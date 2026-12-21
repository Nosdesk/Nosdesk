//! Sites import (location 1.2, P13): a file of sites and the locations inside
//! them makes what it names and, imported again, changes nothing; rows that
//! don't read are skipped with their reasons while the rest land; a location
//! path deeper than eight levels is refused before anything of it is
//! written; a home's address stays out of sync and the audit log; an export
//! reads back as unchanged; a Client column finds each client's sites by
//! name and gives a new site its client; and only a workspace admin, or a
//! token with the admin scope, imports. The asset import's place columns take a whole path
//! in a site column.

use std::collections::HashMap;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, Site, SiteLocation};
use backend::repository::places::clients::{self, ClientInput};
use backend::repository::places::locations::{self, LocationInput};
use backend::repository::places::sites::{self, SiteEdit, SiteInput};
use backend::repository::places::{placing, PlaceError, PlaceReader};
use backend::services::imports::csv_parser::{self, ParsedCsv};
use backend::services::imports::{
    self, importer_for, mapping, ImportContext, ImportSummary, ImportType, RowOutcome, RowResult,
};
use backend::services::search::SearchService;
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};
use crate::imports_assets::{call_import_route, import_workspaces, json as body_json};

const REF: &str = "test:imports_sites";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    /// Head office (code HQ, external reference HO-1) with Level 2 and the
    /// store room inside it.
    hq: i32,
    level2: i32,
    store: i32,
}

fn in_ws<T>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, op).expect("run in the workspace")
}

fn place_err(e: PlaceError) -> diesel::result::Error {
    diesel::result::Error::QueryBuilderError(format!("{e:?}").into())
}

/// The workspace: Head office with Level 2 and the store room inside it; the
/// annex, which has a lab in each of two blocks; and the old depot,
/// archived.
fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let ws = import_workspaces(&pool).a;
    let ids = run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        let staff = PlaceReader::Staff;
        let site = |c: &mut DbConnection, name: &str, code: &str, external_ref: Option<&str>| {
            sites::create(
                c,
                &staff,
                SiteInput {
                    name: name.into(),
                    code: Some(code.into()),
                    street: Some("1 Example St".into()),
                    external_ref: external_ref.map(String::from),
                    ..Default::default()
                },
            )
            .map(|s| s.id)
            .map_err(place_err)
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
            .map_err(place_err)
        };
        let hq = site(c, "Head office", "HQ", Some("HO-1"))?;
        let level2 = location(c, hq, None, "Level 2")?;
        let store = location(c, hq, None, "Store room")?;
        let annex = site(c, "Annex", "ANX", None)?;
        for block in ["Block A", "Block B"] {
            let b = location(c, annex, None, block)?;
            location(c, annex, Some(b), "Lab")?;
        }
        let old = site(c, "Old depot", "OLD", None)?;
        sites::archive(c, &staff, old).map_err(place_err)?;
        Ok(vec![hq, level2, store])
    })
    .expect("seed the places");
    Fixture {
        pool,
        ws,
        hq: ids[0],
        level2: ids[1],
        store: ids[2],
    }
}

/// A file with the template's columns, each row given as (column, cell).
fn file(rows: &[&[(&str, &str)]]) -> String {
    let headers = imports::sites::HEADERS;
    let mut out = headers.join(",");
    for row in rows {
        out.push('\n');
        let cells: Vec<String> = headers
            .iter()
            .map(|h| {
                let cell = row.iter().find(|(k, _)| k == h).map_or("", |(_, v)| *v);
                if cell.contains([',', '"']) {
                    format!("\"{}\"", cell.replace('"', "\"\""))
                } else {
                    cell.to_string()
                }
            })
            .collect();
        out.push_str(&cells.join(","));
    }
    out.push('\n');
    out
}

/// `text` as the importer reads it: each column mapped to the field of the
/// same id, the rest left out, as the Map step does with a template's or an
/// export's headers.
fn sheet(c: &mut DbConnection, text: &str) -> QueryResult<ParsedCsv> {
    let grid = csv_parser::parse_bytes(text.as_bytes()).expect("parse");
    let fields = importer_for(ImportType::Sites).fields(c)?;
    let column_mapping: mapping::ColumnMapping = grid
        .headers
        .iter()
        .enumerate()
        .filter(|(_, h)| fields.iter().any(|f| &f.id == *h))
        .map(|(i, h)| (h.clone(), i))
        .collect();
    Ok(mapping::apply_mapping(&grid, &column_mapping, &fields))
}

fn check(f: &Fixture, text: &str, ctx: &ImportContext) -> (ImportSummary, Vec<RowResult>) {
    in_ws(f, |c| {
        let parsed = sheet(c, text)?;
        imports::check(c, ImportType::Sites, &parsed, ctx)
    })
}

