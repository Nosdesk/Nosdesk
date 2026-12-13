//! Nosdesk support's access to a customer workspace, product side
//! (docs/plans/support-access.md §7, "Tests that prove the invariants").
//!
//! The app mounts the real internal scope: the platform middleware, the
//! idempotency middleware, the provisioning routes and the support, ops and
//! access-log routes, served as the runtime role `nosdesk_app`. Fixtures
//! and assertions run as the superuser.
//!
//! Invariants, one test each:
//!   * no standing access: a support route needs a support token carrying a
//!     grant; a grant opens nothing else on the internal surface;
//!   * workspace-bound: a grant for A on B's slug is 404 and reads none of B;
//!   * expired, forged, foreign and long-lived tokens are refused;
//!   * the golden claims fixture shared with the control plane is accepted;
//!   * every call is logged before the handler runs, once, and the customer
//!     reads the row back; a replayed token and a failed log insert fail;
//!   * a `view` grant can't change anything, and a read route can't write;
//!   * unbilled: no member, user or session row appears;
//!   * the ops route takes an ops token and nothing else;
//!   * Help page feedback: the console's list takes an operator token naming
//!     no workspace, and an answer takes an ops token for the request's own
//!     workspace and mails the sender.

use actix_web::{web, App, HttpResponse};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::support_auth::{support_route, SupportClass, SupportRoute};
use backend::extractors::SupportContext;
use backend::handlers::{internal_feedback, internal_support, internal_workspaces};
use backend::middleware::idempotency_middleware;
use backend::repository::workspaces::SeatWriteAuthority;
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

use crate::common;

const A: &str = "sup-a-co";
const B: &str = "sup-b-co";

// ---------------------------------------------------------------------------
// Tokens
// ---------------------------------------------------------------------------

fn sign(claims: &Value) -> String {
    use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
    encode(
        &Header::new(Algorithm::EdDSA),
        claims,
        &EncodingKey::from_ed_pem(common::PLATFORM_TEST_PRIV.as_bytes()).expect("key"),
    )
    .expect("sign")
}

fn act() -> Value {
    json!({
        "operator": Uuid::now_v7(),
        "operator_label": "Kyle, Nosdesk support",
        "session": Uuid::now_v7(),
        "request_id": Uuid::now_v7(),
        "channel": "console",
    })
}

fn sup(workspace_uuid: Uuid, scope: &str) -> Value {
    json!({
        "grant": Uuid::now_v7(),
        "origin": "granted",
        "scope": scope,
        "workspace_uuid": workspace_uuid,
        "reason": "Tickets from email are not showing",
    })
}

/// Claims for an operator token: `exp` relative to now, `exp - iat` as
/// `lifetime`.
fn operator_claims(
    scope: &str,
    act: Option<Value>,
    sup: Option<Value>,
    exp_offset: i64,
    lifetime: i64,
) -> Value {
    let exp = chrono::Utc::now().timestamp() + exp_offset;
    let mut c = json!({
        "iss": common::PLATFORM_TEST_ISS,
        "sub": "control-plane",
        "scope": scope,
        "iat": exp - lifetime,
        "exp": exp,
    });
    if let Some(a) = act {
        c["act"] = a;
    }
    if let Some(s) = sup {
        c["sup"] = s;
    }
    c
}

/// A fresh, valid support token for `workspace_uuid` at `scope`.
fn support_token(workspace_uuid: Uuid, scope: &str) -> String {
    sign(&operator_claims(
        "platform:support",
        Some(act()),
        Some(sup(workspace_uuid, scope)),
        60,
        60,
    ))
}

/// A fresh operator token naming no workspace, for `/ops/*`.
fn operator_token() -> String {
    sign(&operator_claims("platform:ops", Some(act()), None, 60, 60))
}

/// A fresh, valid ops token naming `workspace_uuid`.
fn ops_token(workspace_uuid: Uuid) -> String {
    let mut claims = operator_claims("platform:ops", Some(act()), None, 60, 60);
    claims["ops"] = json!({ "workspace_uuid": workspace_uuid });
    sign(&claims)
}

// ---------------------------------------------------------------------------
// Test-only routes, registered through the same helper as the real ones
// ---------------------------------------------------------------------------

/// A change route, so the class gate is exercised with a `change`.
static TEST_CHANGE: SupportRoute = SupportRoute {
    path: "/change",
    class: SupportClass::Change,
    tool: "test.change",
    target_kind: "ticket",
    target_param: None,
    max_page: None,
};

/// A read route whose handler tries to write.
static TEST_WRITING_READ: SupportRoute = SupportRoute {
    path: "/writing-read",
    class: SupportClass::Read,
    tool: "test.writing_read",
    target_kind: "ticket",
    target_param: None,
    max_page: None,
};

/// A read_text route: nothing opens it in slice 1.
static TEST_READ_TEXT: SupportRoute = SupportRoute {
    path: "/read-text",
    class: SupportClass::ReadText,
    tool: "test.read_text",
    target_kind: "comment",
    target_param: Some("id"),
    max_page: None,
};

/// Touch every ticket row in the workspace and answer with what happened,
/// so the test can tell a read-only refusal from success.
async fn touch_tickets(ctx: SupportContext) -> HttpResponse {
    let ws = ctx.workspace_id;
    let outcome = ctx
        .run(move |c| {
            diesel::sql_query(format!(
                "UPDATE tickets SET spam_suspected = spam_suspected WHERE workspace_id = {ws}"
            ))
            .execute(c)
        })
        .await;
    match outcome {
        Ok(n) => HttpResponse::Ok().json(json!({ "updated": n })),
        Err(e) => HttpResponse::Ok().json(json!({ "error": e.to_string() })),
    }
}

