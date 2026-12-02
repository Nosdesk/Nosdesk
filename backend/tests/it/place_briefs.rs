//! Place timelines and briefs (location 1.2, P8).
//!
//! The workspace has Head office (14 Church St, Richmond VIC 3121, pinned by
//! hand, with a note about getting in) holding Level 1 and Level 2, with
//! Studio B inside Level 2, each location with its own note; and the
//! Workshop, a site with no fixed address. A camera arrived in Studio B,
//! moved to Level 1 and left for the Workshop; a mixer arrived in Studio B
//! and stays; a monitor arrived on Level 1 and stays; a disposed projector
//! is nowhere. The mixer has a record of work done there. Two open tickets
//! and one closed are at Head office, one at the Workshop, and one awaiting
//! its guest's confirmation is at Head office too.
//!
//! Checks: the timeline merges moves, records, tickets, markers and edits
//! newest first, a move inside the place reads once, paging gives back
//! every entry once in order, a location's timeline is its own and the
//! locations inside it, edits name fields and never values and reach only
//! readers of the audit log; a brief says where the place is, how to get in,
//! what is here and what happened, for a site, a location and a ticket
//! (linked, at an unnamed address, or with no place), says what is missing,
//! and hands off links built as the app builds them; a requester gets
//! neither.

use chrono::Utc;
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use backend::db::DbConnection;
use backend::models::{
    AddressParts, MoveReason, NewAsset, NewTicket, RecordSource, Ticket, TicketUpdate,
    WorkflowStateCategory,
};
use backend::repository::asset_places::{self, MoveInput, Place};
use backend::repository::asset_records::{self as records_repo, NewRecord, WorkDate};
use backend::repository::place_brief::{self, Gap, Precision, Subject};
use backend::repository::place_timeline::{
    self, Direction, EntryData, Scope, Source, TimelineFilter, Viewer,
};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteEdit, SiteInput};
use backend::repository::places::ticket_places::{self, PlaceInput, PlaceSource};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::repository::ticket_visibility::VisibilityContext;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{asset_record_types, assets as asset_repo};
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:place_briefs";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    hq: i32,
    level1: i32,
    level2: i32,
    studio: i32,
    workshop: i32,
    camera: i32,
    mixer: i32,
    monitor: i32,
    /// Open at Studio B, open on Level 1, closed at Head office, at the
    /// Workshop, and awaiting confirmation at Head office.
    at_studio: i32,
    at_level1: i32,
    done: i32,
    at_workshop: i32,
    pending: i32,
}

fn in_ws<T>(pool: &TestPool, ws: i32, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(pool, REF, ws, op).expect("run in the workspace")
}

fn refused<E: std::fmt::Debug>(e: E) -> diesel::result::Error {
    diesel::result::Error::QueryBuilderError(format!("{e:?}").into())
}

