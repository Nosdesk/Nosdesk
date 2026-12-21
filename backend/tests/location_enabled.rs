//! Location with the server's switch on, through the real server.
//!
//! Boots `startup::build_server` on an ephemeral port with `LOCATION_ENABLED`
//! on and `LOCATION_PACKS_DIR` pointing at tiny packs built here with
//! WoopWoop's own builder, then drives it over HTTP: real sign-in sessions
//! and API tokens, the `/api` rate limiter on Redis, token scopes, the
//! workspace's `maps` engine, and every app-level middleware.
//!
//! What it checks:
//! - `/api/config` names the tile host and archive, and the page's policy
//!   admits the tile host;
//! - with the workspace's map off a search reads `off`; an admin turns the
//!   map on through the features route;
//! - a staff session finds a house, settles the country from the request,
//!   the workspace locale an admin set, or asks; PO boxes and countries with
//!   no packs say why;
//! - a requester is refused, and an API token needs `places:read`;
//! - a site saved with an address is placed while the workspace's map is
//!   on, and not while it is off;
//! - saving a requester's address places it on the map;
//! - no search reaches the network: every HTTP client that honours the proxy
//!   settings is pointed at a trap that counts connections.
//!
//! Standalone, with one test: `LOCATION_ENABLED` is read once per process,
//! and `build_server` reads its settings from the process environment.

#![allow(clippy::expect_used)]

mod common;

use std::net::TcpListener;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use backend::config::Config;
use backend::startup::build_server;
use serde_json::{json, Value};
use woopwoop::{Country, PackBuilder, Record};

fn test_redis() -> String {
    std::env::var("TEST_REDIS_URL").expect(
        "TEST_REDIS_URL not set. Bring up the dev stack (redis on 127.0.0.1:63799) \
         or set TEST_REDIS_URL; CI provides it.",
    )
}

fn record(
    n: &str,
    street: &str,
    town: &str,
    region: &str,
    postcode: &str,
    at: (f64, f64),
) -> Record {
    Record {
        street: street.into(),
        number: n.into(),
        locality: town.into(),
        postcode: postcode.into(),
        region: region.into(),
        lat: at.0,
        lon: at.1,
    }
}

/// `au.pack` with houses on St Georges Terrace, Perth WA, and `us.pack` with
/// houses in Perth NY.
fn build_packs(dir: &Path) {
    let mut au = PackBuilder::for_country("Test G-NAF", Country::Australia);
    au.add(&record(
        "100",
        "St Georges Terrace",
        "Perth",
        "WA",
        "6000",
        (-31.95448, 115.85782),
    ));
    au.add(&record(
        "102",
        "St Georges Terrace",
        "Perth",
        "WA",
        "6000",
        (-31.95452, 115.85760),
    ));
    au.finish(dir.join("au.pack")).expect("au.pack");
    let mut us = PackBuilder::for_country("Test addresses", Country::UnitedStates);
    us.add(&record(
        "5",
        "Main Street",
        "Perth",
        "NY",
        "12010",
        (43.01761, -74.26688),
    ));
    us.add(&record(
        "7",
        "Main Street",
        "Perth",
        "NY",
        "12010",
        (43.01770, -74.26690),
    ));
    us.finish(dir.join("us.pack")).expect("us.pack");
}

/// A proxy that answers nothing and counts who connects. The process's
/// proxy settings point here, so any outbound request from a client that
/// honours them (reqwest does) is counted.
fn proxy_trap() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind the trap");
    let addr = listener.local_addr().expect("trap address");
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            seen.fetch_add(1, Ordering::SeqCst);
            drop(stream);
        }
    });
    (format!("http://{addr}"), count)
}

/// A person seated in `ws` with `role`.
fn person(
    conn: &mut backend::db::DbConnection,
    ws: i32,
    name: &str,
    role: &str,
) -> backend::models::User {
    let uuid = common::insert_plain_user(conn, name);
    common::seat(conn, ws, uuid, role);
    backend::repository::users::find_active_by_uuid(&uuid, conn).expect("user")
}

struct Client {
    http: reqwest::Client,
    base: String,
}

