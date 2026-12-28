//! Place events as a workspace's webhooks are told them (location 1.2, P19).
//!
//! A place event's sync record is the wrong shape for a webhook both ways: a
//! business site's carries its address and pin, and a move's, a stand-in's
//! and a ticket place's carry ids without names. So each payload here is
//! built from an allow-list: the record's ids, the names
//! `repository::places::webhooks` reads for them, and a move's or a span's
//! own row. Nothing else of the record passes.
//!
//! What each event carries:
//! - `site.created`, `site.updated`, `site.archived`, `site.restored`: the
//!   site's id, name, code, client, kind and status, whether it is a home,
//!   and when it was archived.
//! - `asset.moved`: the move, the asset by id and name, where it came from
//!   and went to (site and location by id and name), when and why, whether
//!   the place became its usual one, and the ticket and stand-in it was for.
//! - `asset.standin_started`, `asset.standin_ended`: the span, the asset it
//!   stands in for and what stands in (an asset, or a described item's
//!   line), where, its dates, why it ended, and its ticket.
//! - `ticket.place_changed`: the ticket and its place, a site and location
//!   by id and name, or for an unnamed address or a dropped pin its kind
//!   alone; `null` once taken off.
//!
//! Never an address, a pin, an address hash, a move's note or a span's
//! notes, and nothing of a home but its id
//! (`repository::places::webhooks::shows_names`).
//!
//! The drain reads past row security across every workspace, so every read
//! here names the event's workspace.

use diesel::QueryResult;
use serde_json::{json, Value};

use super::types::WebhookEventType;
use crate::db::DbConnection;
use crate::repository::places::{ticket_places, webhooks as place_names, PlaceReader};
use crate::repository::{asset_places, asset_standins, assets};

/// A whole number at `key` of a sync record, as an id.
fn id_at(record: &Value, key: &str) -> Option<i32> {
    record
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
}

/// What `record`, the sync record behind `event`, tells a webhook in
/// `workspace_id`, when `event` is a place event; `None` for any other.
/// `sync_event_type` is the record's own type.
pub fn payload(
    conn: &mut DbConnection,
    workspace_id: i32,
    event: WebhookEventType,
    sync_event_type: &str,
    record: &Value,
) -> QueryResult<Option<Value>> {
    use WebhookEventType::*;
    let reader = PlaceReader::System;
    Ok(Some(match event {
        SiteCreated | SiteUpdated | SiteArchived | SiteRestored => {
            place_names::site_payload(record)
        }
        AssetMoved => moved(conn, &reader, workspace_id, record)?,
        AssetStandinStarted | AssetStandinEnded => standin(conn, &reader, workspace_id, record)?,
        TicketPlaceChanged => place_names::ticket_place_payload(
            conn,
            &reader,
            workspace_id,
            record,
            sync_event_type == ticket_places::REMOVED,
        )?,
        _ => return Ok(None),
    }))
}

/// `asset.moved`: the ids from the move's record, its ticket from its row,
/// and the names read now.
fn moved(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    record: &Value,
) -> QueryResult<Value> {
    let asset_id = id_at(record, "asset_id");
    let from = (
        id_at(record, "from_site_id"),
        id_at(record, "from_location_id"),
    );
    let to = (id_at(record, "to_site_id"), id_at(record, "to_location_id"));
    let row = match id_at(record, "id") {
        Some(id) => asset_places::move_in_workspace(conn, workspace_id, id)?,
        None => None,
    };
    let names = place_names::names(
        conn,
        reader,
        workspace_id,
        &[from.0, to.0].into_iter().flatten().collect::<Vec<_>>(),
        &[from.1, to.1].into_iter().flatten().collect::<Vec<_>>(),
    )?;
    let asset_names = assets::names_in_workspace(
        conn,
        workspace_id,
        &asset_id.into_iter().collect::<Vec<_>>(),
    )?;
    Ok(json!({
        "id": record.get("id"),
        "asset_id": asset_id,
        "asset_name": asset_id.and_then(|id| asset_names.get(&id)),
        "from": names.place(from.0, from.1),
        "to": names.place(to.0, to.1),
        "occurred_at": record.get("occurred_at"),
        "reason": record.get("reason"),
        "sets_home": record.get("sets_home"),
        "ticket_id": row.and_then(|m| m.ticket_id),
        "standin_id": record.get("standin_id"),
    }))
}

/// `asset.standin_started` and `asset.standin_ended`: the ids and dates from
/// the span's record, a described item's line from its row, and the names
/// read now.
fn standin(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    record: &Value,
) -> QueryResult<Value> {
    let original = id_at(record, "original_asset_id");
    let standin_asset = id_at(record, "standin_asset_id");
    let site_id = id_at(record, "site_id");
    let location_id = id_at(record, "location_id");
    let names = place_names::names(
        conn,
        reader,
        workspace_id,
        &site_id.into_iter().collect::<Vec<_>>(),
        &location_id.into_iter().collect::<Vec<_>>(),
    )?;
    let asset_names = assets::names_in_workspace(
        conn,
        workspace_id,
        &[original, standin_asset]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>(),
    )?;
    let standin_name = match standin_asset {
        Some(id) => asset_names.get(&id).cloned(),
        // A described item is named by its line.
        None => match id_at(record, "id") {
            Some(id) => asset_standins::get_in_workspace(conn, workspace_id, id)?
                .map(|span| span.standin_label),
            None => None,
        },
    };
    Ok(json!({
        "id": record.get("id"),
        "original_asset_id": original,
        "original_asset_name": original.and_then(|id| asset_names.get(&id)),
        "standin_asset_id": standin_asset,
        "standin_name": standin_name,
        "place": names.place(site_id, location_id),
        "started_at": record.get("started_at"),
        "ended_at": record.get("ended_at"),
        "end_reason": record.get("end_reason"),
        "ticket_id": record.get("ticket_id"),
    }))
}
