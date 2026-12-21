//! Every way place data leaves the server, walked for one workspace holding
//! two clients' places (architecture section 6.4, the exit table).
//!
//! The workspace serves two clients, Acme Freight and Bolt Logistics. Acme's
//! head office and Bolt's depot each have an address, a code, notes, a
//! location inside with its own notes, and a contact; the workspace's own
//! workshop has no client; and a residential site was made from the
//! requester's home. The requester belongs to Acme (P14): every exit gives
//! them Acme's head office and the room inside it, and their own home by
//! name, and nothing of Bolt's, of the workshop (a site with no client
//! reaches requesters only while the workspace has no clients, decision
//! A8), of any note or contact, or of Bolt's client, the 404 bodies
//! included. A member with no client (the outsider) gets no place at all.
//! Staff get everything, so each exit is known to work. Notes reach no one
//! through sync.
//!
//! API tokens are a row of their own: the places and clients routes are the
//! Places scope's, so a token scoped to tickets reads no place.
//!
//! One test per row of the table. A row whose exit doesn't exist yet is an
//! ignored test naming the PR that brings the exit; that PR fills it in.
//! Asset rows (P6) add an asset placed at Acme's comms room, its free text
//! naming the room, and moved on to Bolt's depot.

use std::collections::HashSet;
use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use futures::StreamExt;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::handlers::sse::{Envelope, SseEvent, SseState, SseStream};
use backend::handlers::sync::delta::ActionRow;
use backend::middleware::RequestContext;
use backend::models::{Claims, ClientSource};
use backend::repository::places::clients::{self, ClientInput};
use backend::repository::places::contacts::{self, ContactInput};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteInput};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::services::search::SearchService;
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;
use backend::sync::visibility::SyncViewer;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:places_exits";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    /// A requester of Acme's.
    requester: Uuid,
    /// A requester with no client.
    outsider: Uuid,
    /// Acme's and Bolt's clients.
    acme: i32,
    bolt: i32,
    /// Acme's head office, Bolt's depot, the requester's home and the
    /// workspace's own workshop.
    site_ids: Vec<i32>,
    location_ids: Vec<i32>,
    /// What Acme's requester must never be given: Bolt's places and client,
    /// the workshop, every note.
    secrets: Vec<&'static str>,
    /// Acme's places and client, which reach Acme's requester.
    acme_named: Vec<&'static str>,
    /// The requester's own home, which reaches them by name (and its street
    /// over REST).
    home_named: Vec<&'static str>,
    /// What no one is given through sync: notes, and a residential site's
    /// pins.
    notes: Vec<&'static str>,
}

/// The fixture's site ids and the ids of the location inside each.
type SeededPlaces = (Vec<i32>, Vec<i32>, i32, i32);

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(6);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Exit Agent");
    let outsider = common::insert_plain_user(&mut pool.get().expect("conn"), "Exit Outsider");
    let requester = ws.member_uuid;
    let mut out: Option<Result<SeededPlaces, PlaceError>> = None;
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )?;
        add_membership(
            c,
            ws.workspace_id,
            outsider,
            "member",
            SeatWriteAuthority::ControlPlane,
        )?;
        out = Some((|| {
            let staff = PlaceReader::Staff;
            let acme = clients::create(
                c,
                &staff,
                ClientInput {
                    name: "Acme Freight".into(),
                    code: Some("ACMEF".into()),
                    notes: Some("Acme invoices go to Rowan".into()),
                    ..Default::default()
                },
            )?
            .id;
            let bolt = clients::create(
                c,
                &staff,
                ClientInput {
                    name: "Bolt Logistics".into(),
                    code: Some("BOLTL".into()),
                    notes: Some("Bolt pays late".into()),
                    ..Default::default()
                },
            )?
            .id;
            clients::set_person_client(c, &staff, requester, Some(acme), ClientSource::Manual)?;
            let mut site_ids = Vec::new();
            let mut location_ids = Vec::new();
            for (name, code, street, notes, room, room_notes, residential, client) in [
                (
                    "Acme Head office",
                    "ACME-HQ",
                    "14 Church St",
                    "Ask Sam at the Acme desk",
                    "Acme comms room",
                    "Acme rack key in the safe",
                    false,
                    Some(acme),
                ),
                (
                    "Bolt Depot",
                    "BOLT-DEPOT",
                    "77 Quarry Rd",
                    "Bolt gate code 4412",
                    "Bolt loading bay",
                    "Bolt forklift charging",
                    false,
                    Some(bolt),
                ),
                (
                    "Requester home",
                    "HOME-1",
                    "12 High St",
                    "Dog in the yard",
                    "Home study",
                    "Router under the desk",
                    true,
                    None,
                ),
                (
                    "Our workshop",
                    "OUR-SHOP",
                    "5 Forge Lane",
                    "Workshop alarm 9090",
                    "Workshop bench",
                    "Bench lamp flickers",
                    false,
                    None,
                ),
            ] {
                let site = sites::create(
                    c,
                    &staff,
                    SiteInput {
                        name: name.into(),
                        code: Some(code.into()),
                        street: Some(street.into()),
                        city: Some("Richmond".into()),
                        notes: Some(notes.into()),
                        residential,
                        origin_person_uuid: residential.then_some(requester),
                        client_id: client,
                        ..Default::default()
                    },
                )?;
                sites::set_pin(c, &staff, site.id, -37.81, 144.96)?;
                let room = locations::create(
                    c,
                    &staff,
                    site.id,
                    LocationInput {
                        name: room.into(),
                        notes: Some(room_notes.into()),
                        ..Default::default()
                    },
                )?;
                contacts::replace(
                    c,
                    &staff,
                    site.id,
                    vec![ContactInput {
                        user_uuid: agent,
                        role: Some("keys".into()),
                        priority: None,
                    }],
                    None,
                )?;
                if residential {
                    // A room of the home with its own pin, which no sync
                    // row may carry.
                    locations::set_pin(c, &staff, room.id, Some((-33.8712, 151.2077)))?;
                }
                site_ids.push(site.id);
                location_ids.push(room.id);
            }
            Ok((site_ids, location_ids, acme, bolt))
        })());
        Ok(())
    })
    .expect("seed the places");
    let (site_ids, location_ids, acme, bolt) = out.expect("ran").expect("places");
    Fixture {
        pool,
        ws,
        agent,
        requester,
        outsider,
        acme,
        bolt,
        site_ids,
        location_ids,
        secrets: vec![
            "Bolt Depot",
            "BOLT-DEPOT",
            "77 Quarry Rd",
            "Bolt loading bay",
            "Bolt Logistics",
            "BOLTL",
            "Our workshop",
            "OUR-SHOP",
            "5 Forge Lane",
            "Workshop bench",
            "Ask Sam",
            "gate code",
            "rack key",
            "forklift",
            "Dog in the yard",
            "Router under",
            "alarm 9090",
            "lamp flickers",
            "Rowan",
            "pays late",
        ],
        acme_named: vec![
            "Acme Head office",
            "ACME-HQ",
            "14 Church St",
            "Acme comms room",
            "Acme Freight",
        ],
        home_named: vec!["Requester home", "Home study"],
        notes: vec![
            "Ask Sam",
            "gate code",
            "rack key",
            "forklift",
            "Dog in the yard",
            "Router under",
            "alarm 9090",
            "lamp flickers",
            "Rowan",
            "pays late",
            "-33.8712",
            "151.2077",
        ],
    }
}

/// What of the secrets Acme's requester may never be given `text` names.
fn leaks<'a>(f: &'a Fixture, text: &str) -> Vec<&'a str> {
    f.secrets
        .iter()
        .copied()
        .filter(|s| text.contains(s))
        .collect()
}

/// What of any place or client `text` names, for the outsider, who sees
/// none: the secrets, Acme's, and the requester's home.
fn outsider_leaks<'a>(f: &'a Fixture, text: &str) -> Vec<&'a str> {
    f.secrets
        .iter()
        .chain(&f.acme_named)
        .chain(&f.home_named)
        .chain(&["12 High St", "HOME-1"])
        .copied()
        .filter(|s| text.contains(s))
        .collect()
}

/// `method uri` as `viewer`, through the places and sync routes: status and
/// raw body.
async fn call(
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
            .service(
                web::scope("/api")
                    .configure(backend::handlers::places::config)
                    .configure(backend::handlers::clients::config)
                    .configure(backend::handlers::ticket_places::config)
                    .configure(backend::handlers::tickets::config)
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
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (status, raw)
}

/// Every read route, for site `site`.
fn read_routes(site: i32) -> Vec<String> {
    vec![
        "/api/places/sites".into(),
        "/api/places/sites?include_archived=true&q=a".into(),
        format!("/api/places/sites/{site}"),
        format!("/api/places/sites/{site}/locations?include_archived=true"),
        format!("/api/places/sites/{site}/contacts"),
        "/api/places/location-suggestions".into(),
        "/api/places/sites/export".into(),
        "/api/clients".into(),
        "/api/clients?include_archived=true".into(),
    ]
}

/// Every write route on site `site` and the location `room` inside it, with
/// a body that would succeed for staff.
fn write_routes(site: i32, room: i32) -> Vec<(Method, String, Option<Value>)> {
    vec![
        (
            Method::POST,
            "/api/places/sites".into(),
            Some(json!({ "name": "Requester's own" })),
        ),
        (
            Method::PATCH,
            format!("/api/places/sites/{site}"),
            Some(json!({ "notes": "changed" })),
        ),
        (
            Method::POST,
            format!("/api/places/sites/{site}/archive"),
            None,
        ),
        (
            Method::POST,
            format!("/api/places/sites/{site}/restore"),
            None,
        ),
        (
            Method::PUT,
            format!("/api/places/sites/{site}/pin"),
            Some(json!({ "latitude": 1.0, "longitude": 1.0 })),
        ),
        (
            Method::DELETE,
            format!("/api/places/sites/{site}/pin"),
            None,
        ),
        (
            Method::POST,
            format!("/api/places/sites/{site}/locations"),
            Some(json!({ "name": "New room" })),
        ),
        (
            Method::POST,
            format!("/api/places/sites/{site}/locations/from-text"),
            Some(json!({ "texts": ["New room"] })),
        ),
        (
            Method::POST,
            "/api/places/sites/from-text".into(),
            Some(json!({ "text": "New site", "move_assets": true })),
        ),
        (
            Method::POST,
            format!("/api/places/sites/{site}/from-text"),
            Some(json!({ "text": "New room" })),
        ),
        (
            Method::PUT,
            format!("/api/places/sites/{site}/contacts"),
            Some(json!({ "contacts": [] })),
        ),
        (
            Method::PATCH,
            format!("/api/places/locations/{room}"),
            Some(json!({ "name": "Renamed" })),
        ),
        (
            Method::DELETE,
            format!("/api/places/locations/{room}"),
            None,
        ),
        (
            Method::PUT,
            format!("/api/places/locations/{room}/pin"),
            Some(json!({ "latitude": null, "longitude": null })),
        ),
    ]
}

/// The names of the sites a list answer holds.
fn site_names(body: &str) -> HashSet<String> {
    serde_json::from_str::<Value>(body).expect("json")["sites"]
        .as_array()
        .expect("sites")
        .iter()
        .map(|s| s["name"].as_str().expect("name").to_string())
        .collect()
}

/// Exit: `/api/places/*` and `/api/clients` lists, details, trees, contacts,
/// suggestions and the export. Acme's requester gets Acme's head office and
/// the room inside it, their own home, and Acme's client by name; never a
/// note, a contact, who made a site or where it came from. Bolt's depot,
/// the workshop and Bolt's client read exactly as places that don't exist,
/// and every write, Acme's site included, is that answer and changes
/// nothing. The outsider gets no place and no client.
#[actix_web::test]
async fn rest_routes_give_a_requester_their_clients_places_and_nothing_else() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let [acme, bolt, home, shop] = [f.site_ids[0], f.site_ids[1], f.site_ids[2], f.site_ids[3]];

    let (status, staff_list) = call(&f, f.agent, Method::GET, "/api/places/sites", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(site_names(&staff_list).len(), 4, "{staff_list}");
    let (_, missing) = call(
        &f,
        f.requester,
        Method::GET,
        "/api/places/sites/999999",
        None,
    )
    .await;
    let (_, no_client) = call(&f, f.requester, Method::GET, "/api/clients/999999", None).await;

    // What reaches Acme's requester.
    let (status, list) = call(&f, f.requester, Method::GET, "/api/places/sites", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        site_names(&list),
        HashSet::from(["Acme Head office".into(), "Requester home".into()])
    );
    assert_eq!(leaks(&f, &list), Vec::<&str>::new(), "{list}");
    let (status, theirs) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/places/sites/{acme}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    let theirs: Value = serde_json::from_str(&theirs).expect("json");
    assert_eq!(theirs["street"], "14 Church St");
    assert_eq!(theirs["client_id"], json!(f.acme));
    for staff_only in [
        "notes",
        "origin_person_uuid",
        "external_ref",
        "source",
        "created_by",
    ] {
        assert!(theirs.get(staff_only).is_none(), "{staff_only}: {theirs}");
    }
    let (_, tree) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/places/sites/{acme}/locations"),
        None,
    )
    .await;
    assert!(tree.contains("Acme comms room"), "{tree}");
    assert_eq!(leaks(&f, &tree), Vec::<&str>::new(), "{tree}");
    let (_, clients) = call(&f, f.requester, Method::GET, "/api/clients", None).await;
    assert_eq!(
        serde_json::from_str::<Value>(&clients).expect("json"),
        json!({ "clients": [{ "id": f.acme, "name": "Acme Freight", "code": "ACMEF" }] })
    );
    let (status, own) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/clients/{}", f.acme),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert_eq!(leaks(&f, &own), Vec::<&str>::new(), "{own}");

    // Every read of what isn't theirs, and what only staff read of theirs.
    for site in [acme, bolt, home, shop] {
        for uri in read_routes(site) {
            let (status, body) = call(&f, f.requester, Method::GET, &uri, None).await;
            assert!(
                status == StatusCode::OK || status == StatusCode::NOT_FOUND,
                "GET {uri}: {status}"
            );
            assert_eq!(leaks(&f, &body), Vec::<&str>::new(), "GET {uri}: {body}");
            if status == StatusCode::NOT_FOUND && uri.starts_with("/api/places/sites/") {
                assert_eq!(body, missing, "GET {uri} reads as a missing place");
            }
        }
    }
    for uri in [
        format!("/api/places/sites/{bolt}"),
        format!("/api/places/sites/{shop}"),
        format!("/api/places/sites/{bolt}/locations"),
        format!("/api/places/sites/{acme}/contacts"),
        "/api/places/sites/export".to_string(),
    ] {
        let (status, body) = call(&f, f.requester, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "GET {uri}: {body}");
        assert_eq!(body, missing, "GET {uri} reads as a missing place");
    }
    for uri in [
        format!("/api/clients/{}", f.bolt),
        format!("/api/clients/{}/domains", f.acme),
        format!("/api/clients/{}/brief", f.acme),
    ] {
        let (status, body) = call(&f, f.requester, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "GET {uri}: {body}");
        assert_eq!(body, no_client, "GET {uri} reads as a missing client");
    }

    // Writes, to their client's site and another's, and to clients.
    let before = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        Ok::<_, diesel::result::Error>((
            sites::snapshot_rows(c, &PlaceReader::System)?,
            clients::snapshot_rows(c, &PlaceReader::System)?,
        ))
    })
    .expect("before");
    for (site, room) in [(acme, f.location_ids[0]), (bolt, f.location_ids[1])] {
        for (method, uri, body) in write_routes(site, room) {
            let (status, answer) = call(&f, f.requester, method.clone(), &uri, body).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {answer}");
            assert_eq!(answer, missing, "{method} {uri} reads as a missing place");
        }
    }
    for (method, uri, body) in [
        (
            Method::POST,
            "/api/clients".to_string(),
            Some(json!({ "name": "Their own" })),
        ),
        (
            Method::PATCH,
            format!("/api/clients/{}", f.acme),
            Some(json!({ "notes": "changed" })),
        ),
        (
            Method::POST,
            format!("/api/clients/{}/archive", f.acme),
            None,
        ),
        (
            Method::PUT,
            format!("/api/clients/{}/domains", f.acme),
            Some(json!({ "domains": ["acme.example"] })),
        ),
    ] {
        let (status, answer) = call(&f, f.requester, method.clone(), &uri, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {answer}");
        assert_eq!(leaks(&f, &answer), Vec::<&str>::new());
    }
    let after = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        Ok::<_, diesel::result::Error>((
            sites::snapshot_rows(c, &PlaceReader::System)?,
            clients::snapshot_rows(c, &PlaceReader::System)?,
        ))
    })
    .expect("after");
    assert_eq!(before, after, "a requester's writes changed nothing");

    // The outsider: no place, no client.
    let (_, list) = call(&f, f.outsider, Method::GET, "/api/places/sites", None).await;
    assert_eq!(
        serde_json::from_str::<Value>(&list).expect("json"),
        json!({ "sites": [], "next_cursor": null })
    );
    let (_, clients) = call(&f, f.outsider, Method::GET, "/api/clients", None).await;
    assert_eq!(
        serde_json::from_str::<Value>(&clients).expect("json"),
        json!({ "clients": [] })
    );
    for site in [acme, home] {
        for uri in read_routes(site) {
            let (_, body) = call(&f, f.outsider, Method::GET, &uri, None).await;
            assert_eq!(
                outsider_leaks(&f, &body),
                Vec::<&str>::new(),
                "GET {uri}: {body}"
            );
        }
    }
}

