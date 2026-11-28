//! The saved-view backfill (`2026-11-28-100000_saved_view_builtin_references`)
//! rewrites saved copies of a built-in view to the built-in's current filter
//! and stamps `base_view`, leaves every other view alone, and changes nothing
//! when run again.

use diesel::sql_types::{Integer, Jsonb, Text, Uuid as SqlUuid};
use diesel::{QueryableByName, RunQueryDsl};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common;

#[derive(QueryableByName)]
struct Stored {
    #[diesel(sql_type = Jsonb)]
    filter: Value,
}

const UP: &str =
    include_str!("../../migrations/2026-11-28-100000_saved_view_builtin_references/up.sql");

fn insert(
    conn: &mut common::TestPooledConn,
    workspace_id: i32,
    owner: Uuid,
    dataset: &str,
    shape: &str,
    filter: Value,
) -> Uuid {
    #[derive(QueryableByName)]
    struct Id {
        #[diesel(sql_type = SqlUuid)]
        uuid: Uuid,
    }
    diesel::sql_query(
        "INSERT INTO saved_views (workspace_id, scope, scope_id, name, shape, filter, created_by, dataset) \
         VALUES ($1, 'private', $2, 'v', jsonb_build_object('type', $3::text), $4, $5, $6) RETURNING uuid",
    )
    .bind::<Integer, _>(workspace_id)
    .bind::<Text, _>(owner.to_string())
    .bind::<Text, _>(shape)
    .bind::<Jsonb, _>(filter)
    .bind::<SqlUuid, _>(owner)
    .bind::<Text, _>(dataset)
    .get_result::<Id>(conn)
    .expect("insert saved view")
    .uuid
}

fn filter_of(conn: &mut common::TestPooledConn, uuid: Uuid) -> Value {
    diesel::sql_query("SELECT filter FROM saved_views WHERE uuid = $1")
        .bind::<SqlUuid, _>(uuid)
        .get_result::<Stored>(conn)
        .expect("read saved view")
        .filter
}

fn active(categories: &[&str]) -> Value {
    json!({ "combinator": "AND", "children": [
        { "field": "workflow_state.category", "op": "not_in", "value": categories }
    ]})
}

#[test]
fn saved_copies_of_built_ins_follow_the_built_in_and_nothing_else_moves() {
    let db = common::TestDb::new();
    let mut conn = db.conn();
    let seeded = common::seed_two_workspaces(&mut conn);
    let ws = &seeded.a;
    let scope = json!({ "project_ids": "all", "cycle_ids": "all", "group_ids": "all", "include_archived": false });
    let nothing = json!({ "combinator": "AND", "children": [] });

    let old_mine = insert(
        &mut conn,
        ws.workspace_id,
        ws.admin_uuid,
        "tickets",
        "list",
        json!({ "predicate": nothing, "quick_filters": ["mine"], "scope": scope }),
    );
    let old_active = insert(
        &mut conn,
        ws.workspace_id,
        ws.admin_uuid,
        "tickets",
        "list",
        json!({ "predicate": active(&["done", "cancelled"]), "quick_filters": [], "scope": scope }),
    );
    let old_calendar = insert(
        &mut conn,
        ws.workspace_id,
        ws.admin_uuid,
        "tickets",
        "calendar",
        json!({ "predicate": nothing, "quick_filters": [], "scope": scope }),
    );
    let own = json!({ "predicate": { "combinator": "AND", "children": [
        { "field": "priority", "op": "eq", "value": "high" }
    ]}, "quick_filters": [], "scope": scope });
    let own_view = insert(
        &mut conn,
        ws.workspace_id,
        ws.admin_uuid,
        "tickets",
        "list",
        own.clone(),
    );
    let searched =
        json!({ "predicate": nothing, "quick_filters": [], "scope": scope, "text_query": "vpn" });
    let searched_view = insert(
        &mut conn,
        ws.workspace_id,
        ws.admin_uuid,
        "tickets",
        "list",
        searched.clone(),
    );
    let assets = json!({ "predicate": nothing, "quick_filters": [] });
    let asset_view = insert(
        &mut conn,
        ws.workspace_id,
        ws.admin_uuid,
        "assets",
        "list",
        assets.clone(),
    );

    diesel::sql_query(UP)
        .execute(&mut conn)
        .expect("run the backfill");

    let mine = filter_of(&mut conn, old_mine);
    assert_eq!(mine["base_view"], "my-open");
    assert_eq!(mine["predicate"], active(&["done", "cancelled", "merged"]));
    assert_eq!(mine["quick_filters"], json!(["mine"]));
    assert_eq!(mine["scope"], scope, "the rest of the filter is kept");
    let all_active = filter_of(&mut conn, old_active);
    assert_eq!(all_active["base_view"], "all-active");
    assert_eq!(
        all_active["predicate"],
        active(&["done", "cancelled", "merged"])
    );
    let calendar = filter_of(&mut conn, old_calendar);
    assert_eq!(calendar["base_view"], "calendar");
    assert_eq!(calendar["predicate"], active(&["merged"]));
    assert_eq!(
        filter_of(&mut conn, own_view),
        own,
        "a filter of its own is left alone"
    );
    assert_eq!(
        filter_of(&mut conn, searched_view),
        searched,
        "a search is not a copy"
    );
    assert_eq!(
        filter_of(&mut conn, asset_view),
        assets,
        "asset views are left alone"
    );

    // Run again: nothing changes.
    diesel::sql_query(UP)
        .execute(&mut conn)
        .expect("run the backfill again");
    assert_eq!(filter_of(&mut conn, old_mine), mine);
    assert_eq!(filter_of(&mut conn, old_calendar), calendar);
}
