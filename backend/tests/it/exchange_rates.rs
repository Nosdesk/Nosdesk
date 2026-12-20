//! Exchange rates: a self-hosted workspace converts with nothing until the
//! server's owner (a platform admin) turns the reference rates on, the scheduled fetch then stores the reference rates
//! once a day (from a fixture here: no test reaches the network), rates an
//! admin enters win and stay in their workspace, and only staff read them.

use std::sync::atomic::{AtomicUsize, Ordering};

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use chrono::{Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::Claims;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::services::exchange_rates::{self as fx, Refreshed};
use backend::sync::actor::ActorContext;
use backend::sync::session::{background_run, run_in_workspace};

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:exchange_rates";
const FIXTURE: &[u8] = include_bytes!("../fixtures/ecb_eurofxref_daily.xml");

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    agent: Uuid,
    /// A platform admin seated as an admin of `ws`: the server's owner.
    owner: Uuid,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent");
    run_in_workspace(&pool, REF, seeded.a.workspace_id, |c| {
        add_membership(
            c,
            seeded.a.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("add the agent");
    let owner = common::insert_user(&mut pool.get().expect("conn"), "Owner").uuid;
    run_in_workspace(&pool, REF, seeded.a.workspace_id, |c| {
        add_membership(
            c,
            seeded.a.workspace_id,
            owner,
            "admin",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("add the owner");
    Fixture {
        pool,
        ws: seeded.a,
        other: seeded.b,
        agent,
        owner,
    }
}

async fn call(
    f: &Fixture,
    ws: &WorkspaceSeed,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, body) = call_raw(f, ws, viewer, method, uri, body).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

async fn call_raw(
    f: &Fixture,
    ws: &WorkspaceSeed,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, actix_web::web::Bytes) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{viewer}@example.com"),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (Utc::now().timestamp() + 3600) as usize,
        iat: Utc::now().timestamp() as usize,
        file_path: None,
    };
    let workspace = WorkspaceContext {
        workspace_id: ws.workspace_id,
        workspace_uuid: ws.workspace_uuid,
        slug: ws.slug.clone(),
        name: ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .configure(backend::handlers::regional::config)
                    .configure(backend::handlers::exchange_rates::config)
                    .configure(backend::handlers::sync::config),
            ),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    (status, http_test::read_body(resp).await)
}

async fn rates(f: &Fixture, ws: &WorkspaceSeed, viewer: Uuid) -> Value {
    let (status, body) = call(f, ws, viewer, Method::GET, "/api/exchange-rates", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

async fn admin(f: &Fixture, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    call(f, &f.ws, f.ws.admin_uuid, method, uri, body).await
}

/// The server's owner chooses the reference rates for `f.ws`.
async fn owner_turns_on_ecb(f: &Fixture) -> Value {
    let (status, state) = call(
        f,
        &f.ws,
        f.owner,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "ecb" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{state}");
    state
}

/// Refresh with the fixture, counting the fetches.
async fn refresh_at(
    f: &Fixture,
    now: chrono::DateTime<Utc>,
    fetches: &AtomicUsize,
) -> anyhow::Result<Refreshed> {
    fx::refresh(&f.pool, now, || async {
        fetches.fetch_add(1, Ordering::SeqCst);
        Ok(FIXTURE.to_vec())
    })
    .await
}

fn stored_rows(f: &Fixture) -> i64 {
    background_run(&f.pool, REF, |c| {
        use diesel::prelude::*;
        backend::schema::exchange_rates::table.count().get_result(c)
    })
    .expect("count")
}

#[actix_web::test]
async fn a_self_hosted_workspace_converts_with_nothing_until_the_servers_owner_turns_rates_on() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let fetches = AtomicUsize::new(0);

    let body = rates(&f, &f.ws, f.agent).await;
    assert_eq!(body["source"], "off", "{body}");
    assert_eq!(body["rates"], json!([]));
    let (_, regional) = admin(&f, Method::GET, "/api/admin/regional", None).await;
    let state = &regional["exchange_rates"];
    assert_eq!(state["source"], "off", "{regional}");
    assert_eq!(state["chosen"], false);
    assert_eq!(state["default_source"], "off");
    assert_eq!(state["fetched_on"], Value::Null);

    // Nobody wants the rates, so nothing is fetched.
    let now = Utc::now();
    assert_eq!(
        refresh_at(&f, now, &fetches).await.expect("refresh"),
        Refreshed::NotWanted
    );
    assert_eq!(fetches.load(Ordering::SeqCst), 0);

    // Only staff read rates, and only admins choose them.
    let (status, _) = call(
        &f,
        &f.ws,
        f.ws.member_uuid,
        Method::GET,
        "/api/exchange-rates",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(
        &f,
        &f.ws,
        f.agent,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "ecb" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "daily" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // A workspace admin chooses no rates or entered ones, but the reference
    // rates make the whole server fetch, so only its owner turns them on.
    assert_eq!(state["ecb_needs_platform_admin"], true, "{regional}");
    let (status, body) = admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "ecb" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    for source in [json!("manual"), json!("off")] {
        let (status, body) = admin(
            &f,
            Method::PUT,
            "/api/admin/exchange-rates",
            Some(json!({ "source": source })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["source"], source);
    }
    assert_eq!(
        refresh_at(&f, now, &fetches).await.expect("refresh"),
        Refreshed::NotWanted
    );

    let state = owner_turns_on_ecb(&f).await;
    assert_eq!(state["source"], "ecb");
    assert_eq!(state["chosen"], true);

    // Now the fetch runs, once a day.
    assert_eq!(
        refresh_at(&f, now, &fetches).await.expect("refresh"),
        Refreshed::Stored {
            date: NaiveDate::from_ymd_opt(2026, 12, 11).expect("day"),
            count: 29
        }
    );
    assert_eq!(
        refresh_at(&f, now + Duration::hours(1), &fetches)
            .await
            .expect("refresh"),
        Refreshed::Fresh
    );
    assert_eq!(fetches.load(Ordering::SeqCst), 1);
    assert!(matches!(
        refresh_at(&f, now + Duration::hours(21), &fetches)
            .await
            .expect("refresh"),
        Refreshed::Stored { .. }
    ));
    assert_eq!(fetches.load(Ordering::SeqCst), 2);
    // The same day again replaces its rates rather than adding rows.
    assert_eq!(stored_rows(&f), 29);

    let body = rates(&f, &f.ws, f.agent).await;
    assert_eq!(body["source"], "ecb");
    assert_eq!(body["stale_after_days"], 7);
    let list = body["rates"].as_array().expect("rates");
    assert_eq!(list.len(), 29, "{body}");
    let usd = list.iter().find(|r| r["quote"] == "USD").expect("USD");
    assert_eq!(
        usd,
        &json!({ "base": "EUR", "quote": "USD", "rate": 1.0512, "date": "2026-12-11", "source": "ecb" })
    );
    let (_, regional) = admin(&f, Method::GET, "/api/admin/regional", None).await;
    assert_eq!(regional["exchange_rates"]["fetched_on"], "2026-12-11");

    // The other workspace never chose, so it still converts with nothing.
    let body = rates(&f, &f.other, f.other.admin_uuid).await;
    assert_eq!(body["source"], "off");
    assert_eq!(body["rates"], json!([]));

    // Back to following the deployment.
    let (_, state) = admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": null })),
    )
    .await;
    assert_eq!(state["source"], "off");
    assert_eq!(state["chosen"], false);
}

#[actix_web::test]
async fn a_failed_fetch_stores_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    owner_turns_on_ecb(&f).await;

    let err = fx::refresh(&f.pool, Utc::now(), || async {
        Err(anyhow::anyhow!("connection refused"))
    })
    .await;
    assert!(err.is_err());
    let err = fx::refresh(&f.pool, Utc::now(), || async {
        Ok(b"<html>Service unavailable</html>".to_vec())
    })
    .await;
    assert!(err.is_err());
    assert_eq!(stored_rows(&f), 0);
}

#[actix_web::test]
async fn rates_an_admin_enters_win_and_stay_in_their_workspace() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let uri = "/api/admin/exchange-rates/manual/USD/AUD";

    let (status, state) = admin(&f, Method::PUT, uri, Some(json!({ "rate": "1.52" }))).await;
    assert_eq!(status, StatusCode::OK, "{state}");
    let manual = state["manual"].as_array().expect("manual");
    assert_eq!(manual.len(), 1);
    assert_eq!(manual[0]["base"], "USD");
    assert_eq!(manual[0]["quote"], "AUD");
    assert_eq!(manual[0]["rate"], 1.52);
    assert_eq!(manual[0]["updated_by"], json!(f.ws.admin_uuid));

    // The same pair the other way round replaces it.
    let (status, state) = admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates/manual/aud/usd",
        Some(json!({ "rate": 0.65 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{state}");
    let manual = state["manual"].as_array().expect("manual");
    assert_eq!(manual.len(), 1, "{state}");
    assert_eq!(manual[0]["base"], "AUD");

    for (uri, body) in [
        (uri, json!({ "rate": "0" })),
        (uri, json!({ "rate": "1,52" })),
        (
            "/api/admin/exchange-rates/manual/AUD/AUD",
            json!({ "rate": "1" }),
        ),
        (
            "/api/admin/exchange-rates/manual/ZZZ/AUD",
            json!({ "rate": "1" }),
        ),
    ] {
        let (status, body) = admin(&f, Method::PUT, uri, Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {body}");
    }
    let (status, _) = call(
        &f,
        &f.ws,
        f.agent,
        Method::PUT,
        uri,
        Some(json!({ "rate": "2" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Off converts with nothing, entered rates included.
    assert_eq!(rates(&f, &f.ws, f.agent).await["rates"], json!([]));
    admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "manual" })),
    )
    .await;
    let body = rates(&f, &f.ws, f.agent).await;
    let list = body["rates"].as_array().expect("rates");
    assert_eq!(list.len(), 1, "{body}");
    assert_eq!(list[0]["source"], "manual");
    assert_eq!(list[0]["rate"], 0.65);

    // The other workspace sees none of them.
    let (_, regional) = call(
        &f,
        &f.other,
        f.other.admin_uuid,
        Method::GET,
        "/api/admin/regional",
        None,
    )
    .await;
    assert_eq!(
        regional["exchange_rates"]["manual"],
        json!([]),
        "{regional}"
    );

    // Removed by naming the pair either way round, once.
    let (status, state) = admin(&f, Method::DELETE, uri, None).await;
    assert_eq!(status, StatusCode::OK, "{state}");
    assert_eq!(state["manual"], json!([]));
    let (status, _) = admin(&f, Method::DELETE, uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Each audit row names its pair.
    #[derive(diesel::QueryableByName)]
    struct Audited {
        #[diesel(sql_type = diesel::sql_types::Text)]
        pk_text: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        op: String,
    }
    let audited: Vec<(String, String)> = background_run(&f.pool, REF, |c| {
        use diesel::prelude::*;
        diesel::sql_query(
            "SELECT pk_text, op::text AS op FROM audit_log \
             WHERE table_name = 'workspace_exchange_rates' AND workspace_id = $1 ORDER BY id",
        )
        .bind::<diesel::sql_types::Integer, _>(f.ws.workspace_id)
        .load::<Audited>(c)
    })
    .expect("read audit rows")
    .into_iter()
    .map(|a| (a.pk_text, a.op))
    .collect();
    let audited: Vec<(&str, &str)> = audited
        .iter()
        .map(|(pk, op)| (pk.as_str(), op.as_str()))
        .collect();
    assert_eq!(
        audited,
        [
            ("USD/AUD", "I"),
            ("USD/AUD", "D"),
            ("AUD/USD", "I"),
            ("AUD/USD", "D"),
        ]
    );
}

#[actix_web::test]
async fn a_staff_bootstrap_carries_the_rates_and_a_requesters_does_not() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "manual" })),
    )
    .await;
    let (status, _) = admin(
        &f,
        Method::PUT,
        "/api/admin/exchange-rates/manual/USD/AUD",
        Some(json!({ "rate": "1.52" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let meta = |viewer: Uuid| {
        let f = &f;
        async move {
            let uri = format!(
                "/api/sync/bootstrap?groups=workspace:{}&schema=test",
                f.ws.workspace_id
            );
            let (status, body) = call_raw(f, &f.ws, viewer, Method::GET, &uri, None).await;
            assert_eq!(status, StatusCode::OK);
            String::from_utf8(body.to_vec())
                .expect("utf8 body")
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find_map(|l| l.get("__meta__").cloned())
                .expect("a __meta__ header")
        }
    };

    // Staff read the same rates `GET /api/exchange-rates` serves.
    let staff = meta(f.agent).await;
    assert_eq!(
        staff["exchange_rates"],
        rates(&f, &f.ws, f.agent).await,
        "{staff}"
    );
    assert_eq!(staff["exchange_rates"]["source"], "manual");
    assert_eq!(staff["exchange_rates"]["rates"][0]["rate"], 1.52);

    let requester = meta(f.ws.member_uuid).await;
    assert_eq!(requester["exchange_rates"], Value::Null, "{requester}");
}