/// The bootstrap snapshot's lines, as `viewer` asks for them.
async fn bootstrap(f: &Fixture, viewer: Uuid) -> Vec<Value> {
    let uri = format!(
        "/api/sync/bootstrap?groups=workspace:{},user:{viewer}&schema=test",
        f.ws.workspace_id
    );
    let (status, body) = call(f, viewer, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("bootstrap line"))
        .collect()
}

fn place_kinds(rows: &[Value]) -> HashSet<String> {
    rows.iter()
        .filter_map(|r| r.get("__model__").or_else(|| r.get("aggregate")))
        .filter_map(Value::as_str)
        .filter(|k| k.starts_with("site") || *k == "client")
        .map(str::to_string)
        .collect()
}

/// The (kind, id) of each place row among bootstrap rows or actions, and
/// whether it is a delete.
fn place_rows(rows: &[Value]) -> HashSet<(String, i64, bool)> {
    rows.iter()
        .filter_map(|r| {
            let (kind, data, delete) = match r.get("__model__") {
                Some(k) => (k.as_str()?, r, false),
                None => (
                    r.get("aggregate")?.as_str()?,
                    r.get("data")?,
                    r.get("op").and_then(Value::as_str) == Some("D"),
                ),
            };
            (kind.starts_with("site") || kind == "client")
                .then(|| (kind.to_string(), data["id"].as_i64().unwrap_or(-1), delete))
        })
        .collect()
}

/// The place rows Acme's requester holds: Acme's head office and its room,
/// their home and its study, and Acme's client.
fn theirs(f: &Fixture) -> HashSet<(String, i64, bool)> {
    HashSet::from([
        ("site".into(), i64::from(f.site_ids[0]), false),
        ("site".into(), i64::from(f.site_ids[2]), false),
        ("site_location".into(), i64::from(f.location_ids[0]), false),
        ("site_location".into(), i64::from(f.location_ids[2]), false),
        ("client".into(), i64::from(f.acme), false),
    ])
}

/// Exit: the sync bootstrap, and the capability flags in its meta line.
#[actix_web::test]
async fn the_bootstrap_gives_a_requester_their_clients_places_and_staff_no_notes() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let staff = bootstrap(&f, f.agent).await;
    assert_eq!(
        place_kinds(&staff),
        HashSet::from([
            "site".into(),
            "site_location".into(),
            "site_contact".into(),
            "client".into()
        ])
    );
    assert_eq!(staff[0]["__meta__"]["has_sites"], true);
    assert_eq!(staff[0]["__meta__"]["has_site_locations"], true);
    assert_eq!(staff[0]["__meta__"]["has_clients"], true);
    let staff_text = serde_json::to_string(&staff).expect("json");
    for note in &f.notes {
        assert!(
            !staff_text.contains(note),
            "the bootstrap carries a note: {note}"
        );
    }
    assert!(!staff_text.contains("12 High St"), "a residential address");

    let requester = bootstrap(&f, f.requester).await;
    assert_eq!(place_rows(&requester), theirs(&f));
    assert_eq!(requester[0]["__meta__"]["has_sites"], true);
    assert_eq!(requester[0]["__meta__"]["has_site_locations"], true);
    assert_eq!(requester[0]["__meta__"]["has_clients"], true);
    let text = serde_json::to_string(&requester).expect("json");
    assert_eq!(leaks(&f, &text), Vec::<&str>::new());
    for note in &f.notes {
        assert!(!text.contains(note), "the bootstrap carries a note: {note}");
    }
    assert!(!text.contains("12 High St"), "a residential address");
    assert!(text.contains("14 Church St"), "their client's address");

    let outsider = bootstrap(&f, f.outsider).await;
    assert_eq!(place_kinds(&outsider), HashSet::new());
    assert_eq!(outsider[0]["__meta__"]["has_sites"], false);
    assert_eq!(outsider[0]["__meta__"]["has_clients"], false);
    let text = serde_json::to_string(&outsider).expect("json");
    assert_eq!(outsider_leaks(&f, &text), Vec::<&str>::new());
}

fn newest_action(f: &Fixture) -> i64 {
    use backend::schema::sync_actions;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .expect("newest")
    .unwrap_or(0)
}

/// The delta from the start of the feed, once it covers `newest`.
async fn delta(f: &Fixture, viewer: Uuid, newest: i64) -> Value {
    let uri = format!(
        "/api/sync/delta?from=0&limit=5000&groups=workspace:{},user:{viewer}",
        f.ws.workspace_id
    );
    let wait = common::FeedWait::new(newest);
    loop {
        let (status, body) = call(f, viewer, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let body: Value = serde_json::from_str(&body).expect("delta json");
        if body["last_sync_id"].as_i64().is_some_and(|id| id >= newest) {
            return body;
        }
        wait.pause().await;
    }
}

/// Exit: the sync delta, and the capability flags it carries. Acme's
/// requester gets Acme's and their home's rows; every row of a place they
/// don't see comes as a delete naming only its id, which drops nothing they
/// hold.
#[actix_web::test]
async fn the_delta_gives_a_requester_their_clients_places_and_staff_no_notes() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let newest = newest_action(&f);

    let staff = delta(&f, f.agent, newest).await;
    let staff_actions = staff["actions"].as_array().expect("actions");
    assert_eq!(
        place_kinds(staff_actions),
        HashSet::from([
            "site".into(),
            "site_location".into(),
            "site_contact".into(),
            "client".into()
        ])
    );
    assert_eq!(staff["capabilities"]["has_sites"], true);
    assert_eq!(staff["capabilities"]["has_clients"], true);
    let staff_text = staff.to_string();
    for note in &f.notes {
        assert!(
            !staff_text.contains(note),
            "the delta carries a note: {note}"
        );
    }

    let requester = delta(&f, f.requester, newest).await;
    let actions = requester["actions"].as_array().expect("actions");
    let rows = place_rows(actions);
    let sent: HashSet<_> = rows.iter().filter(|r| !r.2).cloned().collect();
    assert_eq!(sent, theirs(&f));
    for (kind, id, delete) in &rows {
        if *delete {
            assert!(
                !theirs(&f).contains(&(kind.clone(), *id, false)),
                "{kind} {id} is theirs"
            );
        }
    }
    for a in actions.iter().filter(|a| a["op"] == "D") {
        assert_eq!(a["data"].as_object().map(|o| o.len()), Some(1), "{a}");
    }
    assert_eq!(requester["capabilities"]["has_sites"], true);
    assert_eq!(requester["capabilities"]["has_clients"], true);
    assert_eq!(leaks(&f, &requester.to_string()), Vec::<&str>::new());

    let outsider = delta(&f, f.outsider, newest).await;
    let actions = outsider["actions"].as_array().expect("actions");
    assert!(
        place_rows(actions).iter().all(|(_, _, delete)| *delete),
        "the outsider is sent no place"
    );
    assert_eq!(outsider["capabilities"]["has_sites"], false);
    assert_eq!(
        outsider_leaks(&f, &outsider.to_string()),
        Vec::<&str>::new()
    );
}

/// Every place action recorded, shaped as the live stream carries them.
fn place_actions(f: &Fixture) -> Vec<Value> {
    use backend::schema::sync_actions;
    let rows: Vec<ActionRow> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sync_actions::table
            .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(
                "aggregate::text IN ('site', 'site_location', 'site_contact', 'client')",
            ))
            .order(sync_actions::sync_id.asc())
            .select((
                sync_actions::sync_id,
                sync_actions::aggregate,
                sync_actions::aggregate_id,
                sync_actions::op,
                sync_actions::event_type,
                sync_actions::schema_version,
                sync_actions::data,
                sync_actions::groups,
                sync_actions::actor_uuid,
                sync_actions::actor_kind,
                sync_actions::actor_ref,
                sync_actions::correlation_id,
                sync_actions::causation_id,
                sync_actions::occurred_at,
                sync_actions::xid8,
            ))
            .load::<ActionRow>(c)
    })
    .expect("load actions");
    rows.iter()
        .map(|r| serde_json::to_value(r).expect("row json"))
        .collect()
}

/// The rows of `actions` that `viewer`'s live stream sends.
async fn stream(f: &Fixture, viewer: Uuid, actions: Vec<Value>) -> Vec<Value> {
    let (sync_viewer, allowed) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let user = backend::repository::users::get_user_by_uuid(&viewer, c)?;
        Ok::<_, diesel::result::Error>((
            SyncViewer::resolve(c, &user),
            backend::sync::groups::allowed_for_user(c, &user)?,
        ))
    })
    .expect("viewer");
    let registry =
        Arc::new(backend::services::connection_registry::ConnectionRegistry::with_limits(4, 16));
    let guard = registry
        .try_acquire((viewer, f.ws.workspace_id))
        .expect("connection slot");
    let envelope = Envelope {
        id: 1,
        event: SseEvent::SyncActions {
            actions: Value::Array(actions),
            last_xid8: 0,
            last_sync_id: 0,
            timestamp: chrono::Utc::now(),
        },
        source_client_id: None,
    };
    let mut events = SseStream::new(
        Vec::new(),
        vec![envelope],
        format!("places-{viewer}"),
        web::Data::new(SseState::new()),
        web::Data::new(f.pool.clone()),
        sync_viewer,
        Some(f.ws.workspace_id),
        Arc::new(allowed.into_iter().collect::<HashSet<String>>()),
        guard,
        Uuid::nil(),
        None,
    );
    let frame = events.next().await.expect("a frame").expect("frame bytes");
    let frame = String::from_utf8(frame.to_vec()).expect("utf8 frame");
    let data = frame
        .lines()
        .find_map(|l| l.strip_prefix("data: "))
        .expect("data line");
    let event: Value = serde_json::from_str(data).expect("frame json");
    event
        .get("actions")
        .or_else(|| event.get("data").and_then(|d| d.get("actions")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Exit: the live stream. Acme's requester is sent Acme's and their home's
/// rows, and a delete naming only the id of each row of a place they don't
/// see; the outsider only such deletes.
#[actix_web::test]
async fn the_live_stream_gives_a_requester_their_clients_places() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let actions = place_actions(&f);
    assert!(!actions.is_empty());

    let staff = stream(&f, f.agent, actions.clone()).await;
    assert_eq!(staff.len(), actions.len(), "staff get every place action");
    let requester = stream(&f, f.requester, actions.clone()).await;
    let rows = place_rows(&requester);
    let sent: HashSet<_> = rows.iter().filter(|r| !r.2).cloned().collect();
    assert_eq!(sent, theirs(&f));
    assert!(
        rows.contains(&("site".into(), i64::from(f.site_ids[1]), true)),
        "Bolt's depot is retracted: {requester:?}"
    );
    for a in requester.iter().filter(|a| a["op"] == "D") {
        assert_eq!(a["data"].as_object().map(|o| o.len()), Some(1), "{a}");
    }
    assert_eq!(
        leaks(&f, &serde_json::to_string(&requester).expect("json")),
        Vec::<&str>::new()
    );
    let outsider = stream(&f, f.outsider, actions).await;
    assert!(place_rows(&outsider).iter().all(|(_, _, delete)| *delete));
    assert_eq!(
        outsider_leaks(&f, &serde_json::to_string(&outsider).expect("json")),
        Vec::<&str>::new()
    );
}

fn workspace_context(ws: &WorkspaceSeed) -> WorkspaceContext {
    WorkspaceContext {
        workspace_id: ws.workspace_id,
        workspace_uuid: ws.workspace_uuid,
        slug: ws.slug.clone(),
        name: ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    }
}

/// An API token for `user` with `scopes`, minted by the workspace's admin.
async fn mint(pool: &TestPool, ws: &WorkspaceSeed, user: Uuid, scopes: &[&str]) -> String {
    let now = chrono::Utc::now().timestamp();
    let claims = Claims {
        sub: ws.admin_uuid.to_string(),
        name: "Admin".to_string(),
        email: "admin@example.com".to_string(),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (now + 3600) as usize,
        iat: now as usize,
        file_path: None,
    };
    let workspace = workspace_context(ws);
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(ws.admin_uuid, Some(corr)).with_workspace(ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::api_tokens::config)),
    )
    .await;
    let resp = http_test::call_service(
        &app,
        http_test::TestRequest::post()
            .uri("/api/admin/api-tokens")
            .set_json(json!({ "name": "places", "user_uuid": user, "scopes": scopes }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body: Value = http_test::read_body_json(resp).await;
    body["token"].as_str().expect("token").to_string()
}

/// `method uri` with `token`, through the real auth middleware, which holds
/// a narrowed token to its scopes: status and raw body.
async fn with_token(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    token: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let workspace = workspace_context(ws);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(actix_web::middleware::from_fn(
                backend::middleware::dual_auth_middleware,
            ))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .configure(backend::handlers::places::config)
                    .configure(backend::handlers::clients::config)
                    .configure(backend::handlers::ticket_places::config),
            ),
    )
    .await;
    let mut req = http_test::TestRequest::default()
        .method(method)
        .uri(uri)
        .insert_header(("Authorization", format!("Bearer {token}")));
    if let Some(body) = body {
        req = req.set_json(body);
    }
    match http_test::try_call_service(&app, req.to_request()).await {
        Ok(resp) => {
            let status = resp.status();
            let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
            (status, raw)
        }
        Err(e) => (e.as_response_error().status_code(), String::new()),
    }
}

