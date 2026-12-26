//! The places tables hold their own rules: a location's depth follows its
//! parent and a move carries everything inside it, a person's work place
//! keeps its location inside its site, each workspace sees only its own
//! places, and the audit log records that an address changed, never what it
//! says.

use diesel::prelude::*;
use diesel::sql_types::{Integer, Nullable, Text};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::repository::places::locations::{self, LocationEdit, LocationInput};
use backend::repository::places::sites::{self, SiteEdit, SiteFilter, SiteInput};
use backend::repository::places::{PlaceError, PlaceReader};
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool};

const REF: &str = "test:places_tree";

fn in_ws<T>(
    pool: &TestPool,
    ws: i32,
    op: impl FnOnce(&mut DbConnection) -> Result<T, PlaceError>,
) -> Result<T, PlaceError> {
    let mut out = None;
    let ran = run_in_workspace(pool, REF, ws, |c| {
        out = Some(op(c));
        Ok(())
    });
    ran.expect("run in the workspace");
    out.expect("ran")
}

fn site(pool: &TestPool, ws: i32, name: &str) -> i32 {
    in_ws(pool, ws, |c| {
        sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: name.into(),
                street: Some("14 Church St".into()),
                ..Default::default()
            },
        )
    })
    .expect("a site")
    .id
}

fn location(pool: &TestPool, ws: i32, site_id: i32, parent: Option<i32>, name: &str) -> i32 {
    in_ws(pool, ws, |c| {
        locations::create(
            c,
            &PlaceReader::Staff,
            site_id,
            LocationInput {
                parent_id: parent,
                name: name.into(),
                ..Default::default()
            },
        )
    })
    .expect("a location")
    .id
}

fn depths(pool: &TestPool, ws: i32, site_id: i32) -> Vec<(String, i16)> {
    in_ws(pool, ws, |c| {
        locations::tree(c, &PlaceReader::Staff, site_id, false)
    })
    .expect("tree")
    .into_iter()
    .map(|l| (l.name, l.depth))
    .collect()
}

#[test]
fn a_move_carries_the_locations_inside_and_depth_stays_within_eight() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn"))
        .a
        .workspace_id;
    let s = site(&pool, ws, "Campus");
    let a = location(&pool, ws, s, None, "A");
    let b = location(&pool, ws, s, Some(a), "B");
    let c = location(&pool, ws, s, Some(b), "C");
    let d = location(&pool, ws, s, None, "D");

    // B and C move under D, and down one level each.
    let e = location(&pool, ws, s, Some(d), "E");
    in_ws(&pool, ws, |conn| {
        locations::update(
            conn,
            &PlaceReader::Staff,
            b,
            LocationEdit {
                parent_id: Some(Some(e)),
                ..Default::default()
            },
        )
    })
    .expect("move B under E");
    assert_eq!(
        depths(&pool, ws, s),
        [
            ("A".to_string(), 1),
            ("D".to_string(), 1),
            ("E".to_string(), 2),
            ("B".to_string(), 3),
            ("C".to_string(), 4),
        ]
    );

    // A chain under C reaches the eighth level; one more is refused, and so
    // is a move that would push the chain's end past it.
    let mut last = c;
    for name in ["L5", "L6", "L7", "L8"] {
        last = location(&pool, ws, s, Some(last), name);
    }
    let refused = in_ws(&pool, ws, |conn| {
        locations::create(
            conn,
            &PlaceReader::Staff,
            s,
            LocationInput {
                parent_id: Some(last),
                name: "L9".into(),
                ..Default::default()
            },
        )
    });
    assert!(matches!(refused, Err(PlaceError::TooDeep)), "{refused:?}");
    let f = location(&pool, ws, s, Some(a), "F");
    let refused = in_ws(&pool, ws, |conn| {
        locations::update(
            conn,
            &PlaceReader::Staff,
            d,
            LocationEdit {
                parent_id: Some(Some(f)),
                ..Default::default()
            },
        )
    });
    assert!(matches!(refused, Err(PlaceError::TooDeep)), "{refused:?}");

    // Back to the top: everything inside comes up with it.
    in_ws(&pool, ws, |conn| {
        locations::update(
            conn,
            &PlaceReader::Staff,
            b,
            LocationEdit {
                parent_id: Some(None),
                ..Default::default()
            },
        )
    })
    .expect("move B to the top");
    let tree = depths(&pool, ws, s);
    assert!(tree.contains(&("B".to_string(), 1)), "{tree:?}");
    assert!(tree.contains(&("C".to_string(), 2)), "{tree:?}");
    assert!(tree.contains(&("L8".to_string(), 6)), "{tree:?}");
}

