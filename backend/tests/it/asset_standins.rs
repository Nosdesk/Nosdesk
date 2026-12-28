//! Stand-ins (location 1.2, P9, #736): a loaner, or a described item,
//! standing in for an asset while it is away.
//!
//! The #736 story runs end to end through the transition route: Camera 2
//! goes into repair from Studio B and Loaner camera 4 stands in; Camera 2
//! comes back and the loaner goes home to the loan shelf. The span reads as
//! one sentence on Camera 2's timeline, the loaner's and the site's. A
//! described item ("Rental from Videocraft") stands in the same way with no
//! asset to move. A stand-in kept as the replacement stays where it is. The
//! routes refuse what can't be, and give a requester nothing.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use chrono::Utc;
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    Asset, AssetMove, AssetStandin, AssetUpdate, Claims, MoveReason, NewAsset, NewAssetGroup,
    NewTicket, UpdateSiteSettings,
};
use backend::repository::asset_places::{self, MoveInput, Place};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteInput};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{asset_groups, assets as asset_repo, site_settings, workflow_states};
use backend::schema::{asset_moves, asset_standins, sync_actions, tickets};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:asset_standins";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    requester: Uuid,
    /// Head office, with Studio A and Studio B inside it.
    hq: i32,
    studio_a: i32,
    studio_b: i32,
    /// The workshop, with its bench and the loan shelf.
    workshop: i32,
    bench: i32,
    loan_shelf: i32,
    /// Camera 2, living in Studio B, held by the requester.
    camera: i32,
    /// Loaner camera 4, in stock, living on the loan shelf.
    loaner: i32,
    /// Job 412, "Lens fault on Camera 2".
    ticket: i32,
}

fn in_ws<T>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, op).expect("run in the workspace")
}

fn db_err(e: impl std::fmt::Debug) -> diesel::result::Error {
    diesel::result::Error::QueryBuilderError(format!("{e:?}").into())
}

fn new_asset(name: &str, tag: &str, holder: Option<Uuid>) -> NewAsset {
    NewAsset {
        name: name.to_string(),
        serial_number: None,
        manufacturer: None,
        model: None,
        location: None,
        notes: None,
        primary_user_uuid: holder,
        purchase_date: None,
        asset_tag: Some(tag.to_string()),
        kind: "device".to_string(),
        attributes: json!({}),
        quantity: None,
        unit: None,
        external_sync_source: None,
        low_stock_threshold: None,
        created_by: None,
        purchase_cost_minor: None,
        purchase_cost_currency: None,
    }
}

/// An asset, living at `home`, in `status`.
fn asset_at(c: &mut DbConnection, name: &str, tag: &str, home: Place, status: &str) -> i32 {
    let id = asset_repo::create_device(c, new_asset(name, tag, None))
        .expect("asset")
        .id;
    if status != "in_service" {
        diesel::update(backend::schema::assets::table.find(id))
            .set(backend::schema::assets::status.eq(status))
            .execute(c)
            .expect("status");
    }
    asset_places::move_asset(
        c,
        &PlaceReader::Staff,
        MoveInput {
            sets_home: true,
            // Placed an hour before the story starts.
            occurred_at: Some(Utc::now() - chrono::Duration::hours(1)),
            ..MoveInput::new(id, home, MoveReason::Move)
        },
    )
    .expect("place the asset");
    id
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Kim Agent");
    let requester = ws.member_uuid;
    let mut out = None;
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )?;
        site_settings::update_site_settings(
            c,
            UpdateSiteSettings {
                requester_asset_visibility: Some("all".to_string()),
                default_timezone: Some("UTC".to_string()),
                ..Default::default()
            },
        )?;
        // Sites with no client are staff's once the workspace has a client
        // (decision A8), and the requester is in none: they see no place.
        common::serve_a_client(c);
        let staff = PlaceReader::Staff;
        let ids = (|| -> Result<[i32; 6], PlaceError> {
            let site = |c: &mut DbConnection, name: &str| {
                sites::create(
                    c,
                    &staff,
                    SiteInput {
                        name: name.into(),
                        street: Some("14 Church St".into()),
                        ..Default::default()
                    },
                )
                .map(|s| s.id)
            };
            let location = |c: &mut DbConnection, site: i32, name: &str| {
                locations::create(
                    c,
                    &staff,
                    site,
                    LocationInput {
                        name: name.into(),
                        ..Default::default()
                    },
                )
                .map(|l| l.id)
            };
            let hq = site(c, "Head office")?;
            let studio_b = location(c, hq, "Studio B")?;
            let workshop = site(c, "Workshop")?;
            let bench = location(c, workshop, "Bench")?;
            let loan_shelf = location(c, workshop, "Loan shelf")?;
            let studio_a = location(c, hq, "Studio A")?;
            Ok([hq, studio_b, workshop, bench, loan_shelf, studio_a])
        })()
        .map_err(db_err)?;
        let [hq, studio_b, workshop, _, loan_shelf, _] = ids;
        let camera = asset_at(
            c,
            "Camera 2",
            "CAM-002",
            Place::site(hq, Some(studio_b)),
            "in_service",
        );
        asset_repo::update_device(
            c,
            camera,
            AssetUpdate {
                primary_user_uuid: Some(Some(requester)),
                ..Default::default()
            },
        )?;
        let loaner = asset_at(
            c,
            "Loaner camera 4",
            "CAM-L04",
            Place::site(workshop, Some(loan_shelf)),
            "in_stock",
        );
        // The repair type, as a workspace that has recorded a repair has it.
        backend::repository::asset_record_types::add_from_catalogue(c, "repair", None)
            .map_err(db_err)?;
        let state = workflow_states::default_state(c)?.id;
        let ticket: i32 = diesel::insert_into(tickets::table)
            .values(&NewTicket {
                title: "Lens fault on Camera 2".to_string(),
                workflow_state_id: state,
                requester_uuid: Some(requester),
                ..Default::default()
            })
            .returning(tickets::id)
            .get_result(c)?;
        out = Some((ids, camera, loaner, ticket));
        Ok(())
    })
    .expect("seed");
    let (ids, camera, loaner, ticket) = out.expect("seeded");
    Fixture {
        pool,
        ws,
        agent,
        requester,
        hq: ids[0],
        studio_a: ids[5],
        studio_b: ids[1],
        workshop: ids[2],
        bench: ids[3],
        loan_shelf: ids[4],
        camera,
        loaner,
        ticket,
    }
}