/// Exit: API tokens. The places routes are the Places scope's: a
/// `places:read` token reads sites and writes none, `places:write` writes,
/// and a token scoped to tickets gets nothing.
#[actix_web::test]
async fn a_token_reaches_places_only_with_the_places_scope() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let pool = db.runtime_pool(4);
    let site = f.site_ids[0];

    let reader = mint(&pool, &f.ws, f.agent, &["places:read"]).await;
    for uri in [
        "/api/places/sites".to_string(),
        format!("/api/places/sites/{site}"),
        format!("/api/places/sites/{site}/locations"),
        "/api/clients".to_string(),
        format!("/api/clients/{}", f.acme),
    ] {
        let (status, body) = with_token(&pool, &f.ws, &reader, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
        assert!(body.contains("Acme"), "GET {uri}: {body}");
    }
    let new_site = json!({ "name": "Made by a token" });
    let (status, _) = with_token(
        &pool,
        &f.ws,
        &reader,
        Method::POST,
        "/api/places/sites",
        Some(new_site.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a read token writes nothing");

    let tickets = mint(&pool, &f.ws, f.agent, &["tickets:read"]).await;
    for uri in ["/api/places/sites", "/api/clients"] {
        let (status, body) = with_token(&pool, &f.ws, &tickets, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new());
    }

    let writer = mint(&pool, &f.ws, f.agent, &["places:write"]).await;
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &writer,
        Method::POST,
        "/api/places/sites",
        Some(new_site),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(body.contains("\"source\":\"api\""), "{body}");

    // Locations from text are a places write; moving the assets that carry
    // the text into them is an assets write the places scope doesn't hold.
    let uri = format!("/api/places/sites/{site}/locations/from-text");
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &writer,
        Method::POST,
        &uri,
        Some(json!({ "texts": ["Token room"], "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &writer,
        Method::POST,
        &uri,
        Some(json!({ "texts": ["Token room"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    // So is a site made from text, and moving its assets there likewise.
    let uri = "/api/places/sites/from-text";
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &writer,
        Method::POST,
        uri,
        Some(json!({ "text": "Token site", "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &writer,
        Method::POST,
        uri,
        Some(json!({ "text": "Token site" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert!(body.contains("\"source\":\"api\""), "{body}");
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &reader,
        Method::POST,
        uri,
        Some(json!({ "text": "Read token site" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "a read token makes no site: {body}"
    );

    // Sending a string's assets to a site that has its name always moves
    // them: the places scope alone can't, nor can a read token, and a token
    // that may also move assets can.
    let uri = format!("/api/places/sites/{site}/from-text");
    for token in [&writer, &reader] {
        let (status, body) = with_token(
            &pool,
            &f.ws,
            token,
            Method::POST,
            &uri,
            Some(json!({ "text": "Token room" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    }
    let mover = mint(&pool, &f.ws, f.agent, &["places:write", "assets:write"]).await;
    let (status, body) = with_token(
        &pool,
        &f.ws,
        &mover,
        Method::POST,
        &uri,
        Some(json!({ "text": "Token room" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

// The exits that arrive with later PRs. Each fills its test in with the
// same two viewers and the same secrets.

/// An asset of Acme's at Acme's comms room, usually there, now at Bolt's
/// depot, its free text naming the room; the requester holds it and asked
/// for a ticket it is linked to. Its id and the ticket's.
fn place_an_asset(f: &Fixture) -> (i32, i32) {
    use backend::models::{AssetUpdate, MoveReason, NewAsset, NewTicket, UpdateSiteSettings};
    use backend::repository::asset_places::{self, MoveInput, Place};
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::site_settings::update_site_settings(
            c,
            UpdateSiteSettings {
                requester_asset_visibility: Some("all".to_string()),
                ..Default::default()
            },
        )?;
        let asset = backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "Exit camera".to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: Some(f.requester),
                purchase_date: None,
                asset_tag: Some("EXIT-CAM".to_string()),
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
        )?
        .id;
        let state = backend::repository::workflow_states::default_state(c)?.id;
        let ticket: i32 = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Camera fault".to_string(),
                workflow_state_id: state,
                requester_uuid: Some(f.requester),
                ..Default::default()
            })
            .returning(backend::schema::tickets::id)
            .get_result(c)?;
        backend::repository::tickets::add_device_to_ticket(c, ticket, asset)?;
        let moves = [
            (Place::site(f.site_ids[0], Some(f.location_ids[0])), true),
            (Place::site(f.site_ids[1], None), false),
        ];
        for (to, sets_home) in moves {
            asset_places::move_asset(
                c,
                &PlaceReader::Staff,
                MoveInput {
                    sets_home,
                    ..MoveInput::new(asset, to, MoveReason::Move)
                },
            )
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        }
        // The text names the room once the asset is placed: no row before
        // its first move carries it.
        backend::repository::assets::update_device(
            c,
            asset,
            AssetUpdate {
                location: Some(Some("Acme comms room".to_string())),
                ..Default::default()
            },
        )?;
        // Acme's equipment, wherever it stands.
        clients::set_asset_client(c, &PlaceReader::Staff, asset, Some(f.acme))
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        out = Some((asset, ticket));
        Ok(())
    })
    .expect("place an asset");
    out.expect("placed")
}

/// `GET uri` as `viewer` through the asset and ticket routes: status and
/// raw body.
async fn get_asset_route(f: &Fixture, viewer: Uuid, uri: &str) -> (StatusCode, String) {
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
    let workspace = workspace_context(&f.ws);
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
            .service(
                web::scope("/api")
                    .configure(backend::handlers::assets::config)
                    .route(
                        "/tickets/{id}",
                        web::get().to(backend::handlers::get_ticket),
                    ),
            ),
    )
    .await;
    let req = http_test::TestRequest::get().uri(uri).to_request();
    let resp = http_test::call_service(&app, req).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (status, raw)
}

/// The asset and move actions recorded, shaped as the live stream carries
/// them.
fn asset_actions(f: &Fixture) -> Vec<Value> {
    actions_where(f, "aggregate::text IN ('asset', 'asset_move')")
}

/// The actions `filter` (fixed SQL) picks, shaped as the live stream
/// carries them.
fn actions_where(f: &Fixture, filter: &'static str) -> Vec<Value> {
    use backend::schema::sync_actions;
    let rows: Vec<ActionRow> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sync_actions::table
            .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(filter))
            .order(sync_actions::sync_id.asc())
            .select((
                sync_actions::sync_id,
                sync_actions::aggregate,
                sync_actions::aggregate_id,
                sync_actions::op,
                sync_actions::event_type,
                sync_actions::schema_version,
                sync_actions::data,
                sync_actions::groups,
                sync_actions::actor_uuid,
                sync_actions::actor_kind,
                sync_actions::actor_ref,
                sync_actions::correlation_id,
                sync_actions::causation_id,
                sync_actions::occurred_at,
                sync_actions::xid8,
            ))
            .load::<ActionRow>(c)
    })
    .expect("load actions");
    rows.iter()
        .map(|r| serde_json::to_value(r).expect("row json"))
        .collect()
}

/// The asset rows among sync rows or actions, by their data.
fn asset_rows(rows: &[Value]) -> Vec<&Value> {
    rows.iter()
        .filter_map(|r| {
            if r.get("__model__").and_then(Value::as_str) == Some("asset") {
                Some(r)
            } else if r.get("aggregate").and_then(Value::as_str) == Some("asset") {
                r.get("data")
            } else {
                None
            }
        })
        .collect()
}

fn aggregates(rows: &[Value]) -> HashSet<String> {
    rows.iter()
        .filter_map(|r| r.get("aggregate").and_then(Value::as_str))
        .map(str::to_string)
        .collect()
}

/// A second asset of Acme's, moved into Acme's head office and still
/// there, linked to `ticket`. Its id.
fn an_asset_at_acme(f: &Fixture, ticket: i32) -> i32 {
    use backend::models::{MoveReason, NewAsset};
    use backend::repository::asset_places::{self, MoveInput, Place};
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let asset = backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "Exit radio".to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: Some(f.requester),
                purchase_date: None,
                asset_tag: Some("EXIT-RADIO".to_string()),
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
        )?
        .id;
        backend::repository::tickets::add_device_to_ticket(c, ticket, asset)?;
        asset_places::move_asset(
            c,
            &PlaceReader::Staff,
            MoveInput::new(asset, Place::site(f.site_ids[0], None), MoveReason::Move),
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        clients::set_asset_client(c, &PlaceReader::Staff, asset, Some(f.acme))
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        out = Some(asset);
        Ok(())
    })
    .expect("an asset at Acme");
    out.expect("placed")
}

/// An asset row as Acme's requester may hold it over time: at Acme's head
/// office (`acme`), or at no place they see, and then with no location text
/// or client either.
fn held_at_acme_or_nowhere(row: &Value, acme: i32) {
    if row["site_id"] == json!(acme) {
        return;
    }
    for key in ["site_id", "location_id", "location", "client_id"] {
        assert_eq!(row[key], Value::Null, "{key}: {row}");
    }
}

/// Exit: asset rows over REST, sync, export and embedded in a ticket, and an
/// asset's place, moves and timeline. Of an asset at Bolt's depot that
/// usually lives at Acme's comms room, Acme's requester gets the usual place
/// and nothing of where it is now: no current place keys, not the free text
/// that names it, not its client (which goes with a place they see), and no
/// move that names the depot. Of an asset at Acme's head office they get the
/// place and the client, in a ticket's devices too. Staff get both places
/// and the client.
#[actix_web::test]
async fn asset_rows_carry_only_the_places_and_client_the_reader_sees() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (asset, ticket) = place_an_asset(&f);
    let radio = an_asset_at_acme(&f, ticket);
    let [acme, bolt] = [f.site_ids[0], f.site_ids[1]];

    let routes = [
        format!("/api/assets/{asset}"),
        format!("/api/assets/{radio}"),
        "/api/assets".to_string(),
        "/api/assets/paginated".to_string(),
        "/api/assets/paginated?location=Acme%20comms%20room".to_string(),
        format!("/api/users/{}/assets", f.requester),
        format!("/api/assets/{asset}/place"),
        format!("/api/assets/{asset}/moves"),
        format!("/api/assets/{asset}/timeline"),
        "/api/assets/locations".to_string(),
        "/api/assets/export".to_string(),
        "/api/assets/export?format=json".to_string(),
        "/api/assets/export?scope=moves".to_string(),
        "/api/assets/export?scope=timeline".to_string(),
        format!("/api/tickets/{ticket}"),
    ];
    for uri in &routes {
        let (status, body) = get_asset_route(&f, f.requester, uri).await;
        assert!(
            status.is_success() || status == StatusCode::NOT_FOUND,
            "GET {uri}: {status} {body}"
        );
        assert_eq!(leaks(&f, &body), Vec::<&str>::new(), "GET {uri}: {body}");
        for key in ["site_id", "home_site_id"] {
            assert!(
                !body.contains(&format!("\"{key}\":{bolt}")),
                "GET {uri} names Bolt's depot: {body}"
            );
        }
        let (_, body) = get_asset_route(&f, f.outsider, uri).await;
        assert_eq!(
            outsider_leaks(&f, &body),
            Vec::<&str>::new(),
            "GET {uri}: {body}"
        );
    }
    let (_, detail) = get_asset_route(&f, f.requester, &format!("/api/assets/{asset}")).await;
    let detail: Value = serde_json::from_str(&detail).expect("json");
    assert_eq!(
        detail["name"], "Exit camera",
        "the asset itself reaches them"
    );
    for key in ["site_id", "location_id", "location", "client_id"] {
        assert_eq!(detail[key], Value::Null, "{key}: {detail}");
    }
    assert_eq!(detail["home_site_id"], json!(acme), "their client's site");
    assert_eq!(detail["home_location_id"], json!(f.location_ids[0]));
    let (_, radio_detail) = get_asset_route(&f, f.requester, &format!("/api/assets/{radio}")).await;
    let radio_detail: Value = serde_json::from_str(&radio_detail).expect("json");
    assert_eq!(radio_detail["site_id"], json!(acme));
    assert_eq!(radio_detail["client_id"], json!(f.acme));
    let (_, place) = get_asset_route(&f, f.requester, &format!("/api/assets/{asset}/place")).await;
    let place: Value = serde_json::from_str(&place).expect("json");
    assert_eq!(place["current"], Value::Null, "{place}");
    assert_eq!(
        place["usual"]["label"], "Acme Head office › Acme comms room",
        "{place}"
    );
    let (_, moves) = get_asset_route(&f, f.requester, &format!("/api/assets/{asset}/moves")).await;
    let moves: Value = serde_json::from_str(&moves).expect("json");
    let moves = moves["moves"].as_array().expect("moves");
    assert_eq!(moves.len(), 1, "only the move into Acme's room: {moves:?}");
    assert_eq!(moves[0]["to"]["site_id"], json!(acme));
    assert_eq!(moves[0]["note"], Value::Null);
    // A ticket's devices, as the requester's ticket embeds them.
    let (_, embedded) = get_asset_route(&f, f.requester, &format!("/api/tickets/{ticket}")).await;
    let embedded: Value = serde_json::from_str(&embedded).expect("json");
    let devices = embedded["devices"].as_array().expect("devices");
    let camera = devices
        .iter()
        .find(|d| d["id"] == json!(asset))
        .expect("camera");
    assert_eq!(camera["site_id"], Value::Null);
    assert_eq!(camera["client_id"], Value::Null);
    assert_eq!(camera["home_site_id"], json!(acme));
    let held = devices
        .iter()
        .find(|d| d["id"] == json!(radio))
        .expect("radio");
    assert_eq!(held["site_id"], json!(acme), "{held}");
    assert_eq!(held["client_id"], json!(f.acme), "{held}");

    // Staff get the asset's places and client, by key and in the export.
    let (_, detail) = get_asset_route(&f, f.agent, &format!("/api/assets/{asset}")).await;
    let detail: Value = serde_json::from_str(&detail).expect("json");
    assert_eq!(detail["site_id"], json!(bolt));
    assert_eq!(detail["home_location_id"], json!(f.location_ids[0]));
    assert_eq!(detail["location"], "Acme comms room");
    assert_eq!(detail["client_id"], json!(f.acme));
    let (_, csv) = get_asset_route(&f, f.agent, "/api/assets/export").await;
    assert!(
        csv.contains("BOLT-DEPOT") && csv.contains("ACME-HQ"),
        "{csv}"
    );
    let (_, moves) = get_asset_route(&f, f.agent, "/api/assets/export?scope=moves").await;
    assert!(
        moves.contains("Acme Head office › Acme comms room"),
        "{moves}"
    );

    // The bootstrap and the delta.
    let staff = bootstrap(&f, f.agent).await;
    let staff_asset = asset_rows(&staff)
        .into_iter()
        .find(|r| r["id"] == json!(asset))
        .expect("staff get the asset");
    assert_eq!(staff_asset["site_id"], json!(bolt));
    assert_eq!(staff_asset["client_id"], json!(f.acme));
    let requester = bootstrap(&f, f.requester).await;
    let rows = asset_rows(&requester);
    let camera = rows
        .iter()
        .find(|r| r["id"] == json!(asset))
        .expect("the requester gets the asset");
    for key in ["site_id", "location_id", "location", "client_id"] {
        assert_eq!(camera[key], Value::Null, "bootstrap {key}");
    }
    assert_eq!(camera["home_site_id"], json!(acme));
    let held = rows
        .iter()
        .find(|r| r["id"] == json!(radio))
        .expect("the radio");
    assert_eq!(held["site_id"], json!(acme));
    assert_eq!(held["client_id"], json!(f.acme));
    assert_eq!(
        leaks(&f, &serde_json::to_string(&requester).expect("json")),
        Vec::<&str>::new()
    );

    let newest = newest_action(&f);
    let staff = delta(&f, f.agent, newest).await;
    let staff_actions = staff["actions"].as_array().expect("actions");
    assert!(aggregates(staff_actions).contains("asset_move"));
    let requester = delta(&f, f.requester, newest).await;
    let actions = requester["actions"].as_array().expect("actions");
    assert!(!aggregates(actions).contains("asset_move"));
    let rows = asset_rows(actions);
    assert!(!rows.is_empty(), "the requester gets the asset's updates");
    for row in rows.iter().filter(|r| r["id"] == json!(asset)) {
        held_at_acme_or_nowhere(row, acme);
    }
    assert_eq!(leaks(&f, &requester.to_string()), Vec::<&str>::new());

    // The live stream.
    let actions = asset_actions(&f);
    let staff = stream(&f, f.agent, actions.clone()).await;
    assert_eq!(staff.len(), actions.len(), "staff get every asset action");
    let requester = stream(&f, f.requester, actions).await;
    assert!(!aggregates(&requester).contains("asset_move"));
    assert!(!requester.is_empty());
    for row in asset_rows(&requester)
        .into_iter()
        .filter(|r| r["id"] == json!(asset))
    {
        held_at_acme_or_nowhere(row, acme);
    }
    assert_eq!(
        leaks(&f, &serde_json::to_string(&requester).expect("json")),
        Vec::<&str>::new()
    );
}

/// A described stand-in's line: what no requester is given.
const RENTAL: &str = "Rental from Videocraft, serial 88214";

/// A loaner standing in for the exit camera at Acme's comms room, where the
/// camera lives, and a rental described in a line standing in for a second
/// camera at Acme's head office. The camera's id, the loaner's, and the
/// spans'.
fn stand_in(f: &Fixture) -> (i32, i32, [i32; 2]) {
    use backend::models::{MoveReason, NewAsset};
    use backend::repository::asset_places::{self, MoveInput, Place};
    use backend::repository::asset_standins::{self, Item, StartInput};
    let (camera, ticket) = place_an_asset(f);
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let new = |name: &str, tag: &str| NewAsset {
            name: name.to_string(),
            serial_number: None,
            manufacturer: None,
            model: None,
            location: None,
            notes: None,
            primary_user_uuid: None,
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
        };
        let loaner =
            backend::repository::assets::create_device(c, new("Exit loaner", "EXIT-L"))?.id;
        let second =
            backend::repository::assets::create_device(c, new("Exit camera 2", "EXIT-C2"))?.id;
        let err = |e: &dyn std::fmt::Debug| {
            diesel::result::Error::QueryBuilderError(format!("{e:?}").into())
        };
        asset_places::move_asset(
            c,
            &PlaceReader::Staff,
            MoveInput {
                sets_home: true,
                ..MoveInput::new(second, Place::site(f.site_ids[0], None), MoveReason::Move)
            },
        )
        .map_err(|e| err(&e))?;
        let staff = PlaceReader::Staff;
        let first = asset_standins::start(
            c,
            &staff,
            StartInput {
                ticket_id: Some(ticket),
                notes: Some("Ask Sam for the gate code".to_string()),
                started_by: Some(f.agent),
                ..StartInput::new(camera, Item::Asset(loaner))
            },
        )
        .map_err(|e| err(&e))?;
        let described = asset_standins::start(
            c,
            &staff,
            StartInput::new(second, Item::Described(RENTAL.to_string())),
        )
        .map_err(|e| err(&e))?;
        out = Some((loaner, [first.standin.id, described.standin.id]));
        Ok(())
    })
    .expect("stand in");
    let (loaner, spans) = out.expect("stood in");
    (camera, loaner, spans)
}

/// Exit: stand-ins over REST, the asset and place timelines, briefs, the
/// swap-history export, and sync (P9). A requester gets none of them, and no
/// described item's line; staff get both spans; a token without the assets
/// scope reads the stand-ins at a place by id, a described line apart.
#[actix_web::test]
async fn standins_reach_staff_and_no_requester() {
    let db = common::TestDb::new();
    let mut f = seed(&db);
    f.secrets.push(RENTAL);
    let (camera, loaner, spans) = stand_in(&f);
    let acme = f.site_ids[0];

    // REST through the asset routes.
    for uri in [
        "/api/assets/standins".to_string(),
        format!("/api/assets/{camera}/timeline"),
        format!("/api/assets/{loaner}/timeline"),
        format!("/api/assets/{camera}/place"),
        format!("/api/assets/{loaner}/place"),
        "/api/assets/export?scope=standins".to_string(),
        "/api/assets/export?scope=standins&format=json".to_string(),
        "/api/assets/export?scope=timeline".to_string(),
    ] {
        let (status, body) = get_asset_route(&f, f.requester, &uri).await;
        assert!(
            status.is_success() || status == StatusCode::NOT_FOUND,
            "GET {uri}: {status} {body}"
        );
        assert_eq!(leaks(&f, &body), Vec::<&str>::new(), "GET {uri}: {body}");
        assert!(
            !body.contains("\"source\":\"standin\"") && !body.contains("standin_label"),
            "GET {uri} names a stand-in: {body}"
        );
        if uri.ends_with("/place") {
            let place: Value = serde_json::from_str(&body).expect("json");
            assert_eq!(place["standin"], Value::Null, "GET {uri}: {body}");
        }
    }
    let (status, _) = get_asset_route(&f, f.requester, "/api/assets/standins").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, csv) = get_asset_route(&f, f.requester, "/api/assets/export?scope=standins").await;
    assert_eq!(csv.lines().count(), 1, "the columns, no rows: {csv}");

    // Staff get both spans, the place by name, and the line.
    let (_, list) = get_asset_route(&f, f.agent, "/api/assets/standins").await;
    let list: Value = serde_json::from_str(&list).expect("json");
    let ids: HashSet<i64> = list["standins"]
        .as_array()
        .expect("standins")
        .iter()
        .filter_map(|s| s["id"].as_i64())
        .collect();
    assert_eq!(
        ids,
        HashSet::from([i64::from(spans[0]), i64::from(spans[1])])
    );
    assert!(list
        .to_string()
        .contains("Acme Head office › Acme comms room"));
    assert!(list.to_string().contains(RENTAL));
    let (_, csv) = get_asset_route(&f, f.agent, "/api/assets/export?scope=standins").await;
    assert!(csv.contains(RENTAL) && csv.contains("Exit loaner"), "{csv}");

    // The place routes: a requester's are all missing places (P8); staff
    // read the stand-ins here and on the site's timeline.
    for uri in [
        format!("/api/places/sites/{acme}/brief"),
        format!("/api/places/sites/{acme}/timeline?sources=standin"),
    ] {
        let (status, body) = call(&f, f.requester, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {body}");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new());
    }
    let (_, brief) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/places/sites/{acme}/brief"),
        None,
    )
    .await;
    let brief: Value = serde_json::from_str(&brief).expect("json");
    assert_eq!(brief["here_now"]["counts"]["standins"], 2, "{brief}");
    let (_, timeline) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/places/sites/{acme}/timeline?sources=standin"),
        None,
    )
    .await;
    let timeline: Value = serde_json::from_str(&timeline).expect("json");
    assert_eq!(
        timeline["entries"].as_array().map(Vec::len),
        Some(2),
        "{timeline}"
    );
    assert!(!timeline.to_string().contains("gate code"), "no notes");

    // A token without the assets scope reads stand-ins at a place by id,
    // and a described item's line, which names no asset.
    let places_only = mint(&f.pool, &f.ws, f.agent, &["places:read"]).await;
    let (status, brief) = with_token(
        &f.pool,
        &f.ws,
        &places_only,
        Method::GET,
        &format!("/api/places/sites/{acme}/brief"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{brief}");
    let brief: Value = serde_json::from_str(&brief).expect("json");
    let here = brief["here_now"]["standins"].as_array().expect("standins");
    assert_eq!(here.len(), 2);
    for s in here {
        assert_eq!(s["original"], Value::Null, "{s}");
        if s["described"] == true {
            assert_eq!(s["label"], RENTAL);
        } else {
            assert_eq!(s["label"], Value::Null, "{s}");
        }
    }
    assert!(!brief.to_string().contains("Exit camera"), "{brief}");
    let (_, timeline) = with_token(
        &f.pool,
        &f.ws,
        &places_only,
        Method::GET,
        &format!("/api/places/sites/{acme}/timeline?sources=standin"),
        None,
    )
    .await;
    assert!(
        !timeline.contains("Exit camera") && !timeline.contains("Exit loaner"),
        "{timeline}"
    );
    assert!(timeline.contains(RENTAL), "{timeline}");

    // The bootstrap: staff get the live spans with no notes and the flag;
    // a requester gets neither.
    let staff = bootstrap(&f, f.agent).await;
    let rows: Vec<&Value> = staff
        .iter()
        .filter(|r| r["__model__"] == "asset_standin")
        .collect();
    assert_eq!(rows.len(), 2);
    assert!(rows
        .iter()
        .all(|r| r.get("notes").is_none() && r.get("standin_label").is_none()));
    assert!(!serde_json::to_string(&staff)
        .expect("json")
        .contains(RENTAL));
    assert_eq!(staff[0]["__meta__"]["has_standins"], true);
    let requester = bootstrap(&f, f.requester).await;
    assert!(!requester.iter().any(|r| r["__model__"] == "asset_standin"));
    assert_eq!(requester[0]["__meta__"]["has_standins"], false);
    assert_eq!(
        leaks(&f, &serde_json::to_string(&requester).expect("json")),
        Vec::<&str>::new()
    );

    // The delta and the live stream.
    let newest = newest_action(&f);
    let staff = delta(&f, f.agent, newest).await;
    assert!(aggregates(staff["actions"].as_array().expect("actions")).contains("asset_standin"));
    assert_eq!(staff["capabilities"]["has_standins"], true);
    let requester = delta(&f, f.requester, newest).await;
    assert!(
        !aggregates(requester["actions"].as_array().expect("actions")).contains("asset_standin")
    );
    assert_eq!(requester["capabilities"]["has_standins"], false);
    assert_eq!(leaks(&f, &requester.to_string()), Vec::<&str>::new());
    let actions = actions_where(&f, "aggregate::text = 'asset_standin'");
    assert_eq!(actions.len(), 2);
    let staff = stream(&f, f.agent, actions.clone()).await;
    assert_eq!(staff.len(), 2);
    let requester = stream(&f, f.requester, actions).await;
    assert_eq!(requester, Vec::<Value>::new());
}

/// A typed home address on the requester's own ticket: what no sync row,
/// history line, search document, export or requester may carry.
const JOB_HOME: [&str; 4] = ["7 Lantern Way", "Lantern", "-33.9001", "151.1001"];

/// The requester's two tickets, one at Acme's head office and one at a
/// typed home address with a pin, and a third with no place.
struct Jobs {
    at_acme: i32,
    at_home: i32,
    bare: i32,
}

fn jobs(f: &Fixture) -> Jobs {
    use backend::models::{AddressParts, NewTicket, Ticket};
    use backend::repository::places::ticket_places::{self, GivenPin, PlaceInput, PlaceSource};
    let ws = f.ws.workspace_id;
    let mut out = None;
    run_in_workspace(&f.pool, REF, ws, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let mut ids = Vec::new();
        for title in ["At Acme", "At home", "Nowhere"] {
            let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
                .values(&NewTicket {
                    title: title.to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(f.requester),
                    ..Default::default()
                })
                .get_result(c)?;
            ids.push(t.id);
        }
        let staff = PlaceReader::Staff;
        out = Some((|| -> Result<Jobs, PlaceError> {
            ticket_places::set_place(
                c,
                &staff,
                ids[0],
                &PlaceInput {
                    source: PlaceSource::Site {
                        site_id: Some(f.site_ids[0]),
                        location_id: Some(f.location_ids[0]),
                    },
                    residential: None,
                },
                None,
                Some(f.agent),
            )?;
            ticket_places::set_place(
                c,
                &staff,
                ids[1],
                &PlaceInput {
                    source: PlaceSource::Typed {
                        address: AddressParts {
                            street: Some(JOB_HOME[0].into()),
                            city: Some("Richmond".into()),
                            ..Default::default()
                        },
                        pin: Some(GivenPin::Manual {
                            latitude: -33.9001,
                            longitude: 151.1001,
                        }),
                    },
                    residential: None,
                },
                None,
                Some(f.agent),
            )?;
            Ok(Jobs {
                at_acme: ids[0],
                at_home: ids[1],
                bare: ids[2],
            })
        })());
        Ok(())
    })
    .expect("seed the jobs");
    out.expect("ran").expect("the places")
}

/// What of the job's home `text` names.
fn home_leaks(text: &str) -> Vec<&'static str> {
    JOB_HOME
        .iter()
        .copied()
        .filter(|s| text.contains(s))
        .collect()
}

/// Exit: a ticket's place over REST, sync (bootstrap, delta and the live
/// stream), the ticket list's place filters, exports, webhooks, search,
/// errors and counts. Staff get the place over REST and its ids over sync;
/// the requester, on their own tickets, gets nothing of it here, even a job
/// at their own client's site (the portal shows that one as text, P16:
/// `the_portal_shows_a_requester_only_their_clients_places`): every route
/// reads as a ticket with no place, and every write is that answer and
/// changes nothing. No sync row, history line, search document or
/// export carries the copied home address or its pin. A ticket's client
/// (P14) is set as it opens, from its requester's, and reaches the
/// requester on their own ticket as an id.
#[actix_web::test]
async fn ticket_places_reach_only_who_sees_the_ticket_and_the_place() {
    use backend::repository::places::ticket_places;
    let db = common::TestDb::new();
    let f = seed(&db);
    let jobs = jobs(&f);

    // REST: staff read the copy; the requester reads every place as absent.
    let (status, staff_home) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{}/place", jobs.at_home),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(staff_home.contains(JOB_HOME[0]), "{staff_home}");
    let (_, staff_acme) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{}/place", jobs.at_acme),
        None,
    )
    .await;
    assert!(
        staff_acme.contains("Acme Head office › Acme comms room"),
        "{staff_acme}"
    );

    let (status, none) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/tickets/{}/place", jobs.bare),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let before = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        ticket_places::snapshot_rows(c, &PlaceReader::System)
    })
    .expect("before");
    for (method, uri, body) in [
        (
            Method::GET,
            format!("/api/tickets/{}/place", jobs.at_acme),
            None,
        ),
        (
            Method::GET,
            format!("/api/tickets/{}/place", jobs.at_home),
            None,
        ),
        (
            Method::PUT,
            format!("/api/tickets/{}/place", jobs.at_home),
            Some(json!({ "site_id": f.site_ids[1] })),
        ),
        (
            Method::PUT,
            format!("/api/tickets/{}/place", jobs.bare),
            Some(json!({ "pin": { "latitude": 1.0, "longitude": 1.0 } })),
        ),
        (
            Method::DELETE,
            format!("/api/tickets/{}/place", jobs.at_acme),
            None,
        ),
        (
            Method::POST,
            format!("/api/tickets/{}/place/refresh", jobs.at_acme),
            None,
        ),
    ] {
        let (status, body) = call(&f, f.requester, method.clone(), &uri, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {body}");
        assert_eq!(body, none, "{method} {uri} reads as a ticket with no place");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new());
    }
    let after = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        ticket_places::snapshot_rows(c, &PlaceReader::System)
    })
    .expect("after");
    assert_eq!(before, after, "a requester's writes changed nothing");

    // The bootstrap: staff get each job's ids and flags, never its address
    // or pin; the requester none, and no flag saying there are any.
    let staff = bootstrap(&f, f.agent).await;
    let staff_rows: Vec<&Value> = staff
        .iter()
        .filter(|r| r["__model__"] == "ticket_place")
        .collect();
    assert_eq!(staff_rows.len(), 2);
    assert_eq!(staff[0]["__meta__"]["has_ticket_places"], true);
    let text = serde_json::to_string(&staff_rows).expect("json");
    assert_eq!(home_leaks(&text), Vec::<&str>::new(), "{text}");
    assert!(!text.contains("Acme comms room"), "no name path: {text}");
    let requester = bootstrap(&f, f.requester).await;
    assert!(requester.iter().all(|r| r["__model__"] != "ticket_place"));
    assert_eq!(requester[0]["__meta__"]["has_ticket_places"], false);
    let text = serde_json::to_string(&requester).expect("json");
    assert_eq!(leaks(&f, &text), Vec::<&str>::new());
    assert_eq!(home_leaks(&text), Vec::<&str>::new());

    // The delta.
    let newest = newest_action(&f);
    let staff = delta(&f, f.agent, newest).await;
    let staff_actions: Vec<&Value> = staff["actions"]
        .as_array()
        .expect("actions")
        .iter()
        .filter(|a| a["aggregate"] == "ticket_place")
        .collect();
    assert_eq!(staff_actions.len(), 2);
    assert_eq!(staff["capabilities"]["has_ticket_places"], true);
    let text = serde_json::to_string(&staff_actions).expect("json");
    assert_eq!(home_leaks(&text), Vec::<&str>::new(), "{text}");
    let requester = delta(&f, f.requester, newest).await;
    let actions = requester["actions"].as_array().expect("actions");
    assert!(actions.iter().all(|a| a["aggregate"] != "ticket_place"));
    assert_eq!(requester["capabilities"]["has_ticket_places"], false);
    assert_eq!(home_leaks(&requester.to_string()), Vec::<&str>::new());

    // The live stream.
    let rows: Vec<Value> = {
        use backend::schema::sync_actions;
        run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
            sync_actions::table
                .filter(diesel::dsl::sql::<diesel::sql_types::Bool>(
                    "aggregate::text = 'ticket_place'",
                ))
                .order(sync_actions::sync_id.asc())
                .select((
                    sync_actions::sync_id,
                    sync_actions::aggregate,
                    sync_actions::aggregate_id,
                    sync_actions::op,
                    sync_actions::event_type,
                    sync_actions::schema_version,
                    sync_actions::data,
                    sync_actions::groups,
                    sync_actions::actor_uuid,
                    sync_actions::actor_kind,
                    sync_actions::actor_ref,
                    sync_actions::correlation_id,
                    sync_actions::causation_id,
                    sync_actions::occurred_at,
                    sync_actions::xid8,
                ))
                .load::<ActionRow>(c)
        })
        .expect("load actions")
        .iter()
        .map(|r| serde_json::to_value(r).expect("row json"))
        .collect()
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(stream(&f, f.agent, rows.clone()).await.len(), 2);
    assert_eq!(stream(&f, f.requester, rows).await, Vec::<Value>::new());

    // The ticket list's place filters: staff find the job at Acme; the
    // requester, whose ticket it is, finds no job at any place.
    let by_site = format!("/api/tickets/paginated?siteId={}", f.site_ids[0]);
    let (_, got) = call(&f, f.agent, Method::GET, &by_site, None).await;
    let got: Value = serde_json::from_str(&got).expect("json");
    assert_eq!(got["total"], 1);
    for uri in [
        by_site.clone(),
        format!("/api/tickets/paginated?locationId={}", f.location_ids[0]),
        "/api/tickets/paginated?siteId=999999".to_string(),
    ] {
        let (status, got) = call(&f, f.requester, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {got}");
        let got: Value = serde_json::from_str(&got).expect("json");
        assert_eq!(got["total"], 0, "{uri}");
    }

    // Exports: the sites export carries no ticket's place, for staff or
    // anyone; only the workspace archive (its owner's) carries the table.
    for viewer in [f.agent, f.requester] {
        let (_, export) = call(&f, viewer, Method::GET, "/api/places/sites/export", None).await;
        assert_eq!(home_leaks(&export), Vec::<&str>::new());
    }
    assert!(
        backend::services::workspace_archive::policy::WORKSPACE_TABLES
            .iter()
            .any(|t| t.name == "ticket_places")
    );

    // Webhooks: the places people choose raise `ticket.place_changed`, which
    // names a site by id and name and any other place by its kind alone
    // (`webhooks_carry_no_address`); what follows a change made elsewhere
    // raises nothing.
    use backend::services::webhooks::WebhookEventType;
    for event in [
        ticket_places::ADDED,
        ticket_places::CHANGED,
        ticket_places::REMOVED,
    ] {
        assert_eq!(
            WebhookEventType::from_sync_action(event),
            Some(WebhookEventType::TicketPlaceChanged),
            "{event}"
        );
    }
    for event in ticket_places::QUIET_EVENTS {
        assert!(
            WebhookEventType::from_sync_action(event).is_none(),
            "{event}"
        );
    }

    // Search: a ticket's document is its title and description, never its
    // place.
    let ticket: backend::models::Ticket = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::schema::tickets::table.find(jobs.at_home).first(c)
    })
    .expect("the ticket");
    let doc = backend::services::search::indexer::index_document_from_ticket(&ticket, None);
    assert_eq!(home_leaks(&format!("{doc:?}")), Vec::<&str>::new());

    // History: the line says a place was chosen, never which.
    let (status, history) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{}/activity", jobs.at_home),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(history.contains(ticket_places::ADDED), "{history}");
    assert_eq!(home_leaks(&history), Vec::<&str>::new());
    // The requester's own ticket's history has no place line at all.
    let (status, history) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/tickets/{}/activity", jobs.at_home),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    assert!(!history.contains("ticket_place"), "{history}");
    assert_eq!(home_leaks(&history), Vec::<&str>::new());

    // A ticket's client: set as it opens from its requester's, an id on the
    // requester's own ticket over REST and sync; no client for someone in
    // none.
    let (theirs, outsiders) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let open = |c: &mut backend::db::DbConnection, requester: Uuid, title: &str| {
            backend::repository::tickets::create_ticket(
                c,
                backend::models::NewTicket {
                    title: title.to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(requester),
                    ..Default::default()
                },
            )
        };
        Ok::<_, diesel::result::Error>((
            open(c, f.requester, "Scanner jam")?,
            open(c, f.outsider, "Outsider's printer")?,
        ))
    })
    .expect("tickets");
    assert_eq!(theirs.client_id, Some(f.acme));
    assert_eq!(outsiders.client_id, None);
    let (status, got) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/tickets/{}", theirs.id),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{got}");
    assert_eq!(leaks(&f, &got), Vec::<&str>::new());
    let requester = bootstrap(&f, f.requester).await;
    let row = requester
        .iter()
        .find(|r| r["__model__"] == "ticket" && r["id"] == json!(theirs.id))
        .expect("their ticket");
    assert_eq!(row["client_id"], json!(f.acme));
    let (status, _) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/tickets/{}", outsiders.id),
        None,
    )
    .await;
    assert_ne!(status, StatusCode::OK, "another requester's ticket");
    // The ticket list's client filter: staff and the requester find the one
    // ticket for Acme; no one finds one for Bolt.
    for viewer in [f.agent, f.requester] {
        for (client, want) in [(f.acme, 1), (f.bolt, 0)] {
            let uri = format!("/api/tickets/paginated?clientId={client}");
            let (status, got) = call(&f, viewer, Method::GET, &uri, None).await;
            assert_eq!(status, StatusCode::OK, "{uri}: {got}");
            let got: Value = serde_json::from_str(&got).expect("json");
            assert_eq!(got["total"], want, "{uri}");
        }
    }
}