fn new_asset(name: &str) -> NewAsset {
    NewAsset {
        name: name.to_string(),
        serial_number: None,
        manufacturer: None,
        model: None,
        location: None,
        notes: None,
        primary_user_uuid: None,
        purchase_date: None,
        asset_tag: Some(name.to_uppercase()),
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

fn ticket(c: &mut DbConnection, title: &str, pending: bool) -> QueryResult<i32> {
    let state = backend::repository::workflow_states::default_state(c)?;
    let t: Ticket = diesel::insert_into(backend::schema::tickets::table)
        .values(&NewTicket {
            title: title.to_string(),
            workflow_state_id: state.id,
            verification_state: pending
                .then(|| backend::sync::groups::PENDING_VERIFICATION.to_string()),
            ..Default::default()
        })
        .get_result(c)?;
    Ok(t.id)
}

fn place_at(c: &mut DbConnection, ticket: i32, source: PlaceSource) -> QueryResult<()> {
    ticket_places::set_place(
        c,
        &PlaceReader::Staff,
        ticket,
        &PlaceInput {
            source,
            residential: None,
        },
        None,
        None,
    )
    .map(|_| ())
    .map_err(refused)
}

fn close(c: &mut DbConnection, ticket: i32, resolution: &str) -> QueryResult<()> {
    let done =
        backend::repository::workflow_states::first_in_category(c, WorkflowStateCategory::Done)?;
    backend::repository::tickets::update_ticket_partial(
        c,
        ticket,
        TicketUpdate {
            workflow_state_id: Some(done.id),
            resolution_notes: Some(Some(resolution.to_string())),
            ..Default::default()
        },
        None,
    )
    .map(|_| ())
    .map_err(refused)
}

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(4);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Brief Agent");
    let w = ws.workspace_id;
    in_ws(&pool, w, |c| {
        add_membership(c, w, agent, "agent", SeatWriteAuthority::ControlPlane)
    });
    let staff = PlaceReader::Staff;
    let (hq, level1, level2, studio, workshop) = in_ws(&pool, w, |c| {
        (|| -> Result<_, PlaceError> {
            let hq = sites::create(
                c,
                &staff,
                SiteInput {
                    name: "Head office".into(),
                    street: Some("14 Church St".into()),
                    city: Some("Richmond".into()),
                    region: Some("VIC".into()),
                    postal_code: Some("3121".into()),
                    country: Some("Australia".into()),
                    notes: Some("Loading dock on Lennox St".into()),
                    time_zone: Some("Australia/Melbourne".into()),
                    ..Default::default()
                },
            )?;
            sites::set_pin(c, &staff, hq.id, -37.8136, 144.9631)?;
            let location = |c: &mut DbConnection, parent: Option<i32>, name: &str, notes| {
                locations::create(
                    c,
                    &staff,
                    hq.id,
                    LocationInput {
                        parent_id: parent,
                        name: name.into(),
                        notes,
                        ..Default::default()
                    },
                )
                .map(|l| l.id)
            };
            let level1 = location(c, None, "Level 1", None)?;
            let level2 = location(c, None, "Level 2", Some("Lift is out until January".into()))?;
            let studio = location(
                c,
                Some(level2),
                "Studio B",
                Some("Key in the cabinet".into()),
            )?;
            let workshop = sites::create(
                c,
                &staff,
                SiteInput {
                    name: "Workshop".into(),
                    ..Default::default()
                },
            )?;
            Ok((hq.id, level1, level2, studio, workshop.id))
        })()
        .map_err(refused)
    });

    let mv = |c: &mut DbConnection, asset: i32, to: Place| {
        asset_places::move_asset(c, &staff, MoveInput::new(asset, to, MoveReason::Move))
            .map(|_| ())
            .map_err(refused)
    };
    let (camera, mixer, monitor) = in_ws(&pool, w, |c| {
        let camera = asset_repo::create_device(c, new_asset("Camera 2"))?.id;
        let mixer = asset_repo::create_device(c, new_asset("Vision mixer"))?.id;
        let monitor = asset_repo::create_device(c, new_asset("Monitor"))?.id;
        let projector = asset_repo::create_device(c, new_asset("Projector"))?.id;
        mv(c, camera, Place::site(hq, Some(studio)))?;
        mv(c, mixer, Place::site(hq, Some(studio)))?;
        mv(c, monitor, Place::site(hq, Some(level1)))?;
        mv(c, projector, Place::site(hq, Some(level1)))?;
        mv(c, camera, Place::site(hq, Some(level1)))?;
        mv(c, camera, Place::site(workshop, None))?;
        // Disposed of where it stood: nowhere now.
        diesel::update(backend::schema::assets::table.find(projector))
            .set(backend::schema::assets::status.eq("disposed"))
            .execute(c)?;
        let repair = asset_record_types::add_from_catalogue(c, "repair", None)
            .map(|t| t.id)
            .map_err(refused)?;
        records_repo::create(
            c,
            NewRecord {
                asset_id: mixer,
                record_type_id: repair,
                summary: Some("Fader replaced".into()),
                notes: None,
                occurred: WorkDate::Day(Utc::now().date_naive()),
                completed: None,
                outcome: None,
                vendor: None,
                performed_by_uuid: None,
                reference: None,
                cost: None,
                ticket_id: None,
                replacement_asset_id: None,
                snapshot: None,
                attributes: json!({}),
                source: RecordSource::Manual,
                source_ref: None,
                import_job_id: None,
                rule_id: None,
                lifecycle_event_id: None,
                recorded_by: Some(agent),
            },
        )
        .map_err(refused)?;
        Ok((camera, mixer, monitor))
    });

    let site = |site: i32, location: Option<i32>| PlaceSource::Site {
        site_id: Some(site),
        location_id: location,
    };
    let (at_studio, at_level1, done, at_workshop, pending) = in_ws(&pool, w, |c| {
        let done = ticket(c, "Replace UPS batteries", false)?;
        place_at(c, done, site(hq, None))?;
        close(c, done, "Batteries swapped")?;
        let at_studio = ticket(c, "Lens fault on Camera 2", false)?;
        place_at(c, at_studio, site(hq, Some(studio)))?;
        let at_level1 = ticket(c, "Badge reader offline", false)?;
        place_at(c, at_level1, site(hq, Some(level1)))?;
        let at_workshop = ticket(c, "Bench light", false)?;
        place_at(c, at_workshop, site(workshop, None))?;
        let pending = ticket(c, "Unconfirmed at Head office", true)?;
        place_at(c, pending, site(hq, None))?;
        Ok((at_studio, at_level1, done, at_workshop, pending))
    });
    Fixture {
        pool,
        ws,
        agent,
        hq,
        level1,
        level2,
        studio,
        workshop,
        camera,
        mixer,
        monitor,
        at_studio,
        at_level1,
        done,
        at_workshop,
        pending,
    }
}

fn staff(f: &Fixture, edits: bool) -> Viewer {
    Viewer {
        places: PlaceReader::Staff,
        tickets: VisibilityContext::new(
            f.agent,
            backend::models::PlatformRole::User,
            Some(backend::models::WorkspaceRole::Agent),
        ),
        edits,
    }
}

fn requester(f: &Fixture) -> Viewer {
    Viewer {
        places: PlaceReader::for_person(f.ws.member_uuid, false),
        tickets: VisibilityContext::requester_only(f.ws.member_uuid),
        edits: false,
    }
}

fn page(
    f: &Fixture,
    scope: Scope,
    viewer: &Viewer,
    filter: &TimelineFilter,
    after: Option<backend::repository::asset_timeline::EntryKey>,
    limit: Option<i64>,
) -> Result<place_timeline::Page, PlaceError> {
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        out = Some(place_timeline::page(c, scope, viewer, filter, after, limit));
        Ok(())
    })
    .expect("run in the workspace");
    out.expect("ran")
}

