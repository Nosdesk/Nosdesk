//! Place events reach a workspace's webhooks with ids and names only
//! (location 1.2, P19): `site.created`, `site.updated`, `site.archived` and
//! `site.restored`; `asset.moved`; `asset.standin_started` and
//! `asset.standin_ended`; and `ticket.place_changed`.
//!
//! The workspace has Head office (14 Church St, Richmond, pinned, Acme's)
//! with Studio B inside it, the Workshop with its loan shelf, and Jane's
//! home (12 High St, Hawthorn, residential, made from the member's address)
//! with a study. Every delivery is checked whole, and scanned for any
//! address, pin or address hash the fixture holds: none leaves, and a home
//! leaves as its id alone. A pin, the geocoder's answer, a resend, a pin
//! correction following to a ticket, an address change and erasure raise
//! nothing. A webhook in workspace B hears none of A's events, and A's none
//! of B's.

use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::models::{
    AddressParts, MoveReason, NewAsset, NewTicket, StandinEndReason, UpdateSiteSettings,
};
use backend::repository::asset_places::{self, MoveInput, Place};
use backend::repository::asset_standins::{self, EndInput, Item, StartInput};
use backend::repository::places::clients::{self, ClientInput};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, GeocodeAnswer, SiteEdit, SiteInput};
use backend::repository::places::ticket_places::{self, GivenPin, PlaceInput, PlaceSource};
use backend::repository::places::PlaceReader;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{assets as asset_repo, site_settings};
use backend::schema::webhook_deliveries;
use backend::services::webhooks::WebhookService;
use backend::sync::actor::ActorContext;
use backend::sync::session::{pin_workspace, run_in_workspace, with_actor_bypass_context};

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:webhook_places";

/// Every place event.
const PLACE_EVENTS: [&str; 8] = [
    "site.created",
    "site.updated",
    "site.archived",
    "site.restored",
    "asset.moved",
    "asset.standin_started",
    "asset.standin_ended",
    "ticket.place_changed",
];

/// What the fixture holds that no webhook may be told: address text, pins
/// and a home's names. Address hashes are read from the rows and added.
/// Postcodes aren't scanned for: a timestamp's digits could hold one.
const PRIVATE: [&str; 13] = [
    "Church St",
    "Richmond",
    "High St",
    "Hawthorn",
    "Dock Rd",
    "Lennox St",
    "Jane's home",
    "Study",
    "-37.8",
    "144.96",
    "145.0",
    "Collect from",
    "v1:",
];

/// Keys no place payload carries: an address in parts or in a line, a pin
/// and how good it is, a hash, a name path, free notes, and whose home.
const PRIVATE_KEYS: [&str; 22] = [
    "address",
    "street",
    "city",
    "region",
    "postal_code",
    "country",
    "latitude",
    "longitude",
    "has_pin",
    "has_point",
    "precision",
    "place_confirmed",
    "geocode_source",
    "address_hash",
    "geocoded_hash",
    "label",
    "from_label",
    "to_label",
    "place_label",
    "note",
    "notes",
    "origin_person_uuid",
];

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    /// Workspace A's webhook on every place event.
    hook: i32,
    /// Workspace B's webhook on every place event.
    other_hook: i32,
    /// The newest delivery already read.
    seen: std::cell::Cell<i32>,
}

fn hook(pool: &TestPool, ws: i32, name: &str, events: &[&str]) -> i32 {
    run_in_workspace(pool, REF, ws, |c| {
        backend::repository::webhooks::create_webhook(
            c,
            name.to_string(),
            format!("https://example.invalid/{name}"),
            "whsec_test".to_string(),
            events.iter().map(|e| e.to_string()).collect(),
            None,
            None,
        )
    })
    .expect("create a webhook")
    .id
}

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Kim Agent");
    for ws in [&seeded.a, &seeded.b] {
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
                    default_timezone: Some("UTC".to_string()),
                    ..Default::default()
                },
            )
        })
        .expect("seat the agent");
    }
    let hook_a = hook(&pool, seeded.a.workspace_id, "places", &PLACE_EVENTS);
    let hook_b = hook(&pool, seeded.b.workspace_id, "places-b", &PLACE_EVENTS);
    let f = Fixture {
        pool,
        ws: seeded.a,
        other: seeded.b,
        hook: hook_a,
        other_hook: hook_b,
        seen: std::cell::Cell::new(0),
    };
    settle(&f);
    f
}

