//! Asset places (location 1.2, P6): a move writes the ledger and, when it
//! is the latest, the place the asset is; a backdated move fills history
//! without moving the asset today; a move to where it already is writes
//! nothing; the usual place follows the latest move that set it; a reader
//! puts nothing where it can't see; deleting a place clears the assets and
//! keeps the ledger's names; a status change can send the asset somewhere;
//! records take the place of their day; a replacement takes the old asset's
//! place; locations made from text take the assets carrying it, and so does
//! a site made from it; and the routes move and read for staff and give a
//! requester no place.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use chrono::{Duration, NaiveDate, Utc};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    Asset, AssetMove, Claims, MoveReason, NewAsset, RecordSource, UpdateSiteSettings,
};
use backend::repository::asset_lifecycle::{self, TransitionInput, TransitionPlaces};
use backend::repository::asset_places::{self, MoveError, MoveInput, Place};
use backend::repository::asset_records::{self as records_repo, NewRecord, WorkDate};
use backend::repository::asset_replacement::{self, CarryOver};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteInput};
use backend::repository::places::{suggestions, PlaceError, PlaceReader};
use backend::repository::ticket_visibility::VisibilityContext;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{asset_record_types, assets as asset_repo, site_settings};
use backend::schema::{asset_moves, sync_actions};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:asset_places";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    requester: Uuid,
    /// Head office, with Level 2 and Studio B inside it.
    hq: i32,
    level2: i32,
    studio_b: i32,
    /// The workshop, with its bench.
    workshop: i32,
    bench: i32,
    /// An archived site.
    closed: i32,
}

fn in_ws<T>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, op).expect("run in the workspace")
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Place Agent");
    let requester = ws.member_uuid;
    let mut ids = Vec::new();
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
        let site = |c: &mut DbConnection, name: &str| {
            sites::create(
                c,
                &staff,
                SiteInput {
                    name: name.into(),
                    street: Some("1 Secret Lane".into()),
                    ..Default::default()
                },
            )
            .map(|s| s.id)
        };
        let location = |c: &mut DbConnection, site: i32, parent: Option<i32>, name: &str| {
            locations::create(
                c,
                &staff,
                site,
                LocationInput {
                    parent_id: parent,
                    name: name.into(),
                    ..Default::default()
                },
            )
            .map(|l| l.id)
        };
        let out = (|| -> Result<Vec<i32>, PlaceError> {
            let hq = site(c, "Head office")?;
            let level2 = location(c, hq, None, "Level 2")?;
            let studio_b = location(c, hq, Some(level2), "Studio B")?;
            let workshop = site(c, "Workshop")?;
            let bench = location(c, workshop, None, "Bench")?;
            let closed = site(c, "Old depot")?;
            sites::archive(c, &staff, closed)?;
            Ok(vec![hq, level2, studio_b, workshop, bench, closed])
        })();
        ids = out.map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        Ok(())
    })
    .expect("seed the places");
    Fixture {
        pool,
        ws,
        agent,
        requester,
        hq: ids[0],
        level2: ids[1],
        studio_b: ids[2],
        workshop: ids[3],
        bench: ids[4],
        closed: ids[5],
    }
}

