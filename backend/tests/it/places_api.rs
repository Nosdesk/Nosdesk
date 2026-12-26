//! Places over REST: staff make, read, edit, archive and restore sites, set a
//! pin by hand that lasts until the address changes, nest locations inside a
//! site (one at a time or from an indented outline), keep a site's contacts
//! as an ordered list, turn the location strings assets carry into locations,
//! and export sites as CSV. Every write emits a sync record that carries no
//! notes, and no address or pin of a residential site.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, NewAsset};
use backend::repository::assets as asset_repo;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:places_api";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    agent: Uuid,
}

fn in_ws<T>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, op).expect("run in the workspace")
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
    .expect("seat the agent");
    Fixture {
        pool,
        ws: seeded.a,
        other: seeded.b,
        agent,
    }
}

async fn call(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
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
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::places::config)),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (
        status,
        serde_json::from_str(&raw).unwrap_or(Value::Null),
        raw,
    )
}

/// Make a site as the agent; its body.
async fn make_site(f: &Fixture, body: Value) -> Value {
    let (status, site, _) = call(f, f.agent, Method::POST, "/api/places/sites", Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{site}");
    site
}

fn id_of(v: &Value) -> i64 {
    v["id"].as_i64().expect("an id")
}

/// The place records written since `after`, oldest first: (event type,
/// data).
fn place_actions(f: &Fixture, after: i64) -> Vec<(String, Value)> {
    use backend::schema::sync_actions;
    in_ws(f, |c| {
        sync_actions::table
            .filter(sync_actions::sync_id.gt(after))
            .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(
                "aggregate::text IN ('site', 'site_location', 'site_contact')",
            ))
            .order(sync_actions::sync_id.asc())
            .select((sync_actions::event_type, sync_actions::data))
            .load::<(String, Value)>(c)
    })
}