fn commit(f: &Fixture, text: &str, ctx: &ImportContext) -> Vec<RowResult> {
    in_ws(f, |c| {
        let parsed = sheet(c, text)?;
        imports::apply(c, ImportType::Sites, &parsed, ctx)
            .map(|done| done.rows)
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e}").into()))
    })
}

fn places(f: &Fixture) -> (Vec<Site>, Vec<SiteLocation>) {
    in_ws(f, |c| {
        let directory = placing::directory(c, &PlaceReader::Staff)?;
        Ok((directory.sites().to_vec(), directory.locations().to_vec()))
    })
}

fn site_named(f: &Fixture, name: &str) -> Option<Site> {
    places(f)
        .0
        .into_iter()
        .find(|s| s.name == name && s.archived_at.is_none())
}

/// The names from the top of `site` to each of its locations, by id.
fn paths(f: &Fixture, site: i32) -> HashMap<String, SiteLocation> {
    let rows: Vec<SiteLocation> = places(f)
        .1
        .into_iter()
        .filter(|l| l.site_id == site)
        .collect();
    let by_id: HashMap<i32, &SiteLocation> = rows.iter().map(|l| (l.id, l)).collect();
    rows.iter()
        .map(|l| {
            let mut names = vec![l.name.clone()];
            let mut at = l.parent_id;
            while let Some(p) = at.and_then(|id| by_id.get(&id)) {
                names.push(p.name.clone());
                at = p.parent_id;
            }
            names.reverse();
            (names.join(" > "), l.clone())
        })
        .collect()
}

/// Every error of `rows` as (row, column, message).
fn errors_of(rows: &[RowResult]) -> Vec<(usize, Option<String>, String)> {
    rows.iter()
        .flat_map(|r| {
            r.errors
                .iter()
                .map(move |e| (r.row, e.column.clone(), e.message.clone()))
        })
        .collect()
}

fn outcomes(rows: &[RowResult]) -> Vec<(usize, RowOutcome)> {
    rows.iter().map(|r| (r.row, r.outcome)).collect()
}

/// Sync rows the import's commit wrote, and how many of them reached an
/// outbox.
fn sync_of(f: &Fixture, job: Uuid) -> (i64, i64) {
    #[derive(QueryableByName)]
    struct N {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        n: i64,
    }
    let reference = format!("import:{job}");
    let count = |sql: &str| {
        in_ws(f, |c| {
            diesel::sql_query(sql)
                .bind::<diesel::sql_types::Text, _>(&reference)
                .get_result::<N>(c)
                .map(|r| r.n)
        })
    };
    let written = count("SELECT count(*) AS n FROM sync_actions WHERE actor_ref = $1");
    let outboxed = ["notification_outbox", "rule_event_outbox", "webhook_outbox"]
        .iter()
        .map(|outbox| {
            count(&format!(
                "SELECT count(*) AS n FROM {outbox} o \
                 JOIN sync_actions s ON s.sync_id = o.sync_id WHERE s.actor_ref = $1"
            ))
        })
        .sum();
    (written, outboxed)
}

// The happy path.