/// A short name for each entry: `move:in:<asset>`, `ticket:<id>`, ...
fn names(entries: &[place_timeline::Entry]) -> Vec<String> {
    entries
        .iter()
        .map(|e| match &e.data {
            EntryData::Move { mv, direction, .. } => {
                format!("move:{}:{}", direction.as_str(), mv.asset_id)
            }
            EntryData::Record { record, .. } => format!("record:{}", record.asset_id),
            EntryData::Ticket(t) => format!("ticket:{}", t.id),
            EntryData::Marker { name, .. } => format!("marker:{name}"),
            EntryData::Edit(edit) => format!("edit:{}", edit.changes.join("+")),
            EntryData::Standin { span, ended, .. } => {
                format!(
                    "standin:{}:{}",
                    if *ended { "ended" } else { "started" },
                    span.id
                )
            }
        })
        .collect()
}

#[test]
fn a_sites_timeline_merges_its_sources_and_pages_through_them_once() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let viewer = staff(&f, false);
    let all = page(
        &f,
        Scope::Site(f.hq),
        &viewer,
        &TimelineFilter::default(),
        None,
        None,
    )
    .expect("the timeline");
    let got = names(&all.entries);
    for want in [
        format!("move:in:{}", f.camera),
        format!("move:within:{}", f.camera),
        format!("move:out:{}", f.camera),
        format!("move:in:{}", f.mixer),
        format!("move:in:{}", f.monitor),
        format!("record:{}", f.mixer),
        format!("ticket:{}", f.at_studio),
        format!("ticket:{}", f.at_level1),
        format!("ticket:{}", f.done),
        "marker:Head office".to_string(),
        "marker:Level 1".to_string(),
        "marker:Studio B".to_string(),
    ] {
        assert!(got.contains(&want), "{want} in {got:?}");
    }
    // The move within reads once, as within; the others' tickets aren't here.
    assert_eq!(
        got.iter()
            .filter(|n| n.ends_with(&format!(":{}", f.camera)) && n.starts_with("move:"))
            .count(),
        3,
        "{got:?}"
    );
    for absent in [
        format!("ticket:{}", f.at_workshop),
        format!("ticket:{}", f.pending),
    ] {
        assert!(!got.contains(&absent), "{absent} in {got:?}");
    }
    assert!(
        got.iter().all(|n| !n.starts_with("edit:")),
        "no audit reader"
    );
    // Newest first.
    assert!(all.entries.windows(2).all(|w| w[0].key > w[1].key));
    assert_eq!(all.next, None);

    // Page by three: every entry once, in order.
    let mut paged = Vec::new();
    let mut after = None;
    for _ in 0..20 {
        let p = page(
            &f,
            Scope::Site(f.hq),
            &viewer,
            &TimelineFilter::default(),
            after,
            Some(3),
        )
        .expect("a page");
        assert!(p.entries.len() <= 3);
        paged.extend(p.entries.iter().map(|e| e.key));
        match p.next {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let keys: Vec<_> = all.entries.iter().map(|e| e.key).collect();
    assert_eq!(paged, keys);

    // Sources narrow it.
    let moves = TimelineFilter {
        sources: [Source::Move].into_iter().collect(),
        ..TimelineFilter::default()
    };
    let got = names(
        &page(&f, Scope::Site(f.hq), &viewer, &moves, None, None)
            .expect("moves")
            .entries,
    );
    assert!(got.iter().all(|n| n.starts_with("move:")), "{got:?}");
    assert_eq!(got.len(), 6, "{got:?}");
}

#[test]
fn a_locations_timeline_is_its_own_and_whats_inside_it() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let level2 = page(
        &f,
        Scope::Location(f.level2),
        &staff(&f, false),
        &TimelineFilter::default(),
        None,
        None,
    )
    .expect("level 2");
    let got = names(&level2.entries);
    let mut want = vec![
        format!("move:in:{}", f.camera),
        format!("move:out:{}", f.camera),
        format!("move:in:{}", f.mixer),
        format!("record:{}", f.mixer),
        format!("ticket:{}", f.at_studio),
        "marker:Level 2".to_string(),
        "marker:Studio B".to_string(),
    ];
    want.sort();
    let mut sorted = got.clone();
    sorted.sort();
    assert_eq!(sorted, want, "{got:?}");
    let out = level2
        .entries
        .iter()
        .find_map(|e| match &e.data {
            EntryData::Move {
                mv,
                direction: Direction::Out,
                asset,
            } => Some((mv.clone(), asset.clone())),
            _ => None,
        })
        .expect("the camera left");
    assert_eq!(out.0.to_location_id, Some(f.level1));
    assert_eq!(out.1.map(|a| a.name).as_deref(), Some("Camera 2"));
}