fn read(f: &Fixture, id: i32) -> Asset {
    in_ws(f, |c| asset_repo::get_device_by_id(c, id))
}

fn spans(f: &Fixture) -> Vec<AssetStandin> {
    in_ws(f, |c| {
        asset_standins::table
            .order(asset_standins::id.asc())
            .select(AssetStandin::as_select())
            .load(c)
    })
}

fn moves_of(f: &Fixture, id: i32) -> Vec<AssetMove> {
    in_ws(f, |c| {
        asset_moves::table
            .filter(asset_moves::asset_id.eq(id))
            .order((asset_moves::occurred_at.asc(), asset_moves::id.asc()))
            .select(AssetMove::as_select())
            .load(c)
    })
}

/// `method uri` as `viewer` through the asset and places routes: status and
/// body (raw text when it isn't JSON, as for a CSV).
async fn call_raw(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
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
            .app_data(web::Data::new(common::test_storage()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .configure(backend::handlers::assets::config)
                    .configure(backend::handlers::places::config),
            ),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    (status, String::from_utf8(body.to_vec()).expect("utf8"))
}

async fn call(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, raw) = call_raw(f, viewer, method, uri, body).await;
    (status, serde_json::from_str(&raw).unwrap_or(Value::Null))
}

/// The stand-in entries of a timeline at `uri`, oldest first, as `(kind,
/// role, data)`.
async fn standin_entries(f: &Fixture, uri: &str) -> Vec<(String, Option<String>, Value)> {
    let (status, page) = call(f, f.agent, Method::GET, uri, None).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {page}");
    let mut out: Vec<(String, Option<String>, Value)> = page["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|e| e["source"] == "standin")
        .map(|e| {
            (
                e["kind"].as_str().expect("kind").to_string(),
                e["data"]["role"].as_str().map(str::to_string),
                e["data"].clone(),
            )
        })
        .collect();
    out.reverse();
    out
}

/// Every entry key of the timeline at `uri`, newest first, read in pages
/// of `limit`.
async fn keys_by_pages(f: &Fixture, uri: &str, limit: usize) -> Vec<String> {
    let mut keys = Vec::new();
    let mut cursor: Option<String> = None;
    for _ in 0..200 {
        let sep = if uri.contains('?') { '&' } else { '?' };
        let page_uri = match &cursor {
            Some(c) => format!("{uri}{sep}limit={limit}&before={c}"),
            None => format!("{uri}{sep}limit={limit}"),
        };
        let (status, page) = call(f, f.agent, Method::GET, &page_uri, None).await;
        assert_eq!(status, StatusCode::OK, "{page_uri}: {page}");
        for e in page["entries"].as_array().expect("entries") {
            keys.push(e["key"].as_str().expect("key").to_string());
        }
        match page["next_cursor"].as_str() {
            Some(next) => cursor = Some(next.to_string()),
            None => return keys,
        }
    }
    panic!("the timeline never ended");
}

#[actix_web::test]
async fn the_736_story_reads_as_one_sentence_on_three_timelines() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let studio = Place::site(f.hq, Some(f.studio_b));
    let shelf = Place::site(f.workshop, Some(f.loan_shelf));

    // Step 1: Camera 2 goes into repair, to the workshop bench, and Loaner
    // camera 4 stands in.
    let (status, event) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/lifecycle", f.camera),
        Some(json!({
            "to_status": "in_repair",
            "reason": "Lens fault",
            "ticket_id": f.ticket,
            "record": { "summary": "Lens fault" },
            "move_to": { "site_id": f.workshop, "location_id": f.bench },
            "standin": { "asset_id": f.loaner },
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    let record_id = event["metadata"]["record_id"].as_i64().expect("a record") as i32;

    let [span] = spans(&f).try_into().expect("one span");
    assert!(span.is_live());
    assert_eq!(span.standin_asset_id, Some(f.loaner));
    assert_eq!(span.standin_label, "Loaner camera 4");
    // It took the studio, read before Camera 2 left for the workshop.
    assert_eq!(
        (span.site_id, span.location_id),
        (Some(f.hq), Some(f.studio_b))
    );
    assert_eq!(span.place_label.as_deref(), Some("Head office › Studio B"));
    assert_eq!(span.ticket_id, Some(f.ticket));
    assert_eq!(span.record_id, Some(record_id));
    assert_eq!(span.standin_status_before.as_deref(), Some("in_stock"));
    assert_eq!(span.source, "transition");
    assert_eq!(span.started_by, Some(f.agent));

    let camera = read(&f, f.camera);
    assert_eq!(camera.status, "in_repair");
    assert_eq!(
        Place::current_of(&camera),
        Place::site(f.workshop, Some(f.bench))
    );
    assert_eq!(Place::home_of(&camera), studio, "a repair trip");
    let loaner = read(&f, f.loaner);
    assert_eq!(Place::current_of(&loaner), studio, "the place always");
    assert_eq!(Place::home_of(&loaner), shelf);
    assert_eq!(loaner.status, "in_service", "the status, ticked");
    assert_eq!(loaner.primary_user_uuid, None, "the holder, unticked");
    let repair = moves_of(&f, f.camera).pop().expect("the repair trip");
    assert_eq!(
        (repair.reason.as_str(), repair.standin_id),
        ("repair", Some(span.id))
    );
    let sent = moves_of(&f, f.loaner).pop().expect("the stand-in's move");
    assert_eq!(sent.reason, "standin_start");
    assert_eq!(sent.standin_id, Some(span.id));
    assert_eq!(sent.from_location_id, Some(f.loan_shelf));
    assert_eq!(sent.ticket_id, Some(f.ticket));

    // Step 2: three places show it.
    let (_, place) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/assets/{}/place", f.camera),
        None,
    )
    .await;
    assert_eq!(place["standin"]["role"], "original", "{place}");
    assert_eq!(place["standin"]["standin"]["name"], "Loaner camera 4");
    let (_, place) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/assets/{}/place", f.loaner),
        None,
    )
    .await;
    assert_eq!(place["standin"]["role"], "standin", "{place}");
    assert_eq!(place["standin"]["original"]["name"], "Camera 2");
    let (status, brief) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/places/sites/{}/brief", f.hq),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{brief}");
    assert_eq!(brief["here_now"]["counts"]["standins"], 1, "{brief}");
    let here = &brief["here_now"]["standins"][0];
    assert_eq!(here["label"], "Loaner camera 4");
    assert_eq!(here["original"], "Camera 2");
    assert_eq!(here["location"], "Studio B");
    let names: Vec<&str> = brief["here_now"]["assets"]
        .as_array()
        .expect("assets")
        .iter()
        .filter_map(|a| a["name"].as_str())
        .collect();
    assert_eq!(names, ["Loaner camera 4"], "Camera 2 is away, not here");
    let (_, live) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/assets/standins?active=true&site_id={}", f.hq),
        None,
    )
    .await;
    assert_eq!(live["standins"].as_array().map(Vec::len), Some(1), "{live}");

    // Step 3: Camera 2 comes back into service, home to Studio B, and the
    // stand-in ends: the loaner goes back to the loan shelf, in stock.
    let (status, back) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/lifecycle", f.camera),
        Some(json!({
            "to_status": "in_service",
            "ticket_id": f.ticket,
            "return_to_usual": true,
            "end_standin": {},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{back}");
    let [span] = spans(&f).try_into().expect("one span");
    assert_eq!(span.end_reason.as_deref(), Some("returned"));
    assert_eq!(span.ended_by, Some(f.agent));
    let camera = read(&f, f.camera);
    assert_eq!(Place::current_of(&camera), studio);
    let returned = moves_of(&f, f.camera).pop().expect("the return");
    assert_eq!(
        (returned.reason.as_str(), returned.standin_id),
        ("move", Some(span.id))
    );
    let loaner = read(&f, f.loaner);
    assert_eq!(Place::current_of(&loaner), shelf, "back to its usual place");
    assert_eq!(loaner.status, "in_stock", "its status put back");
    let home = moves_of(&f, f.loaner).pop().expect("the loaner's return");
    assert_eq!(
        (home.reason.as_str(), home.standin_id),
        ("standin_end", Some(span.id))
    );
    let statuses: Vec<(Option<String>, String, Value)> = in_ws(&f, |c| {
        use backend::schema::asset_lifecycle_events as e;
        e::table
            .filter(e::asset_id.eq(f.loaner))
            .order(e::id.asc())
            .select((e::from_status, e::to_status, e::metadata))
            .load(c)
    });
    assert_eq!(
        statuses,
        vec![
            (
                Some("in_stock".into()),
                "in_service".into(),
                json!({ "standin_id": span.id })
            ),
            (
                Some("in_service".into()),
                "in_stock".into(),
                json!({ "standin_id": span.id })
            ),
        ]
    );

    // The same span on three timelines, turned to face each reader.
    let original = standin_entries(
        &f,
        &format!("/api/assets/{}/timeline?sources=standin", f.camera),
    )
    .await;
    let kinds: Vec<(&str, Option<&str>)> = original
        .iter()
        .map(|(k, r, _)| (k.as_str(), r.as_deref()))
        .collect();
    assert_eq!(
        kinds,
        [("started", Some("original")), ("ended", Some("original"))]
    );
    assert_eq!(original[0].2["standin"]["name"], "Loaner camera 4");
    assert_eq!(original[0].2["place"]["label"], "Head office › Studio B");
    assert_eq!(original[0].2["ticket_id"], json!(f.ticket));
    let standin = standin_entries(
        &f,
        &format!("/api/assets/{}/timeline?sources=standin", f.loaner),
    )
    .await;
    let kinds: Vec<(&str, Option<&str>)> = standin
        .iter()
        .map(|(k, r, _)| (k.as_str(), r.as_deref()))
        .collect();
    assert_eq!(
        kinds,
        [("started", Some("standin")), ("ended", Some("standin"))]
    );
    assert_eq!(standin[0].2["original"]["name"], "Camera 2");
    let site = standin_entries(
        &f,
        &format!("/api/places/sites/{}/timeline?sources=standin", f.hq),
    )
    .await;
    let kinds: Vec<&str> = site.iter().map(|(k, _, _)| k.as_str()).collect();
    assert_eq!(kinds, ["started", "ended"]);
    assert_eq!(site[1].2["original"]["name"], "Camera 2");
    assert_eq!(site[1].2["standin"]["name"], "Loaner camera 4");
    assert_eq!(site[1].2["end_reason"], "returned");
    let room = standin_entries(
        &f,
        &format!(
            "/api/places/locations/{}/timeline?sources=standin",
            f.studio_b
        ),
    )
    .await;
    assert_eq!(room.len(), 2, "Studio B's own timeline has it too");
    let workshop = standin_entries(
        &f,
        &format!("/api/places/sites/{}/timeline?sources=standin", f.workshop),
    )
    .await;
    assert!(workshop.is_empty(), "it stood in at the studio");

    // Paging one entry at a time reads every source back as the full read.
    for uri in [
        format!("/api/assets/{}/timeline", f.camera),
        format!("/api/assets/{}/timeline", f.loaner),
        format!("/api/places/sites/{}/timeline", f.hq),
    ] {
        let whole = keys_by_pages(&f, &uri, 200).await;
        assert!(
            whole.iter().any(|k| k.starts_with("standin:")),
            "{uri}: {whole:?}"
        );
        assert_eq!(keys_by_pages(&f, &uri, 1).await, whole, "{uri}");
    }

    // The swap history exports as its own scope.
    let (status, csv) = call_raw(
        &f,
        f.agent,
        Method::GET,
        "/api/assets/export?scope=standins",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 2, "{csv}");
    assert!(lines[0].starts_with("original_asset_tag,original_asset_name,standin_asset_tag"));
    for cell in [
        "CAM-002",
        "Camera 2",
        "CAM-L04",
        "Loaner camera 4",
        "Head office › Studio B",
        "returned",
    ] {
        assert!(lines[1].contains(cell), "{cell}: {csv}");
    }

    // Both ends went out to sync, ids and names only.
    let emitted: Vec<(String, Value)> = in_ws(&f, |c| {
        sync_actions::table
            .filter(sync_actions::event_type.like("asset_standin.%"))
            .order(sync_actions::sync_id.asc())
            .select((sync_actions::event_type, sync_actions::data))
            .load(c)
    });
    let types: Vec<&str> = emitted.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(types, ["asset_standin.started", "asset_standin.ended"]);
    assert_eq!(emitted[1].1["end_reason"], "returned");
    assert_eq!(emitted[1].1["standin_asset_id"], json!(f.loaner));
    for free_text in ["notes", "standin_label", "place_label"] {
        assert!(emitted[1].1.get(free_text).is_none(), "{free_text}");
    }
}

#[actix_web::test]
async fn a_described_item_stands_in_with_nothing_to_move() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let rental = "Rental from Videocraft, serial 88214";

    // A described item can't be lent or take an assignment.
    for part in [
        json!({ "lend_to_holder": true }),
        json!({ "copy_assignment": true }),
    ] {
        let mut standin = json!({ "description": rental });
        standin
            .as_object_mut()
            .expect("object")
            .extend(part.as_object().expect("object").clone());
        let (status, refused) = call(
            &f,
            f.agent,
            Method::POST,
            &format!("/api/assets/{}/lifecycle", f.camera),
            Some(json!({ "to_status": "in_repair", "standin": standin })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
        assert_eq!(refused["code"], "STANDIN_NOT_AN_ASSET");
    }
    assert_eq!(read(&f, f.camera).status, "in_service", "nothing happened");

    let (status, event) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/lifecycle", f.camera),
        Some(json!({
            "to_status": "in_repair",
            "ticket_id": f.ticket,
            "move_to": { "site_id": f.workshop, "location_id": f.bench },
            "standin": { "description": format!("  {rental} ") },
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    let [span] = spans(&f).try_into().expect("one span");
    assert!(span.is_described());
    assert_eq!(span.standin_label, rental);
    assert_eq!(span.site_id, Some(f.hq));
    assert_eq!(span.standin_status_before, None);
    // Only Camera 2 moved: the rental isn't an asset here.
    let named: Vec<(i32, String)> = in_ws(&f, |c| {
        asset_moves::table
            .filter(asset_moves::standin_id.eq(span.id))
            .select((asset_moves::asset_id, asset_moves::reason))
            .load(c)
    });
    assert_eq!(named, [(f.camera, "repair".to_string())]);

    // Ended from its own row: Camera 2 goes home with it.
    let (status, ended) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/standins/{}/end", span.id),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    assert_eq!(ended["standin"]["described"], true);
    assert_eq!(ended["standin_returned"], Value::Null);
    assert_eq!(
        ended["original_returned"]["to"]["label"],
        "Head office › Studio B"
    );
    assert_eq!(
        Place::current_of(&read(&f, f.camera)),
        Place::site(f.hq, Some(f.studio_b))
    );

    // The original's timeline and the site's say it; nothing links it.
    let original = standin_entries(
        &f,
        &format!("/api/assets/{}/timeline?sources=standin", f.camera),
    )
    .await;
    assert_eq!(original.len(), 2);
    assert_eq!(original[0].2["standin"], Value::Null);
    assert_eq!(original[0].2["standin_label"], rental);
    assert_eq!(original[0].2["described"], true);
    let site = standin_entries(
        &f,
        &format!("/api/places/sites/{}/timeline?sources=standin", f.hq),
    )
    .await;
    assert_eq!(site.len(), 2);
    assert_eq!(site[0].2["standin_label"], rental);
    // The loaner was never part of it.
    let loaner = standin_entries(
        &f,
        &format!("/api/assets/{}/timeline?sources=standin", f.loaner),
    )
    .await;
    assert!(loaner.is_empty());

    // Ending it again is refused.
    let (status, again) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/standins/{}/end", span.id),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
    assert_eq!(again["code"], "STANDIN_ENDED");
}

#[actix_web::test]
async fn a_stand_in_kept_as_the_replacement_stays_where_it_is() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let studio = Place::site(f.hq, Some(f.studio_b));

    // Started on its own, lent to Camera 2's holder.
    let (status, started) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/standins", f.camera),
        Some(json!({
            "asset_id": f.loaner,
            "lend_to_holder": true,
            "ticket_id": f.ticket,
            "notes": "Until the lens is back",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    assert_eq!(
        started["status_changed"], false,
        "the loan moves the status"
    );
    let loan_id = started["standin"]["loan_id"].as_i64().expect("a loan") as i32;
    let loaner = read(&f, f.loaner);
    assert_eq!(loaner.status, "on_loan");
    assert_eq!(Place::current_of(&loaner), studio);
    let sent = moves_of(&f, f.loaner).pop().expect("moved");
    assert_eq!(sent.loan_id, Some(loan_id));

    // Camera 2's repair ends with it replaced by the loaner.
    let (status, record) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/records", f.camera),
        Some(json!({
            "record_type": "repair",
            "summary": "Lens beyond repair",
            "occurred_on": Utc::now().date_naive().to_string(),
            "completed_on": Utc::now().date_naive().to_string(),
            "outcome": "replaced",
            "replacement_asset_id": f.loaner,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{record}");
    let record = record["record"]["id"].as_i64().expect("record") as i32;
    let carry = |body: Value| {
        let uri = format!("/api/assets/{}/records/{record}/replacement", f.camera);
        let f = &f;
        async move { call(f, f.agent, Method::POST, &uri, Some(body)).await }
    };
    let (status, result) =
        carry(json!({ "copy_assignment": true, "move_old_to": "retired" })).await;
    assert_eq!(status, StatusCode::OK, "{result}");
    let [span] = spans(&f).try_into().expect("one span");
    assert_eq!(result["standin_ended"], json!(span.id));
    assert_eq!(span.end_reason.as_deref(), Some("became_replacement"));
    assert_eq!(
        result["standin_loan_open"],
        json!(loan_id),
        "the loan is the dialog's call"
    );

    // It stays: in the studio, now its usual place, still out on its loan,
    // and nothing sent it back to the shelf.
    let loaner = read(&f, f.loaner);
    assert_eq!(Place::current_of(&loaner), studio);
    assert_eq!(Place::home_of(&loaner), studio);
    assert_eq!(loaner.status, "on_loan");
    assert_eq!(
        loaner.primary_user_uuid,
        Some(f.requester),
        "R9's assignment"
    );
    let reasons: Vec<String> = moves_of(&f, f.loaner)
        .into_iter()
        .map(|m| m.reason)
        .collect();
    assert_eq!(reasons, ["move", "standin_start", "replacement"]);
    assert_eq!(read(&f, f.camera).status, "retired");

    // A retry ends nothing more.
    let (status, again) = carry(json!({})).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["standin_ended"], Value::Null);
    let ended: Vec<String> = in_ws(&f, |c| {
        sync_actions::table
            .filter(sync_actions::event_type.eq("asset_standin.ended"))
            .select(sync_actions::event_type)
            .load(c)
    });
    assert_eq!(ended.len(), 1);

    // Both timelines read it as ended.
    let original = standin_entries(
        &f,
        &format!("/api/assets/{}/timeline?sources=standin", f.camera),
    )
    .await;
    assert_eq!(original[1].2["end_reason"], "became_replacement");
    // Read with its predecessor, the loaner's timeline holds both sides of
    // the span, each its own entry.
    let both = standin_entries(
        &f,
        &format!(
            "/api/assets/{}/timeline?sources=standin&include_predecessors=true",
            f.loaner
        ),
    )
    .await;
    assert_eq!(both.len(), 4, "{both:?}");
    // Paged one entry at a time, the two sides of each end stay apart.
    let merged = format!(
        "/api/assets/{}/timeline?include_predecessors=true",
        f.loaner
    );
    let whole = keys_by_pages(&f, &merged, 200).await;
    assert_eq!(
        whole.iter().filter(|k| k.starts_with("standin:")).count(),
        4,
        "{whole:?}"
    );
    assert_eq!(keys_by_pages(&f, &merged, 1).await, whole);
}

#[actix_web::test]
async fn a_stand_in_goes_where_the_original_is_leaving() {
    let db = common::TestDb::new();
    let f = seed(&db);
    // Camera 2 is on a shoot in Studio A, away from Studio B, when it fails.
    let shoot = Place::site(f.hq, Some(f.studio_a));
    in_ws(&f, |c| {
        asset_places::move_asset(
            c,
            &PlaceReader::Staff,
            MoveInput::new(f.camera, shoot, MoveReason::Move),
        )
        .map_err(db_err)
    });
    let (status, event) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/lifecycle", f.camera),
        Some(json!({
            "to_status": "in_repair",
            "move_to": { "site_id": f.workshop, "location_id": f.bench },
            "standin": { "asset_id": f.loaner },
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    let [span] = spans(&f).try_into().expect("one span");
    assert_eq!(
        (span.site_id, span.location_id),
        (Some(f.hq), Some(f.studio_a)),
        "where the camera was, not where it lives"
    );
    assert_eq!(Place::current_of(&read(&f, f.loaner)), shoot);

    // Started on its own once the camera is in the workshop, a stand-in
    // goes where the camera lives.
    let (status, ended) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/standins/{}/end", span.id),
        Some(json!({ "return_original": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    let (status, started) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/standins", f.camera),
        Some(json!({ "asset_id": f.loaner })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    assert_eq!(
        started["standin"]["place"]["location_id"],
        json!(f.studio_b)
    );
    assert_eq!(
        Place::current_of(&read(&f, f.loaner)),
        Place::site(f.hq, Some(f.studio_b))
    );
}

#[actix_web::test]
async fn ending_returns_the_loan_and_an_original_with_no_place_moves_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);

    // Lent to Camera 2's holder: the loan takes the status, and the end
    // returns the loan, which puts it back.
    let (status, started) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/standins", f.camera),
        Some(json!({ "asset_id": f.loaner, "lend_to_holder": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    let loan = started["standin"]["loan_id"].as_i64().expect("a loan");
    assert_eq!(read(&f, f.loaner).status, "on_loan");
    let sid = started["standin"]["id"].as_i64().expect("id");
    let (status, ended) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/standins/{sid}/end"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    assert_eq!(ended["loan_returned"], json!(loan));
    assert_eq!(ended["status_restored"], false, "the loan's return did it");
    let loaner = read(&f, f.loaner);
    assert_eq!(loaner.status, "in_stock");
    assert_eq!(
        Place::current_of(&loaner),
        Place::site(f.workshop, Some(f.loan_shelf))
    );
    let returned: Option<chrono::DateTime<Utc>> = in_ws(&f, |c| {
        use backend::schema::asset_loans as l;
        l::table.find(loan as i32).select(l::returned_at).first(c)
    });
    assert!(returned.is_some(), "the loan is closed");

    // An original at no place: the span has none and the stand-in stays.
    let tripod = in_ws(&f, |c| {
        asset_repo::create_device(c, new_asset("Tripod 1", "TRI-001", None)).map(|a| a.id)
    });
    let before = moves_of(&f, f.loaner).len();
    let (status, started) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{tripod}/standins"),
        Some(json!({ "asset_id": f.loaner })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    assert_eq!(started["standin"]["place"], Value::Null);
    assert_eq!(started["move"], Value::Null);
    assert_eq!(started["status_changed"], true);
    assert_eq!(moves_of(&f, f.loaner).len(), before);
    assert_eq!(
        Place::current_of(&read(&f, f.loaner)),
        Place::site(f.workshop, Some(f.loan_shelf))
    );
}

#[actix_web::test]
async fn a_stand_in_copies_the_assignment_only_when_asked() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let group = in_ws(&f, |c| {
        let g = asset_groups::create_group(
            c,
            NewAssetGroup {
                name: "Studio cameras".to_string(),
                description: None,
                color: None,
                display_order: 0,
                created_by: None,
            },
        )?;
        asset_groups::add_groups_to_asset(c, f.camera, &[g.id], None)?;
        Ok(g.id)
    });

    let (status, started) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{}/standins", f.camera),
        Some(json!({ "asset_id": f.loaner, "copy_assignment": true, "set_status": false })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    assert_eq!(started["assignment"]["copied"], json!(["holder"]));
    assert_eq!(started["assignment"]["groups_added"], json!([group]));
    let loaner = read(&f, f.loaner);
    assert_eq!(loaner.primary_user_uuid, Some(f.requester));
    assert_eq!(loaner.status, "in_stock", "status unticked");

    // Ending puts back the place; the assignment stays as it is.
    let sid = started["standin"]["id"].as_i64().expect("id");
    let (status, ended) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/standins/{sid}/end"),
        Some(json!({ "return_original": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    assert_eq!(ended["status_restored"], false, "nothing to put back");
    let loaner = read(&f, f.loaner);
    assert_eq!(
        Place::current_of(&loaner),
        Place::site(f.workshop, Some(f.loan_shelf))
    );
    assert_eq!(loaner.primary_user_uuid, Some(f.requester));
}

#[actix_web::test]
async fn the_routes_refuse_what_cant_be_and_give_a_requester_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let spare = in_ws(&f, |c| {
        Ok(asset_at(
            c,
            "Loaner camera 5",
            "CAM-L05",
            Place::site(f.workshop, Some(f.loan_shelf)),
            "in_stock",
        ))
    });
    let start = |asset: i32, body: Value| {
        let f = &f;
        async move {
            call(
                f,
                f.agent,
                Method::POST,
                &format!("/api/assets/{asset}/standins"),
                Some(body),
            )
            .await
        }
    };

    for (body, status, code) in [
        (json!({}), StatusCode::BAD_REQUEST, Value::Null),
        (
            json!({ "asset_id": f.loaner, "description": "Both" }),
            StatusCode::BAD_REQUEST,
            Value::Null,
        ),
        (
            json!({ "asset_id": f.camera }),
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("STANDIN_SAME_ASSET"),
        ),
        (
            json!({ "description": " " }),
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("STANDIN_LABEL_INVALID"),
        ),
        (
            json!({ "asset_id": 999_999 }),
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("STANDIN_ASSET_NOT_FOUND"),
        ),
        (
            json!({ "asset_id": f.loaner, "started_at": "1899-12-31T00:00:00Z" }),
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("STANDIN_TOO_EARLY"),
        ),
    ] {
        let (got, body_out) = start(f.camera, body.clone()).await;
        assert_eq!(got, status, "{body}: {body_out}");
        if !code.is_null() {
            assert_eq!(body_out["code"], code, "{body}");
        }
    }
    // A loan needs a holder: the loaner has none to lend the spare to.
    let (status, refused) = start(
        f.loaner,
        json!({ "asset_id": spare, "lend_to_holder": true }),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(refused["code"], "NO_HOLDER");

    // One live stand-in per original, and per stand-in asset.
    let (status, started) = start(f.camera, json!({ "asset_id": f.loaner })).await;
    assert_eq!(status, StatusCode::CREATED, "{started}");
    let (status, refused) = start(f.camera, json!({ "asset_id": spare })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["code"], "ORIGINAL_HAS_STANDIN");
    let (status, refused) = start(spare, json!({ "asset_id": f.loaner })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["code"], "STANDIN_BUSY");

    // A disposed asset stands in for nothing.
    in_ws(&f, |c| {
        diesel::update(backend::schema::assets::table.find(spare))
            .set(backend::schema::assets::status.eq("disposed"))
            .execute(c)
    });
    let other = in_ws(&f, |c| {
        Ok(asset_at(
            c,
            "Camera 3",
            "CAM-003",
            Place::site(f.hq, None),
            "in_service",
        ))
    });
    let (status, refused) = start(other, json!({ "asset_id": spare })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["code"], "STANDIN_UNAVAILABLE");

    // A transition refuses to end a stand-in that isn't there, and to send
    // the asset two places at once.
    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{other}/lifecycle"),
        Some(json!({ "to_status": "in_repair", "end_standin": {} })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(refused["code"], "NO_LIVE_STANDIN");
    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{other}/lifecycle"),
        Some(json!({
            "to_status": "in_repair",
            "return_to_usual": true,
            "move_to": { "site_id": f.workshop },
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(read(&f, other).status, "in_service");

    // An end before the start, and a reason only R9 writes, are refused.
    let sid = started["standin"]["id"].as_i64().expect("id");
    let end_uri = format!("/api/assets/standins/{sid}/end");
    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        &end_uri,
        Some(json!({ "ended_at": "2000-01-01T00:00:00Z" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(refused["code"], "STANDIN_END_BEFORE_START");
    let (status, _) = call(
        &f,
        f.agent,
        Method::POST,
        &end_uri,
        Some(json!({ "reason": "became_replacement" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // A requester gets each route as one that isn't there, and changes
    // nothing.
    for (method, uri, body) in [
        (Method::GET, "/api/assets/standins".to_string(), None),
        (
            Method::POST,
            format!("/api/assets/{other}/standins"),
            Some(json!({ "description": "Mine" })),
        ),
        (Method::POST, end_uri.clone(), Some(json!({}))),
    ] {
        let (status, body) = call(&f, f.requester, method, &uri, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {body}");
    }
    assert!(spans(&f).iter().any(AssetStandin::is_live));
    let (_, timeline) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/assets/{}/timeline", f.camera),
        None,
    )
    .await;
    assert!(
        !timeline.to_string().contains("standin"),
        "no stand-in reaches a requester: {timeline}"
    );
    let (_, place) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/assets/{}/place", f.camera),
        None,
    )
    .await;
    assert_eq!(place["standin"], Value::Null, "{place}");
    let (status, csv) = call_raw(
        &f,
        f.requester,
        Method::GET,
        "/api/assets/export?scope=standins",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(csv.lines().count(), 1, "the columns and no rows: {csv}");

    // The end, then: the loaner goes home in stock.
    let (status, ended) = call(&f, f.agent, Method::POST, &end_uri, None).await;
    assert_eq!(status, StatusCode::OK, "{ended}");
    assert_eq!(ended["status_restored"], true);
    assert_eq!(read(&f, f.loaner).status, "in_stock");
}
