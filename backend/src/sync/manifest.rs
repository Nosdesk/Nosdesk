//! The payload fields each aggregate's manifest declares.
//!
//! `backend/sync-models/<name>.json` lists every top-level key a payload of
//! that aggregate may carry: the row's `fields` and the `event_fields` only
//! some events add, each with its data class (`key`, `identity` or
//! `content`; see the manifests' README). Debug and test builds check every
//! payload [`crate::sync::emit::record`] writes against them and panic on a
//! key neither declares, so a new field can't reach `sync_actions`
//! unclassified, and on a key classed `identity` with a value, so history
//! holds keys and content, never identity. Release builds leave the checks
//! out.

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use serde_json::Value;

use crate::models::SyncAggregate;

/// Every manifest, by aggregate name, as compiled in.
const MANIFESTS: &[(&str, &str)] = &[
    ("asset", include_str!("../../sync-models/asset.json")),
    (
        "asset_audit",
        include_str!("../../sync-models/asset_audit.json"),
    ),
    (
        "asset_lifecycle_event",
        include_str!("../../sync-models/asset_lifecycle_event.json"),
    ),
    (
        "asset_loan",
        include_str!("../../sync-models/asset_loan.json"),
    ),
    (
        "asset_media",
        include_str!("../../sync-models/asset_media.json"),
    ),
    (
        "asset_record",
        include_str!("../../sync-models/asset_record.json"),
    ),
    (
        "asset_usage",
        include_str!("../../sync-models/asset_usage.json"),
    ),
    (
        "assignment",
        include_str!("../../sync-models/assignment.json"),
    ),
    (
        "attachment",
        include_str!("../../sync-models/attachment.json"),
    ),
    ("channel", include_str!("../../sync-models/channel.json")),
    ("comment", include_str!("../../sync-models/comment.json")),
    ("cycle", include_str!("../../sync-models/cycle.json")),
    (
        "cycle_ticket",
        include_str!("../../sync-models/cycle_ticket.json"),
    ),
    ("data", include_str!("../../sync-models/data.json")),
    (
        "documentation_collection",
        include_str!("../../sync-models/documentation_collection.json"),
    ),
    (
        "documentation_page",
        include_str!("../../sync-models/documentation_page.json"),
    ),
    (
        "group_membership",
        include_str!("../../sync-models/group_membership.json"),
    ),
    (
        "knowledge_gap",
        include_str!("../../sync-models/knowledge_gap.json"),
    ),
    (
        "linked_ticket",
        include_str!("../../sync-models/linked_ticket.json"),
    ),
    (
        "notification",
        include_str!("../../sync-models/notification.json"),
    ),
    ("plugin", include_str!("../../sync-models/plugin.json")),
    ("project", include_str!("../../sync-models/project.json")),
    (
        "project_ticket",
        include_str!("../../sync-models/project_ticket.json"),
    ),
    ("ticket", include_str!("../../sync-models/ticket.json")),
    (
        "ticket_asset",
        include_str!("../../sync-models/ticket_asset.json"),
    ),
    (
        "ticket_reference",
        include_str!("../../sync-models/ticket_reference.json"),
    ),
    ("user", include_str!("../../sync-models/user.json")),
    ("webhook", include_str!("../../sync-models/webhook.json")),
    (
        "workflow_state",
        include_str!("../../sync-models/workflow_state.json"),
    ),
];

/// Aggregates whose payloads still carry identity values, each with the audit
/// finding that covers it: a notification's rendered title and body and its
/// actor's name and avatar, which are copies kept with the notification
/// (F2, F12; mail and notification copies are their own slice).
const IDENTITY_STILL_STORED: &[SyncAggregate] = &[SyncAggregate::Notification];

/// Each manifest's field classes: `field` -> class, with an object field's
/// own keys as `field.key`.
fn classes() -> &'static HashMap<&'static str, HashMap<String, String>> {
    static CLASSES: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    CLASSES.get_or_init(|| {
        MANIFESTS
            .iter()
            .map(|(name, raw)| {
                let manifest: Value = serde_json::from_str(raw)
                    .unwrap_or_else(|e| panic!("sync-models/{name}.json is malformed: {e}"));
                let mut classes = HashMap::new();
                for section in ["fields", "event_fields"] {
                    let Some(fields) = manifest.get(section).and_then(Value::as_object) else {
                        continue;
                    };
                    for (field, entry) in fields {
                        if let Some(class) = entry.get("class").and_then(Value::as_str) {
                            classes.insert(field.clone(), class.to_string());
                        }
                        let nested = entry.get("fields").and_then(Value::as_object);
                        for (key, entry) in nested.into_iter().flatten() {
                            if let Some(class) = entry.get("class").and_then(Value::as_str) {
                                classes.insert(format!("{field}.{key}"), class.to_string());
                            }
                        }
                    }
                }
                (*name, classes)
            })
            .collect()
    })
}

/// The keys of `data` (an object field's own keys as `field.key`) that
/// `aggregate`'s manifest classes `identity` and that hold a value. History
/// holds keys and content, never identity: a person is named by uuid and
/// readers hydrate them (`sync::user_rows`). Empty for the aggregates in
/// [`IDENTITY_STILL_STORED`].
pub fn stored_identity(aggregate: SyncAggregate, data: &Value) -> Vec<String> {
    if IDENTITY_STILL_STORED.contains(&aggregate) {
        return Vec::new();
    }
    let Some(object) = data.as_object() else {
        return Vec::new();
    };
    let Some(classes) = classes().get(aggregate.as_str()) else {
        return Vec::new();
    };
    let identity = |name: &str| classes.get(name).is_some_and(|c| c == "identity");
    let mut found = Vec::new();
    for (key, value) in object {
        if value.is_null() {
            continue;
        }
        if identity(key) {
            found.push(key.clone());
        } else if let Some(nested) = value.as_object() {
            found.extend(
                nested
                    .iter()
                    .filter(|(k, v)| !v.is_null() && identity(&format!("{key}.{k}")))
                    .map(|(k, _)| format!("{key}.{k}")),
            );
        }
    }
    found
}

fn declared() -> &'static HashMap<&'static str, BTreeSet<String>> {
    static DECLARED: OnceLock<HashMap<&'static str, BTreeSet<String>>> = OnceLock::new();
    DECLARED.get_or_init(|| {
        MANIFESTS
            .iter()
            .map(|(name, raw)| {
                let manifest: Value = serde_json::from_str(raw)
                    .unwrap_or_else(|e| panic!("sync-models/{name}.json is malformed: {e}"));
                let fields = ["fields", "event_fields"]
                    .iter()
                    .filter_map(|section| manifest.get(*section).and_then(Value::as_object))
                    .flat_map(|f| f.keys().cloned())
                    .collect();
                (*name, fields)
            })
            .collect()
    })
}

/// The payload keys `aggregate`'s manifest declares, row and event fields.
pub fn declared_fields(aggregate: SyncAggregate) -> &'static BTreeSet<String> {
    declared()
        .get(aggregate.as_str())
        .unwrap_or_else(|| panic!("no sync-models/{}.json compiled in", aggregate.as_str()))
}

/// The top-level keys of `data` that `aggregate`'s manifest doesn't declare.
/// A payload that isn't an object has none to check.
pub fn undeclared_keys(aggregate: SyncAggregate, data: &Value) -> Vec<String> {
    let Some(object) = data.as_object() else {
        return Vec::new();
    };
    let fields = declared_fields(aggregate);
    object
        .keys()
        .filter(|k| !fields.contains(k.as_str()))
        .cloned()
        .collect()
}