#[test]
fn edits_name_their_fields_for_readers_of_the_audit_log_alone() {
    let db = common::TestDb::new();
    let f = seed(&db);
    in_ws(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            f.hq,
            SiteEdit {
                name: Some("Head office (Richmond)".into()),
                notes: Some(Some("Dock moved to Lennox Lane".into())),
                ..Default::default()
            },
        )
        .map(|_| ())
        .map_err(refused)
    });
    in_ws(&f.pool, f.ws.workspace_id, |c| {
        locations::update(
            c,
            &PlaceReader::Staff,
            f.studio,
            locations::LocationEdit {
                name: Some("Studio Blue".into()),
                ..Default::default()
            },
        )
        .map(|_| ())
        .map_err(refused)
    });
    let edits = TimelineFilter {
        sources: [Source::Edit].into_iter().collect(),
        ..TimelineFilter::default()
    };
    let agent = page(&f, Scope::Site(f.hq), &staff(&f, false), &edits, None, None).expect("agent");
    assert!(agent.entries.is_empty(), "an agent reads no edits");

    let admin = page(&f, Scope::Site(f.hq), &staff(&f, true), &edits, None, None).expect("admin");
    let got = names(&admin.entries);
    assert!(got.contains(&"edit:name+notes".to_string()), "{got:?}");
    assert!(got.contains(&"edit:name".to_string()), "{got:?}");
    let text = format!("{:?}", admin.entries);
    for value in [
        "Lennox",
        "Richmond",
        "Studio Blue",
        "Head office (Richmond)",
    ] {
        assert!(!text.contains(value), "an edit carries {value}: {text}");
    }
    // A location's timeline holds its own edits, not the site's.
    let studio = page(
        &f,
        Scope::Location(f.studio),
        &staff(&f, true),
        &edits,
        None,
        None,
    )
    .expect("studio");
    assert_eq!(names(&studio.entries), vec!["edit:name".to_string()]);
}