#[test]
fn a_file_of_sites_and_locations_imports_and_again_changes_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let text = file(&[
        &[
            ("name", "Riverside studio"),
            ("code", "RIV"),
            ("external_ref", "NB-12"),
            ("kind", "studio"),
            ("status", "Active"),
            ("street", "3 Wharf Rd"),
            ("city", "Southbank"),
            ("region", "VIC"),
            ("postal_code", "3006"),
            ("country", "Australia"),
            ("time_zone", "Australia/Melbourne"),
            ("residential", "no"),
            ("notes", "Keys at the front desk, ask for the duty manager"),
        ],
        // A flat file: the site again, with a location path.
        &[
            ("name", "Riverside studio"),
            ("location", "Level 1 > Control room"),
            ("location_kind", "room"),
        ],
        // A parent column, named as the row above made it.
        &[
            ("name", "riverside STUDIO"),
            ("parent", "Level 1"),
            ("location", "Edit suite"),
            ("location_kind", "room"),
        ],
        // A site the workspace has, by its code: a kind and a room.
        &[
            ("code", "hq"),
            ("kind", "office"),
            ("parent", "Level 2"),
            ("location", "Comms room"),
            ("location_kind", "room"),
        ],
        // A site with no fixed address.
        &[("name", "Van 3"), ("kind", "vehicle")],
    ]);
    let ctx = common::import_ctx();
    let (summary, rows) = check(&f, &text, &ctx);
    assert_eq!(errors_of(&rows), vec![]);
    assert_eq!(summary.would_create, 5, "{:?}", outcomes(&rows));
    assert_eq!(rows[3].record_id, Some(imports::RecordId::Int(f.hq)));
    assert_eq!(
        rows[3].fields_written.get("kind").map(|c| c.after.clone()),
        Some(Some("office".to_string()))
    );
    assert_eq!(
        rows[1].label.as_deref(),
        Some("Riverside studio › Level 1 › Control room")
    );

    let committed = commit(&f, &text, &ctx);
    assert!(committed
        .iter()
        .all(|r| r.outcome == RowOutcome::Create && r.record_id.is_some()));

    let riverside = site_named(&f, "Riverside studio").expect("made");
    assert_eq!(riverside.code.as_deref(), Some("RIV"));
    assert_eq!(riverside.external_ref.as_deref(), Some("NB-12"));
    assert_eq!(riverside.kind.as_deref(), Some("studio"));
    assert_eq!(riverside.status, "active");
    assert_eq!(riverside.street.as_deref(), Some("3 Wharf Rd"));
    assert_eq!(riverside.city.as_deref(), Some("Southbank"));
    assert_eq!(riverside.postal_code.as_deref(), Some("3006"));
    assert_eq!(riverside.time_zone.as_deref(), Some("Australia/Melbourne"));
    assert!(!riverside.residential);
    assert!(riverside.address_hash.is_some(), "the address is hashed");
    assert_eq!(riverside.latitude, None, "nothing geocodes in the import");
    assert_eq!(
        (riverside.source.as_str(), riverside.import_job_id),
        ("import", Some(ctx.job_id))
    );
    let inside = paths(&f, riverside.id);
    let mut names: Vec<&str> = inside.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["Level 1", "Level 1 > Control room", "Level 1 > Edit suite"]
    );
    assert_eq!(inside["Level 1"].kind, None);
    assert_eq!(inside["Level 1 > Edit suite"].kind.as_deref(), Some("room"));

    let hq = places(&f).0.into_iter().find(|s| s.id == f.hq).expect("hq");
    assert_eq!(hq.kind.as_deref(), Some("office"));
    let at_hq = paths(&f, f.hq);
    assert_eq!(at_hq["Level 2 > Comms room"].parent_id, Some(f.level2));
    assert_eq!(at_hq["Store room"].id, f.store);

    let van = site_named(&f, "Van 3").expect("van");
    assert_eq!((van.street.clone(), van.address_hash.clone()), (None, None));

    // Quiet: recorded for the pool, sent to no outbox.
    let (written, outboxed) = sync_of(&f, ctx.job_id);
    assert_eq!(
        written, 7,
        "three sites made or changed, four locations made"
    );
    assert_eq!(outboxed, 0);

    // The same file again changes nothing.
    let (again, rows) = check(&f, &text, &ctx);
    assert_eq!(
        (again.would_create, again.would_update, again.unchanged),
        (0, 0, 5),
        "{:?}",
        errors_of(&rows)
    );
    let before = places(&f);
    commit(&f, &text, &common::import_ctx());
    let after = places(&f);
    assert_eq!(before.0.len(), after.0.len());
    assert_eq!(before.1.len(), after.1.len());

    // Found by its external reference, a site takes a new name and address;
    // a location's kind changes.
    let renamed = file(&[&[
        ("name", "Riverside studios"),
        ("external_ref", "NB-12"),
        ("street", "5 Wharf Rd"),
        ("location", "Level 1 > Control room"),
        ("location_kind", "gallery"),
    ]]);
    let (summary, rows) = check(&f, &renamed, &ctx);
    assert_eq!(summary.would_update, 1, "{:?}", errors_of(&rows));
    let mut fields: Vec<&str> = rows[0].fields_written.keys().map(String::as_str).collect();
    fields.sort_unstable();
    assert_eq!(fields, ["location_kind", "name", "street"]);
    commit(&f, &renamed, &ctx);
    let moved = site_named(&f, "Riverside studios").expect("renamed");
    assert_eq!(moved.id, riverside.id);
    assert_eq!(moved.street.as_deref(), Some("5 Wharf Rd"));
    assert_eq!(
        paths(&f, moved.id)["Level 1 > Control room"]
            .kind
            .as_deref(),
        Some("gallery")
    );
}

// Bad rows.

