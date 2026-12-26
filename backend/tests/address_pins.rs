//! People's address pins with location on for the server (location 1.2, P4).
//!
//! Drives the address routes through actix with a geocoder over tiny packs
//! built here, and the background job's functions directly:
//! - a save places the address inline, text that hashes the same keeps its
//!   pin, and new text is placed again;
//! - a pin set by hand lasts until the text changes, and clearing it places
//!   the address from its text again;
//! - a directory sync keeps its row in place, leaves new text to the job,
//!   and keeps a hand-set pin while the text hashes the same;
//! - turning the map on walks every address in batches, catching text
//!   edited while it was off, and doesn't search again what was recorded as
//!   tried;
//! - turning the map on places the workspace's sites, keeps a site's
//!   hand-set pin, and keeps a home's coordinates out of its sync records;
//! - turning the map on places open tickets' copied addresses, a job at a
//!   site taking the site's pin, and leaves closed tickets and pins set by
//!   hand as they were;
//! - a brief says a place with no pin waits for one, and that no pack
//!   covers it when its country has none loaded;
//! - with the workspace's map off nothing is pinned, sites included;
//! - Admin > Places reads the packs, the default country and how far the
//!   map has got, and Try again searches what the packs couldn't place
//!   (after a new pack, say), leaving closed tickets as they were;
//! - no coordinate reaches a sync action or an audit value.
//!
//! Its own binary: `LOCATION_ENABLED` is read once per process, and every
//! test here needs it on. Location off is `tests/it/address_pins_gate_off.rs`.

#![allow(clippy::expect_used)]

mod common;

use std::path::Path;
use std::sync::{Arc, Once};

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;
use woopwoop::{Country, PackBuilder, Record};

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    AddressParts, Claims, DirectoryAddress, DirectoryContact, Feature, FeatureState, NewTicket,
    Site, Ticket, TicketPlace, TicketUpdate, UserAddress, WorkflowStateCategory,
};
use backend::repository::address_pins::MapWorkspace;
use backend::repository::places::sites::{self, SiteInput};
use backend::repository::places::ticket_places::{self, GivenPin, PlaceInput, PlaceSource};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{user_contact, workspace_features};
use backend::schema::user_addresses;
use backend::services::location::backfill::{self, Tally};
use backend::services::location::{Geocoder, LocationService};
use backend::sync::actor::ActorContext;
use backend::sync::session::{elevate_session_role, reset_session_role, run_in_workspace};
use backend::utils::map_tiles::{MapTiles, TileBase};

use common::{TestDb, TestPool, WorkspaceSeed};

const REF: &str = "test:address_pins";

const AT_100: (f64, f64) = (-31.95448, 115.85782);
const AT_102: (f64, f64) = (-31.95452, 115.85760);

static LOCATION_ON: Once = Once::new();

/// Location on for this process, before anything reads the switch.
fn location_on() {
    LOCATION_ON.call_once(|| std::env::set_var("LOCATION_ENABLED", "true"));
    assert!(backend::utils::location_gate::enabled());
}

fn record(n: &str, at: (f64, f64)) -> Record {
    Record {
        street: "St Georges Terrace".into(),
        number: n.into(),
        locality: "Perth".into(),
        postcode: "6000".into(),
        region: "WA".into(),
        lat: at.0,
        lon: at.1,
    }
}

/// `au.pack`: two houses on St Georges Terrace, Perth WA.
fn build_packs(dir: &Path) {
    let mut au = PackBuilder::for_country("Test G-NAF", Country::Australia);
    au.add(&record("100", AT_100));
    au.add(&record("102", AT_102));
    au.finish(dir.join("au.pack")).expect("au.pack");
}

struct Fixture {
    db: TestDb,
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    agent: Uuid,
    location: Arc<LocationService>,
    _packs: tempfile::TempDir,
}

fn seed() -> Fixture {
    location_on();
    let db = TestDb::new();
    let pool = db.pool_with_size(6);
    let both = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = both.a;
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
    let location = Arc::new(LocationService::new(Geocoder::open_dir(packs.path())));
    Fixture {
        db,
        pool,
        ws,
        other: both.b,
        agent,
        location,
        _packs: packs,
    }
}

impl Fixture {
    fn map(&self, workspace_id: i32, state: FeatureState) {
        run_in_workspace(&self.pool, REF, workspace_id, |c| {
            workspace_features::set_state(c, workspace_id, Feature::Maps, state, None).map_err(
                |e| match e {
                    workspace_features::SetStateError::Db(e) => e,
                    other => panic!("set the map: {other}"),
                },
            )
        })
        .expect("set the map");
    }