fn brief_of(
    f: &Fixture,
    viewer: &Viewer,
    read: impl FnOnce(&mut DbConnection, &Viewer) -> Result<place_brief::Built, PlaceError>,
) -> Result<place_brief::Built, PlaceError> {
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        out = Some(read(c, viewer));
        Ok(())
    })
    .expect("run in the workspace");
    out.expect("ran")
}

#[test]
fn a_sites_brief_says_where_how_to_get_in_whats_here_and_before() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let viewer = staff(&f, false);
    let built = brief_of(&f, &viewer, |c, v| {
        place_brief::of_place(c, Scope::Site(f.hq), v)
    })
    .expect("the brief");
    let brief = &built.brief;
    assert_eq!(brief.subject, Subject::Site(f.hq));
    assert_eq!(brief.identity.label.as_deref(), Some("Head office"));
    assert_eq!(
        brief.place.address.as_deref(),
        Some("14 Church St, Richmond VIC 3121, Australia")
    );
    assert_eq!(brief.place.precision, Some(Precision::Exact));
    assert!(brief.place.pin_by_hand && !brief.place.approximate);
    assert_eq!(
        brief.place.time_zone.as_deref(),
        Some("Australia/Melbourne")
    );
    let notes: Vec<&str> = brief
        .getting_in
        .notes
        .iter()
        .map(|n| n.text.as_str())
        .collect();
    assert_eq!(notes, vec!["Loading dock on Lennox St"]);

    // The mixer and the monitor; the camera left and the projector is gone.
    assert_eq!(brief.here_now.counts.assets, 2);
    let assets: Vec<(i32, Option<&str>)> = brief
        .here_now
        .assets
        .iter()
        .map(|a| (a.id, a.location.as_deref()))
        .collect();
    assert!(
        assets.contains(&(f.mixer, Some("Level 2 › Studio B"))),
        "{assets:?}"
    );
    assert!(assets.contains(&(f.monitor, Some("Level 1"))), "{assets:?}");
    // The two open, not the one awaiting confirmation.
    assert_eq!(brief.here_now.counts.open_tickets, 2);
    let open: Vec<i32> = brief.here_now.open_tickets.iter().map(|t| t.id).collect();
    assert_eq!(open, vec![f.at_level1, f.at_studio], "newest first");
    assert_eq!(brief.here_now.open_tickets[1].location_id, Some(f.studio));
    assert_eq!(brief.before.jobs, 3);
    let visit = brief.before.last_visit.as_ref().expect("a last visit");
    assert_eq!(visit.id, f.done);
    assert_eq!(visit.outcome.as_deref(), Some("Batteries swapped"));
    assert_eq!(built.recent.len(), place_brief::RECENT_MAX as usize);

    assert_eq!(
        brief.hand_off.apple_maps.as_deref(),
        Some("https://maps.apple.com/?ll=-37.813600,144.963100&q=14%20Church%20St%2C%20Richmond%20VIC%203121%2C%20Australia")
    );
    assert_eq!(
        brief.hand_off.google_maps.as_deref(),
        Some("https://www.google.com/maps/search/?api=1&query=-37.813600,144.963100")
    );
    assert_eq!(
        brief.hand_off.place_page.as_deref(),
        Some(format!("/places/{}", f.hq).as_str())
    );
    assert!(brief.gaps.is_empty(), "{:?}", brief.gaps);

    // The shape a client reads: no distance, no travel time.
    let json = serde_json::to_value(brief).expect("json");
    let mut keys: Vec<&str> = json
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        vec![
            "before",
            "gaps",
            "getting_in",
            "hand_off",
            "here_now",
            "identity",
            "subject",
            "where"
        ]
    );
    let text = json.to_string();
    for word in ["distance", "travel", "duration", "eta"] {
        assert!(!text.contains(&format!("\"{word}")), "{word}: {text}");
    }

    // A site with no fixed address says so.
    let van = brief_of(&f, &viewer, |c, v| {
        place_brief::of_place(c, Scope::Site(f.workshop), v)
    })
    .expect("the workshop");
    assert_eq!(van.brief.gaps, vec![Gap::NoAddress]);
    assert_eq!(van.brief.hand_off.apple_maps, None);
    assert_eq!(van.brief.here_now.counts.assets, 1, "the camera");
}