fn asset(f: &Fixture, name: &str, location: Option<&str>) -> i32 {
    in_ws(f, |c| {
        asset_repo::create_device(
            c,
            NewAsset {
                name: name.to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: location.map(str::to_string),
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

fn read(f: &Fixture, id: i32) -> Asset {
    in_ws(f, |c| asset_repo::get_device_by_id(c, id))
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

fn move_as(
    f: &Fixture,
    reader: &PlaceReader,
    input: MoveInput,
) -> Result<asset_places::Moved, MoveError> {
    let mut out = None;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        out = Some(asset_places::move_asset(c, reader, input));
        Ok::<_, diesel::result::Error>(())
    })
    .expect("run the move");
    out.expect("ran")
}

fn staff_move(f: &Fixture, input: MoveInput) -> asset_places::Moved {
    move_as(f, &PlaceReader::Staff, input).expect("the move")
}

fn to(asset_id: i32, place: Place) -> MoveInput {
    MoveInput::new(asset_id, place, MoveReason::Move)
}

#[test]
fn a_move_writes_the_ledger_and_the_place_it_is() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 1", Some("Studio B"));
    let studio = Place::site(f.hq, Some(f.studio_b));

    let moved = staff_move(
        &f,
        MoveInput {
            sets_home: true,
            recorded_by: Some(f.agent),
            ..to(camera, studio)
        },
    );
    let first = moved.written.expect("a move");
    assert_eq!(
        (first.from_site_id, first.from_label.as_deref()),
        (None, None)
    );
    assert_eq!(
        first.to_label.as_deref(),
        Some("Head office › Level 2 › Studio B")
    );
    assert_eq!(first.reason, "move");
    assert_eq!(first.source, "manual");
    let now = read(&f, camera);
    assert_eq!(Place::current_of(&now), studio);
    assert_eq!(Place::home_of(&now), studio);
    // The free text stays as it was.
    assert_eq!(now.location.as_deref(), Some("Studio B"));

    // A trip to the workshop leaves the usual place.
    let bench = Place::site(f.workshop, Some(f.bench));
    let trip = staff_move(&f, to(camera, bench)).written.expect("a trip");
    assert_eq!(
        (trip.from_site_id, trip.from_location_id),
        (Some(f.hq), Some(f.studio_b))
    );
    assert_eq!(
        trip.from_label.as_deref(),
        Some("Head office › Level 2 › Studio B")
    );
    let now = read(&f, camera);
    assert_eq!(Place::current_of(&now), bench);
    assert_eq!(Place::home_of(&now), studio);

    // Moving it where it is writes nothing.
    assert!(staff_move(&f, to(camera, bench)).written.is_none());
    assert_eq!(moves_of(&f, camera).len(), 2);

    // Each move went out to sync, with the asset's new place.
    let emitted: Vec<(String, Value)> = in_ws(&f, |c| {
        sync_actions::table
            .filter(sync_actions::event_type.eq_any(["asset_move.created", "asset.updated"]))
            .order(sync_actions::sync_id.asc())
            .select((sync_actions::event_type, sync_actions::data))
            .load(c)
    });
    let move_rows: Vec<&Value> = emitted
        .iter()
        .filter(|(t, _)| t == "asset_move.created")
        .map(|(_, d)| d)
        .collect();
    assert_eq!(move_rows.len(), 2);
    assert!(move_rows[0].get("to_label").is_none(), "ids only");
    let last_asset = emitted
        .iter()
        .rev()
        .find(|(t, d)| t == "asset.updated" && d["id"] == json!(camera))
        .map(|(_, d)| d)
        .expect("asset.updated");
    assert_eq!(last_asset["site_id"], json!(f.workshop));
    assert_eq!(last_asset["home_location_id"], json!(f.studio_b));
}

#[test]
fn a_backdated_move_fills_history_without_moving_the_asset_today() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 2", None);
    let now = Utc::now();
    let studio = Place::site(f.hq, Some(f.studio_b));
    let workshop = Place::site(f.workshop, None);

    staff_move(
        &f,
        MoveInput {
            occurred_at: Some(now - Duration::days(1)),
            sets_home: true,
            ..to(camera, workshop)
        },
    );
    let back = staff_move(
        &f,
        MoveInput {
            occurred_at: Some(now - Duration::days(10)),
            sets_home: true,
            ..to(camera, studio)
        },
    )
    .written
    .expect("a backdated move");
    // Nothing was recorded before it.
    assert_eq!(back.from_site_id, None);
    let asset = read(&f, camera);
    assert_eq!(Place::current_of(&asset), workshop, "today's place stays");
    assert_eq!(
        Place::home_of(&asset),
        workshop,
        "the later usual place stays"
    );
    let then = in_ws(&f, |c| {
        asset_places::place_at(c, camera, now - Duration::days(5))
    });
    assert_eq!(then, Some(studio));
    assert_eq!(
        in_ws(&f, |c| asset_places::place_at(
            c,
            camera,
            now - Duration::days(20)
        )),
        None,
        "the ledger doesn't reach back that far"
    );
    // The later move's `from` is as it was written.
    let later = moves_of(&f, camera).pop().expect("the later move");
    assert_eq!(later.from_site_id, None);

    // Backdated to where the ledger already has it: nothing.
    assert!(staff_move(
        &f,
        MoveInput {
            occurred_at: Some(now - Duration::days(5)),
            ..to(camera, studio)
        }
    )
    .written
    .is_none());
}

#[test]
fn a_reader_puts_nothing_where_it_cant_see() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 3", None);
    let requester = PlaceReader::for_person(f.requester, false);

    let refused = |reader: &PlaceReader, input: MoveInput| move_as(&f, reader, input).err();
    assert!(matches!(
        refused(&requester, to(camera, Place::site(f.hq, None))),
        Some(MoveError::Place(PlaceError::NotFound))
    ));
    assert!(matches!(
        refused(&requester, to(camera, Place::NOWHERE)),
        Some(MoveError::Place(PlaceError::NotFound))
    ));
    assert!(matches!(
        refused(&PlaceReader::Staff, to(camera, Place::site(999_999, None))),
        Some(MoveError::Place(PlaceError::NotFound))
    ));
    // A location of another site reads as not found.
    assert!(matches!(
        refused(
            &PlaceReader::Staff,
            to(camera, Place::site(f.workshop, Some(f.studio_b)))
        ),
        Some(MoveError::Place(PlaceError::NotFound))
    ));
    assert!(matches!(
        refused(&PlaceReader::Staff, to(camera, Place::site(f.closed, None))),
        Some(MoveError::Place(PlaceError::Invalid { .. }))
    ));
    assert!(matches!(
        refused(
            &PlaceReader::Staff,
            to(
                camera,
                Place {
                    site_id: None,
                    location_id: Some(f.bench)
                }
            )
        ),
        Some(MoveError::LocationWithoutSite)
    ));
    assert!(matches!(
        refused(
            &PlaceReader::Staff,
            MoveInput {
                occurred_at: Some(Utc::now() + Duration::days(3)),
                ..to(camera, Place::site(f.hq, None))
            }
        ),
        Some(MoveError::InFuture)
    ));
    assert!(matches!(
        refused(&PlaceReader::Staff, to(999_999, Place::site(f.hq, None))),
        Some(MoveError::AssetNotFound)
    ));
    assert!(moves_of(&f, camera).is_empty());
    assert_eq!(Place::current_of(&read(&f, camera)), Place::NOWHERE);
}

#[test]
fn deleting_a_place_clears_the_assets_and_keeps_the_ledgers_names() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 4", None);
    let studio = Place::site(f.hq, Some(f.studio_b));
    staff_move(
        &f,
        MoveInput {
            sets_home: true,
            ..to(camera, studio)
        },
    );
    staff_move(&f, to(camera, Place::site(f.workshop, Some(f.bench))));

    // Deleting Level 2 deletes Studio B inside it.
    in_ws(&f, |c| {
        locations::delete(c, &PlaceReader::Staff, f.level2)
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    });
    let asset = read(&f, camera);
    assert_eq!(Place::home_of(&asset), Place::site(f.hq, None));
    let first = moves_of(&f, camera).remove(0);
    assert_eq!((first.to_site_id, first.to_location_id), (Some(f.hq), None));
    assert_eq!(
        first.to_label.as_deref(),
        Some("Head office › Level 2 › Studio B")
    );

    // A site goes with its locations; every key clears and the rows stay.
    in_ws(&f, |c| {
        diesel::sql_query("DELETE FROM sites WHERE id = $1")
            .bind::<diesel::sql_types::Integer, _>(f.workshop)
            .execute(c)
    });
    let asset = read(&f, camera);
    assert_eq!(Place::current_of(&asset), Place::NOWHERE);
    let moves = moves_of(&f, camera);
    assert_eq!(moves.len(), 2);
    assert_eq!(moves[1].to_site_id, None);
    assert_eq!(moves[1].to_label.as_deref(), Some("Workshop › Bench"));
}

