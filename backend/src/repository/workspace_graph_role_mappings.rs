//! The Microsoft Graph group -> role mappings of the pinned workspace
//! (`workspace_graph_role_mappings`, one row per workspace, RLS-isolated).

use diesel::prelude::*;
use serde_json::Value;

use crate::db::DbConnection;
use crate::schema::workspace_graph_role_mappings as m;

/// The pinned workspace's mapping list. An empty list when none is saved.
pub fn get_role_mappings(conn: &mut DbConnection) -> QueryResult<Value> {
    let saved = m::table
        .select(m::role_mappings)
        .first::<Value>(conn)
        .optional()?;
    Ok(saved.unwrap_or_else(|| Value::Array(Vec::new())))
}

// sync-audit-only: Graph role mapping rules; the table's audit trigger records every change.
pub fn set_role_mappings(conn: &mut DbConnection, role_mappings: &Value) -> QueryResult<()> {
    diesel::insert_into(m::table)
        .values(m::role_mappings.eq(role_mappings))
        .on_conflict(m::workspace_id)
        .do_update()
        .set(m::role_mappings.eq(role_mappings))
        .execute(conn)?;
    Ok(())
}

/// Names of the workspace's live Microsoft Graph groups, for the mapping picker.
pub fn synced_group_names(conn: &mut DbConnection) -> QueryResult<Vec<String>> {
    use crate::schema::groups;
    groups::table
        .filter(groups::external_source.eq("microsoft"))
        .filter(groups::sync_enabled.eq(true))
        .select(groups::name)
        .order(groups::name.asc())
        .load(conn)
}

/// The Entra object IDs of the live Microsoft Graph groups with this exact
/// name. One ID is a valid mapping; zero or several are refused by the caller.
pub fn synced_group_ids_named(conn: &mut DbConnection, name: &str) -> QueryResult<Vec<String>> {
    use crate::schema::groups;
    let ids: Vec<Option<String>> = groups::table
        .filter(groups::external_source.eq("microsoft"))
        .filter(groups::sync_enabled.eq(true))
        .filter(groups::name.eq(name))
        .select(groups::external_id)
        .load(conn)?;
    Ok(ids.into_iter().flatten().collect())
}