#[test]
fn a_locations_brief_is_the_site_narrowed_with_every_note_on_the_way_in() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let built = brief_of(&f, &staff(&f, false), |c, v| {
        place_brief::of_place(c, Scope::Location(f.studio), v)
    })
    .expect("the brief");
    let brief = &built.brief;
    assert_eq!(
        brief.identity.label.as_deref(),
        Some("Head office › Level 2 › Studio B")
    );
    let notes: Vec<&str> = brief
        .getting_in
        .notes
        .iter()
        .map(|n| n.text.as_str())
        .collect();
    assert_eq!(
        notes,
        vec![
            "Loading dock on Lennox St",
            "Lift is out until January",
            "Key in the cabinet"
        ]
    );
    assert_eq!(brief.here_now.counts.assets, 1, "the mixer");
    assert_eq!(brief.here_now.counts.open_tickets, 1);
    assert_eq!(brief.here_now.open_tickets[0].id, f.at_studio);
    assert_eq!(brief.before.jobs, 1);
    assert!(brief.before.last_visit.is_none());
    assert_eq!(
        brief.hand_off.place_page.as_deref(),
        Some(format!("/places/{}/{}", f.hq, f.studio).as_str())
    );
}

#[test]
fn a_tickets_brief_reads_its_copy_and_whats_at_its_site() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let viewer = staff(&f, false);
    let built = brief_of(&f, &viewer, |c, v| {
        place_brief::of_ticket(c, f.at_studio, v)
    })
    .expect("the brief");
    let brief = &built.brief;
    assert_eq!(brief.subject, Subject::Ticket(f.at_studio));
    let job = brief.identity.ticket.as_ref().expect("the job");
    assert_eq!(job.title.as_deref(), Some("Lens fault on Camera 2"));
    assert_eq!(job.closed, Some(false));
    assert_eq!(
        brief.identity.label.as_deref(),
        Some("Head office › Level 2 › Studio B")
    );
    assert_eq!(brief.getting_in.notes.len(), 3);
    // The site's line, but this job.
    assert_eq!(brief.here_now.counts.assets, 2);
    assert_eq!(brief.here_now.counts.open_tickets, 1);
    assert_eq!(brief.here_now.open_tickets[0].id, f.at_level1);
    assert_eq!(brief.before.jobs, 2);
    assert_eq!(brief.before.last_visit.as_ref().map(|v| v.id), Some(f.done));
    assert!(built
        .recent
        .iter()
        .all(|e| !matches!(&e.data, EntryData::Ticket(t) if t.id == f.at_studio)));
    let number = in_ws(&f.pool, f.ws.workspace_id, |c| {
        backend::schema::tickets::table
            .find(f.at_studio)
            .select(backend::schema::tickets::number)
            .first::<i32>(c)
    });
    assert_eq!(
        brief.hand_off.ticket_page.as_deref(),
        Some(format!("/tickets/{number}").as_str())
    );
    assert_eq!(
        brief.hand_off.place_page.as_deref(),
        Some(format!("/places/{}/{}", f.hq, f.studio).as_str())
    );
    assert_eq!(brief.place.precision, Some(Precision::Exact));

    // An address changed since the copy: the job's brief says so.
    in_ws(&f.pool, f.ws.workspace_id, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            f.hq,
            SiteEdit {
                street: Some(Some("16 Church St".into())),
                ..Default::default()
            },
        )
        .map(|_| ())
        .map_err(refused)
    });
    let moved = brief_of(&f, &viewer, |c, v| {
        place_brief::of_ticket(c, f.at_studio, v)
    })
    .expect("the brief");
    assert!(
        moved.brief.gaps.contains(&Gap::SiteMoved),
        "{:?}",
        moved.brief.gaps
    );
    assert_eq!(
        moved.brief.place.street.as_deref(),
        Some("14 Church St"),
        "the copy, not the site"
    );
}