/// Run `op` in workspace `ws`; a refusal fails the test.
fn write<T, E: std::fmt::Debug>(
    f: &Fixture,
    ws: i32,
    op: impl FnOnce(&mut DbConnection) -> Result<T, E>,
) -> T {
    let mut out = None;
    run_in_workspace(&f.pool, REF, ws, |c| {
        out = Some(op(c));
        Ok(())
    })
    .expect("run in the workspace");
    out.expect("ran").expect("the write")
}

fn in_a<T, E: std::fmt::Debug>(
    f: &Fixture,
    op: impl FnOnce(&mut DbConnection) -> Result<T, E>,
) -> T {
    write(f, f.ws.workspace_id, op)
}

/// Drain the webhook outbox as the dispatcher does, until it is empty.
fn drain(f: &Fixture) {
    let mut conn = f.pool.get().expect("conn");
    loop {
        let (_, more) = with_actor_bypass_context(
            &mut conn,
            &ActorContext::system("test:webhook_places_drain"),
            WebhookService::drain_batch_txn,
        )
        .expect("drain the outbox");
        if !more {
            break;
        }
    }
}

/// The deliveries `webhook` in `ws` got after the ones already read: each
/// event and its data.
fn deliveries(f: &Fixture, webhook: i32, ws: i32) -> Vec<(String, Value)> {
    let rows: Vec<(String, Value)> = run_in_workspace(&f.pool, REF, ws, |c| {
        webhook_deliveries::table
            .filter(webhook_deliveries::webhook_id.eq(webhook))
            .filter(webhook_deliveries::id.gt(f.seen.get()))
            .order(webhook_deliveries::id.asc())
            .select((webhook_deliveries::event_type, webhook_deliveries::payload))
            .load(c)
    })
    .expect("load deliveries");
    rows.into_iter()
        .map(|(event, payload)| (event, payload["data"].clone()))
        .collect()
}

/// Drain and mark everything delivered so far as read.
fn settle(f: &Fixture) {
    drain(f);
    let newest: Option<i32> = with_actor_bypass_context(
        &mut f.pool.get().expect("conn"),
        &ActorContext::system("test:webhook_places_mark"),
        |c| {
            webhook_deliveries::table
                .select(diesel::dsl::max(webhook_deliveries::id))
                .first(c)
        },
    )
    .expect("newest delivery");
    f.seen.set(newest.unwrap_or(0));
}

/// Every address hash the fixture's rows hold, in any workspace.
fn hashes(f: &Fixture) -> Vec<String> {
    with_actor_bypass_context(
        &mut f.pool.get().expect("conn"),
        &ActorContext::system("test:webhook_places_hashes"),
        |c| {
            let mut out: Vec<Option<String>> = backend::schema::sites::table
                .select(backend::schema::sites::address_hash)
                .load(c)?;
            out.extend(
                backend::schema::ticket_places::table
                    .select(backend::schema::ticket_places::address_hash)
                    .load::<Option<String>>(c)?,
            );
            Ok::<_, diesel::result::Error>(out.into_iter().flatten().collect())
        },
    )
    .expect("the hashes")
}

/// The keys anywhere inside `value`.
fn keys(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                out.push(k.clone());
                keys(v, out);
            }
        }
        Value::Array(items) => items.iter().for_each(|v| keys(v, out)),
        _ => {}
    }
}

/// No delivery names an address, a pin, a hash or a home's details.
fn assert_private(f: &Fixture, got: &[(String, Value)]) {
    let hashes = hashes(f);
    for (event, data) in got {
        let mut found = Vec::new();
        keys(data, &mut found);
        for key in PRIVATE_KEYS {
            assert!(
                !found.iter().any(|k| k == key),
                "{event} carries `{key}`: {data}"
            );
        }
        let text = data.to_string();
        for secret in PRIVATE.iter().map(|s| s.to_string()).chain(hashes.clone()) {
            assert!(!text.contains(&secret), "{event} names {secret}: {data}");
        }
    }
}