#[derive(QueryableByName, Debug, PartialEq)]
struct WorksAt {
    #[diesel(sql_type = Nullable<Integer>)]
    site_id: Option<i32>,
    #[diesel(sql_type = Nullable<Integer>)]
    location_id: Option<i32>,
}

fn works_at(pool: &TestPool, ws: i32, person: Uuid) -> WorksAt {
    run_in_workspace(pool, REF, ws, |c| {
        diesel::sql_query(
            "SELECT site_id, location_id FROM user_profiles \
             WHERE workspace_id = $1 AND user_uuid = $2",
        )
        .bind::<Integer, _>(ws)
        .bind::<diesel::sql_types::Uuid, _>(person)
        .get_result(c)
    })
    .expect("profile")
}

fn set_works_at(
    pool: &TestPool,
    ws: i32,
    person: Uuid,
    site_id: i32,
    location_id: Option<i32>,
) -> bool {
    run_in_workspace(pool, REF, ws, |c| {
        diesel::sql_query(
            "INSERT INTO user_profiles (workspace_id, user_uuid, site_id, location_id) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (workspace_id, user_uuid) \
             DO UPDATE SET site_id = EXCLUDED.site_id, location_id = EXCLUDED.location_id",
        )
        .bind::<Integer, _>(ws)
        .bind::<diesel::sql_types::Uuid, _>(person)
        .bind::<Integer, _>(site_id)
        .bind::<Nullable<Integer>, _>(location_id)
        .execute(c)
    })
    .is_ok()
}

#[test]
fn where_someone_works_keeps_its_location_inside_its_site() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = seeded.a.workspace_id;
    let person = seeded.a.member_uuid;
    let office = site(&pool, ws, "Office");
    let depot = site(&pool, ws, "Depot");
    let floor = location(&pool, ws, office, None, "Level 2");
    let desk = location(&pool, ws, office, Some(floor), "Desk 4");
    let bay = location(&pool, ws, depot, None, "Bay 1");

    assert!(
        set_works_at(&pool, ws, person, office, Some(desk)),
        "works at the office"
    );
    assert_eq!(
        works_at(&pool, ws, person),
        WorksAt {
            site_id: Some(office),
            location_id: Some(desk)
        }
    );
    assert!(
        !set_works_at(&pool, ws, person, office, Some(bay)),
        "a location of another site"
    );

    // Deleting the floor takes the desk, and the profile keeps its site.
    in_ws(&pool, ws, |c| {
        locations::delete(c, &PlaceReader::Staff, floor)
    })
    .expect("delete");
    assert_eq!(
        works_at(&pool, ws, person),
        WorksAt {
            site_id: Some(office),
            location_id: None
        }
    );

    // A site gone by a hard delete (the archive's Remove, a workspace purge)
    // clears both.
    assert!(
        set_works_at(&pool, ws, person, depot, Some(bay)),
        "works at the depot"
    );
    run_in_workspace(&pool, REF, ws, |c| {
        diesel::sql_query("DELETE FROM sites WHERE id = $1")
            .bind::<Integer, _>(depot)
            .execute(c)
    })
    .expect("delete the depot");
    assert_eq!(
        works_at(&pool, ws, person),
        WorksAt {
            site_id: None,
            location_id: None
        }
    );
}

#[test]
fn each_workspace_sees_only_its_own_places() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let (a, b) = (seeded.a.workspace_id, seeded.b.workspace_id);
    let mine = site(&pool, a, "Head office");
    site(&pool, b, "Head office");

    let names = |ws: i32| -> Vec<i32> {
        in_ws(&pool, ws, |c| {
            Ok(sites::list(c, &PlaceReader::Staff, &SiteFilter::default())?
                .sites
                .into_iter()
                .map(|s| s.id)
                .collect())
        })
        .expect("list")
    };
    assert_eq!(names(a), [mine]);
    assert_eq!(names(b).len(), 1);
    assert_ne!(names(b), [mine]);
    let from_b = in_ws(&pool, b, |c| Ok(sites::get(c, &PlaceReader::Staff, mine)?)).expect("get");
    assert!(from_b.is_none(), "another workspace's site is not found");
    let edit = in_ws(&pool, b, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            mine,
            SiteEdit {
                name: Some("Taken".into()),
                ..Default::default()
            },
        )
    });
    assert!(matches!(edit, Err(PlaceError::NotFound)), "{edit:?}");
}

