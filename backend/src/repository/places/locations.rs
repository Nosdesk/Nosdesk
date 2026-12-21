//! Locations: named spots nested inside exactly one site.
//!
//! The database keeps the tree honest (`site_locations_tree_guard`): a
//! location never changes site, its parent is in its own site and never
//! itself or a descendant, nothing sits deeper than eight levels, and depth
//! follows the parent. Every write here locks the site's row first, so two
//! edits to one site's tree run one after the other.
//!
//! Deleting a location deletes the ones inside it. Each goes out as its own
//! `site_location.deleted`, naming only its id. A location's own pin goes
//! out only while its site isn't residential, as the site's does.

use std::collections::{HashMap, HashSet};

use diesel::prelude::*;
use diesel::QueryResult;
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{check_coordinates, check_len, required_name, trimmed, PlaceError};
use super::{KIND_MAX, LOCATION_NAME_MAX, NOTES_MAX};
use crate::db::DbConnection;
use crate::models::{
    NewSiteLocation, SiteLocation, SiteLocationChanges, SiteLocationPin, SyncAggregate, SyncOp,
};
use crate::schema::{site_locations, sites};
use crate::services::places::outline::OutlineNode;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// A new location, as a caller gives it.
#[derive(Debug, Default)]
pub struct LocationInput {
    /// `None` puts it at the top level of the site.
    pub parent_id: Option<i32>,
    pub name: String,
    pub kind: Option<String>,
    /// After its siblings when not given.
    pub sort_order: Option<i32>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
}

/// An edit. `None` leaves a field; `Some(None)` clears it, and a
/// `parent_id` of `Some(None)` moves the location to the top of its site.
#[derive(Debug, Default)]
pub struct LocationEdit {
    pub parent_id: Option<Option<i32>>,
    pub name: Option<String>,
    pub kind: Option<Option<String>>,
    pub sort_order: Option<i32>,
    pub notes: Option<Option<String>>,
}

/// A location an outline or a list of names asked for: the one made, or the
/// live one of that name already there.
#[derive(Debug, Clone)]
pub struct Placed {
    pub location: SiteLocation,
    pub created: bool,
}

/// The sync payload of a location: everything but its notes, and no pin
/// when its site is residential (`in_residential_site`), as the site's own
/// payload carries none: purge can't reach `sync_actions`.
pub fn sync_payload(location: &SiteLocation, in_residential_site: bool) -> Value {
    let shown = !in_residential_site;
    json!({
        "id": location.id,
        "site_id": location.site_id,
        "parent_id": location.parent_id,
        "name": location.name,
        "kind": location.kind,
        "depth": location.depth,
        "sort_order": location.sort_order,
        "latitude": if shown { location.latitude } else { None },
        "longitude": if shown { location.longitude } else { None },
        "archived_at": location.archived_at,
        "updated_at": location.updated_at,
    })
}

/// A location as the REST routes give it to staff, notes included.
pub fn rest_json(location: &SiteLocation) -> Value {
    let mut out = json!(location);
    if let Value::Object(map) = &mut out {
        map.insert("has_pin".into(), json!(location.latitude.is_some()));
    }
    out
}

/// A location as a requester is given one inside a site they see: its
/// place in the tree and its own pin, never its notes or who made it.
pub fn requester_json(location: &SiteLocation) -> Value {
    json!({
        "id": location.id,
        "site_id": location.site_id,
        "parent_id": location.parent_id,
        "name": location.name,
        "kind": location.kind,
        "depth": location.depth,
        "sort_order": location.sort_order,
        "latitude": location.latitude,
        "longitude": location.longitude,
        "has_pin": location.latitude.is_some(),
        "archived_at": location.archived_at,
        "updated_at": location.updated_at,
    })
}

/// A location as `reader` is given it over REST.
pub fn json_for(location: &SiteLocation, reader: &PlaceReader) -> Value {
    if reader.sees_everything() {
        rest_json(location)
    } else {
        requester_json(location)
    }
}

fn emit_location(
    conn: &mut DbConnection,
    op: SyncOp,
    event_type: &'static str,
    location: &SiteLocation,
    in_residential_site: bool,
) -> QueryResult<()> {
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::SiteLocation,
            aggregate_id: location.id.to_string(),
            op,
            event_type,
            data: sync_payload(location, in_residential_site),
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;
    Ok(())
}