/// Drain, and what workspace A's webhook got since the last read, checked
/// for privacy; workspace B's got nothing.
fn heard(f: &Fixture) -> Vec<(String, Value)> {
    drain(f);
    let got = deliveries(f, f.hook, f.ws.workspace_id);
    assert_private(f, &got);
    assert!(
        deliveries(f, f.other_hook, f.other.workspace_id).is_empty(),
        "workspace B hears none of A's places"
    );
    settle(f);
    got
}

struct Places {
    acme: i32,
    hq: i32,
    studio: i32,
    workshop: i32,
    shelf: i32,
    home: i32,
    study: i32,
}

/// Head office (Acme's) with Studio B, the Workshop with its loan shelf, and
/// Jane's home with a study, each pinned. The member is Jane.
fn places(f: &Fixture) -> Places {
    let jane = f.ws.member_uuid;
    in_a(f, |c| {
        let staff = PlaceReader::Staff;
        let acme = clients::create(
            c,
            &staff,
            ClientInput {
                name: "Acme".into(),
                ..Default::default()
            },
        )?
        .id;
        let hq = sites::create(
            c,
            &staff,
            SiteInput {
                name: "Head office".into(),
                code: Some("MEL-HQ".into()),
                kind: Some("office".into()),
                street: Some("14 Church St".into()),
                city: Some("Richmond".into()),
                region: Some("VIC".into()),
                postal_code: Some("3121".into()),
                country: Some("Australia".into()),
                time_zone: Some("Australia/Melbourne".into()),
                notes: Some("Loading dock on Lennox St".into()),
                client_id: Some(acme),
                ..Default::default()
            },
        )?
        .id;
        sites::set_pin(c, &staff, hq, -37.8136, 144.9631)?;
        let studio = locations::create(
            c,
            &staff,
            hq,
            LocationInput {
                name: "Studio B".into(),
                ..Default::default()
            },
        )?
        .id;
        let workshop = sites::create(
            c,
            &staff,
            SiteInput {
                name: "Workshop".into(),
                ..Default::default()
            },
        )?
        .id;
        let shelf = locations::create(
            c,
            &staff,
            workshop,
            LocationInput {
                name: "Loan shelf".into(),
                ..Default::default()
            },
        )?
        .id;
        let home = sites::create(
            c,
            &staff,
            SiteInput {
                name: "Jane's home".into(),
                code: Some("JANE".into()),
                kind: Some("home".into()),
                street: Some("12 High St".into()),
                city: Some("Hawthorn".into()),
                region: Some("VIC".into()),
                postal_code: Some("3122".into()),
                country: Some("Australia".into()),
                residential: true,
                origin_person_uuid: Some(jane),
                ..Default::default()
            },
        )?
        .id;
        sites::set_pin(c, &staff, home, -37.8221, 145.0353)?;
        let study = locations::create(
            c,
            &staff,
            home,
            LocationInput {
                name: "Study".into(),
                latitude: Some(-37.8222),
                longitude: Some(145.0354),
                ..Default::default()
            },
        )?
        .id;
        Ok::<_, backend::repository::places::PlaceError>(Places {
            acme,
            hq,
            studio,
            workshop,
            shelf,
            home,
            study,
        })
    })
}

