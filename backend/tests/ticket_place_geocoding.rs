//! A ticket's copied address with no pin is placed in the same write while
//! location is on for the server and the workspace's map is on (location
//! 1.2, P7), by the rule sites use (`services::places::geocode`): one place
//! found is the pin, an address the packs can't place is settled as tried,
//! and with the workspace's map off nothing is searched.
//!
//! Standalone, with one test: `LOCATION_ENABLED` is read once per process.

#![allow(clippy::expect_used)]

mod common;

use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;
use woopwoop::{Country, PackBuilder, Record};

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, Feature, FeatureState, NewTicket, Ticket, TicketPlace};
use backend::repository::places::sites::{self, SiteInput};
use backend::repository::places::PlaceReader;
use backend::services::location::{Geocoder, LocationService};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use common::{TestPool, WorkspaceSeed};

const REF: &str = "test:ticket_place_geocoding";

fn build_pack(dir: &std::path::Path) {
    let mut au = PackBuilder::for_country("Test G-NAF", Country::Australia);
    for (n, lat, lon) in [("100", -31.95448, 115.85782), ("102", -31.95452, 115.85760)] {
        au.add(&Record {
            street: "St Georges Terrace".into(),
            number: n.into(),
            locality: "Perth".into(),
            postcode: "6000".into(),
            region: "WA".into(),
            lat,
            lon,
        });
    }
    au.finish(dir.join("au.pack")).expect("au.pack");
}

fn ticket(pool: &TestPool, ws: i32) -> i32 {
    run_in_workspace(pool, REF, ws, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "A job".to_string(),
                workflow_state_id: state.id,
                ..Default::default()
            })
            .get_result(c)?;
        Ok(t.id)
    })
    .expect("a ticket")
}

fn stored(pool: &TestPool, ws: i32, ticket_id: i32) -> TicketPlace {
    run_in_workspace(pool, REF, ws, |c| {
        backend::schema::ticket_places::table
            .find(ticket_id)
            .select(TicketPlace::as_select())
            .first(c)
    })
    .expect("the place")
}

async fn put(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    location: Arc<LocationService>,
    ticket_id: i32,
    body: Value,
) -> (StatusCode, Value) {
    let viewer = ws.admin_uuid;
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Admin".to_string(),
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
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(location))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::ticket_places::config)),
    )
    .await;
    let req = http_test::TestRequest::default()
        .method(Method::PUT)
        .uri(&format!("/api/tickets/{ticket_id}/place"))
        .set_json(body)
        .to_request();
    let resp = http_test::call_service(&app, req).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[actix_web::test]