/// Exit: a ticket's place through an API token. It can be someone's home,
/// so it is a Places route: a `places:read` token reads it and writes none,
/// and a token scoped to tickets gets nothing.
#[actix_web::test]
async fn a_token_reaches_a_tickets_place_only_with_the_places_scope() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let jobs = jobs(&f);
    let pool = db.runtime_pool(4);
    let uri = format!("/api/tickets/{}/place", jobs.at_home);

    let reader = mint(&pool, &f.ws, f.agent, &["places:read"]).await;
    let (status, body) = with_token(&pool, &f.ws, &reader, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains(JOB_HOME[0]));
    let (status, _) = with_token(&pool, &f.ws, &reader, Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a read token writes nothing");

    let tickets = mint(&pool, &f.ws, f.agent, &["tickets:read", "tickets:write"]).await;
    for method in [Method::GET, Method::DELETE] {
        let (status, body) = with_token(&pool, &f.ws, &tickets, method.clone(), &uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method}: {body}");
        assert_eq!(home_leaks(&body), Vec::<&str>::new());
    }
}

/// A ticket at Acme's head office still awaiting its guest's confirmation:
/// in nobody's workspace yet, so no timeline, brief or count names it.
const PENDING_TITLE: &str = "Unconfirmed guest at Acme";