fn new_asset(f: &Fixture, ws: i32, name: &str) -> i32 {
    write(f, ws, |c| {
        asset_repo::create_device(
            c,
            NewAsset {
                name: name.to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: Some(name.to_string()),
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

/// An open ticket in `ws`, requested by `requester`.
fn ticket(f: &Fixture, ws: i32, title: &str, requester: Option<Uuid>) -> i32 {
    write(f, ws, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: title.to_string(),
                workflow_state_id: state.id,
                requester_uuid: requester,
                ..Default::default()
            })
            .returning(backend::schema::tickets::id)
            .get_result::<i32>(c)
    })
}

fn move_to(
    f: &Fixture,
    asset: i32,
    to: Place,
    ticket_id: Option<i32>,
    sets_home: bool,
) -> backend::models::AssetMove {
    in_a(f, |c| {
        asset_places::move_asset(
            c,
            &PlaceReader::Staff,
            MoveInput {
                ticket_id,
                sets_home,
                note: Some("Left with reception at 14 Church St".into()),
                ..MoveInput::new(asset, to, MoveReason::Move)
            },
        )
    })
    .written
    .expect("a move written")
}

fn set_place(f: &Fixture, ticket_id: i32, source: PlaceSource) {
    in_a(f, |c| {
        ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            ticket_id,
            &PlaceInput {
                source,
                residential: None,
            },
            None,
            None,
        )
    });
}

fn events(got: &[(String, Value)]) -> Vec<&str> {
    got.iter().map(|(e, _)| e.as_str()).collect()
}

#[actix_web::test]
async fn site_events_carry_ids_and_names_and_a_home_only_its_id() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let p = places(&f);

    let got = heard(&f);
    // Acme is made first, so its resend of the sites with no client finds
    // none. Each pin is its own event, which raises nothing.
    assert_eq!(
        events(&got),
        ["site.created", "site.created", "site.created"],
        "{got:#?}"
    );
    assert_eq!(
        got[0].1,
        json!({
            "id": p.hq,
            "name": "Head office",
            "code": "MEL-HQ",
            "client_id": p.acme,
            "kind": "office",
            "status": "active",
            "residential": false,
            "archived_at": null,
        })
    );
    assert_eq!(
        got[1].1,
        json!({
            "id": p.workshop,
            "name": "Workshop",
            "code": null,
            "client_id": null,
            "kind": null,
            "status": "active",
            "residential": false,
            "archived_at": null,
        })
    );
    assert_eq!(
        got[2].1,
        json!({
            "id": p.home,
            "name": null,
            "code": null,
            "client_id": null,
            "kind": null,
            "status": null,
            "residential": true,
            "archived_at": null,
        })
    );

    // An edit, an archive and a restore each go out; an edit of the home
    // goes out as its id alone.
    let archived = in_a(&f, |c| {
        let staff = PlaceReader::Staff;
        sites::update(
            c,
            &staff,
            p.hq,
            SiteEdit {
                name: Some("Main office".into()),
                status: Some("closed".into()),
                ..Default::default()
            },
        )?;
        let archived = sites::archive(c, &staff, p.hq)?;
        sites::restore(c, &staff, p.hq)?;
        sites::update(
            c,
            &staff,
            p.home,
            SiteEdit {
                name: Some("Jane's flat".into()),
                ..Default::default()
            },
        )?;
        Ok::<_, backend::repository::places::PlaceError>(archived)
    });
    let got = heard(&f);
    let hq = |archived_at: Value| {
        json!({
            "id": p.hq,
            "name": "Main office",
            "code": "MEL-HQ",
            "client_id": p.acme,
            "kind": "office",
            "status": "closed",
            "residential": false,
            "archived_at": archived_at,
        })
    };
    let home = json!({
        "id": p.home,
        "name": null,
        "code": null,
        "client_id": null,
        "kind": null,
        "status": null,
        "residential": true,
        "archived_at": null,
    });
    assert!(archived.archived_at.is_some());
    assert_eq!(
        got,
        vec![
            ("site.updated".to_string(), hq(Value::Null)),
            ("site.archived".to_string(), hq(json!(archived.archived_at))),
            ("site.restored".to_string(), hq(Value::Null)),
            ("site.updated".to_string(), home),
        ]
    );
}