#[test]
fn rows_that_dont_read_are_skipped_with_their_reasons() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let long_name = "x".repeat(201);
    let text = file(&[
        &[("code", "NOPE")],
        &[("name", "Bad status"), ("status", "sideways")],
        &[("name", "Maybe home"), ("residential", "maybe")],
        &[("name", "Half pin"), ("latitude", "-37.8")],
        &[
            ("name", "Far north"),
            ("latitude", "95"),
            ("longitude", "10"),
        ],
        &[("name", "Mars base"), ("time_zone", "Mars/Olympus")],
        &[("name", long_name.as_str())],
        // Head office, by its reference, can't take the annex's code.
        &[("external_ref", "HO-1"), ("code", "ANX")],
        // Head office, by its name, keeps its reference.
        &[("name", "Head office"), ("external_ref", "OTHER")],
        // An archived site takes nothing until it's restored.
        &[("name", "Old depot"), ("street", "2 Example St")],
        // Two labs in the annex.
        &[("name", "Annex"), ("parent", "Lab"), ("location", "Bench")],
        &[("name", "Annex"), ("parent", "Block A")],
        &[("name", "Kindless"), ("location_kind", "room")],
        // The file disagrees with itself.
        &[("name", "Pier"), ("street", "1 Pier St")],
        &[("name", "Pier"), ("street", "2 Pier St")],
        &[("name", "Good one")],
    ]);
    let ctx = common::import_ctx();
    let (summary, rows) = check(&f, &text, &ctx);
    let errors = errors_of(&rows);
    let expect = |row: usize, column: &str, part: &str| {
        assert!(
            errors
                .iter()
                .any(|(r, c, m)| *r == row && c.as_deref() == Some(column) && m.contains(part)),
            "row {row} {column}: no error containing {part:?} in {errors:#?}"
        );
    };
    expect(
        2,
        "name",
        "no site has the code 'NOPE'; a new site needs a name",
    );
    expect(3, "status", "'sideways' is not a status");
    expect(4, "residential", "'maybe' is not yes or no");
    expect(5, "longitude", "a pin needs a longitude");
    expect(6, "latitude", "latitude is between -90 and 90");
    expect(7, "time_zone", "Mars/Olympus isn't a time zone");
    expect(8, "name", "name is longer than 200 characters");
    expect(9, "code", "another site has the code 'ANX'");
    expect(10, "external_ref", "whose external reference is 'HO-1'");
    expect(11, "name", "the site 'Old depot' is archived");
    expect(12, "parent", "'Lab' names more than one location");
    expect(13, "parent", "'Block A' needs a location");
    expect(14, "location_kind", "'room' needs a location");
    expect(
        16,
        "street",
        "row 15 gives this site's street as '1 Pier St'",
    );
    assert_eq!(summary.rows_with_errors, 14, "{errors:#?}");
    assert_eq!(summary.would_create, 2, "Pier's first row and Good one");

    let rows = commit(&f, &text, &ctx);
    assert_eq!(
        rows.iter()
            .filter(|r| r.outcome == RowOutcome::Skipped)
            .count(),
        14
    );
    let (sites_now, _) = places(&f);
    let live: Vec<&str> = sites_now
        .iter()
        .filter(|s| s.archived_at.is_none())
        .map(|s| s.name.as_str())
        .collect();
    for gone in [
        "Bad status",
        "Maybe home",
        "Half pin",
        "Mars base",
        "Kindless",
    ] {
        assert!(!live.contains(&gone), "{gone} was written");
    }
    assert!(live.contains(&"Good one") && live.contains(&"Pier"));
    let pier = site_named(&f, "Pier").expect("pier");
    assert_eq!(pier.street.as_deref(), Some("1 Pier St"));
    let hq = sites_now.iter().find(|s| s.id == f.hq).expect("hq");
    assert_eq!(
        (hq.code.as_deref(), hq.external_ref.as_deref()),
        (Some("HQ"), Some("HO-1"))
    );
    let old: Vec<&Site> = sites_now.iter().filter(|s| s.name == "Old depot").collect();
    assert_eq!(old.len(), 1);
    assert!(old[0].archived_at.is_some() && old[0].street.as_deref() == Some("1 Example St"));
}

// Depth.

#[test]
fn a_location_path_deeper_than_eight_levels_is_refused() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let eight = "L1 > L2 > L3 > L4 > L5 > L6 > L7 > L8";
    let text = file(&[
        &[("name", "Tower"), ("location", eight)],
        &[
            ("name", "Tower"),
            ("location", "A1 > A2 > A3 > A4 > A5 > A6 > A7 > A8 > A9"),
        ],
        &[
            ("name", "Tower"),
            ("parent", "L1 > L2 > L3"),
            ("location", "M4 > M5 > M6 > M7 > M8 > M9"),
        ],
        // Under the eighth level the file just made.
        &[
            ("name", "Tower"),
            ("parent", eight),
            ("location", "Basement"),
        ],
        &[("name", "Tower"), ("parent", "L2"), ("location", "Roof")],
    ]);
    let ctx = common::import_ctx();
    let (_, rows) = check(&f, &text, &ctx);
    let errors = errors_of(&rows);
    for row in [3, 4, 5] {
        assert!(
            errors.iter().any(|(r, c, m)| *r == row
                && c.as_deref() == Some("location")
                && m.contains("levels deep; locations nest at most 8 levels")),
            "row {row}: {errors:#?}"
        );
    }
    assert_eq!(
        outcomes(&rows),
        vec![
            (2, RowOutcome::Create),
            (3, RowOutcome::Skipped),
            (4, RowOutcome::Skipped),
            (5, RowOutcome::Skipped),
            (6, RowOutcome::Create),
        ]
    );

    commit(&f, &text, &ctx);
    let tower = site_named(&f, "Tower").expect("tower");
    let inside = paths(&f, tower.id);
    let mut names: Vec<&str> = inside.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(names.len(), 9, "{names:?}");
    assert_eq!(inside[eight].depth, 8);
    assert!(inside.contains_key("L1 > L2 > Roof"), "{names:?}");
    assert!(
        !names
            .iter()
            .any(|n| n.starts_with("A1") || n.contains("M4") || n.ends_with("Basement")),
        "nothing of a refused path is written: {names:?}"
    );
}