#[test]
fn a_brief_at_an_unnamed_address_lists_the_other_jobs_there_and_one_with_no_place_says_so() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let home = || PlaceSource::Typed {
        address: AddressParts {
            street: Some("7 Lantern Way".into()),
            city: Some("Windsor".into()),
            postal_code: Some("3181".into()),
            ..Default::default()
        },
        pin: None,
    };
    let (first, second, nowhere) = in_ws(&f.pool, f.ws.workspace_id, |c| {
        let first = ticket(c, "Leaking tap", false)?;
        place_at(c, first, home())?;
        let second = ticket(c, "Hot water service", false)?;
        place_at(c, second, home())?;
        let nowhere = ticket(c, "Nowhere yet", false)?;
        Ok((first, second, nowhere))
    });
    let viewer = staff(&f, false);
    let built =
        brief_of(&f, &viewer, |c, v| place_brief::of_ticket(c, first, v)).expect("the brief");
    let brief = &built.brief;
    assert_eq!(brief.identity.label, None);
    assert!(brief.identity.site.is_none());
    assert!(brief.place.residential);
    assert_eq!(brief.gaps, vec![Gap::NoPin]);
    assert_eq!(brief.here_now.counts.open_tickets, 1);
    assert_eq!(brief.here_now.open_tickets[0].id, second);
    assert_eq!(brief.before.jobs, 1);
    assert!(built.recent.is_empty());
    assert_eq!(
        brief.hand_off.apple_maps.as_deref(),
        Some("https://maps.apple.com/?q=7%20Lantern%20Way%2C%20Windsor%203181")
    );
    assert_eq!(brief.hand_off.place_page, None);

    let none =
        brief_of(&f, &viewer, |c, v| place_brief::of_ticket(c, nowhere, v)).expect("the brief");
    assert_eq!(none.brief.gaps, vec![Gap::NoPlace]);
    assert!(none.brief.identity.ticket.is_some());
    assert_eq!(none.brief.hand_off.apple_maps, None);
}

#[test]
fn a_requester_gets_no_timeline_and_no_brief() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let viewer = requester(&f);
    for scope in [Scope::Site(f.hq), Scope::Location(f.studio)] {
        assert!(matches!(
            page(&f, scope, &viewer, &TimelineFilter::default(), None, None),
            Err(PlaceError::NotFound)
        ));
        assert!(matches!(
            brief_of(&f, &viewer, |c, v| place_brief::of_place(c, scope, v)),
            Err(PlaceError::NotFound)
        ));
    }
    assert!(matches!(
        brief_of(&f, &viewer, |c, v| place_brief::of_ticket(
            c,
            f.at_studio,
            v
        )),
        Err(PlaceError::NotFound)
    ));
    // Staff reading a ticket they can't see (awaiting confirmation): not
    // found either.
    assert!(matches!(
        brief_of(&f, &staff(&f, false), |c, v| place_brief::of_ticket(
            c, f.pending, v
        )),
        Err(PlaceError::NotFound)
    ));
}