#[actix_web::test]
async fn a_pin_the_geocoder_a_resend_and_erasure_raise_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    // A site with no client before the workspace's first client: the
    // client's resend of it raises nothing.
    let depot = in_a(&f, |c| {
        sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Depot".into(),
                street: Some("3 Dock Rd".into()),
                city: Some("Hawthorn".into()),
                ..Default::default()
            },
        )
    });
    settle(&f);
    in_a(&f, |c| {
        clients::create(
            c,
            &PlaceReader::Staff,
            ClientInput {
                name: "Globex".into(),
                ..Default::default()
            },
        )
    });
    let resent: i64 = in_a(&f, |c| {
        use backend::schema::sync_actions;
        sync_actions::table
            .filter(sync_actions::event_type.eq("site.audience_changed"))
            .count()
            .get_result(c)
    });
    assert_eq!(resent, 1, "the depot is sent again for each viewer");
    assert!(heard(&f).is_empty(), "and no webhook hears it");
    let p = places(&f);
    let jane = f.ws.member_uuid;
    let t = ticket(&f, f.ws.workspace_id, "Leaking tap", Some(jane));
    set_place(
        &f,
        t,
        PlaceSource::Site {
            site_id: Some(p.hq),
            location_id: None,
        },
    );
    let at_home = ticket(&f, f.ws.workspace_id, "Printer at home", Some(jane));
    set_place(
        &f,
        at_home,
        PlaceSource::Site {
            site_id: Some(p.home),
            location_id: None,
        },
    );
    settle(&f);

    in_a(&f, |c| {
        let staff = PlaceReader::Staff;
        // A pin correction follows to the open ticket at the site.
        sites::set_pin(c, &staff, p.hq, -37.8137, 144.9632)?;
        sites::clear_pin(c, &staff, p.hq)?;
        // The geocoder places the depot.
        let hash = depot.address_hash.clone().expect("hashed");
        sites::record_geocode(
            c,
            &staff,
            depot.id,
            &hash,
            GeocodeAnswer::Pin {
                latitude: -37.8,
                longitude: 145.0,
                precision: "street",
                source: "test".into(),
                place_confirmed: true,
            },
        )?;
        // An address change asks the open ticket at the site.
        sites::update(
            c,
            &staff,
            p.hq,
            SiteEdit {
                street: Some(Some("16 Church St".into())),
                ..Default::default()
            },
        )
    });
    let got = heard(&f);
    // The address change is an edit of the site: it goes out, without the
    // address. Nothing else does.
    assert_eq!(events(&got), ["site.updated"], "{got:#?}");
    assert_eq!(got[0].1["id"], p.hq);

    // Erasure coarsens Jane's home and the ticket's copy of it.
    let mut conn = f.pool.get().expect("conn");
    with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
        pin_workspace(c, f.ws.workspace_id)?;
        backend::repository::users::purge_user(&jane, c, None)
    })
    .expect("purge");
    let erased: Vec<String> = in_a(&f, |c| {
        use backend::schema::sync_actions;
        sync_actions::table
            .filter(sync_actions::event_type.like("%.erased"))
            .select(sync_actions::event_type)
            .load::<String>(c)
    });
    assert!(erased.contains(&"site.erased".to_string()), "{erased:?}");
    assert!(heard(&f).is_empty());
}

#[actix_web::test]
async fn a_move_names_where_from_and_where_to_and_its_ticket() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let p = places(&f);
    let camera = new_asset(&f, f.ws.workspace_id, "Camera 2");
    let t = ticket(&f, f.ws.workspace_id, "Lens fault on Camera 2", None);
    settle(&f);

    let first = move_to(&f, camera, Place::site(p.hq, Some(p.studio)), Some(t), true);
    let got = heard(&f);
    assert_eq!(
        got,
        vec![(
            "asset.moved".to_string(),
            json!({
                "id": first.id,
                "asset_id": camera,
                "asset_name": "Camera 2",
                "from": null,
                "to": {
                    "site_id": p.hq,
                    "site_name": "Head office",
                    "location_id": p.studio,
                    "location_name": "Studio B",
                },
                "occurred_at": first.occurred_at,
                "reason": "move",
                "sets_home": true,
                "ticket_id": t,
                "standin_id": null,
            })
        )]
    );

    // To a home: its id alone, on either side.
    let second = move_to(&f, camera, Place::site(p.home, Some(p.study)), None, false);
    let third = move_to(
        &f,
        camera,
        Place::site(p.workshop, Some(p.shelf)),
        None,
        false,
    );
    let got = heard(&f);
    assert_eq!(events(&got), ["asset.moved", "asset.moved"], "{got:#?}");
    assert_eq!(got[0].1["id"], second.id);
    assert_eq!(
        got[0].1["from"],
        json!({
            "site_id": p.hq,
            "site_name": "Head office",
            "location_id": p.studio,
            "location_name": "Studio B",
        })
    );
    assert_eq!(
        got[0].1["to"],
        json!({
            "site_id": p.home,
            "site_name": null,
            "location_id": p.study,
            "location_name": null,
        })
    );
    assert_eq!(got[0].1["ticket_id"], Value::Null);
    assert_eq!(got[1].1["id"], third.id);
    assert_eq!(got[1].1["from"]["site_id"], p.home);
    assert_eq!(got[1].1["from"]["site_name"], Value::Null);
    assert_eq!(got[1].1["to"]["site_name"], "Workshop");
    assert_eq!(got[1].1["to"]["location_name"], "Loan shelf");

    // To no recorded place.
    let gone = move_to(&f, camera, Place::NOWHERE, None, false);
    let got = heard(&f);
    assert_eq!(got.len(), 1, "{got:#?}");
    assert_eq!(got[0].1["id"], gone.id);
    assert_eq!(got[0].1["to"], Value::Null);
}