// Homes.

/// A home's resident comes in by email, a contact's as much as a member's; an
/// address nobody here has, or a resident of an office, is the row's error.
#[test]
fn a_resident_column_says_whose_home_it_is() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let person = common::insert_contact(
        &mut f.pool.get().expect("conn"),
        f.ws.workspace_id,
        "Sam Resident",
        Some("sam.resident@example.test"),
    );
    let text = file(&[
        &[
            ("name", "Sam's flat"),
            ("residential", "yes"),
            ("resident", "Sam.Resident@example.test"),
        ],
        &[
            ("name", "Other flat"),
            ("residential", "yes"),
            ("resident", "nobody@example.test"),
        ],
        &[("name", "Depot"), ("resident", "sam.resident@example.test")],
    ]);
    let ctx = common::import_ctx();
    let (_, rows) = check(&f, &text, &ctx);
    assert_eq!(
        errors_of(&rows),
        vec![
            (
                3,
                Some("resident".into()),
                "no one here has the email 'nobody@example.test'; add them in People first".into()
            ),
            (
                4,
                Some("resident".into()),
                "only a home has a resident; set residential to yes".into()
            ),
        ]
    );
    commit(&f, &text, &ctx);
    let home = site_named(&f, "Sam's flat").expect("home");
    assert_eq!(home.origin_person_uuid, Some(person));

    // The same row again changes nothing.
    let again = file(&[&[
        ("name", "Sam's flat"),
        ("residential", "yes"),
        ("resident", "sam.resident@example.test"),
    ]]);
    let (_, rows) = check(&f, &again, &ctx);
    assert_eq!(outcomes(&rows), vec![(2, RowOutcome::Unchanged)]);
}

#[test]
fn a_home_imports_with_its_address_kept_out_of_sync_and_the_audit_log() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let text = file(&[&[
        ("name", "Sam's flat"),
        ("street", "9 Quiet Lane"),
        ("city", "Brunswick"),
        ("residential", "yes"),
        ("latitude", "-37.7701"),
        ("longitude", "144.9612"),
        ("location", "Study"),
    ]]);
    let ctx = common::import_ctx();
    let (summary, rows) = check(&f, &text, &ctx);
    assert_eq!(summary.would_create, 1, "{:?}", errors_of(&rows));
    commit(&f, &text, &ctx);

    let home = site_named(&f, "Sam's flat").expect("home");
    assert!(home.residential);
    assert_eq!(home.street.as_deref(), Some("9 Quiet Lane"));
    assert_eq!(
        (
            home.latitude,
            home.longitude,
            home.geocode_source.as_deref()
        ),
        (Some(-37.7701), Some(144.9612), Some("manual"))
    );

    #[derive(QueryableByName)]
    struct Text {
        #[diesel(sql_type = diesel::sql_types::Text)]
        t: String,
    }
    let sync: Vec<Text> = in_ws(&f, |c| {
        diesel::sql_query(
            "SELECT data::text AS t FROM sync_actions \
             WHERE aggregate IN ('site', 'site_location') AND actor_ref = $1",
        )
        .bind::<diesel::sql_types::Text, _>(format!("import:{}", ctx.job_id))
        .load(c)
    });
    assert!(sync.len() >= 3, "made, pinned, and its study");
    let audit: Vec<Text> = in_ws(&f, |c| {
        diesel::sql_query(
            "SELECT coalesce(before_jsonb::text, '') || coalesce(after_jsonb::text, '') AS t \
             FROM audit_log WHERE table_name IN ('sites', 'site_locations')",
        )
        .load(c)
    });
    assert!(!audit.is_empty());
    for row in sync.iter().chain(&audit) {
        for secret in ["Quiet Lane", "Brunswick", "-37.7701", "144.9612"] {
            assert!(!row.t.contains(secret), "{secret} in {}", row.t);
        }
    }

    // Again: unchanged, the pin included. Then it's a business after all.
    let (again, _) = check(&f, &text, &ctx);
    assert_eq!(again.unchanged, 1, "{again:?}");
    let business = file(&[&[("name", "Sam's flat"), ("residential", "No")]]);
    let (summary, rows) = check(&f, &business, &ctx);
    assert_eq!(summary.would_update, 1);
    let change = &rows[0].fields_written["residential"];
    assert_eq!(
        (change.before.as_deref(), change.after.as_deref()),
        (Some("yes"), Some("no"))
    );
    commit(&f, &business, &ctx);
    assert!(
        !site_named(&f, "Sam's flat")
            .expect("still there")
            .residential
    );
}

