//! People's addresses with location off for the server (no
//! `LOCATION_ENABLED` in this process): everything is as it was before pins.
//! Even with a workspace's map row stored as on, a save, an edit and a
//! directory sync write no pin column, responses carry no pin, the pin
//! routes answer as absent and the background job does nothing. The audit
//! log keeps no address values either way. Location on is
//! `tests/address_pins.rs`.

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

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    Claims, DirectoryAddress, DirectoryContact, Feature, FeatureState, UserAddress,
};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{user_contact, workspace_features};
use backend::schema::user_addresses;
use backend::services::location::backfill::{self, Tally};
use backend::services::location::{Geocoder, LocationService};
use backend::sync::actor::ActorContext;
use backend::sync::session::{elevate_session_role, reset_session_role, run_in_workspace};

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:address_pins_gate_off";

fn build_packs(dir: &Path) {
    let mut au = PackBuilder::for_country("Test G-NAF", Country::Australia);
    au.add(&Record {
        street: "St Georges Terrace".into(),
        number: "100".into(),
        locality: "Perth".into(),
        postcode: "6000".into(),
        region: "WA".into(),
        lat: -31.95448,
        lon: 115.85782,
    });
    au.finish(dir.join("au.pack")).expect("au.pack");
}

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    location: Arc<LocationService>,
    _packs: tempfile::TempDir,
}

fn seed(db: &common::TestDb) -> Fixture {
    assert!(!backend::utils::location_gate::enabled());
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
        )?;
        // A map row stored as on: with location off it reads as off.
        workspace_features::set_state(c, ws.workspace_id, Feature::Maps, FeatureState::Shown, None)
            .map_err(|e| match e {
                workspace_features::SetStateError::Db(e) => e,
                other => panic!("set the map: {other}"),
            })?;
        Ok(())
    })
    .expect("seat the agent and store the map on");
    let packs = tempfile::tempdir().expect("tempdir");
    build_packs(packs.path());
    let location = Arc::new(LocationService::new(Geocoder::open_dir(packs.path())));
    Fixture {
        pool,
        ws,
        agent,
        location,
        _packs: packs,
    }
}