#[actix_web::test]
async fn a_standin_names_both_assets_and_where_it_stands_in() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let p = places(&f);
    let camera = new_asset(&f, f.ws.workspace_id, "Camera 2");
    let loaner = new_asset(&f, f.ws.workspace_id, "Loaner camera 4");
    let t = ticket(&f, f.ws.workspace_id, "Lens fault on Camera 2", None);
    move_to(&f, camera, Place::site(p.hq, Some(p.studio)), None, true);
    move_to(
        &f,
        loaner,
        Place::site(p.workshop, Some(p.shelf)),
        None,
        true,
    );
    settle(&f);

    let started = in_a(&f, |c| {
        asset_standins::start(
            c,
            &PlaceReader::Staff,
            StartInput {
                ticket_id: Some(t),
                notes: Some("Collect from 14 Church St".into()),
                ..StartInput::new(camera, Item::Asset(loaner))
            },
        )
    });
    let span = started.standin.id;
    let got = heard(&f);
    assert_eq!(
        events(&got),
        ["asset.standin_started", "asset.moved"],
        "{got:#?}"
    );
    assert_eq!(
        got[0].1,
        json!({
            "id": span,
            "original_asset_id": camera,
            "original_asset_name": "Camera 2",
            "standin_asset_id": loaner,
            "standin_name": "Loaner camera 4",
            "place": {
                "site_id": p.hq,
                "site_name": "Head office",
                "location_id": p.studio,
                "location_name": "Studio B",
            },
            "started_at": started.standin.started_at,
            "ended_at": null,
            "end_reason": null,
            "ticket_id": t,
        })
    );
    // The loaner's move there names the span.
    assert_eq!(got[1].1["asset_id"], loaner);
    assert_eq!(got[1].1["reason"], "standin_start");
    assert_eq!(got[1].1["standin_id"], span);
    assert_eq!(got[1].1["from"]["location_name"], "Loan shelf");
    assert_eq!(got[1].1["to"]["location_name"], "Studio B");
    assert_eq!(got[1].1["ticket_id"], t);

    let ended = in_a(&f, |c| {
        asset_standins::end(
            c,
            &PlaceReader::Staff,
            span,
            EndInput::new(StandinEndReason::Returned),
        )
    });
    let got = heard(&f);
    let ended_event = got
        .iter()
        .find(|(e, _)| e == "asset.standin_ended")
        .map(|(_, d)| d.clone())
        .expect("the end");
    assert_eq!(
        ended_event,
        json!({
            "id": span,
            "original_asset_id": camera,
            "original_asset_name": "Camera 2",
            "standin_asset_id": loaner,
            "standin_name": "Loaner camera 4",
            "place": {
                "site_id": p.hq,
                "site_name": "Head office",
                "location_id": p.studio,
                "location_name": "Studio B",
            },
            "started_at": started.standin.started_at,
            "ended_at": ended.standin.ended_at,
            "end_reason": "returned",
            "ticket_id": t,
        })
    );
    // The loaner goes home to the shelf.
    let back: Vec<&Value> = got
        .iter()
        .filter(|(e, _)| e == "asset.moved")
        .map(|(_, d)| d)
        .collect();
    assert_eq!(back.len(), 1, "{got:#?}");
    assert_eq!(back[0]["reason"], "standin_end");
    assert_eq!(back[0]["to"]["location_name"], "Loan shelf");

    // A described item standing in at a home, where the camera now lives:
    // its line names it, and the home is its id alone.
    move_to(&f, camera, Place::site(p.home, Some(p.study)), None, true);
    settle(&f);
    let described = in_a(&f, |c| {
        asset_standins::start(
            c,
            &PlaceReader::Staff,
            StartInput::new(camera, Item::Described("Rental from Videocraft".into())),
        )
    });
    let got = heard(&f);
    assert_eq!(events(&got), ["asset.standin_started"], "{got:#?}");
    assert_eq!(got[0].1["id"], described.standin.id);
    assert_eq!(got[0].1["standin_asset_id"], Value::Null);
    assert_eq!(got[0].1["standin_name"], "Rental from Videocraft");
    assert_eq!(
        got[0].1["place"],
        json!({
            "site_id": p.home,
            "site_name": null,
            "location_id": p.study,
            "location_name": null,
        })
    );
}