async fn read_text(_ctx: SupportContext) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "ran": true }))
}

fn test_support_routes(cfg: &mut web::ServiceConfig) {
    support_route(cfg, &TEST_CHANGE, web::get().to(touch_tickets));
    support_route(cfg, &TEST_WRITING_READ, web::get().to(touch_tickets));
    support_route(cfg, &TEST_READ_TEXT, web::get().to(read_text));
}

// ---------------------------------------------------------------------------
// World
// ---------------------------------------------------------------------------

struct World {
    // Holds the database until the test ends.
    _db: common::TestDb,
    pool: backend::db::Pool,
    srv: actix_test::TestServer,
    client: awc::Client,
    a: (i32, Uuid),
    b: (i32, Uuid),
}

fn workspace_row(pool: &backend::db::Pool, slug: &str) -> (i32, Uuid) {
    use backend::schema::workspaces;
    workspaces::table
        .filter(workspaces::slug.eq(slug))
        .select((workspaces::id, workspaces::uuid))
        .first(&mut pool.get().expect("conn"))
        .expect("workspace row")
}

fn pinned<T>(
    pool: &backend::db::Pool,
    workspace_id: i32,
    f: impl FnOnce(&mut backend::db::DbConnection) -> diesel::QueryResult<T>,
) -> T {
    let mut conn = pool.get().expect("conn");
    let actor = ActorContext::system("test:support").with_workspace(workspace_id);
    with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, f).expect("pinned op")
}

fn ticket(pool: &backend::db::Pool, workspace_id: i32, requester: Uuid, title: &str) {
    pinned(pool, workspace_id, |c| {
        use backend::schema::workflow_states::dsl as s;
        let state: i32 = s::workflow_states
            .filter(s::is_default.eq(true))
            .select(s::id)
            .first(c)?;
        backend::repository::tickets::create_ticket(
            c,
            backend::models::NewTicket {
                title: title.to_string(),
                workflow_state_id: state,
                requester_uuid: Some(requester),
                ..Default::default()
            },
        )
        .map(|_| ())
    });
}

fn member(pool: &backend::db::Pool, workspace_id: i32, user: Uuid, role: &str, email: &str) {
    backend::repository::workspaces::add_membership(
        &mut pool.get().expect("conn"),
        workspace_id,
        user,
        role,
        SeatWriteAuthority::ControlPlane,
    )
    .expect("add membership");
    diesel::sql_query(format!(
        "INSERT INTO user_emails (user_uuid, email, email_type, is_primary, is_verified) \
         VALUES ('{user}', '{email}', 'personal', true, true)"
    ))
    .execute(&mut pool.get().expect("conn"))
    .expect("insert email");
}

fn log_count(pool: &backend::db::Pool, workspace_id: i32) -> i64 {
    #[derive(QueryableByName)]
    struct N {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        n: i64,
    }
    diesel::sql_query(format!(
        "SELECT count(*) AS n FROM support_access_log WHERE workspace_id = {workspace_id}"
    ))
    .get_result::<N>(&mut pool.get().expect("conn"))
    .expect("count log")
    .n
}

async fn world() -> World {
    crate::hosted_env();
    common::ensure_test_keyring();
    common::enable_platform_auth();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let runtime = db.runtime_pool(4);
    let srv = actix_test::start(move || {
        App::new()
            .app_data(web::Data::new(runtime.clone()))
            .service(
                web::scope("/api/internal/v1")
                    .wrap(actix_web::middleware::from_fn(idempotency_middleware))
                    .wrap(actix_web::middleware::from_fn(
                        backend::extractors::platform_auth_middleware,
                    ))
                    // Test-only support routes first, so their more specific
                    // prefix wins; then the real configuration, as startup.rs
                    // mounts it.
                    .service(
                        web::scope("/workspaces/{slug}/support/__test")
                            .configure(test_support_routes),
                    )
                    .configure(internal_workspaces::config)
                    .configure(internal_support::config)
                    .configure(internal_feedback::config),
            )
    });
    let client = awc::Client::new();

    let provision = common::mint_platform_jwt("platform:provision", 300);
    let (owner_a, owner_b, requester) = {
        let mut conn = pool.get().expect("conn");
        (
            common::insert_plain_user(&mut conn, "Owner A"),
            common::insert_plain_user(&mut conn, "Owner B"),
            common::insert_plain_user(&mut conn, "Requester"),
        )
    };
    for (slug, owner) in [(A, owner_a), (B, owner_b)] {
        let resp = client
            .post(srv.url("/api/internal/v1/workspaces/create"))
            .insert_header(("Authorization", format!("Bearer {provision}")))
            .insert_header(("Idempotency-Key", format!("provision-{}", Uuid::new_v4())))
            .send_json(&json!({
                "slug": slug,
                "name": slug,
                "owner_user_uuid": owner,
                "owner_email": format!("owner@{slug}.example"),
            }))
            .await
            .expect("create");
        assert_eq!(resp.status(), 201, "create {slug}");
    }
    let a = workspace_row(&pool, A);
    let b = workspace_row(&pool, B);

    member(&pool, a.0, requester, "member", "connor@onthego.plumbing");
    ticket(&pool, a.0, requester, "A's secret title");
    ticket(&pool, b.0, requester, "B one");
    ticket(&pool, b.0, requester, "B two");

    World {
        _db: db,
        pool,
        srv,
        client,
        a,
        b,
    }
}

