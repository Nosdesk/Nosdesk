//! What a workspace's webhooks are told of a place (location 1.2, P19): ids
//! and names, never an address, a pin or an address hash.
//!
//! The webhook outbox drain builds every place event's payload with these
//! (`services::webhooks::places`). It runs across every workspace as a role
//! row security doesn't narrow, so each read here names the event's
//! workspace itself.
//!
//! **Homes.** A residential site is someone's home. Its name can say whose
//! ("Jane's home") and its locations' names what is inside it, so a webhook
//! is told its id and nothing else, wherever it is named: [`shows_names`] is
//! the one rule. An address a ticket names without a site, or a dropped pin,
//! is told as its kind alone, with no text, hash or coordinates: those stay
//! staff only on every exit (decision A16).

use std::collections::{BTreeSet, HashMap};

use diesel::prelude::*;
use diesel::QueryResult;
use serde_json::{json, Map, Value};

use super::access::{self, PlaceReader};
use crate::db::DbConnection;
use crate::schema::{site_locations, sites};

/// Whether a webhook may be told a site's name, code and kind, and the
/// names of the locations inside it: never a home's.
pub fn shows_names(residential: bool) -> bool {
    !residential
}

/// A whole number at `key` of a sync record, as an id.
fn id_at(record: &Value, key: &str) -> Option<i32> {
    record
        .get(key)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
}

/// A site's sync record as a webhook is told it: its id, name, code,
/// client, kind and status, whether it is a home, and when it was archived.
/// A home is told its id alone. A record that doesn't say whether it is a
/// home is taken for one.
pub fn site_payload(record: &Value) -> Value {
    let residential = record
        .get("residential")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if !shows_names(residential) {
        return json!({
            "id": record.get("id"),
            "name": null,
            "code": null,
            "client_id": null,
            "kind": null,
            "status": null,
            "residential": true,
            "archived_at": null,
        });
    }
    json!({
        "id": record.get("id"),
        "name": record.get("name"),
        "code": record.get("code"),
        "client_id": record.get("client_id"),
        "kind": record.get("kind"),
        "status": record.get("status"),
        "residential": false,
        "archived_at": record.get("archived_at"),
    })
}

/// A site's name as a webhook may read it.
#[derive(Debug, Clone)]
struct SiteName {
    name: String,
    residential: bool,
}

/// A location's name and the site it is in.
#[derive(Debug, Clone)]
struct LocationName {
    site_id: i32,
    name: String,
}

/// The names of some sites and locations of one workspace, read once for
/// a payload: [`names`].
#[derive(Debug, Default)]
pub struct PlaceNames {
    sites: HashMap<i32, SiteName>,
    locations: HashMap<i32, LocationName>,
}

impl PlaceNames {
    /// A site's name, unless it is a home or isn't found.
    fn site_name(&self, site_id: i32) -> Option<&str> {
        self.sites
            .get(&site_id)
            .filter(|s| shows_names(s.residential))
            .map(|s| s.name.as_str())
    }

    /// A location's name, unless its site is a home or either isn't found.
    fn location_name(&self, location_id: i32) -> Option<&str> {
        let location = self.locations.get(&location_id)?;
        self.site_name(location.site_id)?;
        Some(location.name.as_str())
    }

    /// A place as a webhook names it: the site and location ids, each with
    /// its name, the name `null` for a home or one that is gone.
    fn fields(&self, site_id: Option<i32>, location_id: Option<i32>) -> Map<String, Value> {
        let mut out = Map::new();
        out.insert("site_id".into(), json!(site_id));
        out.insert(
            "site_name".into(),
            json!(site_id.and_then(|id| self.site_name(id))),
        );
        out.insert("location_id".into(), json!(location_id));
        out.insert(
            "location_name".into(),
            json!(location_id.and_then(|id| self.location_name(id))),
        );
        out
    }

    /// A place as a webhook names it, or `null` for no recorded place (a
    /// move to nowhere, a span with no place).
    pub fn place(&self, site_id: Option<i32>, location_id: Option<i32>) -> Value {
        if site_id.is_none() {
            return Value::Null;
        }
        Value::Object(self.fields(site_id, location_id))
    }
}

/// The names of `site_ids` and `location_ids` in `workspace_id`, as
/// `reader` sees them, with the sites the locations are in. The workspace is
/// named outright, since the outbox drain reads past row security. An id
/// that isn't found there has no name.
pub fn names(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    site_ids: &[i32],
    location_ids: &[i32],
) -> QueryResult<PlaceNames> {
    let mut out = PlaceNames::default();
    let (Some(sites_q), Some(locations_q)) =
        (access::sites_query(reader), access::locations_query(reader))
    else {
        return Ok(out);
    };
    if !location_ids.is_empty() {
        let rows: Vec<(i32, i32, String)> = locations_q
            .filter(site_locations::workspace_id.eq(workspace_id))
            .filter(site_locations::id.eq_any(location_ids))
            .select((
                site_locations::id,
                site_locations::site_id,
                site_locations::name,
            ))
            .load(conn)?;
        out.locations = rows
            .into_iter()
            .map(|(id, site_id, name)| (id, LocationName { site_id, name }))
            .collect();
    }
    let wanted: BTreeSet<i32> = site_ids
        .iter()
        .copied()
        .chain(out.locations.values().map(|l| l.site_id))
        .collect();
    if !wanted.is_empty() {
        let wanted: Vec<i32> = wanted.into_iter().collect();
        let rows: Vec<(i32, String, bool)> = sites_q
            .filter(sites::workspace_id.eq(workspace_id))
            .filter(sites::id.eq_any(&wanted))
            .select((sites::id, sites::name, sites::residential))
            .load(conn)?;
        out.sites = rows
            .into_iter()
            .map(|(id, name, residential)| (id, SiteName { name, residential }))
            .collect();
    }
    Ok(out)
}