#[test]
fn a_status_change_can_send_the_asset_away_for_repair() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 5", None);
    let studio = Place::site(f.hq, Some(f.studio_b));
    staff_move(
        &f,
        MoveInput {
            sets_home: true,
            ..to(camera, studio)
        },
    );
    let (moved, event) = in_ws(&f, |c| {
        asset_lifecycle::transition(
            c,
            TransitionInput {
                asset_id: camera,
                to_status: "in_repair".into(),
                to_status_id: None,
                reason: Some("Lens fault".into()),
                ticket_id: None,
                metadata: json!({}),
                actor_uuid: Some(f.agent),
                disposal: None,
                record: None,
                complete_record: None,
                places: Some(TransitionPlaces {
                    move_to: Some(Place::site(f.workshop, Some(f.bench))),
                    ..TransitionPlaces::new(PlaceReader::Staff)
                }),
            },
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    });
    assert_eq!(moved.status, "in_repair");
    assert_eq!(moved.site_id, Some(f.workshop));
    assert_eq!(
        Place::home_of(&moved),
        studio,
        "a repair trip keeps the usual place"
    );
    let trip = moves_of(&f, camera).pop().expect("the repair move");
    assert_eq!(trip.reason, "repair");
    assert_eq!(trip.source, "transition");
    assert_eq!(trip.occurred_at, event.occurred_at);
    assert_eq!(trip.recorded_by, Some(f.agent));

    // A refused move undoes the status change with it.
    let refused = in_ws(&f, |c| {
        Ok(asset_lifecycle::transition(
            c,
            TransitionInput {
                asset_id: camera,
                to_status: "in_service".into(),
                to_status_id: None,
                reason: None,
                ticket_id: None,
                metadata: json!({}),
                actor_uuid: None,
                disposal: None,
                record: None,
                complete_record: None,
                places: Some(TransitionPlaces {
                    move_to: Some(Place::site(f.closed, None)),
                    ..TransitionPlaces::new(PlaceReader::Staff)
                }),
            },
        )
        .is_err())
    });
    assert!(refused);
    assert_eq!(read(&f, camera).status, "in_repair");
}