    fn map_workspace(&self) -> MapWorkspace {
        let turned_on_at = run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            workspace_features::rows(c, self.ws.workspace_id)
        })
        .expect("features")
        .into_iter()
        .find(|r| r.feature == "maps")
        .map(|r| r.updated_at);
        MapWorkspace {
            workspace_id: self.ws.workspace_id,
            turned_on_at,
        }
    }

    fn row(&self, id: i32) -> UserAddress {
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            user_addresses::table.find(id).first(c)
        })
        .expect("address row")
    }

    fn rows_in(&self, workspace_id: i32) -> Vec<UserAddress> {
        run_in_workspace(&self.pool, REF, workspace_id, |c| {
            user_addresses::table
                .filter(user_addresses::workspace_id.eq(workspace_id))
                .order(user_addresses::id.asc())
                .load(c)
        })
        .expect("address rows")
    }

    /// Call the API as `viewer`.
    async fn call(
        &self,
        viewer: Uuid,
        method: &str,
        uri: &str,
        body: Option<Value>,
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
            workspace_id: self.ws.workspace_id,
            workspace_uuid: self.ws.workspace_uuid,
            slug: self.ws.slug.clone(),
            name: self.ws.slug.clone(),
            organisation_id: None,
            custom_domain: None,
        };
        let corr = Uuid::now_v7();
        let actor = ActorContext::user(viewer, Some(corr)).with_workspace(self.ws.workspace_id);
        let app = http_test::init_service(
            App::new()
                .app_data(web::Data::new(self.pool.clone()))
                .app_data(web::Data::new(self.location.clone()))
                .app_data(web::Data::new(MapTiles::on(TileBase::from_setting(None))))
                .wrap_fn(move |req, srv| {
                    req.extensions_mut().insert(workspace.clone());
                    req.extensions_mut().insert(claims.clone());
                    req.extensions_mut()
                        .insert(RequestContext::new(corr, actor.clone()));
                    srv.call(req)
                })
                .service(
                    web::scope("/api")
                        .configure(backend::handlers::users::config)
                        .configure(backend::handlers::location::config)
                        .configure(backend::handlers::location_setup::config)
                        .configure(backend::handlers::places::config),
                ),
        )
        .await;
        let req = match method {
            "GET" => http_test::TestRequest::get(),
            "POST" => http_test::TestRequest::post(),
            "PUT" => http_test::TestRequest::put(),
            "DELETE" => http_test::TestRequest::delete(),
            other => panic!("method {other}"),
        }
        .uri(uri);
        let req = match body {
            Some(body) => req.set_json(body),
            None => req,
        }
        .to_request();
        let resp = http_test::call_service(&app, req).await;
        let status = resp.status();
        let body = http_test::read_body(resp).await;
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    async fn add(&self, person: Uuid, address: Value) -> Value {
        let (status, body) = self
            .call(
                self.agent,
                "POST",
                &format!("/api/users/{person}/addresses"),
                Some(address),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    async fn edit(&self, person: Uuid, id: i64, address: Value) -> Value {
        let (status, body) = self
            .call(
                self.agent,
                "PUT",
                &format!("/api/users/{person}/addresses/{id}"),
                Some(address),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body
    }

    async fn pin(&self, person: Uuid, id: i64, at: (f64, f64)) -> (StatusCode, Value) {
        self.call(
            self.agent,
            "PUT",
            &format!("/api/users/{person}/addresses/{id}/pin"),
            Some(json!({ "latitude": at.0, "longitude": at.1 })),
        )
        .await
    }

    /// Run `f` the way directory sync does: elevated, pinned to the
    /// workspace.
    fn as_sync<T>(&self, f: impl FnOnce(&mut DbConnection) -> T) -> T {
        let mut conn = self.pool.get().expect("conn");
        let actor = ActorContext::system(REF).with_workspace(self.ws.workspace_id);
        elevate_session_role(&mut conn, &actor).expect("elevate");
        let out = f(&mut conn);
        reset_session_role(&mut conn);
        out
    }

    fn sync_address(&self, person: Uuid, street: &str) {
        let contact = DirectoryContact {
            address: Some(DirectoryAddress {
                street: Some(street.to_string()),
                city: Some("Perth".to_string()),
                region: Some("WA".to_string()),
                postal_code: Some("6000".to_string()),
                country: Some("Australia".to_string()),
            }),
            ..DirectoryContact::default()
        };
        self.as_sync(|c| {
            user_contact::apply_directory_contact(c, person, "microsoft", &contact, None)
                .expect("apply the directory's contact")
        });
    }
}

fn perth(street: &str) -> Value {
    json!({
        "address_type": "home",
        "street": street,
        "city": "Perth",
        "region": "WA",
        "postal_code": "6000",
        "country": "Australia",
    })
}

fn id_of(body: &Value) -> i64 {
    body["id"].as_i64().expect("an id")
}

fn assert_at(pin: &Value, at: (f64, f64)) {
    assert_eq!(pin["status"], "placed", "{pin}");
    assert_eq!(pin["latitude"].as_f64(), Some(at.0), "{pin}");
    assert_eq!(pin["longitude"].as_f64(), Some(at.1), "{pin}");
}

#[actix_web::test]
async fn saving_places_an_address_and_only_new_text_moves_it() {
    let f = seed();
    f.map(f.ws.workspace_id, FeatureState::Shown);
    let person = f.ws.member_uuid;

    let body = f.add(person, perth("100 St Georges Terrace")).await;
    let id = id_of(&body);
    assert_at(&body["pin"], AT_100);
    assert_eq!(body["pin"]["precision"], "house");
    assert_eq!(body["pin"]["approximate"], false);
    for hidden in [
        "address_hash",
        "geocoded_hash",
        "latitude",
        "geocode_source",
    ] {
        assert!(body.get(hidden).is_none(), "{hidden} leaked: {body}");
    }
    let placed = f.row(id as i32);
    assert_eq!(placed.geocode_source.as_deref(), Some("Test G-NAF"));
    assert!(placed
        .address_hash
        .as_deref()
        .is_some_and(|h| h.starts_with("v1:")));
    assert_eq!(placed.geocoded_hash, placed.address_hash);

    // Written another way, it hashes the same: not searched again.
    let body = f.edit(person, id, perth("100 St Georges Tce")).await;
    assert_at(&body["pin"], AT_100);
    assert_eq!(f.row(id as i32).geocoded_at, placed.geocoded_at);

    // New text is placed again.
    let body = f.edit(person, id, perth("102 St Georges Terrace")).await;
    assert_at(&body["pin"], AT_102);
    assert_ne!(f.row(id as i32).address_hash, placed.address_hash);

    // The list carries the pin too.
    let (status, list) = f
        .call(
            f.agent,
            "GET",
            &format!("/api/users/{person}/addresses"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_at(&list[0]["pin"], AT_102);
}

#[actix_web::test]
async fn a_hand_set_pin_lasts_until_the_text_changes() {
    let f = seed();
    f.map(f.ws.workspace_id, FeatureState::Shown);
    let person = f.ws.member_uuid;
    let id = id_of(&f.add(person, perth("100 St Georges Terrace")).await);

    let hand = (-31.9501, 115.8601);
    let (status, body) = f.pin(person, id, hand).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_at(&body["pin"], hand);
    assert_eq!(body["pin"]["precision"], "manual");
    assert_eq!(body["pin"]["approximate"], false);

    // The same text written another way keeps it, and so does a walk.
    let body = f.edit(person, id, perth("100 St Georges Tce")).await;
    assert_at(&body["pin"], hand);
    backfill::walk(&f.pool, &f.location, f.map_workspace(), backfill::BATCH)
        .await
        .expect("walk");
    assert_eq!(f.row(id as i32).latitude, Some(hand.0));

    // New text drops it and is placed from the text.
    let body = f.edit(person, id, perth("102 St Georges Terrace")).await;
    assert_at(&body["pin"], AT_102);
    assert_eq!(body["pin"]["precision"], "house");

    // Clearing a hand-set pin places the address from its text again.
    let (status, _) = f.pin(person, id, hand).await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = f
        .call(
            f.agent,
            "DELETE",
            &format!("/api/users/{person}/addresses/{id}/pin"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_at(&body["pin"], AT_102);
    assert_eq!(body["pin"]["precision"], "house");

    // Off the map, or nothing to pin.
    let (status, body) = f.pin(person, id, (91.0, 0.0)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "pin_off_the_map");
    let country_only = id_of(&f.add(person, json!({ "country": "Australia" })).await);
    let (status, body) = f.pin(person, country_only, hand).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["code"], "address_needed");
    assert_eq!(
        f.add(person, json!({ "country": "Australia" })).await["pin"]["status"],
        "none"
    );

    // An agent can't pin a colleague's address, and pins are staff's to
    // set: a requester can't pin even their own.
    let (status, _) = f.pin(f.ws.admin_uuid, id, hand).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = f
        .call(
            person,
            "PUT",
            &format!("/api/users/{person}/addresses/{id}/pin"),
            Some(json!({ "latitude": hand.0, "longitude": hand.1 })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[actix_web::test]
async fn directory_text_is_placed_by_the_job_and_keeps_a_hand_set_pin() {
    let f = seed();
    f.map(f.ws.workspace_id, FeatureState::Shown);
    let person = f.ws.member_uuid;

    // A sync searches nothing: the row waits for the job.
    f.sync_address(person, "100 St Georges Terrace");
    let synced = f.rows_in(f.ws.workspace_id).pop().expect("the synced row");
    assert_eq!(synced.source.as_deref(), Some("microsoft"));
    assert!(synced.address_hash.is_some());
    assert_eq!(synced.latitude, None);
    let tally = backfill::place_waiting(&f.pool, &f.location, f.ws.workspace_id, 50)
        .await
        .expect("place");
    assert_eq!(tally.placed, 1, "{tally:?}");
    assert_eq!(f.row(synced.id).latitude, Some(AT_100.0));

    // The directory owns the text; a pin is anyone's to set.
    let (status, _) = f
        .edit_status(person, synced.id, perth("1 Elsewhere St"))
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let hand = (-31.9502, 115.8602);
    let (status, body) = f.pin(person, i64::from(synced.id), hand).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // The same text again: the row stays, with its pin, and nothing is
    // written.
    let audit_before = audit_rows(&f, synced.id);
    f.sync_address(person, "100 St Georges Terrace");
    let rows = f.rows_in(f.ws.workspace_id);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, synced.id);
    assert_eq!(rows[0].latitude, Some(hand.0));
    assert_eq!(audit_rows(&f, synced.id), audit_before);

    // New text from the directory drops the pin; the scheduled job places
    // it, on the pool and role production runs it with.
    f.sync_address(person, "102 St Georges Terrace");
    let moved = f.row(synced.id);
    assert_eq!(moved.latitude, None);
    assert!(moved.address_hash.is_some());
    assert_ne!(moved.address_hash, moved.geocoded_hash);
    backend::services::scheduled_jobs::place_address_pins(f.db.job_pool(), f.location.clone())
        .await
        .expect("the scheduled job");
    let placed = f.row(synced.id);
    assert_eq!(placed.latitude, Some(AT_102.0));
    assert_eq!(placed.geocode_source.as_deref(), Some("Test G-NAF"));

    // The directory dropping the address removes the row.
    f.as_sync(|c| {
        user_contact::apply_directory_contact(
            c,
            person,
            "microsoft",
            &DirectoryContact::default(),
            None,
        )
        .expect("apply")
    });
    assert!(f.rows_in(f.ws.workspace_id).is_empty());

    no_coordinate_in_sync_or_audit(&f);
}

#[actix_web::test]
async fn turning_the_map_on_places_every_address_in_batches() {
    let f = seed();
    let person = f.ws.member_uuid;

    // Placed while the map is on, then edited while it is off.
    f.map(f.ws.workspace_id, FeatureState::Shown);
    let edited = id_of(&f.add(person, perth("100 St Georges Terrace")).await);
    f.map(f.ws.workspace_id, FeatureState::Off);
    let body = f
        .edit(person, edited, perth("102 St Georges Terrace"))
        .await;
    assert!(
        body.get("pin").is_none(),
        "no pin while the map is off: {body}"
    );
    let stale = f.row(edited as i32);
    assert_eq!(stale.latitude, Some(AT_100.0), "kept, hidden");

    // Saved while it is off: nothing pin-related is written.
    let mut saved = Vec::new();
    for street in [
        "100 St Georges Terrace",
        "102 St Georges Terrace",
        "PO Box 12",
    ] {
        let body = f.add(person, perth(street)).await;
        assert!(body.get("pin").is_none(), "{body}");
        saved.push(id_of(&body) as i32);
    }
    f.add(person, json!({ "country": "Australia" })).await;
    for id in &saved {
        let row = f.row(*id);
        assert_eq!(
            (row.latitude, row.address_hash.as_deref(), row.geocoded_at),
            (None, None, None),
            "row {id}"
        );
    }
    // Another workspace's map stays off.
    let elsewhere = run_in_workspace(&f.pool, REF, f.other.workspace_id, |c| {
        diesel::insert_into(user_addresses::table)
            .values((
                user_addresses::user_uuid.eq(f.other.member_uuid),
                user_addresses::street.eq("100 St Georges Terrace"),
                user_addresses::city.eq("Perth"),
                user_addresses::country.eq("Australia"),
            ))
            .returning(user_addresses::id)
            .get_result::<i32>(c)
    })
    .expect("another workspace's address");

    f.map(f.ws.workspace_id, FeatureState::Shown);
    let (status, before) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{before}");
    assert_eq!(before["maps_on"], true);
    assert_eq!(before["walking"], false);
    assert_eq!(before["addresses"]["total"], 4, "{before}");
    assert_eq!(before["addresses"]["waiting"], 4, "{before}");
    let (status, _) = f.call(f.agent, "GET", "/api/location/backfill", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "admins only");

    // The scheduler's run walks the workspace, two at a time here.
    let tally = backfill::walk(&f.pool, &f.location, f.map_workspace(), 2)
        .await
        .expect("walk");
    assert_eq!(
        tally,
        Tally {
            placed: 3,
            not_found: 1,
            cleared: 0,
            left_waiting: 0
        }
    );
    assert_eq!(f.row(edited as i32).latitude, Some(AT_102.0), "re-placed");
    assert_eq!(f.row(saved[0]).latitude, Some(AT_100.0));
    assert_eq!(f.row(saved[1]).latitude, Some(AT_102.0));
    let po_box = f.row(saved[2]);
    assert_eq!(po_box.latitude, None);
    assert_eq!(po_box.geocoded_hash, po_box.address_hash);

    let (_, after) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(after["addresses"]["placed"], 3, "{after}");
    assert_eq!(after["addresses"]["not_found"], 1, "{after}");
    assert_eq!(after["addresses"]["waiting"], 0, "{after}");
    assert!(after["walked_at"].is_string(), "{after}");

    // Walked, and nothing waits: a run searches nothing more.
    let again = backfill::run(&f.pool, &f.location).await.expect("run");
    assert_eq!(again, Tally::default());
    let untouched = run_in_workspace(&f.pool, REF, f.other.workspace_id, |c| {
        user_addresses::table
            .find(elsewhere)
            .first::<UserAddress>(c)
    })
    .expect("row");
    assert_eq!((untouched.latitude, untouched.address_hash), (None, None));

    // Turned off and on again, the workspace is walked again; what the
    // packs can't place was recorded as tried and isn't searched again.
    f.map(f.ws.workspace_id, FeatureState::Off);
    f.map(f.ws.workspace_id, FeatureState::Shown);
    let tally = backfill::run(&f.pool, &f.location).await.expect("run");
    assert_eq!(tally, Tally::default());
    assert_eq!(f.row(saved[2]).geocoded_at, po_box.geocoded_at);

    no_coordinate_in_sync_or_audit(&f);
}

#[actix_web::test]
async fn with_the_map_off_nothing_is_pinned() {
    let f = seed();
    let person = f.ws.member_uuid;
    let body = f.add(person, perth("100 St Georges Terrace")).await;
    assert!(body.get("pin").is_none(), "{body}");
    let id = id_of(&body);
    f.edit(person, id, perth("102 St Georges Terrace")).await;

    let (status, body) = f.pin(person, id, (-31.95, 115.86)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "maps_off");
    let (status, body) = f
        .call(
            f.agent,
            "DELETE",
            &format!("/api/users/{person}/addresses/{id}/pin"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    f.sync_address(person, "100 St Georges Terrace");
    let office = f.site(site_input(
        "Head office",
        Some("100 St Georges Terrace"),
        false,
    ));
    assert_eq!(
        backfill::run(&f.pool, &f.location).await.expect("run"),
        Tally::default()
    );
    let office = f.site_now(office.id);
    assert_eq!((office.latitude, office.geocoded_hash), (None, None));
    for row in f.rows_in(f.ws.workspace_id) {
        assert_eq!(
            (
                row.latitude,
                row.geocode_source,
                row.geocoded_at,
                row.geocoded_hash,
                row.address_hash
            ),
            (None, None, None, None, None),
            "row {}",
            row.id
        );
    }
    let (_, status) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(status["maps_on"], false);
}

#[actix_web::test]
async fn turning_the_map_on_places_the_workspaces_sites() {
    let f = seed();
    // Saved while the map is off: hashed, not placed.
    let office = f.site(site_input(
        "Head office",
        Some("100 St Georges Terrace"),
        false,
    ));
    let home = f.site(site_input(
        "Jane's place",
        Some("102 St Georges Terrace"),
        true,
    ));
    let pinned = f.site(site_input("Depot", Some("PO Box 12"), false));
    let van = f.site(SiteInput {
        name: "Van".into(),
        ..SiteInput::default()
    });
    let hand = (-31.9503, 115.8603);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sites::set_pin(c, &PlaceReader::System, pinned.id, hand.0, hand.1).map_err(place_error)
    })
    .expect("pin the depot by hand");
    assert!(office.address_hash.is_some());
    assert_eq!(office.latitude, None);

    f.map(f.ws.workspace_id, FeatureState::Shown);
    let (_, before) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(
        before["sites"],
        json!({ "total": 3, "placed": 1, "waiting": 2, "not_found": 0 }),
        "{before}"
    );

    // The scheduled job, on the pool and role production runs it with.
    backend::services::scheduled_jobs::place_address_pins(f.db.job_pool(), f.location.clone())
        .await
        .expect("the scheduled job");
    let office = f.site_now(office.id);
    assert_eq!(
        (office.latitude, office.longitude),
        (Some(AT_100.0), Some(AT_100.1))
    );
    assert_eq!(office.geocoded_hash, office.address_hash);
    assert_eq!(f.site_now(home.id).latitude, Some(AT_102.0));
    assert_eq!(f.site_now(pinned.id).latitude, Some(hand.0), "set by hand");
    assert_eq!(f.site_now(van.id).latitude, None);

    let (_, after) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(
        after["sites"],
        json!({ "total": 3, "placed": 3, "waiting": 0, "not_found": 0 }),
        "{after}"
    );

    // A business site's pin travels in its sync record; a home's never.
    let mut conn = f.pool.get().expect("conn");
    let home_records: Vec<Text> = diesel::sql_query(
        "SELECT data::text AS text FROM sync_actions \
         WHERE aggregate = 'site' AND aggregate_id = $1",
    )
    .bind::<diesel::sql_types::Text, _>(home.id.to_string())
    .load(&mut conn)
    .expect("the home's sync records");
    assert!(!home_records.is_empty());
    for record in &home_records {
        assert!(!record.text.contains("115.857"), "{}", record.text);
    }
}

fn site_input(name: &str, street: Option<&str>, residential: bool) -> SiteInput {
    SiteInput {
        name: name.into(),
        street: street.map(str::to_string),
        city: Some("Perth".into()),
        region: Some("WA".into()),
        postal_code: Some("6000".into()),
        country: Some("Australia".into()),
        residential,
        ..SiteInput::default()
    }
}

fn place_error(e: PlaceError) -> diesel::result::Error {
    match e {
        PlaceError::Db(e) => e,
        other => panic!("place write refused: {other:?}"),
    }
}

impl Fixture {
    fn site(&self, input: SiteInput) -> Site {
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            sites::create(c, &PlaceReader::System, input).map_err(place_error)
        })
        .expect("a site")
    }

    fn site_now(&self, id: i32) -> Site {
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            sites::get(c, &PlaceReader::System, id)
        })
        .expect("read the site")
        .expect("the site")
    }

    async fn edit_status(&self, person: Uuid, id: i32, address: Value) -> (StatusCode, Value) {
        self.call(
            self.agent,
            "PUT",
            &format!("/api/users/{person}/addresses/{id}"),
            Some(address),
        )
        .await
    }
}

#[derive(QueryableByName, Debug, PartialEq)]
struct Text {
    #[diesel(sql_type = diesel::sql_types::Text)]
    text: String,
}

fn audit_rows(f: &Fixture, id: i32) -> Vec<String> {
    let mut conn = f.pool.get().expect("conn");
    diesel::sql_query(
        "SELECT concat_ws('|', op, before_jsonb::text, after_jsonb::text) AS text \
         FROM audit_log WHERE table_name = 'user_addresses' AND pk_text = $1 \
         ORDER BY occurred_at, id",
    )
    .bind::<diesel::sql_types::Text, _>(id.to_string())
    .load::<Text>(&mut conn)
    .expect("audit rows")
    .into_iter()
    .map(|r| r.text)
    .collect()
}

/// Neither the sync stream nor the audit log holds a coordinate or an
/// address of the workspace's people.
fn no_coordinate_in_sync_or_audit(f: &Fixture) {
    let mut conn = f.pool.get().expect("conn");
    let sync: Vec<Text> = diesel::sql_query("SELECT data::text AS text FROM sync_actions")
        .load(&mut conn)
        .expect("sync actions");
    let audit: Vec<Text> = diesel::sql_query(
        "SELECT concat_ws('|', before_jsonb::text, after_jsonb::text) AS text \
         FROM audit_log WHERE table_name = 'user_addresses'",
    )
    .load(&mut conn)
    .expect("audit rows");
    assert!(!audit.is_empty(), "the address writes are audited");
    let needles = [
        "-31.95",
        "115.8",
        "St Georges",
        "\"latitude\":",
        "\"longitude\":",
        "\"street\":",
        "v1:",
    ];
    for row in sync.iter().chain(audit.iter()) {
        for needle in needles {
            assert!(!row.text.contains(needle), "{needle} in {}", row.text);
        }
    }
    assert!(
        audit
            .iter()
            .any(|r| r.text.contains("\"latitude_changed\": true")),
        "the audit says a pin changed, without its value"
    );
}

/// A ticket at `source`, open or closed, its place set while it was open.
fn job(f: &Fixture, title: &str, source: PlaceSource, closed: bool) -> i32 {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let ticket: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: title.to_string(),
                workflow_state_id: state.id,
                ..Default::default()
            })
            .get_result(c)?;
        ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            ticket.id,
            &PlaceInput {
                source,
                residential: None,
            },
            None,
            None,
        )
        .map_err(place_error)?;
        if closed {
            let done = backend::repository::workflow_states::first_in_category(
                c,
                WorkflowStateCategory::Done,
            )?;
            backend::repository::tickets::update_ticket_partial(
                c,
                ticket.id,
                TicketUpdate {
                    workflow_state_id: Some(done.id),
                    ..Default::default()
                },
                None,
            )
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        }
        Ok(ticket.id)
    })
    .expect("a job")
}