/// A requester reads the workspace's own sites, and the locations inside
/// them, only while it has no clients (decision A8), never the export, and
/// writes no place either way.
#[test]
fn a_requester_reader_reads_the_workspaces_own_places_until_it_has_clients_and_writes_none() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = seeded.a.workspace_id;
    let s = site(&pool, ws, "Head office");
    let l = location(&pool, ws, s, None, "Level 1");
    let requester = PlaceReader::for_person(seeded.a.member_uuid, false);

    let reads = || {
        in_ws(&pool, ws, |c| {
            Ok((
                sites::list(c, &requester, &SiteFilter::default())?
                    .sites
                    .len(),
                sites::get(c, &requester, s)?.is_some(),
                locations::get(c, &requester, l)?.is_some(),
                sites::has_sites(c, &requester)?,
                sites::snapshot_rows(c, &requester)?.len(),
                locations::snapshot_rows(c, &requester)?.len(),
                sites::export_rows(c, &requester)?.len(),
            ))
        })
        .expect("reads")
    };
    assert_eq!(reads(), (1, true, true, true, 1, 1, 0), "no clients yet");
    for refused in [
        in_ws(&pool, ws, |c| {
            sites::create(
                c,
                &requester,
                SiteInput {
                    name: "Mine".into(),
                    ..Default::default()
                },
            )
            .map(|_| ())
        }),
        in_ws(&pool, ws, |c| sites::archive(c, &requester, s).map(|_| ())),
        in_ws(&pool, ws, |c| {
            locations::delete(c, &requester, l).map(|_| ())
        }),
    ] {
        assert!(matches!(refused, Err(PlaceError::NotFound)), "{refused:?}");
    }

    in_ws(&pool, ws, |c| {
        common::serve_a_client(c);
        Ok(())
    })
    .expect("a client");
    assert_eq!(
        reads(),
        (0, false, false, false, 0, 0, 0),
        "a client exists"
    );
    let tree = in_ws(&pool, ws, |c| {
        locations::tree(c, &requester, s, true).map(|_| ())
    });
    assert!(matches!(tree, Err(PlaceError::NotFound)), "{tree:?}");
}

#[derive(QueryableByName)]
struct Audited {
    #[diesel(sql_type = Text)]
    after: String,
}

#[test]
fn the_audit_log_records_that_an_address_changed_not_what_it_says() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn"))
        .a
        .workspace_id;
    let s = site(&pool, ws, "Head office");
    in_ws(&pool, ws, |c| {
        sites::set_pin(c, &PlaceReader::Staff, s, -37.8231, 144.9961)?;
        sites::update(
            c,
            &PlaceReader::Staff,
            s,
            SiteEdit {
                street: Some(Some("99 Swan St".into())),
                ..Default::default()
            },
        )
    })
    .expect("pin and move");
    let rows: Vec<Audited> = run_in_workspace(&pool, REF, ws, |c| {
        diesel::sql_query(
            "SELECT coalesce(before_jsonb::text, '') || coalesce(after_jsonb::text, '') AS after \
             FROM audit_log WHERE table_name = 'sites' ORDER BY id",
        )
        .load(c)
    })
    .expect("audit rows");
    assert!(rows.len() >= 3, "{} audit rows", rows.len());
    for row in &rows {
        for secret in ["Church", "Swan", "-37.8231", "144.9961"] {
            assert!(
                !row.after.contains(secret),
                "audit names {secret}: {}",
                row.after
            );
        }
    }
    assert!(
        rows.iter()
            .any(|r| r.after.contains("\"street_changed\": true")),
        "the audit says the street changed"
    );
}