// The export.

#[test]
fn the_sites_export_reads_back_as_unchanged() {
    let db = common::TestDb::new();
    let f = seed(&db);
    in_ws(&f, |c| {
        let staff = PlaceReader::Staff;
        sites::set_pin(c, &staff, f.hq, -33.8688, 151.2093).map_err(place_err)?;
        sites::update(
            c,
            &staff,
            f.hq,
            SiteEdit {
                notes: Some(Some("Badge in at reception, then \"lift 2\"".into())),
                time_zone: Some(Some("Australia/Sydney".into())),
                ..Default::default()
            },
        )
        .map_err(place_err)?;
        Ok(())
    });
    let exported = in_ws(&f, |c| {
        let all = sites::export_rows(c, &PlaceReader::Staff)?;
        Ok(
            String::from_utf8(backend::services::places::export::csv(&all).expect("csv"))
                .expect("utf-8"),
        )
    });
    let (summary, rows) = check(&f, &exported, &common::import_ctx());
    assert_eq!(errors_of(&rows), vec![]);
    assert_eq!(
        (
            summary.would_create,
            summary.would_update,
            summary.unchanged
        ),
        (0, 0, 3),
        "{:?}",
        outcomes(&rows)
    );
}

// Clients.

/// Acme Freight (code ACME) with a Head office of its own beside the
/// workspace's, Bolt Electrical (BOLT), and Kestrel Studios, archived.
/// Answers (acme, bolt, Acme's Head office).
fn seed_clients(f: &Fixture) -> (i32, i32, i32) {
    in_ws(f, |c| {
        let staff = PlaceReader::Staff;
        let client = |c: &mut DbConnection, name: &str, code: &str| {
            clients::create(
                c,
                &staff,
                ClientInput {
                    name: name.into(),
                    code: Some(code.into()),
                    ..Default::default()
                },
            )
            .map(|x| x.id)
            .map_err(place_err)
        };
        let acme = client(c, "Acme Freight", "ACME")?;
        let bolt = client(c, "Bolt Electrical", "BOLT")?;
        let kestrel = client(c, "Kestrel Studios", "KES")?;
        clients::archive(c, &staff, kestrel).map_err(place_err)?;
        let acme_hq = sites::create(
            c,
            &staff,
            SiteInput {
                name: "Head office".into(),
                street: Some("5 Wharf Rd".into()),
                client_id: Some(acme),
                ..Default::default()
            },
        )
        .map(|s| s.id)
        .map_err(place_err)?;
        Ok((acme, bolt, acme_hq))
    })
}

#[test]
fn a_client_column_finds_each_clients_sites_and_gives_a_new_site_its_client() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (acme, bolt, acme_hq) = seed_clients(&f);
    let text = file(&[
        // Acme's Head office, by its client's code: a new street.
        &[
            ("name", "Head office"),
            ("client", "acme"),
            ("street", "9 Dock Rd"),
        ],
        // The workspace's own Head office, the cell blank: as it is.
        &[("name", "Head office"), ("street", "1 Example St")],
        // A new site of Bolt's, with a location.
        &[
            ("name", "Depot"),
            ("client", "Bolt Electrical"),
            ("location", "Bay 1"),
        ],
        // The annex, by its code, becomes Bolt's.
        &[("code", "ANX"), ("client", "BOLT")],
        // No such client.
        &[("name", "Warehouse"), ("client", "Nobody Pty Ltd")],
        // An archived client takes no site.
        &[("name", "Studio"), ("client", "Kestrel Studios")],
        // Bolt's new Depot, found by its name under its client, takes a code.
        &[
            ("name", "Depot"),
            ("client", "Bolt Electrical"),
            ("code", "DEP"),
        ],
    ]);
    let ctx = common::import_ctx();
    let (_, rows) = check(&f, &text, &ctx);
    assert_eq!(
        errors_of(&rows),
        vec![
            (
                6,
                Some("client".into()),
                "no client is named 'Nobody Pty Ltd'; add it in Clients first".into()
            ),
            (
                7,
                Some("client".into()),
                "the client 'Kestrel Studios' is archived; restore it in Clients first".into()
            ),
        ]
    );
    assert_eq!(
        outcomes(&rows),
        vec![
            (2, RowOutcome::Update),
            (3, RowOutcome::Unchanged),
            (4, RowOutcome::Create),
            (5, RowOutcome::Update),
            (6, RowOutcome::Skipped),
            (7, RowOutcome::Skipped),
            (8, RowOutcome::Update),
        ]
    );
    assert_eq!(
        rows[3]
            .fields_written
            .get("client")
            .map(|c| c.after.clone()),
        Some(Some("Bolt Electrical".to_string())),
        "the change names the client"
    );

    commit(&f, &text, &ctx);
    let (sites_now, _) = places(&f);
    let by_id = |id: i32| {
        sites_now
            .iter()
            .find(|s| s.id == id)
            .cloned()
            .expect("site")
    };
    assert_eq!(by_id(acme_hq).street.as_deref(), Some("9 Dock Rd"));
    assert_eq!(by_id(acme_hq).client_id, Some(acme));
    assert_eq!(
        by_id(f.hq).client_id,
        None,
        "the workspace's own stays its own"
    );
    assert_eq!(by_id(f.hq).street.as_deref(), Some("1 Example St"));
    let depot = sites_now
        .iter()
        .find(|s| s.name == "Depot")
        .cloned()
        .expect("the depot is made");
    assert_eq!(depot.client_id, Some(bolt));
    assert_eq!(depot.code.as_deref(), Some("DEP"));
    assert!(paths(&f, depot.id).contains_key("Bay 1"));
    let annex = site_named(&f, "Annex").expect("annex");
    assert_eq!(
        annex.client_id,
        Some(bolt),
        "a client is changed by its code"
    );
    assert!(site_named(&f, "Warehouse").is_none());

    // The export names each site's client, and reads back as unchanged.
    let exported = in_ws(&f, |c| {
        let all = sites::export_rows(c, &PlaceReader::Staff)?;
        Ok(
            String::from_utf8(backend::services::places::export::csv(&all).expect("csv"))
                .expect("utf-8"),
        )
    });
    let header: Vec<&str> = exported
        .lines()
        .next()
        .expect("header")
        .split(',')
        .collect();
    assert_eq!(&header[..3], &["name", "code", "client"]);
    assert!(
        exported
            .lines()
            .any(|l| l.starts_with("Depot,DEP,Bolt Electrical,")),
        "{exported}"
    );
    let (summary, rows) = check(&f, &exported, &ctx);
    assert_eq!(errors_of(&rows), vec![]);
    assert_eq!(
        (summary.would_create, summary.would_update),
        (0, 0),
        "{:?}",
        outcomes(&rows)
    );
}

