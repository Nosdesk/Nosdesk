//! A stored `user.*` event names the person by key; readers send their
//! current row.
//!
//! History holds keys and content, never identity (the data class
//! registry's rule for `sync_actions`). So `repository::users` records a
//! `user.*` change as `{ "uuid": .. }` alone, and every reader that sends
//! history on puts the person's row as it is now in its place before the
//! viewer projection runs: the delta, the live stream's drain and webhook
//! delivery. A replayed event therefore shows the person as they are now,
//! and an erased person as their tombstone. Whoever was purged has no row,
//! and their event stays bare, which the visibility layer drops for everyone
//! but them.
//!
//! What the row holds, and in which workspace's terms (its mail address,
//! its role), is [`crate::repository::users::sync_rows`], the same row a
//! bootstrap sends.

use std::collections::{BTreeMap, BTreeSet};

use diesel::QueryResult;
use serde_json::Value;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::SyncAggregate;

/// Whether a `user` event of `event_type` is a change to the person's row,
/// stored by key and sent hydrated. A delete stays bare (it prunes the row),
/// and an access-change marker is addressed to its person and carries no row.
pub fn hydrates(aggregate: SyncAggregate, event_type: &str) -> bool {
    aggregate == SyncAggregate::User
        && matches!(
            event_type,
            "user.created" | "user.updated" | "user.soft_deleted" | "user.restored" | "user.erased"
        )
}

/// One stored event a reader is about to send: its workspace, aggregate,
/// type and payload.
pub struct Stored<'a> {
    pub workspace_id: i32,
    pub aggregate: SyncAggregate,
    pub event_type: &'a str,
    pub data: &'a mut Value,
}

/// Put each person's current row in place of the stored `user.*` payloads
/// among `events`, in the terms of the workspace each was recorded in. Pins
/// each workspace in turn inside the caller's transaction and puts the
/// caller's pin back. A person with no row keeps the bare payload.
pub fn hydrate(conn: &mut DbConnection, events: Vec<Stored<'_>>) -> QueryResult<()> {
    let mut by_workspace: BTreeMap<i32, Vec<Stored<'_>>> = BTreeMap::new();
    for e in events {
        if hydrates(e.aggregate, e.event_type) {
            by_workspace.entry(e.workspace_id).or_default().push(e);
        }
    }
    if by_workspace.is_empty() {
        return Ok(());
    }
    let previous = crate::sync::session::current_workspace_id(conn)?;
    for (workspace_id, events) in by_workspace {
        crate::sync::session::pin_workspace(conn, workspace_id)?;
        let people: Vec<Uuid> = events
            .iter()
            .filter_map(|e| person(e.data))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let rows = crate::repository::users::sync_rows(conn, &people)?;
        for e in events {
            if let Some(row) = person(e.data).and_then(|p| rows.get(&p)) {
                *e.data = row.clone();
            }
        }
    }
    crate::sync::session::restore_workspace_pin(conn, previous)
}

fn person(data: &Value) -> Option<Uuid> {
    data.get("uuid")
        .and_then(Value::as_str)
        .and_then(|s| Uuid::parse_str(s).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changes_to_the_row_hydrate() {
        for t in [
            "user.created",
            "user.updated",
            "user.soft_deleted",
            "user.restored",
            "user.erased",
        ] {
            assert!(hydrates(SyncAggregate::User, t), "{t}");
        }
        assert!(!hydrates(SyncAggregate::User, "user.deleted"));
        assert!(!hydrates(
            SyncAggregate::User,
            crate::repository::documentation::ACCESS_CHANGED
        ));
        assert!(!hydrates(SyncAggregate::Ticket, "user.updated"));
    }
}