/// Lock the site `site_id` for a change to its tree, when `reader` may make
/// one there. Answers whether the site is residential.
fn lock_site(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
) -> Result<bool, PlaceError> {
    access::require_writer(reader)?;
    super::sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
    Ok(sites::table
        .find(site_id)
        .select(sites::residential)
        .for_no_key_update()
        .first::<bool>(conn)?)
}

/// Every location of a site, archived ones too.
fn site_rows(conn: &mut DbConnection, site_id: i32) -> QueryResult<Vec<SiteLocation>> {
    site_locations::table
        .filter(site_locations::site_id.eq(site_id))
        .select(SiteLocation::as_select())
        .load(conn)
}

/// `rows` in outline order: each location, then the ones inside it, siblings
/// by their order, then name.
pub(super) fn outline_order(rows: Vec<SiteLocation>) -> Vec<SiteLocation> {
    let mut children: HashMap<Option<i32>, Vec<SiteLocation>> = HashMap::new();
    let ids: HashSet<i32> = rows.iter().map(|l| l.id).collect();
    for row in rows {
        // A row whose parent was left out (archived) goes with it.
        let parent = row.parent_id.filter(|p| ids.contains(p));
        if row.parent_id.is_some() && parent.is_none() {
            continue;
        }
        children.entry(parent).or_default().push(row);
    }
    for list in children.values_mut() {
        list.sort_by(|a, b| {
            (a.sort_order, a.name.to_lowercase(), a.id).cmp(&(
                b.sort_order,
                b.name.to_lowercase(),
                b.id,
            ))
        });
    }
    let mut out = Vec::new();
    let mut stack: Vec<SiteLocation> = children.remove(&None).unwrap_or_default();
    stack.reverse();
    while let Some(next) = stack.pop() {
        if let Some(mut inside) = children.remove(&Some(next.id)) {
            inside.reverse();
            stack.extend(inside);
        }
        out.push(next);
    }
    out
}

/// The name path of each location in `rows`, which are the rows of one site
/// named `site_name`: "Head office › Level 2 › Studio B". A chain whose
/// parent isn't in `rows` stops there.
pub fn name_paths(site_name: &str, rows: &[SiteLocation]) -> HashMap<i32, String> {
    let by_id: HashMap<i32, &SiteLocation> = rows.iter().map(|l| (l.id, l)).collect();
    rows.iter()
        .map(|location| {
            let mut chain = Vec::new();
            let mut at = Some(location.id);
            // Eight levels at most; the bound only guards a broken tree.
            while let Some(id) = at.filter(|_| chain.len() < 8) {
                let Some(row) = by_id.get(&id) else { break };
                chain.push(row.name.as_str());
                at = row.parent_id;
            }
            chain.push(site_name);
            chain.reverse();
            (
                location.id,
                chain.join(super::ticket_places::PATH_SEPARATOR),
            )
        })
        .collect()
}

/// The ids of `root` and every location inside it.
pub(super) fn subtree(rows: &[SiteLocation], root: i32) -> Vec<i32> {
    let mut out = vec![root];
    let mut i = 0;
    while let Some(id) = out.get(i).copied() {
        out.extend(
            rows.iter()
                .filter(|l| l.parent_id == Some(id))
                .map(|l| l.id),
        );
        i += 1;
    }
    out
}

/// A site's locations in outline order. Not found when `reader` doesn't see
/// the site.
pub fn tree(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    include_archived: bool,
) -> Result<Vec<SiteLocation>, PlaceError> {
    super::sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
    let Some(mut query) = access::locations_query(reader) else {
        return Err(PlaceError::NotFound);
    };
    query = query.filter(site_locations::site_id.eq(site_id));
    if !include_archived {
        query = query.filter(site_locations::archived_at.is_null());
    }
    let rows = query.select(SiteLocation::as_select()).load(conn)?;
    Ok(outline_order(rows))
}

