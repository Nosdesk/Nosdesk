//! Admin > Places and the map credits with location off for this process
//! (location 1.2, P21): both routes are mounted and say location is off, the
//! retry is refused, and only staff read credits, only admins the rest. With
//! location on, through packs and the map, they're in
//! `tests/address_pins.rs`.

use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use serde_json::Value;
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::Claims;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::services::location::LocationService;
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;
use backend::utils::map_tiles::MapTiles;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:location_setup";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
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
    Fixture { pool, ws, agent }
}

async fn call(f: &Fixture, viewer: Uuid, method: &str, uri: &str) -> (StatusCode, Value) {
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
            .app_data(web::Data::new(Arc::new(LocationService::disabled())))
            .app_data(web::Data::new(MapTiles::off()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::location_setup::config)),
    )
    .await;
    let req = match method {
        "GET" => http_test::TestRequest::get(),
        "POST" => http_test::TestRequest::post(),
        other => panic!("method {other}"),
    }
    .uri(uri)
    .to_request();
    let resp = http_test::call_service(&app, req).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[actix_web::test]
async fn with_location_off_both_pages_say_so_and_nothing_is_retried() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let (status, credits) = call(&f, f.agent, "GET", "/api/location/credits").await;
    assert_eq!(status, StatusCode::OK, "{credits}");
    assert_eq!(credits["location_enabled"], false);
    assert!(credits["tiles"].is_null(), "{credits}");
    assert_eq!(credits["packs"], serde_json::json!([]));

    let (status, places) = call(&f, f.ws.admin_uuid, "GET", "/api/admin/places").await;
    assert_eq!(status, StatusCode::OK, "{places}");
    assert_eq!(places["location_enabled"], false);
    for key in ["tiles", "packs_folder", "default_country", "backfill"] {
        assert!(places[key].is_null(), "{key}: {places}");
    }

    let (status, body) = call(
        &f,
        f.ws.admin_uuid,
        "POST",
        "/api/admin/places/backfill/retry",
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "location_off");
}

#[actix_web::test]
async fn credits_are_for_staff_and_admin_places_for_admins() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let (status, _) = call(&f, f.ws.member_uuid, "GET", "/api/location/credits").await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a requester sees no map");
    for who in [f.agent, f.ws.admin_uuid] {
        let (status, body) = call(&f, who, "GET", "/api/location/credits").await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    for who in [f.ws.member_uuid, f.agent] {
        let (status, _) = call(&f, who, "GET", "/api/admin/places").await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = call(&f, who, "POST", "/api/admin/places/backfill/retry").await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
}