fn site_row(pool: &TestPool, ws: i32, id: i32) -> backend::models::Site {
    in_ws(pool, ws, |c| Ok(sites::get(c, &PlaceReader::Staff, id)?))
        .expect("read")
        .expect("the site")
}

fn edit_street(pool: &TestPool, ws: i32, id: i32, street: &str) {
    in_ws(pool, ws, |c| {
        sites::update(
            c,
            &PlaceReader::Staff,
            id,
            SiteEdit {
                street: Some(Some(street.into())),
                ..Default::default()
            },
        )
    })
    .expect("edit the street");
}

fn record(
    pool: &TestPool,
    ws: i32,
    id: i32,
    hash: &str,
    answer: sites::GeocodeAnswer,
) -> Option<backend::models::Site> {
    in_ws(pool, ws, |c| {
        sites::record_geocode(c, &PlaceReader::Staff, id, hash, answer)
    })
    .expect("record")
}

fn house(latitude: f64) -> sites::GeocodeAnswer {
    sites::GeocodeAnswer::Pin {
        latitude,
        longitude: 144.99,
        precision: "house",
        source: "Test G-NAF".into(),
        place_confirmed: true,
    }
}

/// The address hash is the shared normaliser's: writing an address the same
/// way twice changes nothing, and a new address drops the pin, a hand-set
/// one included. The geocoder's answer is kept only for the address it was
/// asked about, never over a pin set by hand, and once per address.
#[test]
fn the_address_hash_decides_when_a_pin_moves_on() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn"))
        .a
        .workspace_id;
    let s = site(&pool, ws, "Head office");
    let first = site_row(&pool, ws, s);
    let hash = first.address_hash.clone().expect("an address has a hash");
    assert!(hash.starts_with("v1:"), "{hash}");

    let placed = record(&pool, ws, s, &hash, house(-37.82)).expect("placed");
    assert_eq!(placed.latitude, Some(-37.82));
    assert_eq!(placed.precision(), Some("house"));
    assert_eq!(placed.geocoded_hash.as_deref(), Some(hash.as_str()));
    assert!(
        record(&pool, ws, s, &hash, house(-37.9)).is_none(),
        "answered once per address"
    );

    // The same address written differently keeps the pin.
    edit_street(&pool, ws, s, "  14 CHURCH STREET ");
    let same = site_row(&pool, ws, s);
    assert_eq!(same.address_hash.as_deref(), Some(hash.as_str()));
    assert_eq!(same.latitude, Some(-37.82));

    // A new address drops it, and an answer about the old one is stale.
    edit_street(&pool, ws, s, "99 Swan St");
    let moved = site_row(&pool, ws, s);
    let new_hash = moved.address_hash.clone().expect("hash");
    assert_ne!(new_hash, hash);
    assert_eq!((moved.latitude, moved.geocoded_hash.clone()), (None, None));
    assert!(
        record(&pool, ws, s, &hash, house(-37.82)).is_none(),
        "stale"
    );

    // Nothing found is remembered for this address without a pin, until the
    // pin is cleared.
    let tried = record(&pool, ws, s, &new_hash, sites::GeocodeAnswer::NothingFound).expect("tried");
    assert_eq!(tried.latitude, None);
    assert_eq!(tried.geocoded_hash.as_deref(), Some(new_hash.as_str()));
    let cleared = in_ws(&pool, ws, |c| sites::clear_pin(c, &PlaceReader::Staff, s)).expect("clear");
    assert_eq!(cleared.geocoded_hash, None);

    // A pin set by hand wins over the geocoder, and a new address drops it.
    in_ws(&pool, ws, |c| {
        sites::set_pin(c, &PlaceReader::Staff, s, -37.81, 144.98)
    })
    .expect("pin by hand");
    assert!(record(&pool, ws, s, &new_hash, house(-37.7)).is_none());
    assert_eq!(site_row(&pool, ws, s).precision(), Some("manual"));
    edit_street(&pool, ws, s, "1 Bridge Rd");
    assert_eq!(site_row(&pool, ws, s).latitude, None);

    // A site with no fixed address has no hash.
    let van = in_ws(&pool, ws, |c| {
        sites::create(
            c,
            &PlaceReader::Staff,
            SiteInput {
                name: "Van 3".into(),
                ..Default::default()
            },
        )
    })
    .expect("a van");
    assert_eq!(van.address_hash, None);
}