fn repair_type(f: &Fixture) -> i32 {
    in_ws(f, |c| {
        asset_record_types::add_from_catalogue(c, "repair", None)
            .map(|t| t.id)
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
}

fn record_on(
    f: &Fixture,
    asset_id: i32,
    type_id: i32,
    day: &str,
    outcome: Option<(&str, Option<i32>)>,
) -> records_repo::RecordWrite {
    in_ws(f, |c| {
        records_repo::create(
            c,
            NewRecord {
                asset_id,
                record_type_id: type_id,
                summary: Some("Work".into()),
                notes: None,
                occurred: WorkDate::Day(day.parse::<NaiveDate>().expect("day")),
                completed: outcome.map(|_| WorkDate::Day(day.parse::<NaiveDate>().expect("day"))),
                outcome: outcome.map(|(o, _)| o.to_string()),
                vendor: None,
                performed_by_uuid: None,
                reference: None,
                cost: None,
                ticket_id: None,
                replacement_asset_id: outcome.and_then(|(_, r)| r),
                snapshot: None,
                attributes: json!({}),
                source: RecordSource::Manual,
                source_ref: None,
                import_job_id: None,
                rule_id: None,
                lifecycle_event_id: None,
                recorded_by: Some(f.agent),
            },
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
}

fn at_noon(day: &str) -> chrono::DateTime<Utc> {
    day.parse::<NaiveDate>()
        .expect("day")
        .and_hms_opt(12, 0, 0)
        .expect("noon")
        .and_utc()
}

#[test]
fn records_take_the_place_the_ledger_gives_their_day() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 6", None);
    let type_id = repair_type(&f);
    staff_move(
        &f,
        MoveInput {
            occurred_at: Some(at_noon("2024-01-10")),
            ..to(camera, Place::site(f.hq, Some(f.studio_b)))
        },
    );
    staff_move(
        &f,
        MoveInput {
            occurred_at: Some(at_noon("2025-06-01")),
            ..to(camera, Place::site(f.workshop, None))
        },
    );

    let mid = record_on(&f, camera, type_id, "2024-06-01", None);
    assert_eq!(
        (mid.record.site_id, mid.record.location_id),
        (Some(f.hq), Some(f.studio_b))
    );
    assert_eq!(mid.record.snapshot_source, "history");
    assert!(mid
        .warnings
        .iter()
        .any(|w| matches!(w, records_repo::RecordWarning::HolderUnknown)));

    // The day of the move counts to its end.
    let same_day = record_on(&f, camera, type_id, "2025-06-01", None);
    assert_eq!(same_day.record.site_id, Some(f.workshop));

    // Before the ledger: nothing to go on.
    let early = record_on(&f, camera, type_id, "2023-01-01", None);
    assert_eq!(early.record.site_id, None);
    assert_eq!(early.record.snapshot_source, "none");

    // Moving the work to another day takes that day's place.
    let edited = in_ws(&f, |c| {
        records_repo::update(
            c,
            mid.record.id,
            mid.record.version,
            records_repo::RecordChanges {
                occurred: Some(WorkDate::Day("2025-07-01".parse().expect("day"))),
                ..Default::default()
            },
            Some(f.agent),
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    });
    assert_eq!(edited.record.site_id, Some(f.workshop));
    assert_eq!(edited.record.location_id, None);
}

#[test]
fn a_replacement_takes_the_place_the_old_asset_lives() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let old = asset(&f, "Camera 7", None);
    let new = asset(&f, "Loaner 4", None);
    let type_id = repair_type(&f);
    let studio = Place::site(f.hq, Some(f.studio_b));
    staff_move(
        &f,
        MoveInput {
            sets_home: true,
            ..to(old, studio)
        },
    );
    // Away for repair when it was replaced.
    staff_move(&f, to(old, Place::site(f.workshop, None)));
    let record = record_on(
        &f,
        old,
        type_id,
        "2025-03-04",
        Some(("replaced", Some(new))),
    );

    let carry = |reader: &PlaceReader| {
        let mut out = None;
        run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
            out = Some(asset_replacement::carry_over(
                c,
                old,
                record.record.id,
                CarryOver {
                    copy_assignment: true,
                    ..Default::default()
                },
                &VisibilityContext::new(
                    f.agent,
                    backend::models::PlatformRole::User,
                    Some(backend::models::WorkspaceRole::Agent),
                ),
                reader,
                Some(f.agent),
            ));
            Ok::<_, diesel::result::Error>(())
        })
        .expect("run the carry-over");
        out.expect("ran")
    };
    let result = carry(&PlaceReader::Staff).expect("carried over");
    assert!(result
        .assignment
        .expect("assignment")
        .copied
        .contains(&"place"));
    let taken = read(&f, new);
    assert_eq!(Place::current_of(&taken), studio);
    assert_eq!(Place::home_of(&taken), studio);
    let mv = moves_of(&f, new).pop().expect("the replacement's move");
    assert_eq!(mv.reason, "replacement");
    assert_eq!(mv.record_id, Some(record.record.id));

    // A retry moves nothing again.
    let again = carry(&PlaceReader::Staff).expect("carried over again");
    assert!(!again
        .assignment
        .expect("assignment")
        .copied
        .contains(&"place"));
    assert_eq!(moves_of(&f, new).len(), 1);
}

#[test]
fn locations_made_from_text_take_the_assets_that_carry_it() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let loose = asset(&f, "Camera 8", Some("Rack room"));
    let also = asset(&f, "Camera 9", Some(" rack ROOM "));
    let placed = asset(&f, "Camera 10", Some("Rack room"));
    staff_move(&f, to(placed, Place::site(f.workshop, None)));

    let (made, moved) = in_ws(&f, |c| {
        let made = suggestions::from_text(
            c,
            &PlaceReader::Staff,
            f.hq,
            None,
            &["Rack room".to_string()],
            Some(f.agent),
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        let room = &made[0];
        let moved = asset_places::place_from_text(
            c,
            &PlaceReader::Staff,
            f.hq,
            Some(room.placed.location.id),
            &room.asset_ids,
            Some(f.agent),
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))?;
        Ok((made, moved))
    });
    let room = made[0].placed.location.id;
    let mut expected = vec![loose, also];
    expected.sort_unstable();
    assert_eq!(moved, expected);
    for id in [loose, also] {
        let a = read(&f, id);
        assert_eq!(Place::current_of(&a), Place::site(f.hq, Some(room)));
        assert_eq!(Place::home_of(&a), Place::site(f.hq, Some(room)));
        assert!(a.location.is_some(), "the text stays as a note");
        assert_eq!(moves_of(&f, id)[0].reason, "from_text");
    }
    assert_eq!(
        read(&f, placed).site_id,
        Some(f.workshop),
        "a placed asset stays"
    );

    // A requester moves nothing.
    let refused = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        Ok::<_, diesel::result::Error>(
            asset_places::place_from_text(
                c,
                &PlaceReader::for_person(f.requester, false),
                f.hq,
                Some(room),
                &[placed],
                None,
            )
            .is_err(),
        )
    })
    .expect("ran");
    assert!(refused);
}