#[actix_web::test]
async fn a_ticket_place_is_a_site_by_name_or_a_kind_alone() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let p = places(&f);
    let jane = f.ws.member_uuid;
    let t = ticket(&f, f.ws.workspace_id, "Leaking tap", Some(jane));
    settle(&f);

    set_place(
        &f,
        t,
        PlaceSource::Site {
            site_id: Some(p.hq),
            location_id: Some(p.studio),
        },
    );
    assert_eq!(
        heard(&f),
        vec![(
            "ticket.place_changed".to_string(),
            json!({
                "ticket_id": t,
                "place": {
                    "kind": "site",
                    "site_id": p.hq,
                    "site_name": "Head office",
                    "location_id": p.studio,
                    "location_name": "Studio B",
                },
            })
        )]
    );

    let typed = AddressParts {
        street: Some("12 High St".into()),
        city: Some("Hawthorn".into()),
        region: Some("VIC".into()),
        postal_code: Some("3122".into()),
        country: Some("Australia".into()),
    };
    let unnamed = [
        (
            PlaceSource::Typed {
                address: typed.clone(),
                pin: Some(GivenPin::Manual {
                    latitude: -37.8221,
                    longitude: 145.0353,
                }),
            },
            "address",
        ),
        (
            PlaceSource::PersonAddress {
                person: jane,
                address_type: "home".into(),
                address: typed.clone(),
                pin: None,
            },
            "address",
        ),
        (
            PlaceSource::Pin {
                latitude: -37.8221,
                longitude: 145.0353,
            },
            "pin",
        ),
    ];
    for (source, kind) in unnamed {
        set_place(&f, t, source);
        assert_eq!(
            heard(&f),
            vec![(
                "ticket.place_changed".to_string(),
                json!({ "ticket_id": t, "place": { "kind": kind } })
            )],
            "{kind}"
        );
    }

    // A home named as a site: its ids, and no names.
    set_place(
        &f,
        t,
        PlaceSource::Site {
            site_id: Some(p.home),
            location_id: Some(p.study),
        },
    );
    assert_eq!(
        heard(&f),
        vec![(
            "ticket.place_changed".to_string(),
            json!({
                "ticket_id": t,
                "place": {
                    "kind": "site",
                    "site_id": p.home,
                    "site_name": null,
                    "location_id": p.study,
                    "location_name": null,
                },
            })
        )]
    );

    // A business site an agent says is someone's home: no names either.
    in_a(&f, |c| {
        ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            t,
            &PlaceInput {
                source: PlaceSource::Site {
                    site_id: Some(p.workshop),
                    location_id: None,
                },
                residential: Some(true),
            },
            None,
            None,
        )
    });
    let got = heard(&f);
    assert_eq!(got.len(), 1, "{got:#?}");
    assert_eq!(got[0].1["place"]["site_id"], p.workshop);
    assert_eq!(got[0].1["place"]["site_name"], Value::Null);

    in_a(&f, |c| {
        ticket_places::clear_place(c, &PlaceReader::Staff, t)
    });
    assert_eq!(
        heard(&f),
        vec![(
            "ticket.place_changed".to_string(),
            json!({ "ticket_id": t, "place": null })
        )]
    );
}