fn newest_action(f: &Fixture) -> i64 {
    use backend::schema::sync_actions;
    in_ws(f, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .unwrap_or(0)
}

#[actix_web::test]
async fn staff_make_edit_archive_and_restore_a_site() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let before = newest_action(&f);

    let site = make_site(
        &f,
        json!({
            "name": "  Head office ",
            "code": "MEL-HQ",
            "kind": "office",
            "street": "14 Church St",
            "city": "Richmond",
            "region": "VIC",
            "postal_code": "3121",
            "country": "Australia",
            "time_zone": "Australia/Melbourne",
            "notes": "Loading dock on Lennox St. Ask for Sam.",
        }),
    )
    .await;
    let id = id_of(&site);
    assert_eq!(site["name"], "Head office", "trimmed");
    assert_eq!(site["status"], "active");
    assert_eq!(site["source"], "manual");
    assert_eq!(
        site["address"],
        "14 Church St, Richmond VIC 3121, Australia"
    );
    assert_eq!(site["has_pin"], false);
    assert_eq!(site["notes"], "Loading dock on Lennox St. Ask for Sam.");
    assert_eq!(site["created_by"], f.agent.to_string());

    let (status, got, _) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/places/sites/{id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["code"], "MEL-HQ");

    // Edits: a field left out keeps its value, null clears one.
    let (status, edited, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/sites/{id}"),
        Some(json!({ "kind": null, "status": "planned" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert_eq!(edited["kind"], Value::Null);
    assert_eq!(edited["status"], "planned");
    assert_eq!(edited["code"], "MEL-HQ");

    // Names are one per live site, codes one per workspace, in any case.
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/places/sites",
        Some(json!({ "name": "HEAD OFFICE" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "NAME_TAKEN");
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/places/sites",
        Some(json!({ "name": "Depot", "code": "mel-hq" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "CODE_TAKEN");
    for (bad, field) in [
        (json!({ "name": "  " }), "name"),
        (
            json!({ "name": "A", "time_zone": "Mars/Olympus" }),
            "time_zone",
        ),
        (json!({ "name": "A", "status": "archived" }), "status"),
    ] {
        let (status, body, _) =
            call(&f, f.agent, Method::POST, "/api/places/sites", Some(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["field"], field);
    }

    // Archived: out of the list, and its name is free for a new site.
    let (status, archived, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{id}/archive"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(archived["archived_at"].is_string());
    let (_, list, _) = call(&f, f.agent, Method::GET, "/api/places/sites", None).await;
    assert_eq!(list["sites"], json!([]));
    let (_, list, _) = call(
        &f,
        f.agent,
        Method::GET,
        "/api/places/sites?include_archived=true",
        None,
    )
    .await;
    assert_eq!(list["sites"].as_array().map(Vec::len), Some(1));
    let other = make_site(&f, json!({ "name": "Head office" })).await;

    // Restoring needs its name back.
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{id}/restore"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (status, _, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/sites/{}", id_of(&other)),
        Some(json!({ "name": "Head office (new)" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, restored, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{id}/restore"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(restored["archived_at"], Value::Null);

    let events: Vec<String> = place_actions(&f, before)
        .into_iter()
        .map(|(event, _)| event)
        .collect();
    assert_eq!(
        events,
        [
            "site.created",
            "site.updated",
            "site.archived",
            "site.created",
            "site.updated",
            "site.restored"
        ]
    );
}

#[actix_web::test]
async fn a_site_may_have_no_fixed_address_and_a_hand_set_pin_lasts_until_it_moves() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let van = make_site(&f, json!({ "name": "Van 3", "kind": "vehicle" })).await;
    assert_eq!(van["address"], Value::Null, "no fixed address");
    assert_eq!(van["has_pin"], false);

    let site = make_site(
        &f,
        json!({ "name": "Warehouse", "street": "1 Dock Rd", "city": "Laverton North" }),
    )
    .await;
    let id = id_of(&site);
    let pin = format!("/api/places/sites/{id}/pin");
    let (status, pinned, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &pin,
        Some(json!({ "latitude": -37.84, "longitude": 144.79 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{pinned}");
    assert_eq!(pinned["precision"], "manual", "a hand-set pin is exact");
    assert_eq!(pinned["geocode_source"], "manual");
    assert_eq!(pinned["latitude"], -37.84);

    // An edit that leaves the address alone keeps the pin.
    let (_, kept, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/sites/{id}"),
        Some(json!({ "notes": "Gate code at reception" })),
    )
    .await;
    assert_eq!(kept["has_pin"], true);
    // A new address drops it: it marked the old one.
    let (_, moved, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/sites/{id}"),
        Some(json!({ "street": "9 Quay St" })),
    )
    .await;
    assert_eq!(moved["has_pin"], false);
    assert_eq!(moved["latitude"], Value::Null);
    assert_eq!(moved["geocode_source"], Value::Null);

    let (status, body, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &pin,
        Some(json!({ "latitude": 91.0, "longitude": 0.0 })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["field"], "latitude");

    call(
        &f,
        f.agent,
        Method::PUT,
        &pin,
        Some(json!({ "latitude": -37.8, "longitude": 144.9 })),
    )
    .await;
    let (status, cleared, _) = call(&f, f.agent, Method::DELETE, &pin, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cleared["has_pin"], false);
}

#[actix_web::test]
async fn the_list_filters_by_name_status_pin_and_area_and_pages_by_name() {
    let db = common::TestDb::new();
    let f = seed(&db);
    for (name, city, pin) in [
        ("Bravo", "Richmond", Some((-37.82, 145.0))),
        ("alpha", "Geelong", Some((-38.15, 144.36))),
        ("Charlie", "Richmond", None),
        ("Delta", "Sydney", Some((-33.87, 151.21))),
    ] {
        let site = make_site(&f, json!({ "name": name, "city": city })).await;
        if let Some((lat, lon)) = pin {
            call(
                &f,
                f.agent,
                Method::PUT,
                &format!("/api/places/sites/{}/pin", id_of(&site)),
                Some(json!({ "latitude": lat, "longitude": lon })),
            )
            .await;
        }
    }
    let names = |list: &Value| -> Vec<String> {
        list["sites"]
            .as_array()
            .expect("sites")
            .iter()
            .map(|s| s["name"].as_str().expect("name").to_string())
            .collect()
    };
    let get = |uri: String| {
        let f = &f;
        async move { call(f, f.agent, Method::GET, &uri, None).await }
    };

    let (_, all, _) = get("/api/places/sites".into()).await;
    assert_eq!(
        names(&all),
        ["alpha", "Bravo", "Charlie", "Delta"],
        "by name, any case"
    );
    let (_, richmond, _) = get("/api/places/sites?q=richm".into()).await;
    assert_eq!(names(&richmond), ["Bravo", "Charlie"]);
    let (_, wild, _) = get("/api/places/sites?q=%25".into()).await;
    assert_eq!(names(&wild), Vec::<String>::new(), "a % is a percent sign");
    let (_, unpinned, _) = get("/api/places/sites?has_pin=false".into()).await;
    assert_eq!(names(&unpinned), ["Charlie"]);
    let (_, melbourne, _) = get("/api/places/sites?bbox=144.0,-38.5,145.5,-37.5".into()).await;
    assert_eq!(names(&melbourne), ["alpha", "Bravo"]);
    let (status, _, _) = get("/api/places/sites?bbox=1,2,3".into()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (_, first, _) = get("/api/places/sites?limit=3".into()).await;
    assert_eq!(names(&first), ["alpha", "Bravo", "Charlie"]);
    let cursor = first["next_cursor"].as_str().expect("a next page");
    let (_, second, _) = get(format!("/api/places/sites?limit=3&cursor={cursor}")).await;
    assert_eq!(names(&second), ["Delta"]);
    assert_eq!(second["next_cursor"], Value::Null);
    let (status, _, _) = get("/api/places/sites?cursor=nonsense".into()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

/// The site's tree as (name, depth), in outline order.
async fn tree(f: &Fixture, site: i64) -> Vec<(String, i64)> {
    let (status, body, _) = call(
        f,
        f.agent,
        Method::GET,
        &format!("/api/places/sites/{site}/locations"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["locations"]
        .as_array()
        .expect("locations")
        .iter()
        .map(|l| {
            (
                l["name"].as_str().expect("name").to_string(),
                l["depth"].as_i64().expect("depth"),
            )
        })
        .collect()
}

#[actix_web::test]
async fn locations_nest_inside_one_site() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let site = id_of(&make_site(&f, json!({ "name": "Head office" })).await);
    let elsewhere = id_of(&make_site(&f, json!({ "name": "Warehouse" })).await);
    let locations = format!("/api/places/sites/{site}/locations");

    let (status, level1, _) = call(
        &f,
        f.agent,
        Method::POST,
        &locations,
        Some(json!({ "name": "Level 1", "kind": "floor", "notes": "Badge needed" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{level1}");
    assert_eq!(level1["depth"], 1);

    // An outline reuses Level 1 and adds the rest, in its order.
    let (status, made, _) = call(
        &f,
        f.agent,
        Method::POST,
        &locations,
        Some(json!({ "text": "Level 1\n  Reception\n  Studio B\n    Rack 1\nLevel 2\n  Comms room" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let created: Vec<bool> = made["locations"]
        .as_array()
        .expect("locations")
        .iter()
        .map(|l| l["created"].as_bool().expect("created"))
        .collect();
    assert_eq!(created, [false, true, true, true, true, true]);
    assert_eq!(
        tree(&f, site).await,
        [
            ("Level 1".to_string(), 1),
            ("Reception".to_string(), 2),
            ("Studio B".to_string(), 2),
            ("Rack 1".to_string(), 3),
            ("Level 2".to_string(), 1),
            ("Comms room".to_string(), 2),
        ]
    );
    let id_named = |body: &Value, name: &str| -> i64 {
        body["locations"]
            .as_array()
            .expect("locations")
            .iter()
            .find(|l| l["name"] == name)
            .map(id_of)
            .expect("named location")
    };
    let studio = id_named(&made, "Studio B");
    let level2 = id_named(&made, "Level 2");
    let rack = id_named(&made, "Rack 1");

    // A duplicate name under the same parent is refused; elsewhere it's fine.
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::POST,
        &locations,
        Some(json!({ "name": "reception", "parent_id": id_of(&level1) })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let (status, _, _) = call(
        &f,
        f.agent,
        Method::POST,
        &locations,
        Some(json!({ "name": "Reception", "parent_id": level2 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // Moving Studio B under Level 2 takes Rack 1 along, one level on.
    let (status, moved, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/locations/{studio}"),
        Some(json!({ "parent_id": level2, "sort_order": 9 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["depth"], 2);
    let (status, rack_row, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/locations/{rack}"),
        Some(json!({ "name": "Rack 1A" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rack_row["depth"], 3);

    // Inside itself, into another site, and past eight levels: refused.
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/locations/{studio}"),
        Some(json!({ "parent_id": rack })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "CYCLE");
    let (_, other_room, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{elsewhere}/locations"),
        Some(json!({ "name": "Bay 1" })),
    )
    .await;
    let (status, _, _) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/locations/{studio}"),
        Some(json!({ "parent_id": id_of(&other_room) })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "a parent in another site isn't here"
    );
    let deep: String = (0..6)
        .map(|i| format!("{}L{i}\n", "  ".repeat(i)))
        .collect();
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::POST,
        &locations,
        Some(json!({ "text": deep, "parent_id": rack })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["code"], "TOO_DEEP");

    // A location's own pin, then back to the site's.
    let pin = format!("/api/places/locations/{studio}/pin");
    let (_, pinned, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &pin,
        Some(json!({ "latitude": -37.81, "longitude": 144.96 })),
    )
    .await;
    assert_eq!(pinned["has_pin"], true);
    let (_, unpinned, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &pin,
        Some(json!({ "latitude": null, "longitude": null })),
    )
    .await;
    assert_eq!(unpinned["has_pin"], false);

    // Deleting Level 2 takes everything inside it.
    let before = newest_action(&f);
    let (status, deleted, _) = call(
        &f,
        f.agent,
        Method::DELETE,
        &format!("/api/places/locations/{level2}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(deleted["deleted"].as_array().map(Vec::len), Some(5));
    assert_eq!(
        tree(&f, site).await,
        [("Level 1".to_string(), 1), ("Reception".to_string(), 2)]
    );
    let removed: Vec<(String, Value)> = place_actions(&f, before);
    assert_eq!(removed.len(), 5);
    for (event, data) in removed {
        assert_eq!(event, "site_location.deleted");
        assert_eq!(
            data.as_object().map(|o| o.len()),
            Some(1),
            "names only the id"
        );
    }
}

#[actix_web::test]
async fn a_sites_contacts_are_an_ordered_list_of_its_workspaces_people() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let site = id_of(&make_site(&f, json!({ "name": "Head office" })).await);
    let uri = format!("/api/places/sites/{site}/contacts");
    let people = |body: &Value| -> Vec<(String, Value, i64)> {
        body["contacts"]
            .as_array()
            .expect("contacts")
            .iter()
            .map(|c| {
                (
                    c["user_uuid"].as_str().expect("uuid").to_string(),
                    c["role"].clone(),
                    c["priority"].as_i64().expect("priority"),
                )
            })
            .collect()
    };

    let (status, set, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "contacts": [
            { "user_uuid": f.ws.member_uuid, "role": "primary" },
            { "user_uuid": f.agent, "role": "keys" },
        ]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    assert_eq!(
        people(&set),
        [
            (f.ws.member_uuid.to_string(), json!("primary"), 1),
            (f.agent.to_string(), json!("keys"), 2),
        ]
    );

    let before = newest_action(&f);
    let (_, again, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "contacts": [
            { "user_uuid": f.agent, "role": "after_hours", "priority": 1 },
        ]})),
    )
    .await;
    assert_eq!(
        people(&again),
        [(f.agent.to_string(), json!("after_hours"), 1)]
    );
    let events: Vec<String> = place_actions(&f, before)
        .into_iter()
        .map(|(e, _)| e)
        .collect();
    assert_eq!(events, ["site_contact.removed", "site_contact.updated"]);

    let (_, read, _) = call(&f, f.agent, Method::GET, &uri, None).await;
    assert_eq!(people(&read), people(&again));

    for bad in [
        json!({ "contacts": [{ "user_uuid": f.other.admin_uuid }] }),
        json!({ "contacts": [{ "user_uuid": Uuid::new_v4() }] }),
    ] {
        let (status, body, _) = call(&f, f.agent, Method::PUT, &uri, Some(bad)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["code"], "UNKNOWN_PERSON");
    }
    let (status, _, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &uri,
        Some(json!({ "contacts": [{ "user_uuid": f.agent }, { "user_uuid": f.agent }] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

fn asset_at(f: &Fixture, name: &str, location: &str) -> i32 {
    in_ws(f, |c| {
        asset_repo::create_device(
            c,
            NewAsset {
                name: name.to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: Some(location.to_string()),
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: None,
                kind: "device".to_string(),
                attributes: json!({}),
                quantity: None,
                unit: None,
                external_sync_source: None,
                low_stock_threshold: None,
                created_by: None,
                purchase_cost_minor: None,
                purchase_cost_currency: None,
            },
        )
    })
    .id
}

#[actix_web::test]
async fn location_strings_assets_carry_become_locations_of_a_site() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset_at(&f, "Camera 1", "Studio B");
    let mixer = asset_at(&f, "Mixer", " Studio B ");
    let ups = asset_at(&f, "UPS", "Rack room");

    let (status, body, _) = call(
        &f,
        f.agent,
        Method::GET,
        "/api/places/location-suggestions",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["suggestions"],
        json!([
            { "text": "Rack room", "asset_count": 1 },
            { "text": "Studio B", "asset_count": 2 },
        ])
    );

    let site = id_of(&make_site(&f, json!({ "name": "Head office" })).await);
    let uri = format!("/api/places/sites/{site}/locations/from-text");
    let (status, made, _) = call(
        &f,
        f.agent,
        Method::POST,
        &uri,
        Some(json!({ "texts": ["Studio B", "studio b", "Rack room"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let rows = made["locations"].as_array().expect("locations");
    assert_eq!(rows.len(), 2, "one location per name in any case");
    assert_eq!(rows[0]["location"]["name"], "Studio B");
    assert_eq!(rows[0]["created"], true);
    assert_eq!(rows[0]["asset_ids"], json!([camera, mixer]));
    assert_eq!(rows[1]["asset_ids"], json!([ups]));

    let (_, again, _) = call(
        &f,
        f.agent,
        Method::POST,
        &uri,
        Some(json!({ "texts": ["Studio B"] })),
    )
    .await;
    assert_eq!(again["locations"][0]["created"], false);
    assert_eq!(
        again["locations"][0]["location"]["id"],
        rows[0]["location"]["id"]
    );
}

#[actix_web::test]
async fn the_sites_export_is_csv_for_staff() {
    let db = common::TestDb::new();
    let f = seed(&db);
    make_site(
        &f,
        json!({ "name": "=HYPERLINK(\"x\")", "city": "Richmond", "notes": "Keys at desk" }),
    )
    .await;
    let home = make_site(
        &f,
        json!({ "name": "Jane's home", "street": "12 High St", "residential": true }),
    )
    .await;
    call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{}/archive", id_of(&home)),
        None,
    )
    .await;

    let (status, _, csv) = call(&f, f.agent, Method::GET, "/api/places/sites/export", None).await;
    assert_eq!(status, StatusCode::OK);
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(
        lines[0],
        "name,code,client,kind,status,street,city,region,postal_code,country,latitude,\
         longitude,time_zone,residential,resident,notes,external_ref,archived"
    );
    assert_eq!(lines.len(), 3);
    assert!(
        lines[1].starts_with("\"'=HYPERLINK"),
        "a formula is guarded: {}",
        lines[1]
    );
    assert!(
        lines[2].contains("12 High St") && lines[2].ends_with(",yes,,,,yes"),
        "{}",
        lines[2]
    );
}

#[actix_web::test]
async fn writes_send_no_notes_and_no_residential_address() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let before = newest_action(&f);
    let office = make_site(
        &f,
        json!({ "name": "Office", "street": "1 Main St", "notes": "Door code 4412" }),
    )
    .await;
    let home = make_site(
        &f,
        json!({ "name": "Jane's home", "street": "12 High St", "residential": true,
                "origin_person_uuid": f.ws.member_uuid }),
    )
    .await;
    assert_eq!(home["origin_person_uuid"], f.ws.member_uuid.to_string());
    for id in [id_of(&office), id_of(&home)] {
        call(
            &f,
            f.agent,
            Method::PUT,
            &format!("/api/places/sites/{id}/pin"),
            Some(json!({ "latitude": -37.8, "longitude": 145.0 })),
        )
        .await;
    }
    call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{}/locations", id_of(&office)),
        Some(json!({ "name": "Server room", "notes": "Key in the safe" })),
    )
    .await;
    // A room of the home with its own pin, made with it and set after.
    let (status, study, _) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{}/locations", id_of(&home)),
        Some(json!({ "name": "Study", "latitude": -33.8712, "longitude": 151.2077 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{study}");
    assert_eq!(study["latitude"], -33.8712, "staff read the pin over REST");
    call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/places/locations/{}/pin", id_of(&study)),
        Some(json!({ "latitude": -33.8713, "longitude": 151.2078 })),
    )
    .await;

    // A home says whether it names its resident, never who.
    call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/sites/{}", id_of(&home)),
        Some(json!({ "origin_person_uuid": null })),
    )
    .await;

    let actions = place_actions(&f, before);
    assert!(!actions.is_empty());
    let missing: Vec<&Value> = actions
        .iter()
        .filter(|(event, data)| event.starts_with("site.") && data["id"] == home["id"])
        .map(|(_, data)| &data["resident_missing"])
        .collect();
    assert_eq!(missing.first(), Some(&&json!(false)));
    assert_eq!(missing.last(), Some(&&json!(true)));
    for (event, data) in &actions {
        assert!(data.get("notes").is_none(), "{event} carries no notes");
        assert!(
            !data.to_string().contains(&f.ws.member_uuid.to_string()),
            "{event} names no resident"
        );
        let text = data.to_string();
        for secret in [
            "Door code",
            "Key in the safe",
            "12 High St",
            "-33.871",
            "151.207",
        ] {
            assert!(!text.contains(secret), "{event} names {secret}: {text}");
        }
    }
    let home_rows: Vec<&Value> = actions
        .iter()
        .filter(|(e, d)| e.starts_with("site.") && d["id"] == home["id"])
        .map(|(_, d)| d)
        .collect();
    assert_eq!(home_rows.len(), 3, "made, then edited twice");
    for row in home_rows {
        assert_eq!(row["residential"], true);
        assert_eq!(row["address"], Value::Null);
        assert_eq!(row["latitude"], Value::Null);
        assert_eq!(row["longitude"], Value::Null);
    }
    let office_pinned = actions
        .iter()
        .filter(|(e, d)| e == "site.pin_changed" && d["id"] == office["id"])
        .map(|(_, d)| d)
        .next()
        .expect("the office's pin");
    assert_eq!(office_pinned["address"], "1 Main St");
    assert_eq!(office_pinned["latitude"], -37.8);
    assert_eq!(office_pinned["precision"], "manual");

    // A pinned room of the office goes out again without its pin when the
    // office turns residential, and with it when it turns back.
    let room = in_ws(&f, |c| {
        use backend::schema::site_locations;
        site_locations::table
            .filter(site_locations::name.eq("Server room"))
            .select(site_locations::id)
            .first::<i32>(c)
    });
    call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/places/locations/{room}/pin"),
        Some(json!({ "latitude": -37.9, "longitude": 145.1 })),
    )
    .await;
    let room_pin_after = |after: i64| -> Vec<Value> {
        place_actions(&f, after)
            .into_iter()
            .filter(|(e, d)| e == "site_location.updated" && d["id"] == room)
            .map(|(_, d)| d["latitude"].clone())
            .collect()
    };
    let mark = newest_action(&f);
    for residential in [true, false] {
        let (status, _, _) = call(
            &f,
            f.agent,
            Method::PATCH,
            &format!("/api/places/sites/{}", id_of(&office)),
            Some(json!({ "residential": residential })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }
    assert_eq!(room_pin_after(mark), [Value::Null, json!(-37.9)]);

    // A person of another workspace can't be the site's origin.
    let (status, body, _) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/places/sites",
        Some(json!({ "name": "Elsewhere", "origin_person_uuid": f.other.member_uuid })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert_eq!(body["code"], "UNKNOWN_PERSON");
}