impl Fixture {
    async fn call(&self, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let viewer = self.agent;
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
                .wrap_fn(move |req, srv| {
                    req.extensions_mut().insert(workspace.clone());
                    req.extensions_mut().insert(claims.clone());
                    req.extensions_mut()
                        .insert(RequestContext::new(corr, actor.clone()));
                    srv.call(req)
                })
                .service(web::scope("/api").configure(backend::handlers::users::config)),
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

    fn rows(&self) -> Vec<UserAddress> {
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            user_addresses::table
                .filter(user_addresses::workspace_id.eq(self.ws.workspace_id))
                .order(user_addresses::id.asc())
                .load(c)
        })
        .expect("address rows")
    }

    fn as_sync<T>(&self, f: impl FnOnce(&mut DbConnection) -> T) -> T {
        let mut conn = self.pool.get().expect("conn");
        let actor = ActorContext::system(REF).with_workspace(self.ws.workspace_id);
        elevate_session_role(&mut conn, &actor).expect("elevate");
        let out = f(&mut conn);
        reset_session_role(&mut conn);
        out
    }

    fn sync_address(&self, person: Uuid, street: Option<&str>) {
        let contact = DirectoryContact {
            address: street.map(|street| DirectoryAddress {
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

fn no_pin_columns(row: &UserAddress) {
    assert_eq!(
        (
            row.latitude,
            row.longitude,
            row.geocode_precision.as_deref(),
            row.geocode_source.as_deref(),
            row.geocode_place_confirmed,
            row.geocoded_at,
            row.geocoded_hash.as_deref(),
            row.address_hash.as_deref(),
        ),
        (None, None, None, None, None, None, None, None),
        "row {}",
        row.id
    );
}

#[actix_web::test]
async fn with_location_off_nothing_is_pinned() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let person = f.ws.member_uuid;
    let address = json!({
        "street": "100 St Georges Terrace",
        "city": "Perth",
        "region": "WA",
        "postal_code": "6000",
        "country": "Australia",
    });

    let (status, body) = f
        .call(
            "POST",
            &format!("/api/users/{person}/addresses"),
            Some(address.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.get("pin").is_none(), "{body}");
    let id = body["id"].as_i64().expect("id");
    let (status, body) = f
        .call(
            "PUT",
            &format!("/api/users/{person}/addresses/{id}"),
            Some(json!({ "street": "102 St Georges Terrace", "city": "Perth" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.get("pin").is_none(), "{body}");
    let (status, list) = f
        .call("GET", &format!("/api/users/{person}/addresses"), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(list[0].get("pin").is_none(), "{list}");

    // The pin routes aren't there.
    for method in ["PUT", "DELETE"] {
        let (status, _) = f
            .call(
                method,
                &format!("/api/users/{person}/addresses/{id}/pin"),
                Some(json!({ "latitude": -31.95, "longitude": 115.86 })),
            )
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method}");
    }

    // A directory sync keeps its row in place and writes no pin either.
    f.sync_address(f.agent, Some("100 St Georges Terrace"));
    let synced = f
        .rows()
        .into_iter()
        .find(|r| r.user_uuid == f.agent)
        .expect("synced");
    f.sync_address(f.agent, Some("100 St Georges Terrace"));
    f.sync_address(f.agent, Some("102 St Georges Terrace"));
    let kept = f
        .rows()
        .into_iter()
        .find(|r| r.user_uuid == f.agent)
        .expect("kept");
    assert_eq!(kept.id, synced.id, "updated in place");
    assert_eq!(kept.street.as_deref(), Some("102 St Georges Terrace"));

    // The job does nothing.
    assert_eq!(
        backfill::run(&f.pool, &f.location).await.expect("run"),
        Tally::default()
    );
    for row in f.rows() {
        no_pin_columns(&row);
    }

    f.sync_address(f.agent, None);
    assert!(f.rows().iter().all(|r| r.user_uuid != f.agent), "removed");
}

#[derive(QueryableByName)]
struct Audit {
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Jsonb>)]
    before_jsonb: Option<Value>,
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Jsonb>)]
    after_jsonb: Option<Value>,
}

#[actix_web::test]
async fn the_audit_log_records_that_an_address_changed_never_the_address() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let person = f.ws.member_uuid;
    let (_, body) = f
        .call(
            "POST",
            &format!("/api/users/{person}/addresses"),
            Some(json!({ "street": "100 St Georges Terrace", "city": "Perth" })),
        )
        .await;
    let id = body["id"].as_i64().expect("id");
    f.call(
        "PUT",
        &format!("/api/users/{person}/addresses/{id}"),
        Some(json!({ "street": "102 St Georges Terrace", "city": "Perth", "label": "Home" })),
    )
    .await;

    let rows: Vec<Audit> = diesel::sql_query(
        "SELECT before_jsonb, after_jsonb FROM audit_log \
         WHERE table_name = 'user_addresses' AND pk_text = $1 ORDER BY id",
    )
    .bind::<diesel::sql_types::Text, _>(id.to_string())
    .load(&mut f.pool.get().expect("conn"))
    .expect("audit rows");
    assert_eq!(rows.len(), 2, "an insert and an update");
    for side in rows.iter().flat_map(|r| [&r.before_jsonb, &r.after_jsonb]) {
        let Some(side) = side else { continue };
        for column in [
            "street",
            "city",
            "region",
            "postal_code",
            "country",
            "latitude",
            "longitude",
            "address_hash",
            "geocoded_hash",
        ] {
            assert!(side.get(column).is_none(), "{column} valued in {side}");
        }
    }
    let update = rows[1].after_jsonb.as_ref().expect("after");
    assert_eq!(update["street_changed"], true, "{update}");
    assert_eq!(update["city_changed"], false, "{update}");
    // Someone can type a name or a place into the label, so it is identity too.
    assert!(update.get("label").is_none(), "{update}");
    assert_eq!(update["label_changed"], true, "{update}");
    assert!(
        update["is_primary"].is_boolean(),
        "flags keep their values: {update}"
    );
}