async fn a_copy_with_no_pin_is_placed_while_the_workspaces_map_is_on() {
    std::env::set_var("LOCATION_ENABLED", "true");
    assert!(backend::utils::location_gate::enabled());
    common::ensure_test_keyring();
    let packs = tempfile::tempdir().expect("tempdir");
    build_pack(packs.path());
    let location = Arc::new(LocationService::new(Geocoder::open_dir(packs.path())));

    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let two = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let (on, off) = (two.a, two.b);
    run_in_workspace(&pool, REF, on.workspace_id, |c| {
        backend::repository::workspace_features::set_state(
            c,
            on.workspace_id,
            Feature::Maps,
            FeatureState::Shown,
            None,
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        Ok(())
    })
    .expect("turn the map on");

    let perth = json!({
        "address": {
            "street": "100 St Georges Terrace",
            "city": "Perth",
            "region": "WA",
            "postal_code": "6000",
            "country": "AU"
        }
    });

    // Typed, with no pin: placed in the write.
    let typed = ticket(&pool, on.workspace_id);
    let (status, got) = put(&pool, &on, location.clone(), typed, perth.clone()).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["latitude"], -31.95448, "{got}");
    assert_eq!(got["precision"], "house");
    assert_eq!(got["geocode_source"], "Test G-NAF");
    let p = stored(&pool, on.workspace_id, typed);
    assert_eq!(p.geocoded_hash, p.address_hash, "settled for this text");

    // A site with no pin: the copy is placed, the site is left to its own
    // geocoding.
    let site = {
        let mut out = None;
        run_in_workspace(&pool, REF, on.workspace_id, |c| {
            out = Some(sites::create(
                c,
                &PlaceReader::Staff,
                SiteInput {
                    name: "Perth office".into(),
                    street: Some("102 St Georges Terrace".into()),
                    city: Some("Perth".into()),
                    region: Some("WA".into()),
                    postal_code: Some("6000".into()),
                    country: Some("AU".into()),
                    ..Default::default()
                },
            ));
            Ok(())
        })
        .expect("run");
        out.expect("ran").expect("a site")
    };
    assert_eq!(site.latitude, None);
    let linked = ticket(&pool, on.workspace_id);
    let (status, got) = put(
        &pool,
        &on,
        location.clone(),
        linked,
        json!({ "site_id": site.id }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["latitude"], -31.95452, "{got}");
    assert_eq!(got["site_id"], site.id);

    // A street the packs don't hold, in a town they do: the town, and it
    // says so.
    let unknown_street = ticket(&pool, on.workspace_id);
    let (status, got) = put(
        &pool,
        &on,
        location.clone(),
        unknown_street,
        json!({ "address": { "street": "999 Nowhere Rd", "city": "Perth", "region": "WA",
                             "postal_code": "6000", "country": "AU" } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["precision"], "locality", "{got}");

    // An address that isn't a place on a map: no pin, settled as tried.
    let po_box = ticket(&pool, on.workspace_id);
    let (status, got) = put(
        &pool,
        &on,
        location.clone(),
        po_box,
        json!({ "address": { "street": "PO Box 12", "city": "Perth", "region": "WA",
                             "postal_code": "6000", "country": "AU" } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["has_point"], false, "{got}");
    let p = stored(&pool, on.workspace_id, po_box);
    assert!(p.address_hash.is_some());
    assert_eq!(p.geocoded_hash, p.address_hash, "not searched again");

    // A pin given is kept: nothing is searched.
    let pinned = ticket(&pool, on.workspace_id);
    let mut body = perth.clone();
    body["pin"] = json!({ "latitude": -31.9, "longitude": 115.9 });
    let (_, got) = put(&pool, &on, location.clone(), pinned, body).await;
    assert_eq!(got["latitude"], -31.9);
    assert_eq!(got["precision"], "manual");

    // A person's address copies its own pin while it stands for the text,
    // and nothing is searched for it.
    let parts = backend::models::AddressParts {
        street: Some("5 Hay St".into()),
        city: Some("Perth".into()),
        region: Some("WA".into()),
        postal_code: Some("6000".into()),
        country: Some("AU".into()),
    };
    let hash = sites::address_fields(&parts)
        .address_hash()
        .expect("hashed");
    let address_id: i32 = run_in_workspace(&pool, REF, on.workspace_id, |c| {
        #[derive(QueryableByName)]
        struct Id {
            #[diesel(sql_type = diesel::sql_types::Integer)]
            id: i32,
        }
        diesel::sql_query(
            "INSERT INTO user_addresses (user_uuid, address_type, is_primary, street, city, \
               region, postal_code, country, latitude, longitude, geocode_source, \
               geocoded_at, geocoded_hash, address_hash) \
             VALUES ($1, 'home', true, '5 Hay St', 'Perth', 'WA', '6000', 'AU', -31.951, \
               115.861, 'manual', now(), $2, $2) RETURNING id",
        )
        .bind::<diesel::sql_types::Uuid, _>(on.member_uuid)
        .bind::<diesel::sql_types::Text, _>(&hash)
        .get_result::<Id>(c)
        .map(|r| r.id)
    })
    .expect("an address");
    let homed = ticket(&pool, on.workspace_id);
    let (status, got) = put(
        &pool,
        &on,
        location.clone(),
        homed,
        json!({ "address_id": address_id }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["latitude"], -31.951, "{got}");
    assert_eq!(got["precision"], "manual");
    assert_eq!(got["residential"], true);

    // The other workspace's map is off: nothing is searched.
    let elsewhere = ticket(&pool, off.workspace_id);
    let (status, got) = put(&pool, &off, location, elsewhere, perth).await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(got["has_point"], false);
    let p = stored(&pool, off.workspace_id, elsewhere);
    assert_eq!(p.geocoded_hash, None, "not tried while the map is off");
}