/// What kind of place a ticket's place record is, as a webhook is told:
/// `site` (a site, or a location inside one), `address` (one of a person's
/// addresses, or one typed or found by search) or `pin` (a pin and nothing
/// else).
fn ticket_place_kind(origin: Option<&str>) -> &'static str {
    match origin {
        Some("site") => "site",
        Some("pin") => "pin",
        _ => "address",
    }
}

/// A ticket's place record as a webhook is told it: the ticket, and its
/// place, `null` once `removed`. A site's place names the site and location
/// by id and name, the names withheld for a home (the site's, or the
/// place's own answer that it is one); any other place is its kind alone.
/// The workspace is named outright, as in [`names`].
pub fn ticket_place_payload(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    record: &Value,
    removed: bool,
) -> QueryResult<Value> {
    let ticket_id = record.get("ticket_id").cloned().unwrap_or(Value::Null);
    if removed {
        return Ok(json!({ "ticket_id": ticket_id, "place": null }));
    }
    let kind = ticket_place_kind(record.get("origin").and_then(Value::as_str));
    if kind != "site" {
        return Ok(json!({ "ticket_id": ticket_id, "place": { "kind": kind } }));
    }
    let site_id = id_at(record, "site_id");
    let location_id = id_at(record, "location_id");
    let home = record
        .get("residential")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let names = if shows_names(home) {
        names(
            conn,
            reader,
            workspace_id,
            &site_id.into_iter().collect::<Vec<_>>(),
            &location_id.into_iter().collect::<Vec<_>>(),
        )?
    } else {
        PlaceNames::default()
    };
    let mut place = Map::new();
    place.insert("kind".into(), json!(kind));
    place.extend(names.fields(site_id, location_id));
    Ok(json!({ "ticket_id": ticket_id, "place": place }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names_of(sites: &[(i32, &str, bool)], locations: &[(i32, i32, &str)]) -> PlaceNames {
        PlaceNames {
            sites: sites
                .iter()
                .map(|(id, name, residential)| {
                    (
                        *id,
                        SiteName {
                            name: name.to_string(),
                            residential: *residential,
                        },
                    )
                })
                .collect(),
            locations: locations
                .iter()
                .map(|(id, site_id, name)| {
                    (
                        *id,
                        LocationName {
                            site_id: *site_id,
                            name: name.to_string(),
                        },
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn a_business_site_is_told_by_id_and_name_and_never_its_address() {
        let record = json!({
            "id": 7,
            "name": "Head office",
            "code": "MEL-HQ",
            "client_id": 3,
            "kind": "office",
            "status": "active",
            "residential": false,
            "time_zone": "Australia/Melbourne",
            "has_pin": true,
            "precision": "manual",
            "place_confirmed": true,
            "address": "14 Church St, Richmond VIC 3121",
            "latitude": -37.81,
            "longitude": 144.96,
            "archived_at": null,
            "updated_at": "2026-12-03T00:00:00Z",
        });
        assert_eq!(
            site_payload(&record),
            json!({
                "id": 7,
                "name": "Head office",
                "code": "MEL-HQ",
                "client_id": 3,
                "kind": "office",
                "status": "active",
                "residential": false,
                "archived_at": null,
            })
        );
    }

    #[test]
    fn a_home_is_told_by_id_alone() {
        let record = json!({
            "id": 8,
            "name": "Jane's home",
            "code": "JANE",
            "client_id": 3,
            "kind": "home",
            "status": "active",
            "residential": true,
        });
        let told = site_payload(&record);
        assert_eq!(told["id"], 8);
        assert_eq!(told["residential"], true);
        for key in ["name", "code", "client_id", "kind", "status", "archived_at"] {
            assert_eq!(told[key], Value::Null, "{key}");
        }
        // A record that doesn't say is a home.
        let told = site_payload(&json!({ "id": 9, "name": "Unknown" }));
        assert_eq!(told["name"], Value::Null);
    }

    #[test]
    fn a_place_names_its_site_and_location_unless_the_site_is_a_home() {
        let names = names_of(
            &[(1, "Head office", false), (2, "Jane's home", true)],
            &[(10, 1, "Studio B"), (20, 2, "Study")],
        );
        assert_eq!(
            names.place(Some(1), Some(10)),
            json!({
                "site_id": 1,
                "site_name": "Head office",
                "location_id": 10,
                "location_name": "Studio B",
            })
        );
        assert_eq!(
            names.place(Some(2), Some(20)),
            json!({
                "site_id": 2,
                "site_name": null,
                "location_id": 20,
                "location_name": null,
            })
        );
        // Gone, or never in this workspace: no name.
        assert_eq!(names.place(Some(3), Some(30))["site_name"], Value::Null);
        assert_eq!(names.place(None, None), Value::Null);
    }

    #[test]
    fn an_unnamed_place_is_its_kind() {
        assert_eq!(ticket_place_kind(Some("site")), "site");
        assert_eq!(ticket_place_kind(Some("person_address")), "address");
        assert_eq!(ticket_place_kind(Some("typed")), "address");
        assert_eq!(ticket_place_kind(Some("pin")), "pin");
        assert_eq!(ticket_place_kind(None), "address");
    }
}