impl Client {
    /// `method path` with `bearer`: status and body.
    async fn call(
        &self,
        bearer: &str,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> (u16, Value) {
        let mut req = self
            .http
            .request(method, format!("{}{path}", self.base))
            .bearer_auth(bearer);
        if let Some(body) = body {
            req = req.json(&body);
        }
        let resp = req.send().await.expect("request");
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn search(&self, bearer: &str, body: Value) -> (u16, Value) {
        let resp = self
            .http
            .post(format!("{}/api/location/search", self.base))
            .bearer_auth(bearer)
            .json(&body)
            .send()
            .await
            .expect("POST /api/location/search");
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }
}

#[actix_web::test]
async fn location_through_the_real_server() {
    // `build_server` sets up the keyring itself, so set its keys here rather
    // than through `common::ensure_test_keyring`. The JWT secret signs the
    // sessions below and the server checks them with it.
    std::env::set_var(
        "MFA_KEK_V1",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    );
    std::env::set_var("JWT_SECRET", "test-jwt-secret-32-characters-min-for-tests");
    let db = common::TestDb::new();
    let pool = db.pool();
    let redis = test_redis();
    let packs = tempfile::tempdir().expect("packs dir");
    build_packs(packs.path());
    let (trap, outbound) = proxy_trap();

    // The only test in its binary, so these can't race another test.
    std::env::set_var("LOCATION_ENABLED", "true");
    std::env::set_var("LOCATION_PACKS_DIR", packs.path());
    std::env::set_var("DATABASE_URL", db.url());
    std::env::set_var("MIGRATION_DATABASE_URL", db.url());
    std::env::set_var("REDIS_URL", &redis);
    let scratch = tempfile::tempdir().expect("scratch dir");
    std::env::set_var("NOSDESK_UPLOAD_DIR", scratch.path().join("uploads"));
    std::env::set_var("SEARCH_INDEX_PATH", scratch.path().join("search"));
    std::env::set_var("NOSDESK_REGISTRY_URL", "");
    for name in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ] {
        std::env::set_var(name, &trap);
    }
    std::env::set_var("NO_PROXY", "127.0.0.1,localhost");
    std::env::set_var("no_proxy", "127.0.0.1,localhost");

    let config = Config::from_source(&|k| match k {
        "ENVIRONMENT" => Some("development".to_string()),
        "JWT_SECRET" => Some("0123456789abcdef0123456789abcdef01".to_string()),
        "REDIS_URL" => Some(redis.clone()),
        _ => None,
    })
    .expect("test config builds");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let addr = listener.local_addr().expect("local_addr");
    let built = build_server(config, listener)
        .await
        .expect("build_server boots");
    let handle = built.server.handle();
    let scheduler = built.scheduler_shutdown.clone();
    let server_task = actix_web::rt::spawn(built.server);

    let client = Client {
        http: reqwest::Client::builder()
            .no_proxy()
            .build()
            .expect("client"),
        base: format!("http://{addr}"),
    };

    // People in the bootstrap workspace: an admin, an agent and a requester.
    let ws = backend::middleware::WorkspaceContextConfig::initialise(&pool)
        .expect("workspace context")
        .bootstrap
        .expect("the bootstrap workspace")
        .workspace_id;
    let mut conn = pool.get().expect("conn");
    let admin = common::insert_user(&mut conn, "Admin");
    common::seat(&mut conn, ws, admin.uuid, "owner");
    let agent = person(&mut conn, ws, "Agent", "agent");
    let requester = person(&mut conn, ws, "Requester", "member");
    let places_token = common::mint_scoped_api_token(&mut conn, &agent, "places", &["places:read"]);
    let tickets_token =
        common::mint_scoped_api_token(&mut conn, &agent, "tickets", &["tickets:read"]);
    drop(conn);
    let (admin_s, agent_s, requester_s) = (
        common::session_bearer(&pool, &admin),
        common::session_bearer(&pool, &agent),
        common::session_bearer(&pool, &requester),
    );

    // The client learns where tiles are, and the page's policy admits them.
    let config: Value = client
        .http
        .get(format!("{}/api/config", client.base))
        .send()
        .await
        .expect("GET /api/config")
        .json()
        .await
        .expect("config json");
    assert_eq!(config["location_enabled"], true, "{config}");
    assert_eq!(config["tile_base"], "https://maps.nosdesk.com");
    assert_eq!(config["tile_archive_version"], "20261103");
    let health = client
        .http
        .get(format!("{}/health", client.base))
        .send()
        .await
        .expect("GET /health");
    let csp = health
        .headers()
        .get("content-security-policy")
        .or_else(|| health.headers().get("content-security-policy-report-only"))
        .and_then(|v| v.to_str().ok())
        .expect("a CSP header")
        .to_string();
    let img_src = csp
        .split(';')
        .map(str::trim)
        .find(|d| d.starts_with("img-src"))
        .expect("img-src");
    assert!(img_src.contains("https://maps.nosdesk.com"), "{img_src}");

    let before = outbound.load(Ordering::SeqCst);
    let perth = json!({ "text": "100 St Georges Tce, Perth", "country": "AU" });

    // The workspace's map starts off: nothing is searched.
    let (status, got) = client.search(&agent_s, perth.clone()).await;
    assert_eq!(status, 200, "{got}");
    assert_eq!(got["status"], "declined");
    assert_eq!(got["reason"], "off");
    // A site saved while the map is off isn't placed.
    let (status, depot) = client
        .call(
            &agent_s,
            reqwest::Method::POST,
            "/api/places/sites",
            Some(json!({
                "name": "Perth depot",
                "street": "102 St Georges Tce",
                "city": "Perth",
                "region": "WA",
                "postal_code": "6000",
                "country": "Australia",
            })),
        )
        .await;
    assert_eq!(status, 201, "{depot}");
    assert_eq!(depot["has_pin"], false, "{depot}");

    // An admin turns it on.
    let resp = client
        .http
        .patch(format!("{}/api/admin/workspace/features", client.base))
        .bearer_auth(&admin_s)
        .json(&json!({ "feature": "maps", "state": "shown" }))
        .send()
        .await
        .expect("PATCH features");
    assert_eq!(resp.status().as_u16(), 200, "{:?}", resp.text().await);

    // A staff session finds the house.
    let (status, got) = client.search(&agent_s, perth.clone()).await;
    assert_eq!(status, 200, "{got}");
    assert_eq!(got["status"], "found", "{got}");
    assert_eq!(got["country"], "AU");
    assert_eq!(got["country_from"], "request");
    assert_eq!(got["countries"], json!(["AU", "US"]));
    let first = &got["candidates"][0];
    assert_eq!(first["precision"], "house");
    assert_eq!(first["approximate"], false);
    assert_eq!(first["region"], "WA");
    assert!(got["candidates"].as_array().is_some_and(|c| c.len() <= 5));

    // With the map on, a site saved with an address is placed as it saves.
    let (status, office) = client
        .call(
            &agent_s,
            reqwest::Method::POST,
            "/api/places/sites",
            Some(json!({
                "name": "Perth office",
                "street": "100 St Georges Terrace",
                "city": "Perth",
                "region": "WA",
                "postal_code": "6000",
                "country": "Australia",
            })),
        )
        .await;
    assert_eq!(status, 201, "{office}");
    assert_eq!(office["has_pin"], true, "{office}");
    assert_eq!(office["precision"], "house");
    assert_eq!(office["latitude"], -31.95448);
    // Clearing the depot's pin places it from its address now.
    let (status, depot) = client
        .call(
            &agent_s,
            reqwest::Method::DELETE,
            &format!("/api/places/sites/{}/pin", depot["id"]),
            None,
        )
        .await;
    assert_eq!(status, 200, "{depot}");
    assert_eq!(depot["precision"], "house", "{depot}");
    assert_eq!(depot["latitude"], -31.95452);

    // With no country named and none in the workspace's regional settings,
    // two loaded countries make the search ask.
    let untyped = json!({ "text": "100 St Georges Tce, Perth" });
    let (_, got) = client.search(&agent_s, untyped.clone()).await;
    assert_eq!(got["reason"], "country_needed", "{got}");
    // The workspace's country picks it, whatever its language says.
    {
        use diesel::RunQueryDsl;
        diesel::sql_query(
            "UPDATE site_settings SET country_code = 'AU', default_locale = 'en-US' WHERE workspace_id = $1",
        )
        .bind::<diesel::sql_types::Integer, _>(ws)
        .execute(&mut pool.get().expect("conn"))
        .expect("set the workspace country");
    }
    let (_, got) = client.search(&agent_s, untyped).await;
    assert_eq!(got["country"], "AU", "{got}");
    assert_eq!(got["country_from"], "regional");
    assert_eq!(got["candidates"][0]["region"], "WA");

    // Finding nothing says why.
    let (_, got) = client
        .search(
            &agent_s,
            json!({ "text": "PO Box 12, Perth WA 6000", "country": "AU" }),
        )
        .await;
    assert_eq!(got["reason"], "postal_address", "{got}");
    assert!(got["message"]
        .as_str()
        .is_some_and(|m| m.contains("PO box")));
    let (_, got) = client
        .search(
            &agent_s,
            json!({ "text": "1 Queen St, Auckland", "country": "NZ" }),
        )
        .await;
    assert_eq!(got["reason"], "country_not_covered", "{got}");

    // A requester is refused; an API token needs places:read.
    let (status, _) = client.search(&requester_s, perth.clone()).await;
    assert_eq!(status, 403);
    let (status, got) = client.search(&places_token, perth.clone()).await;
    assert_eq!(status, 200, "{got}");
    assert_eq!(got["status"], "found");
    let (status, _) = client.search(&tickets_token, perth).await;
    assert_eq!(status, 403);

    // Saving a requester's address places it on the map as it is saved.
    let resp = client
        .http
        .post(format!(
            "{}/api/users/{}/addresses",
            client.base, requester.uuid
        ))
        .bearer_auth(&agent_s)
        .json(&json!({
            "street": "100 St Georges Terrace",
            "city": "Perth",
            "region": "WA",
            "postal_code": "6000",
            "country": "Australia",
        }))
        .send()
        .await
        .expect("POST an address");
    assert_eq!(resp.status().as_u16(), 200);
    let address: Value = resp.json().await.expect("address json");
    assert_eq!(address["pin"]["status"], "placed", "{address}");
    assert_eq!(address["pin"]["precision"], "house", "{address}");

    // Nothing above went out.
    assert_eq!(
        outbound.load(Ordering::SeqCst),
        before,
        "a search made an outbound connection"
    );

    scheduler.cancel();
    handle.stop(true).await;
    let _ = server_task.await;
}