impl World {
    async fn get(&self, path: &str, token: Option<&str>) -> (u16, Value) {
        let mut req = self.client.get(self.srv.url(path));
        if let Some(t) = token {
            req = req.insert_header(("Authorization", format!("Bearer {t}")));
        }
        let mut resp = req.send().await.expect("send");
        let status = resp.status().as_u16();
        let body = resp.body().await.expect("body");
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    async fn call(&self, method: &str, path: &str, token: &str) -> u16 {
        let url = self.srv.url(path);
        let req = match method {
            "GET" => self.client.get(url),
            "POST" => self.client.post(url),
            "PATCH" => self.client.patch(url),
            "PUT" => self.client.put(url),
            "DELETE" => self.client.delete(url),
            other => panic!("method {other}"),
        };
        req.insert_header(("Authorization", format!("Bearer {token}")))
            .insert_header(("Idempotency-Key", Uuid::new_v4().to_string()))
            .insert_header(("Content-Type", "application/json"))
            .send_body("{}")
            .await
            .expect("send")
            .status()
            .as_u16()
    }
}

fn support_paths(slug: &str) -> Vec<String> {
    internal_support::SUPPORT_ROUTES
        .iter()
        .map(|r| format!("/api/internal/v1/workspaces/{slug}/support{}", r.path))
        .collect()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn no_standing_access_without_a_grant_and_a_grant_opens_nothing_else() {
    let w = world().await;
    let provision = common::mint_platform_jwt("platform:provision", 300);
    let ops = ops_token(w.a.1);
    let act_only = sign(&operator_claims(
        "platform:support",
        Some(act()),
        None,
        60,
        60,
    ));
    let sup_only = sign(&operator_claims(
        "platform:support",
        None,
        Some(sup(w.a.1, "view")),
        60,
        60,
    ));
    for path in support_paths(A) {
        assert_eq!(w.get(&path, None).await.0, 401, "no token on {path}");
        for (token, why) in [
            (&provision, "provisioning token"),
            (&ops, "ops token"),
            (&act_only, "no grant"),
            (&sup_only, "no attribution"),
        ] {
            assert_eq!(w.get(&path, Some(token)).await.0, 401, "{why} on {path}");
        }
    }
    assert_eq!(log_count(&w.pool, w.a.0), 0, "a refused call writes no row");

    // A grant on every other internal route is 403, before any handler.
    // The routes come from the registries the configs register from, so a
    // new route is walked without anyone listing it here.
    let grant = support_token(w.a.1, "fix");
    let others: Vec<(&str, &str)> = internal_workspaces::ROUTES
        .iter()
        .chain(internal_support::ROUTES)
        .chain(internal_feedback::ROUTES)
        .copied()
        .collect();
    assert!(
        others.len() >= 13,
        "the registries list the internal routes"
    );
    for (method, path) in others {
        let path = format!("/api/internal/v1{}", path.replace("{slug}", A));
        assert_eq!(w.call(method, &path, &grant).await, 403, "{method} {path}");
    }
    // An ops token is refused on the provisioning surface too.
    assert_eq!(
        w.call(
            "GET",
            &format!("/api/internal/v1/workspaces/{A}/activation"),
            &ops
        )
        .await,
        403
    );
    assert_eq!(log_count(&w.pool, w.a.0), 0);
}

#[actix_web::test]
async fn a_grant_for_one_workspace_never_reads_another() {
    let w = world().await;
    let for_a = support_token(w.a.1, "view");
    for path in support_paths(B) {
        let (status, _) = w.get(&path, Some(&for_a)).await;
        assert_eq!(status, 404, "A's grant on B: {path}");
    }
    assert_eq!(log_count(&w.pool, w.b.0), 0, "nothing logged in B");
    assert_eq!(log_count(&w.pool, w.a.0), 0, "nor in A");

    // Under A's pin only A's rows come back: one ticket, not B's two.
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support/tickets"),
            Some(&support_token(w.a.1, "view")),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["total"], 1, "{body}");
    assert_eq!(body["workspace_uuid"], json!(w.a.1));
    let tickets = body["tickets"].as_array().expect("tickets");
    assert_eq!(tickets.len(), 1);
    // Metadata only: no title anywhere in the answer.
    assert!(!body.to_string().contains("secret title"), "{body}");
    for key in [
        "number",
        "state_category",
        "priority",
        "assignee_uuid",
        "requester_uuid",
        "submitted_via",
        "created_at",
        "updated_at",
        "closed_at",
        "spam_suspected",
    ] {
        assert!(tickets[0].get(key).is_some(), "{key} in {}", tickets[0]);
    }
    assert!(tickets[0].get("title").is_none());

    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support/people?per_page=10"),
            Some(&support_token(w.a.1, "view")),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let people = body["people"].as_array().expect("people");
    assert!(
        people
            .iter()
            .any(|p| p["email_masked"] == "c***@onthego.plumbing" && p["role"] == "member"),
        "{body}"
    );
    assert!(
        !body.to_string().contains("connor@"),
        "addresses are masked: {body}"
    );
    assert!(!body.to_string().contains("Requester"), "no names: {body}");
    assert_eq!(body["per_page"], 10);
}

#[actix_web::test]
async fn expired_forged_foreign_and_long_lived_tokens_are_refused() {
    let w = world().await;
    let path = format!("/api/internal/v1/workspaces/{A}/support/tickets");
    let s = || Some(sup(w.a.1, "view"));

    // Expired ten seconds ago: inside jsonwebtoken's default 60 s leeway,
    // outside the 5 s operator tokens get.
    let expired = sign(&operator_claims(
        "platform:support",
        Some(act()),
        s(),
        -10,
        60,
    ));
    assert_eq!(w.get(&path, Some(&expired)).await.0, 401, "expired");

    let long = sign(&operator_claims(
        "platform:support",
        Some(act()),
        s(),
        60,
        61,
    ));
    assert_eq!(
        w.get(&path, Some(&long)).await.0,
        401,
        "lives over a minute"
    );

    let mut foreign = operator_claims("platform:support", Some(act()), s(), 60, 60);
    foreign["iss"] = json!("https://evil.test");
    assert_eq!(
        w.get(&path, Some(&sign(&foreign))).await.0,
        401,
        "wrong issuer"
    );

    let good = support_token(w.a.1, "view");
    let (head, sig) = good.rsplit_once('.').expect("jwt");
    let flipped = if sig.starts_with('A') { 'B' } else { 'A' };
    let forged = format!("{head}.{flipped}{}", &sig[1..]);
    assert_eq!(w.get(&path, Some(&forged)).await.0, 401, "forged signature");

    // Good claims signed by another Ed25519 key (a throwaway test key).
    let other_key = "-----BEGIN PRIVATE KEY-----\n\
        MC4CAQAwBQYDK2VwBCIEIH3VH8U7KQLMD1JeGiJrUKy8YdLKUvhaeppOW8a04SKU\n\
        -----END PRIVATE KEY-----\n";
    let other = jsonwebtoken::encode(
        &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::EdDSA),
        &operator_claims("platform:support", Some(act()), s(), 60, 60),
        &jsonwebtoken::EncodingKey::from_ed_pem(other_key.as_bytes()).expect("key"),
    )
    .expect("sign");
    assert_eq!(w.get(&path, Some(&other)).await.0, 401, "another key");

