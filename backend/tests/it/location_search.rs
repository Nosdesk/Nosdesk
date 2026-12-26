//! `POST /api/location/search` with location off for this process: who may
//! search, the input it refuses, the route absent while the server's switch
//! is off, and `off` for a workspace whose map is off. No test process here
//! sets `LOCATION_ENABLED`, so no workspace's map can be on; searches that
//! find places, through the real server with the switch on, are in
//! `tests/location_enabled.rs`. Packs are built here, tiny, with WoopWoop's
//! own builder.

use std::path::Path;
use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use serde_json::{json, Value};
use uuid::Uuid;
use woopwoop::{Country, PackBuilder, Record};

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::Claims;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::services::location::{Geocoder, LocationService};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:location_search";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    packs: tempfile::TempDir,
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

/// `au.pack` with houses on St Georges Terrace, Perth WA, and `us.pack`
/// with houses in Perth NY: the same words find different places.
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

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(6);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent");
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("seat the agent");
    let packs = tempfile::tempdir().expect("tempdir");
    build_packs(packs.path());
    Fixture {
        pool,
        ws,
        agent,
        packs,
    }
}

async fn search(f: &Fixture, geocoder: Geocoder, viewer: Uuid, body: Value) -> (StatusCode, Value) {
    search_with(f, LocationService::new(geocoder), viewer, body).await
}

async fn search_with(
    f: &Fixture,
    service: LocationService,
    viewer: Uuid,
    body: Value,
) -> (StatusCode, Value) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{viewer}@example.com"),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (chrono::Utc::now().timestamp() + 3600) as usize,
        iat: chrono::Utc::now().timestamp() as usize,
        file_path: None,
    };
    let workspace = WorkspaceContext {
        workspace_id: f.ws.workspace_id,
        workspace_uuid: f.ws.workspace_uuid,
        slug: f.ws.slug.clone(),
        name: f.ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(f.ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .app_data(web::Data::new(Arc::new(service)))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::location::config)),
    )
    .await;
    let req = http_test::TestRequest::post()
        .uri("/api/location/search")
        .set_json(body)
        .to_request();
    let resp = http_test::call_service(&app, req).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[actix_web::test]
async fn only_agents_and_up_may_search() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let body = json!({ "text": "100 St Georges Tce, Perth", "country": "AU" });

    let (status, _) = search(
        &f,
        Geocoder::open_dir(f.packs.path()),
        f.ws.member_uuid,
        body.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    for who in [f.agent, f.ws.admin_uuid] {
        let (status, got) = search(&f, Geocoder::open_dir(f.packs.path()), who, body.clone()).await;
        assert_eq!(status, StatusCode::OK, "{got}");
    }
}

/// A workspace whose map is off searches nothing: `off`, with no country.
/// Here that's every workspace, as the server's switch is off.
#[actix_web::test]
async fn a_workspace_whose_map_is_off_searches_nothing() {
    assert!(!backend::utils::location_gate::enabled());
    let db = common::TestDb::new();
    let f = seed(&db);
    let (status, got) = search(
        &f,
        Geocoder::open_dir(f.packs.path()),
        f.agent,
        json!({ "text": "100 St Georges Tce, Perth", "country": "AU" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["status"], "declined");
    assert_eq!(got["reason"], "off");
    assert_eq!(got["country"], Value::Null);
    assert_eq!(got["candidates"], json!([]));
}

#[actix_web::test]
async fn bad_input_is_refused() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let open = || Geocoder::open_dir(f.packs.path());

    let (status, got) = search(&f, open(), f.agent, json!({ "text": "   " })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(got["code"], "text_required");

    let long = "1 Main St ".repeat(40);
    let (status, got) = search(&f, open(), f.agent, json!({ "text": long })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(got["code"], "text_too_long");

    let (status, got) = search(
        &f,
        open(),
        f.agent,
        json!({ "text": "1 Main St", "country": "Narnia" }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(got["code"], "unknown_country");
}

#[actix_web::test]
async fn with_location_off_for_the_server_the_route_is_absent() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (status, got) = search_with(
        &f,
        LocationService::disabled(),
        f.agent,
        json!({ "text": "100 St Georges Tce, Perth", "country": "AU" }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(got["error"], "No such API route");
}