fn pending_at_acme(f: &Fixture) -> i32 {
    use backend::models::{NewTicket, Ticket};
    use backend::repository::places::ticket_places::{self, PlaceInput, PlaceSource};
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: PENDING_TITLE.to_string(),
                workflow_state_id: state.id,
                verification_state: Some(backend::sync::groups::PENDING_VERIFICATION.to_string()),
                ..Default::default()
            })
            .get_result(c)?;
        out = Some(ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            t.id,
            &PlaceInput {
                source: PlaceSource::Site {
                    site_id: Some(f.site_ids[0]),
                    location_id: None,
                },
                residential: None,
            },
            None,
            None,
        ));
        Ok(())
    })
    .expect("a pending ticket");
    out.expect("ran").expect("placed").ticket_id
}

/// Exit: site timelines and briefs (sites, locations, a ticket's place).
/// A requester gets every one of them as a place that doesn't exist, and
/// every ticket's brief as a ticket with no place, their own included; no
/// body names a site, a move, a record, a ticket or a home. Staff get them,
/// a home's street and pin included; a ticket awaiting confirmation is in
/// none of them. A token narrowed to Places reads tickets and assets by id
/// alone, and a token without Places gets nothing.
#[actix_web::test]
async fn timelines_and_briefs_name_only_what_the_reader_sees() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let jobs = jobs(&f);
    let (asset, _) = place_an_asset(&f);
    let pending = pending_at_acme(&f);
    let (acme, room, home, home_room) = (
        f.site_ids[0],
        f.location_ids[0],
        f.site_ids[2],
        f.location_ids[2],
    );
    let routes = [
        format!("/api/places/sites/{acme}/brief"),
        format!("/api/places/sites/{acme}/timeline"),
        format!("/api/places/sites/{acme}/timeline?sources=move,record,ticket,marker,edit"),
        format!("/api/places/locations/{room}/brief"),
        format!("/api/places/locations/{room}/timeline"),
        format!("/api/places/sites/{home}/brief"),
        format!("/api/places/sites/{home}/timeline"),
        format!("/api/places/locations/{home_room}/brief"),
        format!("/api/places/sites/{}/brief", f.site_ids[1]),
    ];

    let (_, missing) = call(
        &f,
        f.requester,
        Method::GET,
        "/api/places/sites/999999",
        None,
    )
    .await;
    for uri in &routes {
        let (status, body) = call(&f, f.requester, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "GET {uri}: {body}");
        assert_eq!(body, missing, "GET {uri} reads as a missing place");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new());
        assert_eq!(home_leaks(&body), Vec::<&str>::new());
    }
    let (_, none) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/tickets/{}/place", jobs.bare),
        None,
    )
    .await;
    for ticket in [jobs.at_acme, jobs.at_home, jobs.bare] {
        let uri = format!("/api/tickets/{ticket}/place/brief");
        let (status, body) = call(&f, f.requester, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "GET {uri}: {body}");
        assert_eq!(body, none, "GET {uri} reads as a ticket with no place");
        assert_eq!(home_leaks(&body), Vec::<&str>::new());
    }

    // Staff: the site's brief and timeline, without the pending ticket.
    let (status, brief) = call(&f, f.agent, Method::GET, &routes[0], None).await;
    assert_eq!(status, StatusCode::OK, "{brief}");
    assert!(brief.contains("Ask Sam at the Acme desk"), "{brief}");
    assert!(brief.contains("14 Church St"), "{brief}");
    assert!(!brief.contains(PENDING_TITLE), "{brief}");
    let brief: Value = serde_json::from_str(&brief).expect("json");
    assert_eq!(brief["here_now"]["counts"]["open_tickets"], 1, "{brief}");
    assert_eq!(brief["before"]["jobs"], 1, "{brief}");
    assert_eq!(brief["here_now"]["open_tickets"][0]["id"], jobs.at_acme);
    let (status, timeline) = call(&f, f.agent, Method::GET, &routes[1], None).await;
    assert_eq!(status, StatusCode::OK, "{timeline}");
    assert!(!timeline.contains(PENDING_TITLE), "{timeline}");
    let timeline: Value = serde_json::from_str(&timeline).expect("json");
    let entries = timeline["entries"].as_array().expect("entries");
    let keys: HashSet<&str> = entries.iter().filter_map(|e| e["key"].as_str()).collect();
    assert!(
        keys.contains(format!("ticket:{}", jobs.at_acme).as_str()),
        "{keys:?}"
    );
    assert!(
        !keys.contains(format!("ticket:{pending}").as_str()),
        "{keys:?}"
    );
    let moves: Vec<&Value> = entries.iter().filter(|e| e["source"] == "move").collect();
    assert_eq!(moves.len(), 2, "the asset arrived and left: {moves:?}");
    assert!(moves.iter().all(|m| m["asset_id"] == json!(asset)));
    assert!(
        entries.iter().all(|e| e["source"] != "edit"),
        "an agent doesn't read the audit log"
    );
    // A home is staff's to read, street and pin.
    let (status, home_brief) = call(&f, f.agent, Method::GET, &routes[5], None).await;
    assert_eq!(status, StatusCode::OK, "{home_brief}");
    assert!(home_brief.contains("12 High St"), "{home_brief}");
    let (status, job) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{}/place/brief", jobs.at_home),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{job}");
    assert!(
        job.contains(JOB_HOME[0]) && job.contains("151.1001"),
        "{job}"
    );
    let (_, bare) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/tickets/{}/place/brief", jobs.bare),
        None,
    )
    .await;
    let bare: Value = serde_json::from_str(&bare).expect("json");
    assert_eq!(bare["gaps"], json!(["no_place"]), "{bare}");

    // Tokens: Places alone names tickets and assets by id; no Places, no
    // brief.
    let pool = db.runtime_pool(4);
    let reader = mint(&pool, &f.ws, f.agent, &["places:read"]).await;
    for uri in [
        routes[0].clone(),
        routes[1].clone(),
        format!("/api/tickets/{}/place/brief", jobs.at_acme),
    ] {
        let (status, body) = with_token(&pool, &f.ws, &reader, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
        for named in ["At Acme", "Exit camera", "EXIT-CAM", "Camera fault"] {
            assert!(!body.contains(named), "GET {uri} names {named}: {body}");
        }
    }
    let tickets = mint(&pool, &f.ws, f.agent, &["tickets:read", "assets:read"]).await;
    for uri in [
        routes[0].clone(),
        routes[1].clone(),
        format!("/api/tickets/{}/place/brief", jobs.at_acme),
    ] {
        let (status, body) = with_token(&pool, &f.ws, &tickets, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "GET {uri}: {body}");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new());
    }
}

/// A second open job at the typed home address of [`jobs`], with no pin of
/// its own: the two share one place on the map.
fn second_job_at_home(f: &Fixture) -> i32 {
    use backend::models::{AddressParts, NewTicket, Ticket};
    use backend::repository::places::ticket_places::{self, PlaceInput, PlaceSource};
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "At home again".to_string(),
                workflow_state_id: state.id,
                requester_uuid: Some(f.requester),
                ..Default::default()
            })
            .get_result(c)?;
        out = Some(ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            t.id,
            &PlaceInput {
                source: PlaceSource::Typed {
                    address: AddressParts {
                        street: Some(JOB_HOME[0].to_uppercase()),
                        city: Some("Richmond".into()),
                        ..Default::default()
                    },
                    pin: None,
                },
                residential: None,
            },
            None,
            Some(f.agent),
        ));
        Ok(())
    })
    .expect("a second job");
    out.expect("ran").expect("placed").ticket_id
}

/// Exit: the suggested layer. The technician a job is assigned to is shown
/// the requester's own address, signed in; an API token of theirs with the
/// Places scope is not, since that scope reads no contact details.
#[actix_web::test]
async fn a_token_is_suggested_nobodys_home() {
    use backend::models::{NewTicket, Ticket, UserAddressInput};
    let db = common::TestDb::new();
    let f = seed(&db);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::user_contact::create_address(
            c,
            f.outsider,
            &UserAddressInput {
                address_type: "home".into(),
                is_primary: true,
                street: Some("91 Suggested Rd".into()),
                city: Some("Windsor".into()),
                region: None,
                postal_code: None,
                country: None,
                label: None,
            },
            None,
            None,
            false,
        )?;
        let state = backend::repository::workflow_states::default_state(c)?;
        let _: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "No place yet".to_string(),
                workflow_state_id: state.id,
                requester_uuid: Some(f.outsider),
                assignee_uuid: Some(f.agent),
                ..Default::default()
            })
            .get_result(c)?;
        Ok(())
    })
    .expect("a job with no place");

    let uri = "/api/places/pins?layers=suggested";
    let (status, body) = call(&f, f.agent, Method::GET, uri, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("91 Suggested Rd"), "{body}");

    let pool = db.runtime_pool(4);
    let token = mint(&pool, &f.ws, f.agent, &["places:read"]).await;
    let (status, body) = with_token(&pool, &f.ws, &token, Method::GET, uri, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(!body.contains("91 Suggested Rd"), "{body}");
}

