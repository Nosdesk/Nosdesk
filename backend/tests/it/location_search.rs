//! `POST /api/location/search`: who may search, what a search answers, the
//! country it runs in (named, typed, or the workspace's locale), and the
//! reasons it gives for finding nothing. Packs are built here, tiny, with
//! WoopWoop's own builder; the geocoder's grouping and ordering are covered
//! by the unit tests in `services::location`.

use std::path::Path;
use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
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

fn set_locale(f: &Fixture, locale: &str) {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        diesel::sql_query(
            "INSERT INTO site_settings DEFAULT VALUES ON CONFLICT (workspace_id) DO NOTHING",
        )
        .execute(c)?;
        diesel::sql_query("UPDATE site_settings SET default_locale = $1")
            .bind::<diesel::sql_types::Text, _>(locale)
            .execute(c)
    })
    .expect("set the workspace locale");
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
        assert_eq!(got["status"], "found");
    }
}

#[actix_web::test]
async fn a_found_place_says_how_exact_it_is_and_where_it_came_from() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (status, got) = search(
        &f,
        Geocoder::open_dir(f.packs.path()),
        f.agent,
        json!({ "text": "100 St Georges Tce, Perth", "country": "au" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["status"], "found");
    assert_eq!(got["country"], "AU");
    assert_eq!(got["country_from"], "request");
    assert_eq!(got["countries"], json!(["AU", "US"]));
    assert_eq!(got["reason"], Value::Null);
    let first = &got["candidates"][0];
    assert_eq!(first["precision"], "house");
    assert_eq!(first["place_confirmed"], true);
    assert_eq!(first["approximate"], false);
    assert_eq!(first["source"], "Test G-NAF");
    assert_eq!(first["region"], "WA");
    assert_eq!(first["country"], "AU");
    assert!(first["label"]
        .as_str()
        .is_some_and(|l| l.contains("St Georges")));
    let lat = first["position"]["lat"].as_f64().expect("lat");
    assert!((lat - -31.95448).abs() < 1e-4, "{lat}");
    assert!(got["candidates"].as_array().is_some_and(|c| c.len() <= 5));
}

#[actix_web::test]
async fn with_no_country_named_the_workspace_locale_picks_one() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let body = json!({ "text": "100 St Georges Tce, Perth" });

    // Workspaces start on en-US, so the search runs in the US and finds
    // Perth, New York, if anything: never Western Australia.
    set_locale(&f, "en-US");
    let (_, got) = search(
        &f,
        Geocoder::open_dir(f.packs.path()),
        f.agent,
        body.clone(),
    )
    .await;
    assert_eq!(got["country"], "US", "{got}");
    assert_eq!(got["country_from"], "locale");
    if got["status"] == "found" {
        let candidates = got["candidates"].as_array().expect("candidates");
        assert!(candidates.iter().all(|c| c["region"] == "NY"), "{got}");
    }

    set_locale(&f, "en-AU");
    let (_, got) = search(&f, Geocoder::open_dir(f.packs.path()), f.agent, body).await;
    assert_eq!(got["country"], "AU", "{got}");
    assert_eq!(got["candidates"][0]["region"], "WA");

    // A country typed at the end beats the locale.
    let (_, got) = search(
        &f,
        Geocoder::open_dir(f.packs.path()),
        f.agent,
        json!({ "text": "5 Main St, Perth NY 12010, USA" }),
    )
    .await;
    assert_eq!(got["country"], "US", "{got}");
    assert_eq!(got["country_from"], "text");
}

#[actix_web::test]
async fn finding_nothing_says_why() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let open = || Geocoder::open_dir(f.packs.path());

    let (status, got) = search(
        &f,
        open(),
        f.agent,
        json!({ "text": "PO Box 12, Perth WA 6000", "country": "AU" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["status"], "declined");
    assert_eq!(got["reason"], "postal_address");
    assert!(
        got["message"]
            .as_str()
            .is_some_and(|m| m.contains("PO box")),
        "{got}"
    );
    assert_eq!(got["candidates"], json!([]));

    let (_, got) = search(
        &f,
        open(),
        f.agent,
        json!({ "text": "1 Queen St, Auckland", "country": "NZ" }),
    )
    .await;
    assert_eq!(got["reason"], "country_not_covered");
    assert_eq!(got["country"], "NZ");
    assert_eq!(got["countries"], json!(["AU", "US"]));

    let (_, got) = search(
        &f,
        Geocoder::off(),
        f.agent,
        json!({ "text": "100 St Georges Tce, Perth", "country": "AU" }),
    )
    .await;
    assert_eq!(got["status"], "declined");
    assert_eq!(got["reason"], "off");
    assert_eq!(got["countries"], json!([]));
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