// Who may import.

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
            .set_json(json!({ "name": "sites", "user_uuid": user, "scopes": scopes }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body: Value = http_test::read_body_json(resp).await;
    body["token"].as_str().expect("token").to_string()
}

/// An upload of `body` as a sites file with `token`, through the real auth
/// middleware, which holds a narrowed token to its scopes.
async fn upload_with_token(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    token: &str,
    body: &str,
) -> (StatusCode, String) {
    let workspace = workspace_context(ws);
    let search_dir = tempfile::tempdir().expect("search dir");
    let search =
        std::sync::Arc::new(SearchService::new(search_dir.path(), pool).expect("init search"));
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(search))
            .app_data(web::Data::new(common::test_storage()))
            .wrap(actix_web::middleware::from_fn(
                backend::middleware::dual_auth_middleware,
            ))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::imports::config)),
    )
    .await;
    let req = crate::imports_assets::upload_request_for("sites", "sites.csv", body.as_bytes())
        .insert_header(("Authorization", format!("Bearer {token}")));
    match http_test::try_call_service(&app, req.to_request()).await {
        Ok(resp) => {
            let status = resp.status();
            let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
            (status, raw)
        }
        Err(e) => (e.as_response_error().status_code(), String::new()),
    }
}

/// Only a workspace admin imports sites: a requester is refused, and so is a
/// token without the admin scope, places scope or not. An admin's upload,
/// check and commit land the sites, with the values Match values read
/// (a status spelled "Open", a "Y") written as the site takes them.
#[actix_web::test]
async fn only_an_admin_or_an_admin_token_imports_sites() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let text = file(&[&[
        ("name", "Token studio"),
        ("status", "Open"),
        ("residential", "Y"),
        ("latitude", "-27.4705"),
        ("longitude", "153.026"),
        ("location", "Booth 1"),
    ]]);

    let (status, body) = call_import_route(
        &f.pool,
        &f.ws,
        f.ws.member_uuid,
        crate::imports_assets::upload_request_for("sites", "sites.csv", text.as_bytes()),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{}", body_json(&body));
    let (status, _) = call_import_route(
        &f.pool,
        &f.ws,
        f.ws.member_uuid,
        http_test::TestRequest::get().uri("/api/admin/import/template/sites"),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let pool = db.runtime_pool(4);
    for scopes in [&["places:write"][..], &["places:write", "assets:write"]] {
        let token = mint(&pool, &f.ws, f.ws.admin_uuid, scopes).await;
        let (status, body) = upload_with_token(&pool, &f.ws, &token, &text).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{scopes:?}: {body}");
    }
    let admin_token = mint(&pool, &f.ws, f.ws.admin_uuid, &["admin"]).await;
    let (status, body) = upload_with_token(&pool, &f.ws, &admin_token, &text).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        site_named(&f, "Token studio").is_none(),
        "an upload writes nothing"
    );

    // The admin's own import, through every step.
    let (status, body) = call_import_route(
        &f.pool,
        &f.ws,
        f.ws.admin_uuid,
        crate::imports_assets::upload_request_for("sites", "sites.csv", text.as_bytes()),
    )
    .await;
    let job = body_json(&body);
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["job_type"], "sites", "{job}");
    let id = job["id"].as_str().expect("job id").to_string();
    let suggested: Vec<String> = job["suggested_mapping"]
        .as_array()
        .map(|s| {
            s.iter()
                .filter_map(|x| x["field"].as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    assert!(suggested.contains(&"location".to_string()), "{job}");
    let column_mapping: serde_json::Map<String, Value> = imports::sites::HEADERS
        .iter()
        .enumerate()
        .map(|(i, h)| (h.to_string(), i.into()))
        .collect();
    let (status, body) = call_import_route(
        &f.pool,
        &f.ws,
        f.ws.admin_uuid,
        crate::imports_assets::mapping_request(&id, json!({ "mapping": column_mapping })),
    )
    .await;
    let job = body_json(&body);
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "dry_run_done", "{job}");
    assert_eq!(job["summary"]["would_create"], 1, "{job}");
    // The reads the steps and the hub make for a sites job.
    for uri in [
        format!("/api/admin/import/{id}/values"),
        "/api/admin/import/fields?type=sites".to_string(),
        "/api/admin/import/answers?type=sites".to_string(),
        "/api/admin/import/template/sites".to_string(),
        "/api/admin/import/template/sites?format=xlsx".to_string(),
    ] {
        let (status, body) = call_import_route(
            &f.pool,
            &f.ws,
            f.ws.admin_uuid,
            http_test::TestRequest::get().uri(&uri),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "GET {uri}: {}", body_json(&body));
    }
    let (status, body) = call_import_route(
        &f.pool,
        &f.ws,
        f.ws.admin_uuid,
        http_test::TestRequest::post().uri(&format!("/api/admin/import/{id}/commit")),
    )
    .await;
    let job = body_json(&body);
    assert_eq!(status, StatusCode::OK, "{job}");
    assert_eq!(job["status"], "done", "{job}");
    let made = site_named(&f, "Token studio").expect("committed");
    assert_eq!(made.created_by, Some(f.ws.admin_uuid));
    assert_eq!(made.status, "active", "Open reads as active");
    assert!(made.residential, "Y reads as yes");
    assert_eq!(
        (made.latitude, made.longitude),
        (Some(-27.4705), Some(153.026))
    );
    assert!(paths(&f, made.id).contains_key("Booth 1"));
}

// The asset import's place columns.

#[test]
fn the_asset_import_takes_a_whole_place_path_in_a_site_column() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let header =
        "name,kind,asset_tag,serial_number,manufacturer,model,location,notes,quantity,unit,\
                  low_stock_threshold,asset:site,asset:site_location,asset:usual_site,\
                  asset:usual_site_location";
    let text = format!(
        "{header}\n\
         Cam W,device,WP-1,,,,,,,,,Head office › Level 2,,HQ > Store room,\n\
         Cam X,device,WP-2,,,,,,,,,HQ,Level 2,Head office,Store room\n\
         Cam Y,device,WP-3,,,,,,,,,Head office > Nowhere,,,\n\
         Cam Z,device,WP-4,,,,,,,,,Head office > Level 2,Store room,,\n"
    );
    let parsed = csv_parser::parse_bytes(text.as_bytes()).expect("parse");
    let ctx = common::import_ctx();
    let (summary, rows) = in_ws(&f, |c| imports::check(c, ImportType::Assets, &parsed, &ctx));
    let errors = errors_of(&rows);
    assert_eq!(summary.would_create, 2, "{errors:#?}");
    assert!(
        errors.iter().any(|(r, c, m)| *r == 4
            && c.as_deref() == Some("asset:site")
            && m.contains("Head office has no location 'Nowhere'")),
        "{errors:#?}"
    );
    // A path in the site column with a location of its own names no site.
    assert!(
        errors.iter().any(|(r, c, m)| *r == 5
            && c.as_deref() == Some("asset:site")
            && m.contains("no site has the code or name 'Head office > Level 2'")),
        "{errors:#?}"
    );
    in_ws(&f, |c| {
        imports::commit(c, ImportType::Assets, &parsed, &ctx)
            .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e}").into()))
    });
    let placed = |tag: &str| -> (Option<i32>, Option<i32>, Option<i32>, Option<i32>) {
        in_ws(&f, |c| {
            use backend::schema::assets::dsl as a;
            a::assets
                .filter(a::asset_tag.eq(tag))
                .select((
                    a::site_id,
                    a::location_id,
                    a::home_site_id,
                    a::home_location_id,
                ))
                .first(c)
        })
    };
    let expected = (Some(f.hq), Some(f.level2), Some(f.hq), Some(f.store));
    assert_eq!(placed("WP-1"), expected);
    assert_eq!(placed("WP-2"), expected);
}