/// Exit: map pins and nearby. Both are staff's alone: Acme's requester and
/// the outsider are answered with every layer empty, Acme's own office
/// included, since no requester's browser draws a map. Staff get every
/// pinned site (a home's pin too, which no sync row carries), the open jobs
/// grouped by place (a site's jobs under the site, two jobs at one typed
/// address as one place by its hash) and never a ticket awaiting
/// confirmation. A token reads them only with the Places scope.
#[actix_web::test]
async fn map_pins_and_nearby_give_a_requester_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let jobs = jobs(&f);
    let again = second_job_at_home(&f);
    let pending = pending_at_acme(&f);
    let (acme, home) = (f.site_ids[0], f.site_ids[2]);
    let all = "/api/places/pins?layers=sites,locations,jobs";
    let near_home = "/api/places/nearby?lat=-33.9&lon=151.1";

    // Requesters: nothing, from every layer and every box.
    for viewer in [f.requester, f.outsider] {
        for uri in [
            "/api/places/pins",
            all,
            "/api/places/pins?layers=suggested",
            "/api/places/pins?bbox=144,-38.5,146,-37&layers=sites,jobs",
        ] {
            let (status, body) = call(&f, viewer, Method::GET, uri, None).await;
            assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
            assert_eq!(
                serde_json::from_str::<Value>(&body).expect("json"),
                json!({ "sites": [], "locations": [], "jobs": [], "suggested": [], "truncated": false }),
                "GET {uri}"
            );
        }
        for uri in [
            near_home,
            "/api/places/nearby?lat=-37.81&lon=144.96&limit=50",
        ] {
            let (status, body) = call(&f, viewer, Method::GET, uri, None).await;
            assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
            assert_eq!(
                serde_json::from_str::<Value>(&body).expect("json"),
                json!({ "sites": [], "jobs": [] }),
                "GET {uri}"
            );
        }
    }
    // The repository answers the same, whatever route reaches it.
    let requester = PlaceReader::for_person(f.requester, false);
    let mut direct = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        use backend::repository::places::pins::{self, PinFilter, Point};
        use backend::repository::ticket_visibility::VisibilityContext;
        let viewer = VisibilityContext::requester_only(f.requester);
        let filter = PinFilter {
            locations: true,
            ..Default::default()
        };
        let point = Point {
            latitude: -37.81,
            longitude: 144.96,
        };
        direct = Some((
            pins::pins(c, &requester, &viewer, &filter)?,
            pins::nearby(c, &requester, &viewer, point, None)?,
        ));
        Ok(())
    })
    .expect("read as the requester");
    let (pins, near) = direct.expect("ran");
    assert!(pins.sites.is_empty() && pins.locations.is_empty() && pins.jobs.is_empty());
    assert!(near.sites.is_empty() && near.jobs.is_empty());

    // Staff: every pinned site, a home's among them.
    let (status, body) = call(&f, f.agent, Method::GET, all, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let got: Value = serde_json::from_str(&body).expect("json");
    let site_ids: HashSet<i64> = got["sites"]
        .as_array()
        .expect("sites")
        .iter()
        .filter_map(|s| s["id"].as_i64())
        .collect();
    assert_eq!(
        site_ids,
        f.site_ids
            .iter()
            .map(|id| i64::from(*id))
            .collect::<HashSet<_>>(),
        "{got}"
    );
    let home_pin = got["sites"]
        .as_array()
        .expect("sites")
        .iter()
        .find(|s| s["id"] == json!(home))
        .expect("the home");
    assert_eq!(home_pin["latitude"], -37.81, "{home_pin}");
    assert_eq!(home_pin["residential"], true);
    assert_eq!(home_pin["precision"], "manual");
    assert!(body.contains("12 High St"), "{body}");
    // Where a place is, never what staff wrote about getting in.
    for note in ["Ask Sam", "gate code", "Dog in the yard", "alarm 9090"] {
        assert!(!body.contains(note), "the map carries a note: {note}");
    }

    // Jobs: one place per site and per address, never the pending ticket.
    let groups = got["jobs"].as_array().expect("jobs");
    assert_eq!(groups.len(), 2, "{groups:?}");
    let at_site = groups
        .iter()
        .find(|g| g["key"] == json!(format!("site:{acme}")))
        .expect("Acme's jobs");
    assert_eq!(
        at_site["jobs"],
        json!([{ "ticket_id": jobs.at_acme, "location_id": f.location_ids[0] }]),
        "the pending ticket {pending} is nobody's job yet"
    );
    assert_eq!(at_site["latitude"], -37.81);
    let at_address = groups
        .iter()
        .find(|g| g["site_id"].is_null())
        .expect("the typed address");
    assert!(
        at_address["key"]
            .as_str()
            .expect("key")
            .starts_with("address:v1:"),
        "{at_address}"
    );
    assert_eq!(
        at_address["jobs"],
        json!([
            { "ticket_id": jobs.at_home, "location_id": null },
            { "ticket_id": again, "location_id": null },
        ]),
        "two jobs at one address are one place"
    );
    assert_eq!(at_address["latitude"], -33.9001);
    assert_eq!(at_address["street"], JOB_HOME[0]);
    assert_eq!(at_address["city"], "Richmond");
    assert_eq!(at_address["precision"], "manual");
    assert!(
        !groups.iter().any(|g| g["jobs"]
            .as_array()
            .is_some_and(|j| j.iter().any(|t| t["ticket_id"] == json!(jobs.bare)))),
        "a ticket with no place is on no map"
    );

    // A box narrows every layer to the pins inside it.
    let (_, sydney) = call(
        &f,
        f.agent,
        Method::GET,
        "/api/places/pins?bbox=150,-35,152,-33",
        None,
    )
    .await;
    let sydney: Value = serde_json::from_str(&sydney).expect("json");
    assert_eq!(sydney["sites"], json!([]), "{sydney}");
    assert_eq!(sydney["jobs"].as_array().map(Vec::len), Some(1), "{sydney}");
    assert_eq!(sydney["jobs"][0]["key"], at_address["key"]);
    // A client narrows sites to its own; a layer not asked for is empty.
    let (_, acmes) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/places/pins?client={}&layers=sites", f.acme),
        None,
    )
    .await;
    let acmes: Value = serde_json::from_str(&acmes).expect("json");
    assert_eq!(acmes["sites"].as_array().map(Vec::len), Some(1), "{acmes}");
    assert_eq!(acmes["sites"][0]["id"], acme);
    assert_eq!(acmes["jobs"], json!([]));
    for bad in [
        "/api/places/pins?bbox=1,2,3",
        "/api/places/pins?layers=sites,people",
        "/api/places/pins?client=acme",
        "/api/places/nearby?lat=91&lon=0",
    ] {
        let (status, body) = call(&f, f.agent, Method::GET, bad, None).await;
        assert!(status.is_client_error(), "GET {bad}: {status} {body}");
    }

    // Nearby: nearest first, with how far.
    let (status, near) = call(&f, f.agent, Method::GET, near_home, None).await;
    assert_eq!(status, StatusCode::OK, "{near}");
    let near: Value = serde_json::from_str(&near).expect("json");
    assert_eq!(near["jobs"][0]["key"], at_address["key"], "{near}");
    assert!(near["jobs"][0]["distance_m"].as_i64().expect("metres") < 500);
    let far = near["sites"][0]["distance_m"].as_i64().expect("metres");
    assert!(
        (690_000..740_000).contains(&far),
        "Sydney to Melbourne: {far}"
    );
    assert_eq!(near["sites"].as_array().map(Vec::len), Some(4));
    let (_, one) = call(
        &f,
        f.agent,
        Method::GET,
        "/api/places/nearby?lat=-37.81&lon=144.96&limit=1",
        None,
    )
    .await;
    let one: Value = serde_json::from_str(&one).expect("json");
    assert_eq!(one["sites"].as_array().map(Vec::len), Some(1), "{one}");
    assert_eq!(one["sites"][0]["distance_m"], 0);

    // Tokens: the Places scope reads them, and names no ticket but by id.
    let pool = db.runtime_pool(4);
    let reader = mint(&pool, &f.ws, f.agent, &["places:read"]).await;
    for uri in [all, near_home] {
        let (status, body) = with_token(&pool, &f.ws, &reader, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
        for named in ["At Acme", "At home", PENDING_TITLE] {
            assert!(!body.contains(named), "GET {uri} names {named}: {body}");
        }
    }
    let tickets = mint(&pool, &f.ws, f.agent, &["tickets:read", "assets:read"]).await;
    for uri in [all, near_home] {
        let (status, body) = with_token(&pool, &f.ws, &tickets, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "GET {uri}: {body}");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new());
        assert_eq!(home_leaks(&body), Vec::<&str>::new());
    }
}

/// A search index built over the fixture once it is seeded: its first build
/// is the backfill an index empty of places gets.
fn search_index(pool: &TestPool) -> (tempfile::TempDir, Arc<SearchService>) {
    let dir = tempfile::tempdir().expect("index dir");
    let search = Arc::new(SearchService::new(dir.path(), pool).expect("search index"));
    search.reload().expect("reload");
    (dir, search)
}

/// The query string of a search for `q` that asks for places and clients.
fn asking_for_places(q: &str) -> String {
    format!("q={q}&types=site,site_location,client&limit=50")
}

/// `GET /api/search?{params}` as `viewer`: status and body.
async fn search_as(
    f: &Fixture,
    pool: &TestPool,
    search: &Arc<SearchService>,
    viewer: Uuid,
    params: &str,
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
    let workspace = workspace_context(&f.ws);
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(f.ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(Arc::clone(search)))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::search::config)),
    )
    .await;
    let req = http_test::TestRequest::get()
        .uri(&format!("/api/search?{params}"))
        .to_request();
    let resp = http_test::call_service(&app, req).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (status, serde_json::from_str(&raw).unwrap_or(Value::Null))
}

/// `GET /api/search?{params}` with `token`, through the real auth
/// middleware.
async fn search_with_token(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    search: &Arc<SearchService>,
    token: &str,
    params: &str,
) -> (StatusCode, String) {
    let workspace = workspace_context(ws);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(Arc::clone(search)))
            .wrap(actix_web::middleware::from_fn(
                backend::middleware::dual_auth_middleware,
            ))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::search::config)),
    )
    .await;
    let req = http_test::TestRequest::get()
        .uri(&format!("/api/search?{params}"))
        .insert_header(("Authorization", format!("Bearer {token}")))
        .to_request();
    match http_test::try_call_service(&app, req).await {
        Ok(resp) => {
            let status = resp.status();
            let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
            (status, raw)
        }
        Err(e) => (e.as_response_error().status_code(), String::new()),
    }
}

/// The place hits in a search answer: (kind, id).
fn place_hits(body: &Value) -> HashSet<(String, i64)> {
    body["results"]
        .as_array()
        .expect("results")
        .iter()
        .filter(|r| {
            r["entity_type"] == "site"
                || r["entity_type"] == "site_location"
                || r["entity_type"] == "client"
        })
        .map(|r| {
            (
                r["entity_type"].as_str().expect("kind").to_string(),
                r["entity_id"].as_i64().expect("id"),
            )
        })
        .collect()
}

fn site_hit(id: i32) -> (String, i64) {
    ("site".to_string(), i64::from(id))
}

fn location_hit(id: i32) -> (String, i64) {
    ("site_location".to_string(), i64::from(id))
}

fn client_hit(id: i32) -> (String, i64) {
    ("client".to_string(), i64::from(id))
}

/// Exit: search documents for sites, the locations inside them and
/// clients, which a search gets only by asking for them (`types`), each hit
/// post-filtered through the place rule with the caller's reader. Staff find
/// a site by its name, a business site by its street, its town and its
/// client's name, a location by its name path, and a client by its name; a
/// residential site by its name only, never by its address; notes never.
/// Acme's requester finds Acme's head office, its room, their own home by
/// name and Acme's client, and nothing of Bolt's or the workshop; the
/// outsider finds nothing, and no total counts what is held back. A token
/// finds places only with the Places scope: one scoped to tickets can't
/// search, and one that can search without the Places scope gets no place.
#[actix_web::test]
async fn search_finds_no_place_the_reader_cant_see() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let pool = db.runtime_pool(4);
    let (_dir, search) = search_index(&pool);
    let [acme, bolt, home, shop] = [f.site_ids[0], f.site_ids[1], f.site_ids[2], f.site_ids[3]];
    let [acme_room, _, home_study, _] = [
        f.location_ids[0],
        f.location_ids[1],
        f.location_ids[2],
        f.location_ids[3],
    ];

    // Staff: by name, by a business site's street, town and client, by a
    // location's name path, a client by its name. The total counts what is
    // given.
    for (q, want) in [
        (
            "Acme",
            vec![site_hit(acme), location_hit(acme_room), client_hit(f.acme)],
        ),
        ("Church", vec![site_hit(acme)]),
        ("Quarry", vec![site_hit(bolt)]),
        (
            "Richmond",
            vec![site_hit(acme), site_hit(bolt), site_hit(shop)],
        ),
        ("comms", vec![location_hit(acme_room)]),
        ("ACME-HQ", vec![site_hit(acme)]),
        ("Freight", vec![site_hit(acme), client_hit(f.acme)]),
        ("Logistics", vec![site_hit(bolt), client_hit(f.bolt)]),
    ] {
        let (status, body) = search_as(&f, &pool, &search, f.agent, &asking_for_places(q)).await;
        assert_eq!(status, StatusCode::OK, "{q}: {body}");
        assert_eq!(
            place_hits(&body),
            want.into_iter().collect::<HashSet<_>>(),
            "{q}: {body}"
        );
        assert_eq!(
            body["total"].as_u64(),
            Some(body["results"].as_array().expect("results").len() as u64),
            "{q}: {body}"
        );
    }
    let (_, body) = search_as(&f, &pool, &search, f.agent, &asking_for_places("Acme")).await;
    let room = body["results"]
        .as_array()
        .expect("results")
        .iter()
        .find(|r| r["entity_type"] == "site_location")
        .expect("the room");
    assert_eq!(room["title"], "Acme Head office › Acme comms room");

    // A residential site by its name, and the room inside it by its path;
    // never by its street, and nothing of the home's address on any hit.
    let (_, body) = search_as(&f, &pool, &search, f.agent, &asking_for_places("Requester")).await;
    assert_eq!(
        place_hits(&body),
        [site_hit(home), location_hit(home_study)]
            .into_iter()
            .collect::<HashSet<_>>(),
        "{body}"
    );
    assert!(!body.to_string().contains("12 High St"), "{body}");
    for q in ["High", "HOME-1"] {
        let (_, body) = search_as(&f, &pool, &search, f.agent, &asking_for_places(q)).await;
        assert_eq!(place_hits(&body), HashSet::new(), "{q}: {body}");
    }

    // Notes reach no one through search, staff included.
    for q in [
        "Sam", "gate", "rack", "forklift", "Dog", "Router", "alarm", "Rowan", "late",
    ] {
        let (_, body) = search_as(&f, &pool, &search, f.agent, &asking_for_places(q)).await;
        assert_eq!(place_hits(&body), HashSet::new(), "{q}: {body}");
    }

    // Acme's requester: Acme's, their home by name, and nothing else, with
    // no total that counts what is held back.
    for (q, want) in [
        (
            "Acme",
            vec![site_hit(acme), location_hit(acme_room), client_hit(f.acme)],
        ),
        ("Church", vec![site_hit(acme)]),
        ("Richmond", vec![site_hit(acme)]),
        ("comms", vec![location_hit(acme_room)]),
        ("Requester", vec![site_hit(home), location_hit(home_study)]),
        ("Bolt", vec![]),
        ("Quarry", vec![]),
        ("Logistics", vec![]),
        ("workshop", vec![]),
    ] {
        let (status, body) =
            search_as(&f, &pool, &search, f.requester, &asking_for_places(q)).await;
        assert_eq!(status, StatusCode::OK, "{q}: {body}");
        assert_eq!(
            place_hits(&body),
            want.into_iter().collect::<HashSet<_>>(),
            "{q}: {body}"
        );
        assert_eq!(
            body["total"].as_u64(),
            Some(body["results"].as_array().expect("results").len() as u64),
            "{q}: {body}"
        );
        assert_eq!(leaks(&f, &body.to_string()), Vec::<&str>::new(), "{q}");
    }
    // The outsider: nothing of any place.
    for q in [
        "Acme",
        "Bolt",
        "Church",
        "Richmond",
        "comms",
        "Requester",
        "Freight",
    ] {
        let (status, body) = search_as(&f, &pool, &search, f.outsider, &asking_for_places(q)).await;
        assert_eq!(status, StatusCode::OK, "{q}: {body}");
        assert_eq!(body["results"], json!([]), "{q}: {body}");
        assert_eq!(body["total"], 0, "{q}: {body}");
    }

    // Tokens. A token scoped to tickets can't search at all.
    let tickets = mint(&pool, &f.ws, f.agent, &["tickets:read"]).await;
    let (status, body) =
        search_with_token(&pool, &f.ws, &search, &tickets, &asking_for_places("Acme")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(leaks(&f, &body), Vec::<&str>::new());
    // One that can search, without the Places scope, gets no place.
    let analytics = mint(&pool, &f.ws, f.agent, &["analytics:read"]).await;
    let (status, raw) = search_with_token(
        &pool,
        &f.ws,
        &search,
        &analytics,
        &asking_for_places("Acme"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let body: Value = serde_json::from_str(&raw).expect("json");
    assert_eq!(place_hits(&body), HashSet::new(), "{raw}");
    assert_eq!(body["total"], 0, "{raw}");
    assert_eq!(leaks(&f, &raw), Vec::<&str>::new());
    // With the Places scope it finds them.
    let places = mint(&pool, &f.ws, f.agent, &["analytics:read", "places:read"]).await;
    let (status, raw) =
        search_with_token(&pool, &f.ws, &search, &places, &asking_for_places("Church")).await;
    assert_eq!(status, StatusCode::OK, "{raw}");
    let body: Value = serde_json::from_str(&raw).expect("json");
    assert_eq!(
        place_hits(&body),
        [site_hit(acme)].into_iter().collect::<HashSet<_>>(),
        "{raw}"
    );
}

/// The ticket hits in a search answer, by id.
fn ticket_hits(body: &Value) -> Vec<i64> {
    body["results"]
        .as_array()
        .expect("results")
        .iter()
        .filter(|r| r["entity_type"] == "ticket")
        .map(|r| r["entity_id"].as_i64().expect("id"))
        .collect()
}

/// Places are opt-in: a search gets them only by naming a place kind in
/// `types`. Shipped apps send no `types` and have no row for a place, so a
/// search that doesn't ask leaves place documents out of the query: thirty
/// sites named like a ticket take none of its result slots, for staff or
/// for the requester whose ticket it is.
#[actix_web::test]
async fn search_leaves_places_out_unless_asked() {
    use backend::models::{NewTicket, Ticket};
    let db = common::TestDb::new();
    let f = seed(&db);
    let mut made: Option<Result<i32, PlaceError>> = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        // A long title, so the short site names would outrank it.
        let ticket: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Toner order for the second floor printer at Acme".to_string(),
                workflow_state_id: state.id,
                requester_uuid: Some(f.requester),
                ..Default::default()
            })
            .get_result(c)?;
        made = Some((|| {
            for n in 0..30 {
                sites::create(
                    c,
                    &PlaceReader::Staff,
                    SiteInput {
                        name: format!("Acme annex {n}"),
                        code: Some(format!("ACME-{n}")),
                        ..Default::default()
                    },
                )?;
            }
            Ok(ticket.id)
        })());
        Ok(())
    })
    .expect("seed the ticket and sites");
    let ticket = i64::from(made.expect("ran").expect("the sites"));
    let pool = db.runtime_pool(4);
    let (_dir, search) = search_index(&pool);

    // Not asked: the ticket comes back in three slots, and no place.
    for viewer in [f.agent, f.requester] {
        for params in ["q=Acme&limit=3", "q=Acme&types=garbage&limit=3"] {
            let (status, body) = search_as(&f, &pool, &search, viewer, params).await;
            assert_eq!(status, StatusCode::OK, "{params}: {body}");
            assert_eq!(ticket_hits(&body), vec![ticket], "{params}: {body}");
            assert_eq!(place_hits(&body), HashSet::new(), "{params}: {body}");
            assert_eq!(
                body["total"].as_u64(),
                Some(body["results"].as_array().expect("results").len() as u64),
                "{params}: {body}"
            );
        }
    }

    // Asked alongside tickets: staff get both kinds, and only the place kind
    // asked for.
    let (_, body) = search_as(
        &f,
        &pool,
        &search,
        f.agent,
        "q=Acme&types=ticket,site&limit=50",
    )
    .await;
    assert_eq!(ticket_hits(&body), vec![ticket], "{body}");
    let places = place_hits(&body);
    assert_eq!(places.len(), 31, "the annexes and the head office: {body}");
    assert!(places.iter().all(|(kind, _)| kind == "site"), "{body}");

    // A requester who asks for places gets their client's only: the
    // annexes have no client, and the workspace has clients, so they are
    // staff's. No total counts one.
    let (status, body) = search_as(
        &f,
        &pool,
        &search,
        f.requester,
        "q=Acme&types=site&limit=50",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        place_hits(&body),
        [site_hit(f.site_ids[0])]
            .into_iter()
            .collect::<HashSet<_>>(),
        "{body}"
    );
    assert_eq!(body["total"], 1, "{body}");
}