// --- REST -----------------------------------------------------------------

/// `method uri` as `viewer` through the asset routes: status and body.
async fn call(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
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
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[actix_web::test]
async fn the_routes_move_and_read_for_staff_and_give_a_requester_no_place() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let camera = asset(&f, "Camera 11", Some("Studio B"));
    let tripod = asset(&f, "Tripod 1", None);

    let body =
        json!({ "site_id": f.hq, "location_id": f.studio_b, "sets_home": true, "note": "Rigged" });
    let (status, moved) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{camera}/moves"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{moved}");
    assert_eq!(
        moved["move"]["to"]["label"],
        "Head office › Level 2 › Studio B"
    );
    assert_eq!(moved["move"]["note"], "Rigged");
    assert_eq!(moved["asset"]["site_id"], json!(f.hq));
    let (status, again) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{camera}/moves"),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again["move"], Value::Null);

    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{camera}/moves"),
        Some(json!({ "site_id": 999_999 })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");

    // A body that names no site_id is refused, never read as clearing the
    // place.
    for (uri, body) in [
        (format!("/api/assets/{camera}/moves"), json!({})),
        (
            "/api/assets/moves".to_string(),
            json!({ "asset_ids": [camera, tripod] }),
        ),
        (
            format!("/api/assets/{tripod}/lifecycle"),
            json!({ "to_status": "in_repair", "move_to": {} }),
        ),
    ] {
        let (status, refused) = call(&f, f.agent, Method::POST, &uri, Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {refused}");
    }
    assert_eq!(read(&f, camera).site_id, Some(f.hq));
    assert_eq!(read(&f, tripod).status, "in_service");

    let (status, bulk) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/assets/moves",
        Some(json!({ "asset_ids": [camera, tripod], "site_id": f.workshop })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{bulk}");
    let mut moved_ids: Vec<i64> = bulk["moved"]
        .as_array()
        .expect("moved")
        .iter()
        .filter_map(Value::as_i64)
        .collect();
    moved_ids.sort_unstable();
    let mut expected = vec![i64::from(camera), i64::from(tripod)];
    expected.sort_unstable();
    assert_eq!(moved_ids, expected);

    let (status, place) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/assets/{camera}/place"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(place["current"]["label"], "Workshop");
    assert_eq!(place["usual"]["label"], "Head office › Level 2 › Studio B");
    assert_eq!(place["away"], true);
    assert_eq!(place["moves"].as_array().map(Vec::len), Some(2));

    let (_, list) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/assets/{camera}/moves"),
        None,
    )
    .await;
    assert_eq!(list["moves"].as_array().map(Vec::len), Some(2));
    assert_eq!(list["moves"][0]["to"]["label"], "Workshop");

    let (_, timeline) = call(
        &f,
        f.agent,
        Method::GET,
        &format!("/api/assets/{camera}/timeline?sources=move"),
        None,
    )
    .await;
    let entries = timeline["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["source"], "move");
    assert_eq!(entries[0]["data"]["to"]["label"], "Workshop");

    // A requester reads no place, no move and no text of a placed asset, and
    // moves nothing.
    let (status, _) = call(
        &f,
        f.requester,
        Method::POST,
        &format!("/api/assets/{camera}/moves"),
        Some(json!({ "site_id": f.hq })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, place) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/assets/{camera}/place"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(place["current"], Value::Null);
    assert_eq!(place["usual"], Value::Null);
    assert_eq!(place["moves"], json!([]));
    let (_, list) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/assets/{camera}/moves"),
        None,
    )
    .await;
    assert_eq!(list["moves"], json!([]));
    let (_, timeline) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/assets/{camera}/timeline"),
        None,
    )
    .await;
    assert!(timeline["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .all(|e| e["source"] != "move"));
    let (status, detail) = call(
        &f,
        f.requester,
        Method::GET,
        &format!("/api/assets/{camera}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    for key in [
        "site_id",
        "location_id",
        "home_site_id",
        "home_location_id",
        "location",
    ] {
        assert_eq!(detail[key], Value::Null, "{key}: {detail}");
    }
    // The text filter and the distinct strings don't name it either.
    let (_, filtered) = call(
        &f,
        f.requester,
        Method::GET,
        "/api/assets/paginated?location=studio%20b",
        None,
    )
    .await;
    assert_eq!(filtered["total"], 0, "{filtered}");
    let (_, strings) = call(&f, f.requester, Method::GET, "/api/assets/locations", None).await;
    assert_eq!(strings, json!([]));
    let (_, strings) = call(&f, f.agent, Method::GET, "/api/assets/locations", None).await;
    assert_eq!(strings.as_array().map(Vec::len), Some(1), "{strings}");

    // A status change sends it away over REST too.
    let (status, event) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{tripod}/lifecycle"),
        Some(json!({ "to_status": "in_repair", "move_to": { "site_id": f.workshop, "location_id": f.bench } })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{event}");
    assert_eq!(read(&f, tripod).location_id, Some(f.bench));
    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/assets/{tripod}/lifecycle"),
        Some(json!({ "to_status": "in_service", "move_to": { "site_id": f.closed } })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(read(&f, tripod).status, "in_repair");

    // Locations from text move the assets carrying the string when asked.
    let loose = asset(&f, "Camera 12", Some("Gallery"));
    let (status, made) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{}/locations/from-text", f.hq),
        Some(json!({ "texts": ["Gallery"], "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    assert_eq!(made["locations"][0]["moved_asset_ids"], json!([loose]));
    assert_eq!(read(&f, loose).site_id, Some(f.hq));
}

/// The live site named `name`, in any case, if there is one.
fn site_named(f: &Fixture, name: &str) -> Option<i32> {
    let wanted = name.to_lowercase();
    in_ws(f, |c| {
        Ok(sites::snapshot_rows(c, &PlaceReader::System)?
            .into_iter()
            .find(|s| {
                s["name"].as_str().map(str::to_lowercase).as_deref() == Some(wanted.as_str())
                    && s["archived_at"].is_null()
            })
            .and_then(|s| s["id"].as_i64())
            .map(|id| id as i32))
    })
}

/// A string assets carry becomes a site of its own in one call, named from
/// the string: its assets at no site move to the site itself as their usual
/// place (reason `from_text`), one already placed stays, and the text stays
/// as each asset's note. The site and the moves commit together, so a
/// refusal after the site is written leaves no site. A requester makes
/// nothing.
#[actix_web::test]
async fn a_string_assets_carry_becomes_a_site_and_its_assets_move_there() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let rack = asset(&f, "Rack 1", Some("Server room"));
    let ups = asset(&f, "UPS 1", Some(" server ROOM "));
    // Trimmed of tabs and no-break spaces too, as the web app lists them.
    let panel = asset(&f, "Patch panel", Some("\tServer room\u{a0}"));
    let placed = asset(&f, "Switch 1", Some("Server room"));
    staff_move(&f, to(placed, Place::site(f.workshop, None)));
    let printer = asset(&f, "Printer 1", Some("Mail room"));
    let uri = "/api/places/sites/from-text";

    // A requester makes nothing and moves nothing.
    let (status, _) = call(
        &f,
        f.requester,
        Method::POST,
        uri,
        Some(json!({ "text": "Server room", "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(site_named(&f, "Server room"), None);

    // A pin out of range is refused after the site is written: the site
    // goes with it, and nothing moved.
    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        uri,
        Some(json!({
            "text": "Server room",
            "pin": { "latitude": 200.0, "longitude": 0.0 },
            "move_assets": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(site_named(&f, "Server room"), None, "no half a sort");
    assert_eq!(read(&f, rack).site_id, None);

    let before: i64 = in_ws(&f, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .unwrap_or(0);
    let (status, made) = call(
        &f,
        f.agent,
        Method::POST,
        uri,
        Some(json!({
            "text": " Server room ",
            "street": "14 Church St",
            "city": "Richmond",
            "move_assets": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let site = made["site"]["id"].as_i64().expect("site id") as i32;
    assert_eq!(made["text"], "Server room");
    assert_eq!(made["site"]["name"], "Server room");
    assert_eq!(made["site"]["street"], "14 Church St");
    assert_eq!(made["site"]["residential"], false);
    let mut carriers = vec![rack, ups, panel, placed];
    carriers.sort_unstable();
    assert_eq!(made["asset_ids"], json!(carriers));
    let mut moved = vec![rack, ups, panel];
    moved.sort_unstable();
    assert_eq!(made["moved_asset_ids"], json!(moved));
    for id in [rack, ups, panel] {
        let a = read(&f, id);
        assert_eq!(Place::current_of(&a), Place::site(site, None));
        assert_eq!(Place::home_of(&a), Place::site(site, None));
        assert!(a.location.is_some(), "the text stays as a note");
        let moves = moves_of(&f, id);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].reason, "from_text");
    }
    assert_eq!(
        read(&f, placed).site_id,
        Some(f.workshop),
        "a placed asset stays"
    );
    assert_eq!(read(&f, printer).site_id, None, "another string's asset");

    // The site, each move and each asset's new place went out to sync.
    let emitted: Vec<String> = in_ws(&f, |c| {
        sync_actions::table
            .filter(sync_actions::sync_id.gt(before))
            .order(sync_actions::sync_id.asc())
            .select(sync_actions::event_type)
            .load(c)
    });
    let count = |t: &str| emitted.iter().filter(|e| *e == t).count();
    assert_eq!(count("site.created"), 1, "{emitted:?}");
    assert_eq!(count("asset_move.created"), 3, "{emitted:?}");
    assert_eq!(count("asset.updated"), 3, "{emitted:?}");

    // A name that's taken is refused, and moves nothing.
    let (status, taken) = call(
        &f,
        f.agent,
        Method::POST,
        uri,
        Some(json!({ "text": "Mail room", "name": "server ROOM", "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{taken}");
    assert_eq!(taken["code"], "NAME_TAKEN", "{taken}");
    assert_eq!(read(&f, printer).site_id, None);

    // A name of its own and a pin set by hand; without `move_assets` the
    // assets stay where they are.
    let (status, named) = call(
        &f,
        f.agent,
        Method::POST,
        uri,
        Some(json!({
            "text": "Mail room",
            "name": "Post room",
            "pin": { "latitude": -37.8, "longitude": 144.9 },
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{named}");
    assert_eq!(named["site"]["name"], "Post room");
    assert_eq!(named["site"]["latitude"], json!(-37.8));
    assert_eq!(named["asset_ids"], json!([printer]));
    assert_eq!(named["moved_asset_ids"], json!([]));
    assert_eq!(read(&f, printer).site_id, None);

    // An empty string names nothing.
    let (status, _) = call(
        &f,
        f.agent,
        Method::POST,
        uri,
        Some(json!({ "text": "  ", "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// A string that already names a site moves its assets to that site itself
/// in one call, where making a site of it is refused as a taken name: the
/// assets at no site go there as their usual place (reason `from_text`,
/// no location), one already placed stays, and the text stays as each
/// asset's note. A requester moves nothing and reads it as a missing site;
/// an archived site and an empty string are refused and move nothing.
#[actix_web::test]
async fn a_string_that_names_a_site_moves_its_assets_to_that_site() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let desk = asset(&f, "Desk phone", Some("Head office"));
    let printer = asset(&f, "Printer 2", Some(" head OFFICE\t"));
    let placed = asset(&f, "Switch 2", Some("Head office"));
    staff_move(&f, to(placed, Place::site(f.workshop, None)));
    let other = asset(&f, "Camera 9", Some("Gallery"));
    let uri = format!("/api/places/sites/{}/from-text", f.hq);

    // Making a site of it is refused: the name is taken.
    let (status, taken) = call(
        &f,
        f.agent,
        Method::POST,
        "/api/places/sites/from-text",
        Some(json!({ "text": "Head office", "move_assets": true })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{taken}");
    assert_eq!(taken["code"], "NAME_TAKEN", "{taken}");

    // A requester moves nothing, and reads the site as missing.
    let (status, missing) = call(
        &f,
        f.requester,
        Method::POST,
        &uri,
        Some(json!({ "text": "Head office" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing}");
    assert_eq!(read(&f, desk).site_id, None);

    // An archived site is refused, and nothing moves.
    let (status, refused) = call(
        &f,
        f.agent,
        Method::POST,
        &format!("/api/places/sites/{}/from-text", f.closed),
        Some(json!({ "text": "Head office" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");
    assert_eq!(read(&f, desk).site_id, None);

    let before: i64 = in_ws(&f, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .unwrap_or(0);
    let (status, moved) = call(
        &f,
        f.agent,
        Method::POST,
        &uri,
        Some(json!({ "text": " Head office " })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert_eq!(moved["text"], "Head office");
    assert_eq!(moved["site"]["id"], f.hq);
    let mut carriers = vec![desk, printer, placed];
    carriers.sort_unstable();
    assert_eq!(moved["asset_ids"], json!(carriers));
    let mut went = vec![desk, printer];
    went.sort_unstable();
    assert_eq!(moved["moved_asset_ids"], json!(went));
    for id in [desk, printer] {
        let a = read(&f, id);
        assert_eq!(Place::current_of(&a), Place::site(f.hq, None));
        assert_eq!(Place::home_of(&a), Place::site(f.hq, None));
        assert!(a.location.is_some(), "the text stays as a note");
        let moves = moves_of(&f, id);
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].reason, "from_text");
        assert_eq!(moves[0].to_location_id, None);
    }
    assert_eq!(
        read(&f, placed).site_id,
        Some(f.workshop),
        "a placed asset stays"
    );
    assert_eq!(read(&f, other).site_id, None, "another string's asset");

    // Each move and each asset's new place went out to sync; no site was
    // made or changed.
    let emitted: Vec<String> = in_ws(&f, |c| {
        sync_actions::table
            .filter(sync_actions::sync_id.gt(before))
            .order(sync_actions::sync_id.asc())
            .select(sync_actions::event_type)
            .load(c)
    });
    let count = |t: &str| emitted.iter().filter(|e| *e == t).count();
    assert_eq!(count("asset_move.created"), 2, "{emitted:?}");
    assert_eq!(count("asset.updated"), 2, "{emitted:?}");
    assert_eq!(
        emitted.iter().filter(|e| e.starts_with("site.")).count(),
        0,
        "{emitted:?}"
    );

    // Again, nothing is left to move.
    let (status, again) = call(
        &f,
        f.agent,
        Method::POST,
        &uri,
        Some(json!({ "text": "Head office" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["moved_asset_ids"], json!([]));

    // An empty string names nothing.
    let (status, _) = call(
        &f,
        f.agent,
        Method::POST,
        &uri,
        Some(json!({ "text": " " })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

// --- Import and export ------------------------------------------------------

fn parse(body: &str) -> backend::services::imports::csv_parser::ParsedCsv {
    let file = tempfile::NamedTempFile::new().expect("temp csv");
    std::fs::write(file.path(), body).expect("write csv");
    backend::services::imports::csv_parser::parse_file(file.path()).expect("parse")
}

fn by_tag(f: &Fixture, tag: &str) -> Asset {
    in_ws(f, |c| {
        backend::schema::assets::table
            .filter(backend::schema::assets::asset_tag.eq(tag))
            .first(c)
    })
}

#[test]
fn the_import_places_assets_and_the_export_names_their_places() {
    use backend::services::imports::{self, ImportType};
    let db = common::TestDb::new();
    let f = seed(&db);
    let header =
        "name,kind,asset_tag,serial_number,manufacturer,model,location,notes,quantity,unit,\
                  low_stock_threshold,asset:site,asset:site_location,asset:usual_site,\
                  asset:usual_site_location";
    let file = format!(
        "{header}\n\
         Cam A,device,IMP-1,,,,,,,,,head office,Level 2 > Studio B,,\n\
         Cam B,device,IMP-2,,,,,,,,,,,Workshop,Bench\n\
         Cam C,device,IMP-3,,,,,,,,,Workshop,,Head office,Studio B\n\
         Cam D,device,IMP-4,,,,,,,,,Nowhere,,,\n\
         Cam E,device,IMP-5,,,,,,,,,,Bench,,\n\
         Cam F,device,IMP-6,,,,,,,,,Old depot,,,\n\
         Cam G,device,IMP-7,,,,,,,,,Head office,Rack 9,,\n"
    );
    let parsed = parse(&file);
    let ctx = common::import_ctx();
    let (summary, rows) = in_ws(&f, |c| imports::check(c, ImportType::Assets, &parsed, &ctx));
    assert_eq!(summary.would_create, 3, "{:?}", summary.errors);
    let errors: Vec<String> = rows
        .iter()
        .flat_map(|r| r.errors.iter().map(|e| format!("{:?}", e)))
        .collect();
    let all = errors.join(" | ");
    assert!(
        all.contains("no site has the code or name 'Nowhere'"),
        "{all}"
    );
    assert!(all.contains("'Bench' needs its site"), "{all}");
    assert!(all.contains("the site 'Old depot' is archived"), "{all}");
    assert!(
        all.contains("Head office has no location 'Rack 9'"),
        "{all}"
    );

    in_ws(&f, |c| {
        imports::commit(c, ImportType::Assets, &parsed, &ctx)
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e}").into()))
    });
    let studio = Place::site(f.hq, Some(f.studio_b));
    let bench = Place::site(f.workshop, Some(f.bench));
    let a = by_tag(&f, "IMP-1");
    assert_eq!(Place::current_of(&a), studio);
    assert_eq!(Place::home_of(&a), Place::NOWHERE);
    let b = by_tag(&f, "IMP-2");
    assert_eq!((Place::current_of(&b), Place::home_of(&b)), (bench, bench));
    let c_asset = by_tag(&f, "IMP-3");
    assert_eq!(Place::current_of(&c_asset), Place::site(f.workshop, None));
    assert_eq!(Place::home_of(&c_asset), studio);
    let moves = moves_of(&f, c_asset.id);
    assert_eq!(moves.len(), 2);
    assert!(moves.iter().all(|m| m.reason == "import"
        && m.source == "import"
        && m.import_job_id == Some(ctx.job_id)));
    assert!(moves[0].sets_home && !moves[1].sets_home);

    // The same file again changes nothing.
    let (again, _) = in_ws(&f, |c| imports::check(c, ImportType::Assets, &parsed, &ctx));
    assert_eq!(again.would_create, 0);
    assert_eq!(again.would_update, 0, "{again:?}");

    // A row that moves an existing asset is an update.
    let moved = parse(&format!(
        "{header}\nCam A,device,IMP-1,,,,,,,,,Workshop,,,\n"
    ));
    let (update, _) = in_ws(&f, |c| imports::check(c, ImportType::Assets, &moved, &ctx));
    assert_eq!(update.would_update, 1, "{update:?}");

    // The snapshot export names each place as an import finds it again.
    let csv = in_ws(&f, |c| {
        let assets = vec![by_tag(&f, "IMP-3")];
        let headers = backend::services::imports::assets::ExportHeaders::workspace(c)?;
        let places = backend::repository::places::placing::directory(c, &PlaceReader::Staff)?;
        Ok(String::from_utf8(
            backend::services::imports::assets::write_assets_csv(
                &assets,
                &Default::default(),
                &headers,
                &places,
            )
            .expect("csv"),
        )
        .expect("utf-8"))
    });
    let mut lines = csv.lines();
    let head = lines.next().expect("header");
    assert!(
        head.ends_with("site,site_location,usual_site,usual_site_location"),
        "{head}"
    );
    let row = lines.next().expect("row");
    assert!(
        row.ends_with("Workshop,,Head office,Level 2 › Studio B"),
        "{row}"
    );
}

/// A file's Site column is the site once the workspace has one, and stays
/// the location text while it has none.
#[test]
fn a_site_column_maps_to_the_site_only_once_there_is_one() {
    use backend::services::imports::mapping::{self, HeaderMemory, SourceHeader};
    use backend::services::imports::{importer_for, ImportType};
    let headers: Vec<SourceHeader> = ["Name", "Site", "Room"]
        .into_iter()
        .enumerate()
        .map(|(index, name)| SourceHeader {
            index,
            name: name.to_string(),
            samples: Vec::new(),
        })
        .collect();
    let suggested = |pool: &TestPool, ws: i32| {
        run_in_workspace(pool, REF, ws, |c| {
            let importer = importer_for(ImportType::Assets);
            let fields = importer.fields(c)?;
            Ok::<_, diesel::result::Error>(mapping::suggest(
                &headers,
                &fields,
                importer.synonyms(),
                &HeaderMemory::default(),
            ))
        })
        .expect("suggest")
        .into_iter()
        .find(|s| s.index == 1)
        .and_then(|s| s.field)
    };

    let db = common::TestDb::new();
    let f = seed(&db);
    assert_eq!(
        suggested(&f.pool, f.ws.workspace_id).as_deref(),
        Some("asset:site")
    );

    let bare = common::TestDb::new();
    let pool = bare.pool_with_size(2);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    assert_eq!(
        suggested(&pool, ws.workspace_id).as_deref(),
        Some("location")
    );
}