#[actix_web::test]
async fn a_webhook_hears_only_its_own_workspaces_places() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let p = places(&f);
    let camera = new_asset(&f, f.ws.workspace_id, "Camera 2");
    let t = ticket(&f, f.ws.workspace_id, "Lens fault", None);

    // Workspace B has its own site, asset, move, stand-in and ticket place.
    let b = f.other.workspace_id;
    let depot = write(&f, b, |c| {
        sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Northside depot".into(),
                code: Some("NTH".into()),
                ..Default::default()
            },
        )
    })
    .id;
    let truck = new_asset(&f, b, "Truck 9");
    let spare = new_asset(&f, b, "Spare truck");
    let b_ticket = ticket(&f, b, "Brakes", None);
    write(&f, b, |c| {
        asset_places::move_asset(
            c,
            &PlaceReader::Staff,
            MoveInput::new(truck, Place::site(depot, None), MoveReason::Move),
        )
    });
    write(&f, b, |c| {
        asset_standins::start(
            c,
            &PlaceReader::Staff,
            StartInput::new(truck, Item::Asset(spare)),
        )
    });
    write(&f, b, |c| {
        ticket_places::set_place(
            c,
            &PlaceReader::Staff,
            b_ticket,
            &PlaceInput {
                source: PlaceSource::Site {
                    site_id: Some(depot),
                    location_id: None,
                },
                residential: None,
            },
            None,
            None,
        )
    });
    // And A's, in the same drain.
    move_to(&f, camera, Place::site(p.hq, Some(p.studio)), Some(t), true);
    set_place(
        &f,
        t,
        PlaceSource::Site {
            site_id: Some(p.hq),
            location_id: None,
        },
    );

    drain(&f);
    let a_got = deliveries(&f, f.hook, f.ws.workspace_id);
    let b_got = deliveries(&f, f.other_hook, b);
    assert_private(&f, &a_got);
    assert_private(&f, &b_got);

    let a_events = events(&a_got);
    for e in ["site.created", "asset.moved", "ticket.place_changed"] {
        assert!(a_events.contains(&e), "A hears its {e}: {a_events:?}");
    }
    let b_events = events(&b_got);
    for e in [
        "site.created",
        "asset.moved",
        "asset.standin_started",
        "ticket.place_changed",
    ] {
        assert!(b_events.contains(&e), "B hears its {e}: {b_events:?}");
    }
    let a_text = serde_json::to_string(&a_got).expect("json");
    let b_text = serde_json::to_string(&b_got).expect("json");
    for theirs in ["Northside depot", "NTH", "Truck 9", "Spare truck"] {
        assert!(!a_text.contains(theirs), "A hears B's {theirs}");
    }
    for ours in ["Head office", "MEL-HQ", "Camera 2", "Studio B", "Workshop"] {
        assert!(!b_text.contains(ours), "B hears A's {ours}");
    }
    // Ids too: B's site, assets and ticket appear only in B's deliveries.
    let ids_in = |got: &[(String, Value)], key: &str| -> Vec<Value> {
        got.iter()
            .filter_map(|(_, d)| d.get(key).cloned())
            .collect()
    };
    for id in ids_in(&a_got, "ticket_id") {
        assert_ne!(id, json!(b_ticket));
    }
    for id in ids_in(&b_got, "ticket_id") {
        assert_ne!(id, json!(t));
    }
    for id in ids_in(&a_got, "asset_id") {
        assert!(id != json!(truck) && id != json!(spare));
    }
    for id in ids_in(&b_got, "asset_id") {
        assert_ne!(id, json!(camera));
    }
}