/// The delta after `from`, once it covers `newest`.
async fn delta_from(f: &Fixture, viewer: Uuid, from: i64, newest: i64) -> Value {
    let uri = format!(
        "/api/sync/delta?from={from}&limit=5000&groups=workspace:{},user:{viewer}",
        f.ws.workspace_id
    );
    let wait = common::FeedWait::new(newest);
    loop {
        let (status, body) = call(f, viewer, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let body: Value = serde_json::from_str(&body).expect("delta json");
        if body["last_sync_id"].as_i64().is_some_and(|id| id >= newest) {
            return body;
        }
        wait.pause().await;
    }
}

/// A workspace with no clients yet: its workshop, with an address, notes
/// and a room, and a home made from its admin's address. The requester is
/// in no client; the agent is staff.
fn seed_without_clients(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(6);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Exit Agent");
    let requester = ws.member_uuid;
    let admin = ws.admin_uuid;
    let mut out: Option<Result<SeededPlaces, PlaceError>> = None;
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )?;
        out = Some((|| {
            let staff = PlaceReader::Staff;
            let mut site_ids = Vec::new();
            let mut location_ids = Vec::new();
            for (name, street, notes, residential) in [
                ("Our workshop", "5 Forge Lane", "Workshop alarm 9090", false),
                ("Admin home", "3 Elm Rise", "Spare key with Rowan", true),
            ] {
                let site = sites::create(
                    c,
                    &staff,
                    SiteInput {
                        name: name.into(),
                        street: Some(street.into()),
                        notes: Some(notes.into()),
                        residential,
                        origin_person_uuid: residential.then_some(admin),
                        ..Default::default()
                    },
                )?;
                let room = locations::create(
                    c,
                    &staff,
                    site.id,
                    LocationInput {
                        name: format!("{name} room"),
                        ..Default::default()
                    },
                )?;
                site_ids.push(site.id);
                location_ids.push(room.id);
            }
            Ok((site_ids, location_ids, 0, 0))
        })());
        Ok(())
    })
    .expect("seed the places");
    let (site_ids, location_ids, _, _) = out.expect("ran").expect("places");
    Fixture {
        pool,
        ws,
        agent,
        requester,
        outsider: admin,
        acme: 0,
        bolt: 0,
        site_ids,
        location_ids,
        secrets: vec!["Admin home", "3 Elm Rise", "alarm 9090", "Rowan"],
        acme_named: Vec::new(),
        home_named: Vec::new(),
        notes: Vec::new(),
    }
}

/// Decision A8. While a workspace has no clients, a requester sees its
/// business sites with no client (an internal team's people see their own
/// offices with nobody setting clients up), and never someone else's home
/// or a note. Its first client closes those sites to requesters: the REST
/// list empties, and the delta and the live stream send each site as a
/// delete naming only its id.
#[actix_web::test]
async fn sites_with_no_client_reach_requesters_only_until_the_first_client() {
    let db = common::TestDb::new();
    let f = seed_without_clients(&db);
    let shop = f.site_ids[0];

    let (_, list) = call(&f, f.requester, Method::GET, "/api/places/sites", None).await;
    assert_eq!(site_names(&list), HashSet::from(["Our workshop".into()]));
    assert_eq!(leaks(&f, &list), Vec::<&str>::new(), "{list}");
    let rows = bootstrap(&f, f.requester).await;
    assert_eq!(
        place_rows(&rows),
        HashSet::from([
            ("site".into(), i64::from(shop), false),
            ("site_location".into(), i64::from(f.location_ids[0]), false),
        ])
    );
    assert_eq!(rows[0]["__meta__"]["has_sites"], true);
    assert_eq!(rows[0]["__meta__"]["has_clients"], false);
    assert_eq!(
        leaks(&f, &serde_json::to_string(&rows).expect("json")),
        Vec::<&str>::new()
    );

    let from = newest_action(&f);
    let (status, made) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/clients",
        Some(json!({ "name": "Kestrel Studios" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");

    let (_, list) = call(&f, f.requester, Method::GET, "/api/places/sites", None).await;
    assert_eq!(site_names(&list), HashSet::new(), "{list}");
    let (status, _) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/places/sites/{shop}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let newest = newest_action(&f);
    let body = delta_from(&f, f.requester, from, newest).await;
    let actions = body["actions"].as_array().expect("actions");
    assert!(
        place_rows(actions).contains(&("site".into(), i64::from(shop), true)),
        "the workshop leaves the requester's pool: {body}"
    );
    assert_eq!(body["capabilities"]["has_sites"], false);
    assert_eq!(leaks(&f, &body.to_string()), Vec::<&str>::new());
    let live = stream(&f, f.requester, place_actions_after(&f, from)).await;
    assert!(
        place_rows(&live).contains(&("site".into(), i64::from(shop), true)),
        "{live:?}"
    );
    let staff = delta_from(&f, f.agent, from, newest).await;
    assert!(
        place_rows(staff["actions"].as_array().expect("actions")).contains(&(
            "site".into(),
            i64::from(shop),
            false
        )),
        "staff keep the workshop"
    );
}

/// The place actions recorded after `from`, shaped as the live stream
/// carries them.
fn place_actions_after(f: &Fixture, from: i64) -> Vec<Value> {
    place_actions(f)
        .into_iter()
        .filter(|a| a["sync_id"].as_i64().is_some_and(|id| id > from))
        .collect()
}

/// A site moved from one client to another leaves the first client's
/// requesters and reaches the second's: the delta and the live stream send
/// the site and the locations inside it as deletes to Acme's requester, and
/// as rows to the person Bolt's client now holds. A person moved to another
/// client is told their access changed, and their next delta asks for a
/// fresh snapshot.
#[actix_web::test]
async fn moving_a_site_or_a_person_between_clients_moves_what_they_hold() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (acme, room) = (f.site_ids[0], f.location_ids[0]);

    // The outsider joins Bolt, by hand.
    let (status, set) = call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/users/{}/client", f.outsider),
        Some(json!({ "client_id": f.bolt })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let set: Value = serde_json::from_str(&set).expect("json");
    assert_eq!(set["client_id"], json!(f.bolt));
    assert_eq!(set["client_source"], "manual");

    let from = newest_action(&f);
    let (status, moved) = call(
        &f,
        f.agent,
        Method::PATCH,
        &format!("/api/places/sites/{acme}"),
        Some(json!({ "client_id": f.bolt })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    let newest = newest_action(&f);

    let lost = delta_from(&f, f.requester, from, newest).await;
    let rows = place_rows(lost["actions"].as_array().expect("actions"));
    assert!(
        rows.contains(&("site".into(), i64::from(acme), true)),
        "{lost}"
    );
    assert!(
        rows.contains(&("site_location".into(), i64::from(room), true)),
        "{lost}"
    );
    assert!(rows.iter().all(|(_, _, delete)| *delete), "{lost}");
    let (_, list) = call(&f, f.requester, Method::GET, "/api/places/sites", None).await;
    assert_eq!(site_names(&list), HashSet::from(["Requester home".into()]));

    let gained = delta_from(&f, f.outsider, from, newest).await;
    let rows = place_rows(gained["actions"].as_array().expect("actions"));
    assert!(
        rows.contains(&("site".into(), i64::from(acme), false)),
        "{gained}"
    );
    assert!(
        rows.contains(&("site_location".into(), i64::from(room), false)),
        "{gained}"
    );

    let live = stream(&f, f.requester, place_actions_after(&f, from)).await;
    let rows = place_rows(&live);
    assert!(
        rows.contains(&("site".into(), i64::from(acme), true)),
        "{live:?}"
    );
    let live = stream(&f, f.outsider, place_actions_after(&f, from)).await;
    let rows = place_rows(&live);
    assert!(
        rows.contains(&("site".into(), i64::from(acme), false)),
        "{live:?}"
    );

    // The requester moved to Bolt by hand: their next delta takes a fresh
    // snapshot, which holds Bolt's places now.
    let from = newest_action(&f);
    let (status, _) = call(
        &f,
        f.agent,
        Method::PUT,
        &format!("/api/users/{}/client", f.requester),
        Some(json!({ "client_id": f.bolt })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let newest = newest_action(&f);
    let body = delta_from(&f, f.requester, from, newest).await;
    assert_eq!(body["resnapshot"], true, "{body}");
    let rows = bootstrap(&f, f.requester).await;
    let names: HashSet<i64> = place_rows(&rows)
        .into_iter()
        .filter(|(kind, _, _)| kind == "site")
        .map(|(_, id, _)| id)
        .collect();
    assert_eq!(
        names,
        HashSet::from([
            i64::from(f.site_ids[0]),
            i64::from(f.site_ids[1]),
            i64::from(f.site_ids[2])
        ]),
        "Bolt's depot, the head office now Bolt's, and their home"
    );
}

/// Exit: webhooks (P19). An admin's webhook on every place event hears the
/// sites made, the asset's moves, both stand-ins and the tickets' places,
/// by ids and names: never an address (a business site's included), a pin,
/// an address hash, a note, or the requester's home by name. A job at a
/// typed home address is its kind alone.
#[test]
fn webhooks_carry_no_address() {
    use backend::schema::webhook_deliveries;
    use backend::services::webhooks::WebhookService;
    use backend::sync::session::with_actor_bypass_context;

    let db = common::TestDb::new();
    let f = seed(&db);
    let events = [
        "site.created",
        "site.updated",
        "site.archived",
        "site.restored",
        "asset.moved",
        "asset.standin_started",
        "asset.standin_ended",
        "ticket.place_changed",
    ];
    let hook = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::webhooks::create_webhook(
            c,
            "places".to_string(),
            "https://example.invalid/places".to_string(),
            "whsec_test".to_string(),
            events.iter().map(|e| e.to_string()).collect(),
            None,
            None,
        )
    })
    .expect("a webhook")
    .id;
    stand_in(&f);
    let jobs = jobs(&f);

    let mut conn = f.pool.get().expect("conn");
    loop {
        let (_, more) = with_actor_bypass_context(
            &mut conn,
            &ActorContext::system(REF),
            WebhookService::drain_batch_txn,
        )
        .expect("drain the outbox");
        if !more {
            break;
        }
    }
    let got: Vec<(String, Value)> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        webhook_deliveries::table
            .filter(webhook_deliveries::webhook_id.eq(hook))
            .order(webhook_deliveries::id.asc())
            .select((webhook_deliveries::event_type, webhook_deliveries::payload))
            .load(c)
    })
    .expect("the deliveries");
    let heard: HashSet<&str> = got.iter().map(|(e, _)| e.as_str()).collect();
    for event in [
        "site.created",
        "asset.moved",
        "asset.standin_started",
        "ticket.place_changed",
    ] {
        assert!(heard.contains(event), "{event}: {heard:?}");
    }

    let text = serde_json::to_string(&got).expect("json");
    let hashes: Vec<String> =
        with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
            use backend::schema::{sites as site_rows, ticket_places as place_rows};
            let mut out: Vec<Option<String>> =
                site_rows::table.select(site_rows::address_hash).load(c)?;
            out.extend(
                place_rows::table
                    .select(place_rows::address_hash)
                    .load::<Option<String>>(c)?,
            );
            Ok::<_, diesel::result::Error>(out.into_iter().flatten().collect())
        })
        .expect("the hashes");
    assert!(!hashes.is_empty());
    let mut never: Vec<String> = [
        "14 Church St",
        "77 Quarry Rd",
        "12 High St",
        "5 Forge Lane",
        "Richmond",
        "Requester home",
        "HOME-1",
        "Home study",
        "-37.81",
        "144.96",
        "v1:",
    ]
    .iter()
    .chain(JOB_HOME.iter())
    .chain(f.notes.iter())
    .map(|s| s.to_string())
    .collect();
    never.extend(hashes);
    for secret in &never {
        assert!(!text.contains(secret.as_str()), "a webhook names {secret}");
    }
    // Business places by name.
    for named in ["Acme Head office", "Bolt Depot", "Acme comms room"] {
        assert!(text.contains(named), "{named}");
    }
    // The job at a typed home address is its kind alone.
    let at_home: Vec<&Value> = got
        .iter()
        .filter(|(e, d)| e == "ticket.place_changed" && d["data"]["ticket_id"] == jobs.at_home)
        .map(|(_, d)| &d["data"])
        .collect();
    assert_eq!(
        at_home,
        vec![&json!({ "ticket_id": jobs.at_home, "place": { "kind": "address" } })]
    );
    // The requester's home site goes out as its id alone.
    let home = got
        .iter()
        .find(|(e, d)| e == "site.created" && d["data"]["id"] == f.site_ids[2])
        .map(|(_, d)| &d["data"])
        .expect("the home's site.created");
    assert_eq!(home["name"], Value::Null);
    assert_eq!(home["residential"], true);
}

/// The portal's routes as `viewer` signed in (`full`) or through a ticket's
/// link (`ticket`), as its middlewares would set them up.
async fn portal(
    f: &Fixture,
    viewer: Uuid,
    scope: backend::handlers::portal::PortalScope,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let workspace = WorkspaceContext {
        workspace_id: f.ws.workspace_id,
        workspace_uuid: f.ws.workspace_uuid,
        slug: f.ws.slug.clone(),
        name: f.ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let session = backend::handlers::portal::PortalContext {
        user_uuid: viewer,
        workspace_id: f.ws.workspace_id,
        workspace_uuid: f.ws.workspace_uuid,
        scope,
    };
    let storage_dir = tempfile::tempdir().expect("storage dir");
    let storage =
        backend::utils::storage::create_storage(backend::utils::storage::StorageConfig::Local {
            base_path: storage_dir.path().to_string_lossy().into_owned(),
        });
    let (_search_dir, search) = search_index(&f.pool);
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(f.ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .app_data(web::Data::new(storage))
            .app_data(web::Data::new(search))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(session.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api/portal").configure(backend::handlers::portal::config)),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (status, raw)
}

/// What no portal body may carry: a pin, its precision or an address hash,
/// for any place. The portal draws no map (decision A9).
fn portal_pin_leaks(text: &str) -> Vec<&'static str> {
    [
        "-37.81",
        "144.96",
        "-33.8712",
        "151.2077",
        "latitude",
        "longitude",
        "has_point",
        "precision",
        "address_hash",
        "geocode",
    ]
    .into_iter()
    .filter(|s| text.contains(s))
    .collect()
}

/// A ticket `requester` asked for, which staff placed at `site` (and
/// `location`, when given).
fn placed_by_staff(
    f: &Fixture,
    title: &str,
    requester: Uuid,
    site: i32,
    location: Option<i32>,
) -> i32 {
    use backend::models::{NewTicket, Ticket};
    use backend::repository::places::ticket_places::{self, PlaceInput, PlaceSource};
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: title.to_string(),
                workflow_state_id: state.id,
                requester_uuid: Some(requester),
                ..Default::default()
            })
            .get_result(c)?;
        out = Some(ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            t.id,
            &PlaceInput {
                source: PlaceSource::Site {
                    site_id: Some(site),
                    location_id: location,
                },
                residential: None,
            },
            None,
            Some(f.agent),
        ));
        Ok(())
    })
    .expect("a placed ticket");
    out.expect("ran").expect("placed").ticket_id
}