fn typed(street: &str, pin: Option<(f64, f64)>) -> PlaceSource {
    PlaceSource::Typed {
        address: AddressParts {
            street: Some(street.into()),
            city: Some("Perth".into()),
            region: Some("WA".into()),
            postal_code: Some("6000".into()),
            country: Some("Australia".into()),
        },
        pin: pin.map(|(latitude, longitude)| GivenPin::Manual {
            latitude,
            longitude,
        }),
    }
}

impl Fixture {
    fn place_of(&self, ticket: i32) -> TicketPlace {
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            backend::schema::ticket_places::table
                .find(ticket)
                .select(TicketPlace::as_select())
                .first(c)
        })
        .expect("the place")
    }
}

/// Every column a place holds, to tell an untouched place from one written.
fn columns(p: &TicketPlace) -> String {
    format!("{p:?}")
}

#[actix_web::test]
async fn turning_the_map_on_places_open_tickets_places_and_leaves_closed_ones() {
    let f = seed();
    // Saved while the map is off: hashed, not placed.
    let office = f.site(site_input(
        "Head office",
        Some("102 St Georges Terrace"),
        false,
    ));
    let open = job(
        &f,
        "Leaking tap",
        typed("100 St Georges Terrace", None),
        false,
    );
    let closed = job(&f, "Old job", typed("100 St Georges Terrace", None), true);
    let by_hand = (-31.9503, 115.8603);
    let pinned = job(
        &f,
        "Pinned by hand",
        typed("100 St Georges Terrace", Some(by_hand)),
        false,
    );
    let at_office = job(
        &f,
        "At the office",
        PlaceSource::Site {
            site_id: Some(office.id),
            location_id: None,
        },
        false,
    );
    let po_box = job(&f, "Post", typed("PO Box 12", None), false);
    let pin_only = job(
        &f,
        "A pin",
        PlaceSource::Pin {
            latitude: by_hand.0,
            longitude: by_hand.1,
        },
        false,
    );
    for ticket in [open, closed, at_office, po_box] {
        let place = f.place_of(ticket);
        assert!(place.address_hash.is_some(), "{ticket}");
        assert_eq!(place.latitude, None, "{ticket}");
    }
    // Open tickets with an address to place; a closed one and a bare pin
    // aren't counted.
    let untouched: Vec<(i32, String)> = [closed, pinned, pin_only]
        .into_iter()
        .map(|t| (t, columns(&f.place_of(t))))
        .collect();

    // With the map off, nothing is placed.
    backend::services::scheduled_jobs::place_address_pins(f.db.job_pool(), f.location.clone())
        .await
        .expect("the scheduled job");
    assert_eq!(f.place_of(open).latitude, None);

    f.map(f.ws.workspace_id, FeatureState::Shown);
    let (_, before) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(
        before["open_tickets"],
        json!({ "total": 4, "placed": 1, "waiting": 3, "not_found": 0 }),
        "{before}"
    );
    backend::services::scheduled_jobs::place_address_pins(f.db.job_pool(), f.location.clone())
        .await
        .expect("the scheduled job");

    let placed = f.place_of(open);
    assert_eq!(
        (placed.latitude, placed.longitude),
        (Some(AT_100.0), Some(AT_100.1))
    );
    assert_eq!(placed.geocoded_hash, placed.address_hash);
    let office_job = f.place_of(at_office);
    assert_eq!(
        (office_job.latitude, office_job.longitude),
        (Some(AT_102.0), Some(AT_102.1)),
        "the office's pin followed to its open job"
    );
    let post = f.place_of(po_box);
    assert_eq!(post.latitude, None);
    assert_eq!(post.geocoded_hash, post.address_hash, "tried, not found");
    for (ticket, was) in &untouched {
        assert_eq!(
            &columns(&f.place_of(*ticket)),
            was,
            "ticket {ticket} untouched"
        );
    }
    let (_, after) = f
        .call(f.ws.admin_uuid, "GET", "/api/location/backfill", None)
        .await;
    assert_eq!(
        after["open_tickets"],
        json!({ "total": 4, "placed": 3, "waiting": 0, "not_found": 1 }),
        "{after}"
    );

    // Each placed job went out as a quiet record of ids and flags.
    let mut conn = f.pool.get().expect("conn");
    let records: Vec<Text> = diesel::sql_query(
        "SELECT data::text AS text FROM sync_actions \
         WHERE aggregate = 'ticket_place' AND event_type = 'ticket_place.placed'",
    )
    .load(&mut conn)
    .expect("the placed records");
    assert_eq!(records.len(), 2, "the typed job and the PO box");
    for record in &records {
        for needle in ["-31.95", "115.8", "St Georges"] {
            assert!(!record.text.contains(needle), "{needle} in {}", record.text);
        }
    }
}

