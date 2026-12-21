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
//!
//! A stored `notification.created` names its actor by key too, and its body
//! keeps each mention as a key: readers send the actor's name and photo and
//! the body named, as they are now ([`notification_reads`]).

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

/// Whether a stored event of `event_type` is a notification whose actor and
/// body readers fill in.
pub fn notification_reads(aggregate: SyncAggregate, event_type: &str) -> bool {
    aggregate == SyncAggregate::Notification && event_type == "notification.created"
}

/// Put each person's current row in place of the stored `user.*` payloads
/// among `events`, and fill in each stored notification's actor and body,
/// in the terms of the workspace each was recorded in. Pins each workspace
/// in turn inside the caller's transaction and puts the caller's pin back.
/// A person with no row keeps the bare payload.
pub fn hydrate(conn: &mut DbConnection, events: Vec<Stored<'_>>) -> QueryResult<()> {
    let mut by_workspace: BTreeMap<i32, Vec<Stored<'_>>> = BTreeMap::new();
    for e in events {
        if hydrates(e.aggregate, e.event_type) || notification_reads(e.aggregate, e.event_type) {
            by_workspace.entry(e.workspace_id).or_default().push(e);
        }
    }
    if by_workspace.is_empty() {
        return Ok(());
    }
    let previous = crate::sync::session::current_workspace_id(conn)?;
    for (workspace_id, events) in by_workspace {
        crate::sync::session::pin_workspace(conn, workspace_id)?;
        let (users, notifications): (Vec<_>, Vec<_>) = events
            .into_iter()
            .partition(|e| hydrates(e.aggregate, e.event_type));
        let people: Vec<Uuid> = users
            .iter()
            .filter_map(|e| person(e.data))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let rows = crate::repository::users::sync_rows(conn, &people)?;
        for e in users {
            if let Some(row) = person(e.data).and_then(|p| rows.get(&p)) {
                *e.data = row.clone();
            }
        }
        name_notifications(conn, notifications)?;
    }
    crate::sync::session::restore_workspace_pin(conn, previous)
}

/// Fill in stored notifications (pinned to their workspace): the actor's
/// name and photo, or the name of a non-person actor by its kind, and the
/// body with each mention named.
fn name_notifications(conn: &mut DbConnection, events: Vec<Stored<'_>>) -> QueryResult<()> {
    if events.is_empty() {
        return Ok(());
    }
    // Each is named as its recipient may know of people: a requester
    // reads "Someone", with no photo, for anyone outside their roster. An
    // event from before the recipient was recorded names only those
    // everyone may know of.
    let recipient_of = |data: &Value| -> Uuid {
        data.get("recipient")
            .and_then(Value::as_str)
            .and_then(|s| Uuid::parse_str(s).ok())
            .unwrap_or_else(Uuid::nil)
    };
    let mut by_recipient: BTreeMap<Uuid, Vec<Stored<'_>>> = BTreeMap::new();
    for e in events {
        by_recipient
            .entry(recipient_of(e.data))
            .or_default()
            .push(e);
    }
    for (recipient, events) in by_recipient {
        name_for(conn, recipient, events)?;
    }
    Ok(())
}

/// [`name_notifications`] for the events of one recipient.
fn name_for(conn: &mut DbConnection, recipient: Uuid, events: Vec<Stored<'_>>) -> QueryResult<()> {
    use crate::services::notifications::mentions::{named_preview, parse_mentions};
    use crate::services::notifications::types::NotificationActor;
    use crate::sync::actor::ActorKind;
    let kind_of = |data: &Value| -> ActorKind {
        data.get("actor")
            .and_then(|a| a.get("kind"))
            .and_then(|k| serde_json::from_value(k.clone()).ok())
            .unwrap_or_default()
    };
    let actor_of = |data: &Value| -> Option<Uuid> {
        data.get("actor")
            .and_then(|a| a.get("uuid"))
            .and_then(Value::as_str)
            .and_then(|s| Uuid::parse_str(s).ok())
            .filter(|u| !u.is_nil())
    };
    let mut people: BTreeSet<Uuid> = BTreeSet::new();
    for e in &events {
        if kind_of(e.data) == ActorKind::User {
            people.extend(actor_of(e.data));
        }
        if let Some(body) = e.data.get("body").and_then(Value::as_str) {
            people.extend(parse_mentions(body));
        }
    }
    let people: Vec<Uuid> = people.into_iter().collect();
    let reader = crate::repository::users::reader_in_pinned(conn, recipient)?;
    let shown = crate::repository::users::display_people_for(conn, &reader, &people)?;
    let names = shown
        .iter()
        .map(|(p, s)| (*p, s.name.clone()))
        .collect::<std::collections::HashMap<_, _>>();
    for e in events {
        let kind = kind_of(e.data);
        let person = (kind == ActorKind::User)
            .then(|| actor_of(e.data))
            .flatten()
            .and_then(|p| shown.get(&p));
        let (name, avatar) = match person {
            Some(s) => (s.name.clone(), s.avatar_thumb.clone()),
            None => (NotificationActor::non_person_name(kind).to_string(), None),
        };
        if let Some(actor) = e.data.get_mut("actor").and_then(Value::as_object_mut) {
            actor.insert("name".into(), Value::String(name));
            actor.insert(
                "avatar_thumb".into(),
                avatar.map_or(Value::Null, Value::String),
            );
        }
        if let Some(body) = e.data.get("body").and_then(Value::as_str) {
            let named = named_preview(body, &names);
            e.data["body"] = Value::String(named);
        }
    }
    Ok(())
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