/// The labels of the Where field's choices.
fn choice_labels(body: &str) -> Vec<String> {
    serde_json::from_str::<Value>(body).expect("json")["places"]
        .as_array()
        .expect("places")
        .iter()
        .map(|c| c["label"].as_str().expect("label").to_string())
        .collect()
}

/// How many tickets the workspace holds.
fn ticket_count(f: &Fixture) -> i64 {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::schema::tickets::table.count().get_result::<i64>(c)
    })
    .expect("count")
}

/// Exit: the portal (P16, decisions A9 and E6). Acme's requester is offered
/// Acme's head office and the room inside it in the Where field, and never
/// Bolt's depot, the workshop or their own home. Their ticket shows its place
/// as text (the name path and the address copied with it) only when staff
/// placed it at an Acme site; at Bolt's depot, the workshop, their home or an
/// unnamed address it shows none. A new request placed at the room takes
/// Acme's client and the room; any other choice, an id that doesn't exist
/// included, is refused alike and writes nothing. No portal body carries a
/// pin, a precision or an address hash. The outsider, in no client, and a
/// session opened from a ticket's link (a guest's) see no place. Once
/// Acme's head office moves to Bolt, the requester loses it everywhere.
#[actix_web::test]
async fn the_portal_shows_a_requester_only_their_clients_places() {
    use backend::handlers::portal::PortalScope;
    use backend::repository::places::ticket_places;
    let db = common::TestDb::new();
    let f = seed(&db);
    let jobs = jobs(&f);
    let (acme, bolt_depot, home, shop) =
        (f.site_ids[0], f.site_ids[1], f.site_ids[2], f.site_ids[3]);
    let (room, bolt_bay) = (f.location_ids[0], f.location_ids[1]);
    let at_bolt = placed_by_staff(&f, "At Bolt", f.requester, bolt_depot, None);
    let at_shop = placed_by_staff(&f, "At the workshop", f.requester, shop, None);
    let at_their_home = placed_by_staff(&f, "At their home", f.requester, home, None);
    let full = PortalScope::Full;

    // The Where field: Acme's head office and the room, by name path, the
    // room first: their Acme job is there.
    let (status, list) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(
        choice_labels(&list),
        vec!["Acme Head office › Acme comms room", "Acme Head office"]
    );
    assert_eq!(leaks(&f, &list), Vec::<&str>::new(), "{list}");
    assert_eq!(portal_pin_leaks(&list), Vec::<&str>::new(), "{list}");
    assert!(
        !list.contains("Requester home") && !list.contains("Home study"),
        "{list}"
    );
    assert!(!list.contains("14 Church St"), "a choice is a name: {list}");

    // Their tickets: the Acme job reads as text, every other place as none.
    let detail = |body: &str| serde_json::from_str::<Value>(body).expect("json");
    let (status, body) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        &format!("/api/portal/tickets/{}", jobs.at_acme),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        detail(&body)["place"],
        json!({
            "label": "Acme Head office › Acme comms room",
            "address": "14 Church St, Richmond",
        })
    );
    assert_eq!(portal_pin_leaks(&body), Vec::<&str>::new(), "{body}");
    for ticket in [jobs.at_home, jobs.bare, at_bolt, at_shop, at_their_home] {
        let uri = format!("/api/portal/tickets/{ticket}");
        let (status, body) = portal(&f, f.requester, full, Method::GET, &uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        assert_eq!(detail(&body)["place"], Value::Null, "{uri}: {body}");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new(), "{uri}: {body}");
        assert_eq!(home_leaks(&body), Vec::<&str>::new(), "{uri}: {body}");
        assert_eq!(portal_pin_leaks(&body), Vec::<&str>::new(), "{uri}: {body}");
        assert!(
            !body.contains("Requester home") && !body.contains("12 High St"),
            "{body}"
        );
    }
    // A session opened from the job's link, as a guest's is: no place.
    let link = PortalScope::Ticket(jobs.at_acme);
    let (status, body) = portal(
        &f,
        f.requester,
        link,
        Method::GET,
        &format!("/api/portal/tickets/{}", jobs.at_acme),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(detail(&body)["place"], Value::Null, "{body}");
    let (_, list) = portal(
        &f,
        f.requester,
        link,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(choice_labels(&list), Vec::<String>::new());
    // The outsider, in no client: no choice.
    let (_, list) = portal(
        &f,
        f.outsider,
        full,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(choice_labels(&list), Vec::<String>::new());
    assert_eq!(outsider_leaks(&f, &list), Vec::<&str>::new());

    // A new request at the room: Acme's client, the room as its place.
    let (status, made) = portal(
        &f,
        f.requester,
        full,
        Method::POST,
        "/api/portal/tickets",
        Some(json!({ "title": "Projector in the comms room", "place": { "site_id": acme, "location_id": room } })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    assert_eq!(portal_pin_leaks(&made), Vec::<&str>::new(), "{made}");
    let made_id = i32::try_from(detail(&made)["id"].as_i64().expect("id")).expect("i32");
    let (ticket, place) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let t: backend::models::Ticket = backend::schema::tickets::table.find(made_id).first(c)?;
        Ok::<_, diesel::result::Error>((t, ticket_places::get(c, &PlaceReader::Staff, made_id)?))
    })
    .expect("the new request");
    assert_eq!(ticket.client_id, Some(f.acme));
    let place = place.expect("placed").place;
    assert_eq!((place.site_id, place.location_id), (Some(acme), Some(room)));
    assert_eq!(place.origin, "site");
    assert_eq!(place.created_by, Some(f.requester));
    assert!(!place.residential);
    let (_, body) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        &format!("/api/portal/tickets/{made_id}"),
        None,
    )
    .await;
    assert_eq!(
        detail(&body)["place"]["label"],
        "Acme Head office › Acme comms room"
    );
    // A request at the head office itself: the head office, chosen last,
    // comes first.
    let (status, made) = portal(
        &f,
        f.requester,
        full,
        Method::POST,
        "/api/portal/tickets",
        Some(json!({ "title": "Front door badge reader", "place": { "site_id": acme } })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let (_, list) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(
        choice_labels(&list),
        vec!["Acme Head office", "Acme Head office › Acme comms room"]
    );

    // Anything else is refused alike and writes nothing: Bolt's depot, its
    // bay, the workshop, their home, a room of Bolt's named with Acme's site,
    // an id that doesn't exist, and Acme's site for the outsider.
    let before = ticket_count(&f);
    let mut refusals = Vec::new();
    for (who, place) in [
        (f.requester, json!({ "site_id": bolt_depot })),
        (f.requester, json!({ "location_id": bolt_bay })),
        (f.requester, json!({ "site_id": shop })),
        (f.requester, json!({ "site_id": home })),
        (f.requester, json!({ "location_id": f.location_ids[2] })),
        (
            f.requester,
            json!({ "site_id": acme, "location_id": bolt_bay }),
        ),
        (f.requester, json!({ "site_id": 999_999 })),
        (f.requester, json!({ "location_id": 999_999 })),
        (f.outsider, json!({ "site_id": acme })),
    ] {
        let (status, body) = portal(
            &f,
            who,
            full,
            Method::POST,
            "/api/portal/tickets",
            Some(json!({ "title": "Somewhere", "place": place })),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{place}: {body}");
        assert_eq!(leaks(&f, &body), Vec::<&str>::new(), "{body}");
        refusals.push(body);
    }
    refusals.dedup();
    assert_eq!(refusals.len(), 1, "every refusal reads alike: {refusals:?}");
    assert_eq!(ticket_count(&f), before, "a refused request writes nothing");
    // A request with no place opens with none, and the requester's client.
    let (status, made) = portal(
        &f,
        f.requester,
        full,
        Method::POST,
        "/api/portal/tickets",
        Some(json!({ "title": "Password reset" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let plain = i32::try_from(detail(&made)["id"].as_i64().expect("id")).expect("i32");
    let (client, placed) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let t: backend::models::Ticket = backend::schema::tickets::table.find(plain).first(c)?;
        Ok::<_, diesel::result::Error>((
            t.client_id,
            ticket_places::get(c, &PlaceReader::Staff, plain)?.is_some(),
        ))
    })
    .expect("the plain request");
    assert_eq!(client, Some(f.acme));
    assert!(!placed);

    // Acme's head office moves to Bolt: the requester loses it from the
    // Where field and from their tickets.
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            acme,
            sites::SiteEdit {
                client_id: Some(Some(f.bolt)),
                ..Default::default()
            },
        )
        .map_err(|e| match e {
            PlaceError::Db(e) => e,
            other => panic!("move the site: {other:?}"),
        })
    })
    .expect("move the site");
    let (_, list) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(choice_labels(&list), Vec::<String>::new());
    for ticket in [jobs.at_acme, made_id] {
        let (_, body) = portal(
            &f,
            f.requester,
            full,
            Method::GET,
            &format!("/api/portal/tickets/{ticket}"),
            None,
        )
        .await;
        assert_eq!(detail(&body)["place"], Value::Null, "{body}");
        assert!(!body.contains("Acme Head office"), "{body}");
    }
}

/// Decision A8 in the portal: while the workspace has no clients, its
/// requesters are offered its business sites with no client, never a home.
#[actix_web::test]
async fn the_portal_offers_unclient_sites_until_the_first_client() {
    use backend::handlers::portal::PortalScope;
    let db = common::TestDb::new();
    let f = seed_without_clients(&db);
    let full = PortalScope::Full;
    let (_, list) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(
        choice_labels(&list),
        vec!["Our workshop", "Our workshop › Our workshop room"]
    );
    assert_eq!(leaks(&f, &list), Vec::<&str>::new(), "{list}");
    let (status, made) = portal(
        &f,
        f.requester,
        full,
        Method::POST,
        "/api/portal/tickets",
        Some(json!({ "title": "Bench lamp", "place": { "site_id": f.site_ids[0] } })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let (status, _) = portal(
        &f,
        f.requester,
        full,
        Method::POST,
        "/api/portal/tickets",
        Some(json!({ "title": "At the admin's", "place": { "site_id": f.site_ids[1] } })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "someone else's home"
    );
    let (status, _) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/clients",
        Some(json!({ "name": "Kestrel Studios" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, list) = portal(
        &f,
        f.requester,
        full,
        Method::GET,
        "/api/portal/places",
        None,
    )
    .await;
    assert_eq!(choice_labels(&list), Vec::<String>::new());
}

/// Exit: the rules engine. Conditions read a ticket's client and its
/// requester's as the system (`ticket.client`, `ticket.requester.client`),
/// whoever the requester is: a rule on Acme matches the requester's ticket
/// and not the outsider's. No action sends place text to a requester: no
/// template a rule or a reply fills names a place, a site, an address or a
/// client.
#[test]
fn rules_read_clients_as_the_system_and_send_no_place_text() {
    use backend::models::{NewTicket, RuleTriggerKind};
    use backend::services::rules::conditions;
    use backend::utils::template_variables as vars;
    let db = common::TestDb::new();
    let f = seed(&db);
    let facts = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let mut ids = Vec::new();
        for (requester, title) in [(f.requester, "Acme's"), (f.outsider, "Nobody's")] {
            let t = backend::repository::tickets::create_ticket(
                c,
                NewTicket {
                    title: title.to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(requester),
                    ..Default::default()
                },
            )?;
            ids.push(t.id);
        }
        backend::repository::rules::load_ticket_facts(c, &ids)
    })
    .expect("facts");
    for field in ["ticket.client", "ticket.requester.client"] {
        let rule = conditions::compile(
            &json!({ "kind": "leaf", "field": field, "op": "eq", "value": f.acme }),
            RuleTriggerKind::TicketCreated,
        )
        .expect(field);
        assert!(rule.matches(&facts[0], None), "{field} on Acme's ticket");
        assert!(!rule.matches(&facts[1], None), "{field} on the outsider's");
        assert_eq!(
            rule.references().client_ids,
            std::collections::BTreeSet::from([f.acme])
        );
    }
    for list in [
        vars::RULE_REPLY_VARIABLES,
        vars::CANNED_RESPONSE_VARIABLES,
        vars::AUTO_ACK_VARIABLES,
        vars::SIGNATURE_VARIABLES,
    ] {
        for name in list {
            for place in ["site", "place", "address", "client", "location"] {
                assert!(!name.contains(place), "{name}");
            }
        }
    }
}

/// Exit: MCP tools call the REST routes with the caller's token.
#[test]
#[ignore = "P17 (MCP place tools)"]
fn mcp_tools_answer_as_the_rest_routes_do() {}