/// The location `id`, when `reader` sees it.
pub fn get(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> QueryResult<Option<SiteLocation>> {
    let Some(query) = access::locations_query(reader) else {
        return Ok(None);
    };
    query
        .filter(site_locations::id.eq(id))
        .select(SiteLocation::as_select())
        .first(conn)
        .optional()
}

/// A location with the locations it sits inside and those inside it.
#[derive(Debug, Clone)]
pub struct Lineage {
    /// The location's ancestors, outermost first, then the location itself.
    pub chain: Vec<SiteLocation>,
    /// The location's id, then every location inside it, archived ones
    /// included.
    pub subtree: Vec<i32>,
}

impl Lineage {
    /// The location itself.
    pub fn location(&self) -> Option<&SiteLocation> {
        self.chain.last()
    }
}

/// The location `id` with its ancestors and everything inside it, when
/// `reader` sees it: what a location's timeline and brief read. One query
/// over its site's locations.
pub fn lineage(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> QueryResult<Option<Lineage>> {
    let Some(location) = get(conn, reader, id)? else {
        return Ok(None);
    };
    let Some(query) = access::locations_query(reader) else {
        return Ok(None);
    };
    let rows: Vec<SiteLocation> = query
        .filter(site_locations::site_id.eq(location.site_id))
        .select(SiteLocation::as_select())
        .load(conn)?;
    let by_id: HashMap<i32, &SiteLocation> = rows.iter().map(|l| (l.id, l)).collect();
    let mut chain = vec![location];
    // Eight levels at most; the bound only guards a broken tree.
    while chain.len() < 8 {
        let Some(parent) = chain
            .last()
            .and_then(|l| l.parent_id)
            .and_then(|p| by_id.get(&p))
        else {
            break;
        };
        chain.push((*parent).clone());
    }
    chain.reverse();
    let subtree = subtree(&rows, id);
    Ok(Some(Lineage { chain, subtree }))
}

/// The location `id` for a change, with its site locked, and whether the
/// site is residential.
fn for_change(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<(SiteLocation, bool), PlaceError> {
    let location = get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
    let residential = lock_site(conn, reader, location.site_id)?;
    Ok((location, residential))
}

/// Refuse a parent that isn't a location of `site_id`. A parent in another
/// site reads as not found, as one that doesn't exist does.
fn check_parent(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    parent_id: i32,
) -> Result<(), PlaceError> {
    match get(conn, reader, parent_id)? {
        Some(parent) if parent.site_id == site_id => Ok(()),
        _ => Err(PlaceError::NotFound),
    }
}

/// The order after the last of `parent_id`'s children in `site_id`.
fn next_order(conn: &mut DbConnection, site_id: i32, parent_id: Option<i32>) -> QueryResult<i32> {
    let mut query = site_locations::table
        .filter(site_locations::site_id.eq(site_id))
        .into_boxed();
    query = match parent_id {
        Some(p) => query.filter(site_locations::parent_id.eq(p)),
        None => query.filter(site_locations::parent_id.is_null()),
    };
    let last: Option<i32> = query
        .select(diesel::dsl::max(site_locations::sort_order))
        .first(conn)?;
    Ok(last.map_or(0, |n| n.saturating_add(1)))
}

fn optional_text(
    field: &'static str,
    value: Option<String>,
    max: usize,
) -> Result<Option<String>, PlaceError> {
    let value = trimmed(value);
    check_len(field, value.as_deref(), max)?;
    Ok(value)
}

fn pin(latitude: Option<f64>, longitude: Option<f64>) -> Result<SiteLocationPin, PlaceError> {
    match (latitude, longitude) {
        (Some(lat), Some(lon)) => {
            check_coordinates(lat, lon)?;
            Ok(SiteLocationPin {
                latitude: Some(lat),
                longitude: Some(lon),
            })
        }
        (None, None) => Ok(SiteLocationPin {
            latitude: None,
            longitude: None,
        }),
        _ => Err(PlaceError::Invalid {
            field: "latitude",
            message: "a pin has both a latitude and a longitude".into(),
        }),
    }
}

/// Check a location's name and kind as [`create`] does, writing nothing: an
/// import's dry run refuses what the commit would.
pub fn check_input(name: &str, kind: Option<&str>) -> Result<(), PlaceError> {
    required_name("name", name, LOCATION_NAME_MAX)?;
    optional_text("kind", kind.map(str::to_string), KIND_MAX)?;
    Ok(())
}

/// Add a location to a site.
pub fn create(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    input: LocationInput,
) -> Result<SiteLocation, PlaceError> {
    access::require_writer(reader)?;
    let name = required_name("name", &input.name, LOCATION_NAME_MAX)?;
    let kind = optional_text("kind", input.kind, KIND_MAX)?;
    let notes = optional_text("notes", input.notes, NOTES_MAX)?;
    let own_pin = pin(input.latitude, input.longitude)?;
    conn.transaction(|conn| {
        let residential = lock_site(conn, reader, site_id)?;
        if let Some(parent) = input.parent_id {
            check_parent(conn, reader, site_id, parent)?;
        }
        let sort_order = match input.sort_order {
            Some(n) => n,
            None => next_order(conn, site_id, input.parent_id)?,
        };
        let location: SiteLocation = diesel::insert_into(site_locations::table)
            .values(&NewSiteLocation {
                site_id,
                parent_id: input.parent_id,
                name,
                kind,
                sort_order,
                latitude: own_pin.latitude,
                longitude: own_pin.longitude,
                notes,
                created_by: input.created_by,
            })
            .returning(SiteLocation::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_location.
        emit_location(
            conn,
            SyncOp::Insert,
            "site_location.created",
            &location,
            residential,
        )?;
        Ok(location)
    })
}

/// The live location named `name` under `parent_id` in `site_id`, or a new
/// one after its siblings. The caller holds the site's lock and says whether
/// the site is residential.
fn find_or_create(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    (site_id, in_residential_site): (i32, bool),
    parent_id: Option<i32>,
    name: &str,
    created_by: Option<Uuid>,
) -> Result<Placed, PlaceError> {
    access::require_writer(reader)?;
    let name = required_name("name", name, LOCATION_NAME_MAX)?;
    let mut existing = site_locations::table
        .filter(site_locations::site_id.eq(site_id))
        .filter(site_locations::archived_at.is_null())
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("lower(name) = lower(")
                .bind::<diesel::sql_types::Text, _>(name.clone())
                .sql(")"),
        )
        .into_boxed();
    existing = match parent_id {
        Some(p) => existing.filter(site_locations::parent_id.eq(p)),
        None => existing.filter(site_locations::parent_id.is_null()),
    };
    if let Some(location) = existing
        .select(SiteLocation::as_select())
        .first(conn)
        .optional()?
    {
        return Ok(Placed {
            location,
            created: false,
        });
    }
    let sort_order = next_order(conn, site_id, parent_id)?;
    let location: SiteLocation = diesel::insert_into(site_locations::table)
        .values(&NewSiteLocation {
            site_id,
            parent_id,
            name,
            kind: None,
            sort_order,
            latitude: None,
            longitude: None,
            notes: None,
            created_by,
        })
        .returning(SiteLocation::as_returning())
        .get_result(conn)?;
    // emit::record fires inside emit_location.
    emit_location(
        conn,
        SyncOp::Insert,
        "site_location.created",
        &location,
        in_residential_site,
    )?;
    Ok(Placed {
        location,
        created: true,
    })
}

/// Add the locations of an outline to a site, under `parent_id` or at its
/// top level. A name already live at its place in the tree is reused, so an
/// outline can add rooms to a floor that exists. Answers every location the
/// outline names, in its order.
pub fn create_outline(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    parent_id: Option<i32>,
    outline: &[OutlineNode],
    created_by: Option<Uuid>,
) -> Result<Vec<Placed>, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let residential = lock_site(conn, reader, site_id)?;
        if let Some(parent) = parent_id {
            check_parent(conn, reader, site_id, parent)?;
        }
        let mut placed = Vec::new();
        // Depth first, keeping the outline's order: (node, its parent).
        let mut stack: Vec<(&OutlineNode, Option<i32>)> =
            outline.iter().rev().map(|n| (n, parent_id)).collect();
        while let Some((node, parent)) = stack.pop() {
            // emit::record fires inside find_or_create.
            let here = find_or_create(
                conn,
                reader,
                (site_id, residential),
                parent,
                &node.name,
                created_by,
            )?;
            let id = here.location.id;
            placed.push(here);
            stack.extend(node.children.iter().rev().map(|c| (c, Some(id))));
        }
        Ok(placed)
    })
}