#[actix_web::test]
async fn a_brief_says_when_no_pack_covers_a_places_country() {
    let f = seed();
    let perth = f.site(site_input(
        "Head office",
        Some("100 St Georges Terrace"),
        false,
    ));
    let auckland = f.site(SiteInput {
        name: "Auckland office".into(),
        street: Some("1 Queen St".into()),
        city: Some("Auckland".into()),
        country: Some("NZ".into()),
        ..SiteInput::default()
    });
    let (status, brief) = f
        .call(
            f.agent,
            "GET",
            &format!("/api/places/sites/{}/brief", perth.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{brief}");
    assert_eq!(brief["gaps"], json!(["no_pin"]), "a pack covers Australia");
    let (status, brief) = f
        .call(
            f.agent,
            "GET",
            &format!("/api/places/sites/{}/brief", auckland.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{brief}");
    assert_eq!(brief["gaps"], json!(["no_pin", "no_pack"]), "{brief}");
}

const AT_HAY: (f64, f64) = (-31.94672, 115.82551);

fn subiaco(street: &str) -> AddressParts {
    AddressParts {
        street: Some(street.into()),
        city: Some("Subiaco".into()),
        region: Some("WA".into()),
        postal_code: Some("6008".into()),
        country: Some("Australia".into()),
    }
}

/// The first packs, and a Subiaco house they don't hold.
fn with_subiaco(dir: &Path) {
    let mut au = PackBuilder::for_country("Test G-NAF, later", Country::Australia);
    au.add(&record("100", AT_100));
    au.add(&record("102", AT_102));
    au.add(&Record {
        street: "Hay Street".into(),
        number: "12".into(),
        locality: "Subiaco".into(),
        postcode: "6008".into(),
        region: "WA".into(),
        lat: AT_HAY.0,
        lon: AT_HAY.1,
    });
    au.finish(dir.join("au.pack")).expect("au.pack");
}

fn close(f: &Fixture, ticket: i32) {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let done = backend::repository::workflow_states::first_in_category(
            c,
            WorkflowStateCategory::Done,
        )?;
        backend::repository::tickets::update_ticket_partial(
            c,
            ticket,
            TicketUpdate {
                workflow_state_id: Some(done.id),
                ..Default::default()
            },
            None,
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("close the job");
}

#[actix_web::test]
async fn admin_places_reads_the_packs_and_try_again_searches_what_wasnt_found() {
    let f = seed();
    f.map(f.ws.workspace_id, FeatureState::Shown);
    let person = f.ws.member_uuid;
    let mut hay = perth("12 Hay Street");
    hay["city"] = json!("Subiaco");
    hay["postal_code"] = json!("6008");
    let at_hay = id_of(&f.add(person, hay).await) as i32;
    let po_box = id_of(&f.add(person, perth("PO Box 12")).await) as i32;
    let mut site = site_input("Subiaco office", Some("12 Hay Street"), false);
    site.city = Some("Subiaco".into());
    site.postal_code = Some("6008".into());
    let site = f.site(site);
    let open = job(
        &f,
        "Subiaco job",
        PlaceSource::Typed {
            address: subiaco("12 Hay Street"),
            pin: None,
        },
        false,
    );
    let later_closed = job(
        &f,
        "Old Subiaco job",
        PlaceSource::Typed {
            address: subiaco("12 Hay Street"),
            pin: None,
        },
        false,
    );

    // The first packs have no Subiaco: each is tried and not found.
    backfill::walk(&f.pool, &f.location, f.map_workspace(), BATCH_OF_TEN)
        .await
        .expect("walk");
    close(&f, later_closed);
    let closed_before = columns(&f.place_of(later_closed));
    assert_eq!(f.row(at_hay).geocoded_hash, f.row(at_hay).address_hash);

    let (status, view) = f
        .call(f.ws.admin_uuid, "GET", "/api/admin/places", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["location_enabled"], true);
    assert_eq!(
        view["tiles"],
        json!({
            "base": "https://maps.nosdesk.com",
            "archive_version": "20261103",
            "nosdesk_host": true,
        })
    );
    assert_eq!(view["packs_folder"], "read");
    assert_eq!(view["packs"][0]["file"], "au.pack");
    assert_eq!(view["packs"][0]["country"], "AU");
    assert_eq!(view["packs"][0]["source"], "Test G-NAF");
    assert_eq!(view["packs"][0]["notice_from"], "built_in");
    assert!(view["packs"][0]["notice"]
        .as_str()
        .is_some_and(|n| n.contains("Geoscape")));
    assert_eq!(view["skipped"], json!([]));
    assert_eq!(
        view["default_country"],
        json!({ "code": "AU", "from": "only_country", "covered": true })
    );
    let backfill = &view["backfill"];
    assert_eq!(backfill["maps_on"], true);
    assert_eq!(backfill["addresses"]["not_found"], 2, "{backfill}");
    assert_eq!(backfill["sites"]["not_found"], 1, "{backfill}");
    assert_eq!(backfill["open_tickets"]["not_found"], 1, "{backfill}");
    let (status, _) = f.call(f.agent, "GET", "/api/admin/places", None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "admins only");

    // Staff read the credits: the same packs, each with its notice.
    let (status, credits) = f.call(f.agent, "GET", "/api/location/credits", None).await;
    assert_eq!(status, StatusCode::OK, "{credits}");
    assert_eq!(credits["packs"], view["packs"]);
    assert_eq!(credits["tiles"], view["tiles"]);

    // A pack that covers Subiaco arrives. What was tried stays tried.
    let later = tempfile::tempdir().expect("tempdir");
    with_subiaco(later.path());
    let newer = Arc::new(LocationService::new(Geocoder::open_dir(later.path())));
    let tally = backfill::run(&f.pool, &newer).await.expect("run");
    assert_eq!(tally, Tally::default(), "nothing searched again by itself");
    assert_eq!(f.row(at_hay).latitude, None);

    let (status, _) = f
        .call(f.agent, "POST", "/api/admin/places/backfill/retry", None)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "admins only");
    let (status, body) = f
        .call(
            f.ws.admin_uuid,
            "POST",
            "/api/admin/places/backfill/retry",
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["retried"], 4,
        "two addresses, the site and the open job"
    );
    let backfill = &body["places"]["backfill"];
    assert_eq!(backfill["addresses"]["waiting"], 2, "{backfill}");
    assert_eq!(backfill["addresses"]["not_found"], 0, "{backfill}");
    assert_eq!(backfill["open_tickets"]["waiting"], 1, "{backfill}");

    // Any process searches them on its next run: the rows say so.
    let tally = backfill::run(&f.pool, &newer).await.expect("run");
    assert_eq!(
        tally,
        Tally {
            placed: 3,
            not_found: 1,
            cleared: 0,
            left_waiting: 0
        }
    );
    assert_eq!(f.row(at_hay).latitude, Some(AT_HAY.0));
    assert_eq!(f.site_now(site.id).latitude, Some(AT_HAY.0));
    assert_eq!(f.place_of(open).latitude, Some(AT_HAY.0));
    let post = f.row(po_box);
    assert_eq!((post.latitude, post.geocoded_hash.is_some()), (None, true));
    assert_eq!(
        columns(&f.place_of(later_closed)),
        closed_before,
        "a closed job keeps what it had"
    );

    // With the map off there's nothing to search.
    f.map(f.ws.workspace_id, FeatureState::Off);
    let (status, body) = f
        .call(
            f.ws.admin_uuid,
            "POST",
            "/api/admin/places/backfill/retry",
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "maps_off");
}

const BATCH_OF_TEN: i64 = 10;