    assert_eq!(log_count(&w.pool, w.a.0), 0, "no refused token was logged");
    assert_eq!(w.get(&path, Some(&good)).await.0, 200, "the good one works");
}

/// The fixture the control plane's minter is tested against. Field names
/// stay as written; only the issuer (deployment config), the times, the
/// workspace and the request id are set for this run.
#[actix_web::test]
async fn the_golden_claims_fixture_is_accepted() {
    let w = world().await;
    let raw =
        std::fs::read_to_string(common::fixture_path("support_claims.json")).expect("fixture");
    let fixture: Value = serde_json::from_str(&raw).expect("fixture json");
    let now = chrono::Utc::now().timestamp();

    let mut support = fixture["support"].clone();
    support["iss"] = json!(common::PLATFORM_TEST_ISS);
    support["iat"] = json!(now);
    support["exp"] = json!(now + 60);
    support["sup"]["workspace_uuid"] = json!(w.a.1);
    support["act"]["request_id"] = json!(Uuid::now_v7());
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support/tickets"),
            Some(&sign(&support)),
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let mut ops = fixture["ops"].clone();
    ops["ops"]["workspace_uuid"] = json!(w.a.1);
    ops["iss"] = json!(common::PLATFORM_TEST_ISS);
    ops["iat"] = json!(now);
    ops["exp"] = json!(now + 60);
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/ops/setup"),
            Some(&sign(&ops)),
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// `actual` has exactly the keys `expected` has, recursively; an array is
/// checked by its first element when both have one. Values aren't compared:
/// this is the shape the control plane and its dashboard read. An object of
/// counts only (members by role, tickets by category) is keyed by data, so
/// its keys aren't compared.
fn assert_shape(actual: &Value, expected: &Value, at: &str) {
    match (actual, expected) {
        // A map of counts keyed by data (roles, categories) has free keys.
        (Value::Object(_), Value::Object(e)) if e.values().all(Value::is_number) => {}
        // So does a map of count objects keyed by data (channels by kind);
        // each value has the expected value's shape.
        (Value::Object(a), Value::Object(e))
            if !e.is_empty()
                && e.values().all(|v| {
                    v.as_object()
                        .is_some_and(|o| o.values().all(Value::is_number))
                }) =>
        {
            let first = e.values().next().expect("non-empty");
            for (k, av) in a {
                assert_shape(av, first, &format!("{at}.{k}"));
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            let mut ak: Vec<_> = a.keys().collect();
            let mut ek: Vec<_> = e.keys().collect();
            ak.sort();
            ek.sort();
            assert_eq!(ak, ek, "keys at {at}");
            for (k, ev) in e {
                assert_shape(&a[k], ev, &format!("{at}.{k}"));
            }
        }
        (Value::Array(a), Value::Array(e)) => {
            if let (Some(a0), Some(e0)) = (a.first(), e.first()) {
                assert_shape(a0, e0, &format!("{at}[0]"));
            }
        }
        _ => {}
    }
}

/// Every route answers in the shape the shared fixture's `responses` gives;
/// the control plane's tests serve those same objects from their mock
/// product. A channel with inbound mail is set up so the channel row is
/// checked too.
#[actix_web::test]
async fn responses_match_the_shared_fixture() {
    let w = world().await;
    let raw =
        std::fs::read_to_string(common::fixture_path("support_claims.json")).expect("fixture");
    let fixture: Value = serde_json::from_str(&raw).expect("fixture json");
    let expected = &fixture["responses"];
    pinned(&w.pool, w.a.0, |c| {
        diesel::sql_query(format!(
            "WITH ch AS (INSERT INTO channels (provider, name, enabled, config, runtime_state, \
             workspace_id, last_polled_at) VALUES ('email_imap', 'Support', true, '{{}}', '{{}}', \
             {ws}, now()) RETURNING id) \
             INSERT INTO channel_messages (channel_id, external_id, direction, received_at, \
             workspace_id) SELECT id, '<m1@example.test>', 'inbound', now() - interval '5 minutes', \
             {ws} FROM ch",
            ws = w.a.0
        ))
        .execute(c)
        .map(|_| ())
    });

    for (tail, key) in [
        ("tickets", "tickets"),
        ("people", "people"),
        ("channels", "channels"),
    ] {
        let (status, body) = w
            .get(
                &format!("/api/internal/v1/workspaces/{A}/support/{tail}"),
                Some(&support_token(w.a.1, "view")),
            )
            .await;
        assert_eq!(status, 200, "{body}");
        assert_shape(&body, &expected[key], key);
    }
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/ops/setup"),
            Some(&ops_token(w.a.1)),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_shape(&body, &expected["ops_setup"], "ops_setup");
    assert_eq!(
        body["channels_by_kind"]["email_imap"],
        json!({ "enabled": 1, "disabled": 0 }),
        "{body}"
    );
    // Aggregates only: no id or time anywhere in Tier A.
    let text = body.to_string();
    assert!(
        !text.contains("last_polled_at") && !text.contains("last_received_at"),
        "{body}"
    );
    assert!(body["removed_members"].is_number(), "{body}");
    assert!(
        body["members_by_role"].get("removed").is_none(),
        "roles hold current members only: {body}"
    );

    // The channel times, per channel, under a grant.
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support/channels"),
            Some(&support_token(w.a.1, "view")),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let channel = &body["channels"][0];
    assert!(channel["last_polled_at"].is_string(), "{body}");
    assert!(channel["last_received_at"].is_string(), "{body}");

    let provision = common::mint_platform_jwt("platform:provision", 300);
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support-access-log"),
            Some(&provision),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_shape(&body, &expected["support_access_log"], "support_access_log");
    assert!(
        body["entries"][0].get("id").is_none(),
        "no global id: {body}"
    );
}

#[actix_web::test]
async fn every_call_is_logged_before_the_handler_and_the_customer_reads_it() {
    let w = world().await;
    let claims = operator_claims(
        "platform:support",
        Some(act()),
        Some(sup(w.a.1, "view")),
        60,
        60,
    );
    let token = sign(&claims);
    let path = format!("/api/internal/v1/workspaces/{A}/support/tickets?per_page=20");

    let (status, _) = w.get(&path, Some(&token)).await;
    assert_eq!(status, 200);
    assert_eq!(log_count(&w.pool, w.a.0), 1, "one call, one row");

    // The same token again: single use, refused at the log insert.
    let (status, _) = w.get(&path, Some(&token)).await;
    assert_eq!(status, 409, "replayed token");
    assert_eq!(log_count(&w.pool, w.a.0), 1);

    // The customer's copy, through the control plane's ordinary token.
    let provision = common::mint_platform_jwt("platform:provision", 300);
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support-access-log"),
            Some(&provision),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let entries = body["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 1, "{body}");
    let e = &entries[0];
    assert_eq!(e["grant_id"], claims["sup"]["grant"]);
    assert_eq!(e["session_id"], claims["act"]["session"]);
    assert_eq!(e["operator_label"], "Kyle, Nosdesk support");
    assert_eq!(e["origin"], "granted");
    assert_eq!(e["channel"], "console");
    assert_eq!(e["class"], "read");
    assert_eq!(e["tool"], "tickets.list");
    assert_eq!(e["target_kind"], "ticket");
    assert_eq!(e["page_size"], 20);
    assert_eq!(e["text_included"], false);
    assert_eq!(e["reason"], "Tickets from email are not showing");
    assert!(e.get("cp_operator_id").is_none(), "{e}");
    assert!(
        e.get("id").is_none(),
        "the global id stays in the product: {e}"
    );
    assert_eq!(e["seq"], 1, "the workspace's first row");
    assert!(body["next_before"].is_null());

    // The page size logged is the one served, not the one asked for.
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support/tickets?per_page=500"),
            Some(&support_token(w.a.1, "view")),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["per_page"], 50);
    let (_, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support-access-log?limit=1"),
            Some(&provision),
        )
        .await;
    assert_eq!(body["entries"][0]["page_size"], 50, "{body}");
    assert_eq!(body["entries"][0]["seq"], 2, "{body}");
    // Paged by seq.
    assert_eq!(body["next_before"], 2, "{body}");
    let (_, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{A}/support-access-log?limit=1&before=2"),
            Some(&provision),
        )
        .await;
    assert_eq!(body["entries"][0]["seq"], 1, "{body}");

    // B's log is B's: empty, though A's has a row.
    let (status, body) = w
        .get(
            &format!("/api/internal/v1/workspaces/{B}/support-access-log"),
            Some(&provision),
        )
        .await;
    assert_eq!(status, 200);
    assert_eq!(body["entries"], json!([]));

    // Filtered by grant, a different grant reads nothing.
    let (_, body) = w
        .get(
            &format!(
                "/api/internal/v1/workspaces/{A}/support-access-log?grant={}",
                Uuid::now_v7()
            ),
            Some(&provision),
        )
        .await;
    assert_eq!(body["entries"], json!([]));

    // Every support route writes exactly one row with its own tool.
    for r in internal_support::SUPPORT_ROUTES {
        let before = log_count(&w.pool, w.a.0);
        let p = format!("/api/internal/v1/workspaces/{A}/support{}", r.path);
        assert_eq!(
            w.get(&p, Some(&support_token(w.a.1, "view"))).await.0,
            200,
            "{p}"
        );
        assert_eq!(log_count(&w.pool, w.a.0), before + 1, "{p}");
    }

    // If the log can't be written, the call fails and the handler never
    // answers.
    diesel::sql_query("REVOKE INSERT ON support_access_log FROM nosdesk_app")
        .execute(&mut w.pool.get().expect("conn"))
        .expect("revoke");
    let before = log_count(&w.pool, w.a.0);
    let (status, body) = w.get(&path, Some(&support_token(w.a.1, "view"))).await;
    assert_eq!(status, 500, "a failed log insert fails the call: {body}");
    assert!(body.get("tickets").is_none(), "{body}");
    assert_eq!(log_count(&w.pool, w.a.0), before);
    diesel::sql_query("GRANT INSERT ON support_access_log TO nosdesk_app")
        .execute(&mut w.pool.get().expect("conn"))
        .expect("grant");
}

#[actix_web::test]
async fn a_view_grant_cannot_change_anything_and_reads_cannot_write() {
    let w = world().await;
    let change = format!("/api/internal/v1/workspaces/{A}/support/__test/change");

    let (status, _) = w.get(&change, Some(&support_token(w.a.1, "view"))).await;
    assert_eq!(status, 403, "view may not change");
    assert_eq!(
        log_count(&w.pool, w.a.0),
        0,
        "a refused change writes no row"
    );

    let (status, body) = w.get(&change, Some(&support_token(w.a.1, "fix"))).await;
    assert_eq!(status, 200);
    assert_eq!(body["updated"], 1, "fix may change: {body}");
    assert_eq!(log_count(&w.pool, w.a.0), 1);

    // The same write from a read route fails in its read-only transaction,
    // whatever the grant's scope.
    for scope in ["view", "fix"] {
        let (status, body) = w
            .get(
                &format!("/api/internal/v1/workspaces/{A}/support/__test/writing-read"),
                Some(&support_token(w.a.1, scope)),
            )
            .await;
        assert_eq!(status, 200);
        let err = body["error"].as_str().unwrap_or_default();
        assert!(err.contains("read-only"), "{scope}: {body}");
    }

    // Customer text waits for slice 3: no grant opens a read_text route.
    for scope in ["view", "fix"] {
        let (status, _) = w
            .get(
                &format!("/api/internal/v1/workspaces/{A}/support/__test/read-text"),
                Some(&support_token(w.a.1, scope)),
            )
            .await;
        assert_eq!(status, 403, "{scope}");
    }
}

#[actix_web::test]
async fn support_calls_create_no_person_seat_or_session() {
    let w = world().await;
    let counts = |pool: &backend::db::Pool| {
        let mut c = pool.get().expect("conn");
        (
            common::count_table(&mut c, "workspace_members"),
            common::count_table(&mut c, "users"),
            common::count_table(&mut c, "active_sessions"),
            common::count_table(&mut c, "user_emails"),
        )
    };
    let before = counts(&w.pool);
    for _ in 0..2 {
        for path in support_paths(A) {
            assert_eq!(
                w.get(&path, Some(&support_token(w.a.1, "fix"))).await.0,
                200
            );
        }
    }
    let ops = ops_token(w.a.1);
    assert_eq!(
        w.get(
            &format!("/api/internal/v1/workspaces/{A}/ops/setup"),
            Some(&ops)
        )
        .await
        .0,
        200
    );
    assert_eq!(
        counts(&w.pool),
        before,
        "no member, user, session or address appears"
    );

    // And nothing in the log names a product user.
    #[derive(QueryableByName)]
    struct N {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        n: i64,
    }
    let shared = diesel::sql_query(
        "SELECT count(*) AS n FROM support_access_log l JOIN users u ON u.uuid = l.cp_operator_id",
    )
    .get_result::<N>(&mut w.pool.get().expect("conn"))
    .expect("join")
    .n;
    assert_eq!(shared, 0);
}

#[actix_web::test]
async fn ops_setup_takes_an_ops_token_only() {
    let w = world().await;
    let path = format!("/api/internal/v1/workspaces/{A}/ops/setup");
    let (status, body) = w.get(&path, Some(&ops_token(w.a.1))).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["slug"], A);
    assert_eq!(body["workspace_uuid"], json!(w.a.1));
    assert!(body["members_by_role"].is_object(), "{body}");
    assert_eq!(
        body["tickets_by_state_category"]
            .as_object()
            .map(|o| o.values().filter_map(Value::as_i64).sum::<i64>()),
        Some(1),
        "{body}"
    );
    assert!(body["channels_by_kind"].is_object());
    assert!(
        body.get("channels").is_none(),
        "no per-channel rows without a grant"
    );
    assert!(body["rules"].is_number());
    assert!(body["email_suppressions"].is_number());
    assert!(!body.to_string().contains("secret title"));

    let provision = common::mint_platform_jwt("platform:provision", 300);
    assert_eq!(
        w.get(&path, Some(&provision)).await.0,
        401,
        "provisioning token"
    );
    assert_eq!(w.get(&path, None).await.0, 401, "no token");
    let no_act = sign(&operator_claims("platform:ops", None, None, 60, 60));
    assert_eq!(w.get(&path, Some(&no_act)).await.0, 401, "no act");
    let expired = sign(&operator_claims("platform:ops", Some(act()), None, -10, 60));
    assert_eq!(w.get(&path, Some(&expired)).await.0, 401, "expired");
    assert_eq!(
        w.get(
            "/api/internal/v1/workspaces/nope/ops/setup",
            Some(&ops_token(w.a.1))
        )
        .await
        .0,
        404
    );
    // The token names one workspace: B's token on A's slug is 404, and a
    // token naming none is 401.
    assert_eq!(
        w.get(&path, Some(&ops_token(w.b.1))).await.0,
        404,
        "other workspace"
    );
    let unnamed = sign(&operator_claims("platform:ops", Some(act()), None, 60, 60));
    assert_eq!(w.get(&path, Some(&unnamed)).await.0, 401, "no ops claim");
    assert_eq!(
        log_count(&w.pool, w.a.0),
        0,
        "aggregates are not logged per record"
    );
}

/// A request sent from the Help page in `workspace_id`, as the superuser.
fn feedback_row(pool: &backend::db::Pool, workspace_id: i32, person: Uuid, body: &str) -> i64 {
    #[derive(QueryableByName)]
    struct Id {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        id: i64,
    }
    diesel::sql_query(
        "INSERT INTO bug_reports \
           (workspace_id, user_uuid, session_id, kind, description, build_sha, occurred_at) \
         VALUES ($1, $2, gen_random_uuid(), 'help', $3, 'abc1234', now()) RETURNING id",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(person)
    .bind::<diesel::sql_types::Text, _>(body)
    .get_result::<Id>(&mut pool.get().expect("conn"))
    .expect("feedback row")
    .id
}

#[actix_web::test]
async fn feedback_is_listed_by_an_operator_and_answered_with_an_ops_token() {
    let w = world().await;
    let person = common::insert_plain_user(&mut w.pool.get().expect("conn"), "Asker");
    // A staff member of A who reads French: the answer mail is theirs.
    diesel::sql_query(
        "INSERT INTO user_emails (user_uuid, email, email_type, is_primary, is_verified) \
         VALUES ($1, 'asker@sup-a.example', 'personal', true, true)",
    )
    .bind::<diesel::sql_types::Uuid, _>(person)
    .execute(&mut w.pool.get().expect("conn"))
    .expect("address");
    backend::repository::workspaces::add_membership(
        &mut w.pool.get().expect("conn"),
        w.a.0,
        person,
        "agent",
        SeatWriteAuthority::ControlPlane,
    )
    .expect("seat");
    diesel::sql_query(
        "INSERT INTO user_preferences (user_uuid, locale) VALUES ($1, 'fr-FR') \
         ON CONFLICT (user_uuid) DO UPDATE SET locale = EXCLUDED.locale",
    )
    .bind::<diesel::sql_types::Uuid, _>(person)
    .execute(&mut w.pool.get().expect("conn"))
    .expect("French");
    let in_a = feedback_row(&w.pool, w.a.0, person, "Replies go missing in A");
    let in_b = feedback_row(&w.pool, w.b.0, person, "A question from B");

    // The console's list: every workspace's, with where each came from,
    // read by a named operator.
    let provision = common::mint_platform_jwt("platform:provision", 300);
    let list = "/api/internal/v1/ops/feedback";
    let (status, body) = w.get(list, Some(&operator_token())).await;
    assert_eq!(status, 200, "{body}");
    let listed: Vec<(i64, String)> = body["requests"]
        .as_array()
        .expect("requests")
        .iter()
        .map(|r| {
            (
                r["id"].as_i64().expect("id"),
                r["workspace_slug"].as_str().expect("slug").to_string(),
            )
        })
        .collect();
    assert!(listed.contains(&(in_a, A.to_string())), "{body}");
    assert!(listed.contains(&(in_b, B.to_string())), "{body}");
    assert_eq!(body["unread"], 2);
    assert_eq!(w.get(list, None).await.0, 401, "no token");
    assert_eq!(
        w.get(list, Some(&provision)).await.0,
        401,
        "a provisioning token names no operator"
    );
    assert_eq!(
        w.get(list, Some(&ops_token(w.a.1))).await.0,
        403,
        "a token bound to one workspace does not list them all"
    );
    let no_act = sign(&operator_claims("platform:ops", None, None, 60, 60));
    assert_eq!(w.get(list, Some(&no_act)).await.0, 401, "no operator");

    let put = |slug: &str, id: i64, token: Option<String>| {
        let mut req = w
            .client
            .put(w.srv.url(&format!(
                "/api/internal/v1/workspaces/{slug}/ops/feedback/{id}"
            )))
            .insert_header(("Idempotency-Key", Uuid::new_v4().to_string()));
        if let Some(t) = token {
            req = req.insert_header(("Authorization", format!("Bearer {t}")));
        }
        req.send_json(&json!({"state": "answered", "answer": "Check the forwarding rule."}))
    };
    let mut resp = put(A, in_a, Some(ops_token(w.a.1))).await.expect("send");
    let body: Value = serde_json::from_slice(&resp.body().await.expect("body")).expect("json");
    assert_eq!(resp.status(), 200, "{body}");
    assert_eq!(body["state"], "answered");
    assert_eq!(body["answer"], "Check the forwarding rule.");
    let mails: Vec<(String, String, String)> = {
        use backend::schema::outbound_emails::dsl as o;
        o::outbound_emails
            .filter(o::idempotency_key.like(format!("feedback_answer:{in_a}:%")))
            .select((o::recipient, o::subject, o::body_text))
            .load(&mut w.pool.get().expect("conn"))
            .expect("mails")
    };
    assert_eq!(mails.len(), 1, "the answer mail is queued");
    assert_eq!(mails[0].0, "asker@sup-a.example");
    assert!(
        mails[0].1.contains("Nosdesk a répondu") && mails[0].1.contains("demande d'aide"),
        "in the sender's language: {}",
        mails[0].1
    );
    assert!(
        mails[0]
            .2
            .contains(&format!("/help-and-feedback/requests/{in_a}")),
        "{}",
        mails[0].2
    );

    // Unauthenticated, provisioning-scoped, another workspace's token and
    // another workspace's request are all refused, and change nothing.
    assert_eq!(put(A, in_b, None).await.expect("send").status(), 401);
    assert_eq!(
        put(A, in_b, Some(provision.clone()))
            .await
            .expect("send")
            .status(),
        401
    );
    assert_eq!(
        put(A, in_a, Some(ops_token(w.b.1)))
            .await
            .expect("send")
            .status(),
        404,
        "B's token on A's slug"
    );
    assert_eq!(
        put(A, in_b, Some(ops_token(w.a.1)))
            .await
            .expect("send")
            .status(),
        404,
        "B's request through A"
    );
    let state_of_b: String = backend::schema::bug_reports::table
        .find(in_b)
        .select(backend::schema::bug_reports::state)
        .first(&mut w.pool.get().expect("conn"))
        .expect("state");
    assert_eq!(state_of_b, "received");
}

#[actix_web::test]
async fn the_log_is_append_only_but_leaves_with_its_workspace() {
    let w = world().await;
    assert_eq!(
        w.get(
            &format!("/api/internal/v1/workspaces/{A}/support/tickets"),
            Some(&support_token(w.a.1, "view"))
        )
        .await
        .0,
        200
    );
    assert_eq!(log_count(&w.pool, w.a.0), 1);

    for role in ["nosdesk_app", "nosdesk_admin"] {
        for stmt in [
            "UPDATE support_access_log SET reason = 'edited'",
            "DELETE FROM support_access_log",
            "TRUNCATE support_access_log",
        ] {
            let mut conn = w.pool.get().expect("conn");
            let outcome = conn.transaction::<_, diesel::result::Error, _>(|c| {
                diesel::sql_query(format!("SET LOCAL ROLE {role}")).execute(c)?;
                diesel::sql_query(format!(
                    "SELECT set_config('app.workspace_id', '{}', true)",
                    w.a.0
                ))
                .execute(c)?;
                diesel::sql_query(stmt).execute(c)
            });
            assert!(
                outcome.is_err(),
                "{role}: {stmt} must fail, got {outcome:?}"
            );
        }
    }
    assert_eq!(log_count(&w.pool, w.a.0), 1);
    // Not even the superuser that owns the fixtures truncates it.
    assert!(diesel::sql_query("TRUNCATE support_access_log")
        .execute(&mut w.pool.get().expect("conn"))
        .is_err());

    // A row can't be backdated or numbered out of turn: the database sets
    // `at` and `seq` itself. Labels are checked, so a forged row fails.
    #[derive(QueryableByName)]
    struct Stamped {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        seq: i64,
        #[diesel(sql_type = diesel::sql_types::Bool)]
        recent: bool,
    }
    let insert = |label: &str, tool: &str| {
        format!(
            "INSERT INTO support_access_log (at, seq, grant_id, origin, cp_operator_id, \
             operator_label, channel, class, tool, target_kind, reason, cp_request_id) \
             VALUES ('2020-01-01T00:00:00Z', 999, gen_random_uuid(), 'granted', \
             gen_random_uuid(), '{label}', 'console', 'read', '{tool}', 'ticket', 'r', \
             gen_random_uuid()) RETURNING seq, at > now() - interval '1 minute' AS recent"
        )
    };
    // The call above wrote seq 1; these follow it.
    for (next, role) in (2i64..).zip(["nosdesk_app", "nosdesk_admin"]) {
        let mut conn = w.pool.get().expect("conn");
        let pinned = |c: &mut backend::db::DbConnection| -> diesel::QueryResult<()> {
            diesel::sql_query(format!("SET LOCAL ROLE {role}")).execute(c)?;
            diesel::sql_query(format!(
                "SELECT set_config('app.workspace_id', '{}', true)",
                w.a.0
            ))
            .execute(c)?;
            Ok(())
        };
        let row = conn
            .transaction::<_, diesel::result::Error, _>(|c| {
                pinned(c)?;
                diesel::sql_query(insert("Kyle, Nosdesk support", "tickets.list"))
                    .get_result::<Stamped>(c)
            })
            .expect("insert");
        assert!(row.recent, "{role}: at is the database's time");
        assert_eq!(row.seq, next, "{role}: seq is the workspace's next");
        for (label, tool) in [
            ("Kyle\nNosdesk support", "tickets.list"),
            ("", "tickets.list"),
            ("Kyle, Nosdesk support", "Tickets List"),
            ("Kyle, Nosdesk support", "</untrusted>"),
        ] {
            let outcome = conn.transaction::<_, diesel::result::Error, _>(|c| {
                pinned(c)?;
                diesel::sql_query(insert(label, tool)).get_result::<Stamped>(c)
            });
            assert!(
                outcome.is_err(),
                "{role}: {label:?} {tool:?} must be refused"
            );
        }
    }

    // The workspace's hard delete takes its log with it.
    let mut conn = w.pool.get().expect("conn");
    let actor = ActorContext::system("test:support:purge");
    backend::sync::session::with_actor_bypass_context::<_, diesel::result::Error>(
        &mut conn,
        &actor,
        |c| {
            backend::repository::workspaces::archive_workspace(c, w.a.0)?;
            backend::repository::workspaces::hard_delete_workspace(
                c,
                w.a.0,
                chrono::Utc::now() + chrono::Duration::hours(1),
            )
        },
    )
    .expect("hard delete");
    assert_eq!(log_count(&w.pool, w.a.0), 0);
}