/// Edit a location: rename it, change its kind, notes or order, or move it
/// within its site. A move takes the locations inside it along, and each of
/// them goes out again with its new depth.
pub fn update(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    edit: LocationEdit,
) -> Result<SiteLocation, PlaceError> {
    access::require_writer(reader)?;
    let changes = SiteLocationChanges {
        parent_id: edit.parent_id,
        name: edit
            .name
            .map(|n| required_name("name", &n, LOCATION_NAME_MAX))
            .transpose()?,
        kind: edit
            .kind
            .map(|k| optional_text("kind", k, KIND_MAX))
            .transpose()?,
        sort_order: edit.sort_order,
        notes: edit
            .notes
            .map(|n| optional_text("notes", n, NOTES_MAX))
            .transpose()?,
    };
    conn.transaction(|conn| {
        let (before, residential) = for_change(conn, reader, id)?;
        if changes.is_empty() {
            return Ok(before);
        }
        let moved = changes.parent_id.is_some_and(|p| p != before.parent_id);
        if moved {
            if let Some(Some(parent)) = changes.parent_id {
                check_parent(conn, reader, before.site_id, parent)?;
            }
        }
        let location: SiteLocation = diesel::update(site_locations::table.find(id))
            .set(&changes)
            .returning(SiteLocation::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_location.
        emit_location(
            conn,
            SyncOp::Update,
            "site_location.updated",
            &location,
            residential,
        )?;
        if moved && location.depth != before.depth {
            let rows = site_rows(conn, location.site_id)?;
            let inside: HashSet<i32> = subtree(&rows, id).into_iter().skip(1).collect();
            for row in rows.iter().filter(|r| inside.contains(&r.id)) {
                emit_location(
                    conn,
                    SyncOp::Update,
                    "site_location.updated",
                    row,
                    residential,
                )?;
            }
        }
        Ok(location)
    })
}

/// Delete a location and the ones inside it. Answers the ids deleted. A
/// ticket whose place was one of them keeps its copy and its name path, and
/// stays linked to the site; the pools hear it lost the location.
pub fn delete(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Vec<i32>, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let (location, _) = for_change(conn, reader, id)?;
        let rows = site_rows(conn, location.site_id)?;
        let gone = subtree(&rows, id);
        let unlinked = super::ticket_places::at_locations(conn, reader, &gone)?;
        diesel::delete(site_locations::table.find(id)).execute(conn)?;
        super::ticket_places::location_deleted(conn, reader, &unlinked)?;
        for removed in &gone {
            emit::record(
                conn,
                SyncEmit {
                    aggregate: SyncAggregate::SiteLocation,
                    aggregate_id: removed.to_string(),
                    op: SyncOp::Delete,
                    event_type: "site_location.deleted",
                    data: json!({ "id": removed }),
                    groups: groups::workspace(),
                    causation_id: None,
                },
            )?;
        }
        Ok(gone)
    })
}

/// Set a location's own pin, or clear it (`None`) so it reads as the site's.
/// The change follows to the open tickets at this location whose copied
/// address is still the site's (`ticket_places::follow_site_pin`).
pub fn set_pin(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    coordinates: Option<(f64, f64)>,
) -> Result<SiteLocation, PlaceError> {
    access::require_writer(reader)?;
    let own_pin = pin(
        coordinates.map(|(lat, _)| lat),
        coordinates.map(|(_, lon)| lon),
    )?;
    conn.transaction(|conn| {
        let (_, residential) = for_change(conn, reader, id)?;
        let location: SiteLocation = diesel::update(site_locations::table.find(id))
            .set(&own_pin)
            .returning(SiteLocation::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_location.
        emit_location(
            conn,
            SyncOp::Update,
            "site_location.updated",
            &location,
            residential,
        )?;
        let site =
            super::sites::get(conn, reader, location.site_id)?.ok_or(PlaceError::NotFound)?;
        super::ticket_places::follow_site_pin(
            conn,
            reader,
            &site,
            super::ticket_places::Follow::Location(location.id),
        )?;
        Ok(location)
    })
}

/// Erase the rooms of the home `site_id`: each is named by its number alone
/// ("Room #88"), with no notes and no pin of its own, and goes out again.
/// Answers them as they are now.
pub(super) fn erase_rooms(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
) -> Result<Vec<SiteLocation>, PlaceError> {
    access::require_writer(reader)?;
    let mut erased = Vec::new();
    for room in site_rows(conn, site_id)? {
        let room: SiteLocation = diesel::update(site_locations::table.find(room.id))
            .set((
                site_locations::name.eq(format!("Room #{}", room.id)),
                site_locations::notes.eq(None::<String>),
                &SiteLocationPin {
                    latitude: None,
                    longitude: None,
                },
            ))
            .returning(SiteLocation::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_location.
        emit_location(conn, SyncOp::Update, "site_location.updated", &room, true)?;
        erased.push(room);
    }
    Ok(erased)
}

/// Send again every location of `site_id`, after who sees the site changed
/// (another client, or it turned residential or back). The caller holds
/// the site's lock.
pub(super) fn resend(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    in_residential_site: bool,
) -> Result<(), PlaceError> {
    access::require_writer(reader)?;
    for location in site_rows(conn, site_id)? {
        // emit::record fires inside emit_location.
        emit_location(
            conn,
            SyncOp::Update,
            "site_location.updated",
            &location,
            in_residential_site,
        )?;
    }
    Ok(())
}

/// Every location `reader` sees, archived ones too, as sync rows: the
/// bootstrap snapshot's.
pub fn snapshot_rows(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Value>> {
    let (Some(query), Some(homes)) = (access::locations_query(reader), access::sites_query(reader))
    else {
        return Ok(Vec::new());
    };
    let homes: HashSet<i32> = homes
        .filter(sites::residential.eq(true))
        .select(sites::id)
        .load::<i32>(conn)?
        .into_iter()
        .collect();
    Ok(query
        .order(site_locations::id)
        .select(SiteLocation::as_select())
        .load(conn)?
        .iter()
        .map(|l| sync_payload(l, homes.contains(&l.site_id)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn row(id: i32, parent_id: Option<i32>, sort_order: i32, name: &str) -> SiteLocation {
        SiteLocation {
            id,
            workspace_id: 1,
            site_id: 1,
            parent_id,
            name: name.into(),
            kind: None,
            depth: 1,
            sort_order,
            latitude: None,
            longitude: None,
            notes: None,
            archived_at: None,
            created_at: Utc::now(),
            created_by: None,
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn the_tree_reads_in_outline_order() {
        let rows = vec![
            row(1, None, 1, "Level 2"),
            row(2, None, 0, "Level 1"),
            row(3, Some(2), 0, "Studio B"),
            row(4, Some(2), 0, "Reception"),
            row(5, Some(1), 0, "Comms room"),
            row(6, Some(3), 0, "Rack 1"),
            // Inside a location the read left out.
            row(7, Some(99), 0, "Orphan"),
        ];
        let order: Vec<i32> = outline_order(rows).iter().map(|l| l.id).collect();
        assert_eq!(order, vec![2, 4, 3, 6, 1, 5]);
    }

    #[test]
    fn each_location_is_named_by_the_names_above_it() {
        let rows = vec![
            row(1, None, 0, "Level 2"),
            row(2, Some(1), 0, "Comms room"),
            row(3, Some(2), 0, "Rack 1"),
            // Inside a location the rows left out.
            row(4, Some(99), 0, "Orphan"),
        ];
        let paths = name_paths("Head office", &rows);
        assert_eq!(paths[&1], "Head office › Level 2");
        assert_eq!(paths[&3], "Head office › Level 2 › Comms room › Rack 1");
        assert_eq!(paths[&4], "Head office › Orphan");
        assert!(name_paths("Head office", &[]).is_empty());
    }

    #[test]
    fn a_subtree_is_the_root_and_everything_inside() {
        let rows = vec![
            row(1, None, 0, "A"),
            row(2, Some(1), 0, "B"),
            row(3, Some(2), 0, "C"),
            row(4, None, 0, "D"),
        ];
        assert_eq!(subtree(&rows, 1), vec![1, 2, 3]);
        assert_eq!(subtree(&rows, 4), vec![4]);
    }
}
