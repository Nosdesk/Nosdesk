//! A ticket's place: where the job is (location 1.2, P7).
//!
//! **Link plus copy.** Choosing a site (or a location inside one) links the
//! ticket to it, so the ticket shows in "jobs at this site", and copies the
//! site's address, pin and name path, so history never moves under it. Any
//! other place (one of a person's addresses, an address typed or found by
//! search, a dropped pin) is a copy alone. Every copy hashes its address
//! through [`sites::address_fields`] and the shared normaliser, as sites and
//! people's addresses do, so "jobs at this address" and "the site has moved"
//! compare like with like.
//!
//! **When the site changes.**
//! - A pin correction follows: [`follow_site_pin`] gives the site's open
//!   tickets whose copied address still hashes as the site's the pin their
//!   location or the site now has, in the same transaction as the
//!   correction, a page of tickets at a time.
//! - An address change asks: nothing on a ticket is written. Each open
//!   ticket at the site hears `ticket_place.site_moved` ([`site_moved`]),
//!   its REST read carries `site_moved` with the date, and [`refresh_place`]
//!   copies the site again when someone says Update. Keep is the ticket's
//!   answer too ([`keep_site_move`]): the date of the move is stored, so no
//!   agent is asked again until the site moves once more.
//! - A closed ticket never changes: every writer here refuses one or passes
//!   it by, except erasure (`super::erasure`).
//!
//! **Personal location stays here.** The sync record of a ticket's place
//! ([`sync_payload`]) names the ticket, the site and location ids, the
//! origin and a few flags: never the address, the pin or the name path,
//! which staff read over REST. Purge can't reach `sync_actions`, and history
//! shows "place changed" from that record. The audit trigger records which
//! address, coordinate, label and hash columns changed, never their values.
//!
//! **Who.** Every read and write takes a [`PlaceReader`]: staff see every
//! ticket's place, and a requester none of what is here. The portal shows a
//! requester their own ticket's place as text when it is a site of theirs,
//! and lets them place a new request at one ([`place_new_request`]), both
//! through `super::portal` (P16).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use diesel::dsl::sql;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::sql_types::Bool;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::sites::{self, GeocodeAnswer, POSTAL_CODE_MAX, STREET_MAX, TOWN_MAX};
use super::{check_coordinates, check_len, trimmed, PlaceError};
use crate::db::DbConnection;
use crate::models::{
    AddressParts, AddressText, PlaceOrigin, Site, SiteLocation, SyncAggregate, SyncOp, Ticket,
    TicketPlace, TicketPlaceCopy, TicketPlacePin, MANUAL_PIN_SOURCE,
};
use crate::schema::sites as site_rows;
use crate::schema::{site_locations, ticket_places, tickets};
use crate::services::location::pin::{PinCounts, PinStatus};
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// The most tickets one statement of a fan-out reads or writes. A site with
/// more open tickets than this is followed a page at a time, in the same
/// transaction.
pub const FANOUT_BATCH: i64 = 200;

/// A place set on a ticket that had none.
pub const ADDED: &str = "ticket_place.added";
/// A ticket's place replaced, or copied again from its site.
pub const CHANGED: &str = "ticket_place.changed";
/// A ticket's place taken off.
pub const REMOVED: &str = "ticket_place.removed";
/// A site's pin correction followed to the ticket.
pub const PIN_FOLLOWED: &str = "ticket_place.pin_followed";
/// The ticket's site has a new address: the card asks whether to follow.
pub const SITE_MOVED: &str = "ticket_place.site_moved";
/// The location the place named was deleted; the copy and path stay.
pub const LOCATION_DELETED: &str = "ticket_place.location_deleted";
/// Erasure coarsened the place, or took it off when nothing was left.
pub const ERASED: &str = "ticket_place.erased";
/// The background job placed the copied address on the map, or found it
/// can't be placed ([`record_geocode`]).
pub const PLACED: &str = "ticket_place.placed";
/// Someone answered Keep to the site's move: the cards showing the place
/// read it again and stop asking.
pub const SITE_MOVE_KEPT: &str = "ticket_place.site_move_kept";

/// The events that follow a change made somewhere else (a site, a location,
/// an erasure, the map's background job). The ticket's history leaves them
/// out: it records the places people chose ([`ADDED`], [`CHANGED`],
/// [`REMOVED`]).
pub const QUIET_EVENTS: &[&str] = &[
    PIN_FOLLOWED,
    SITE_MOVED,
    LOCATION_DELETED,
    ERASED,
    PLACED,
    SITE_MOVE_KEPT,
];

/// Between the names in a place's path ("Head office › Level 2 › Studio B").
pub const PATH_SEPARATOR: &str = " › ";

/// The longest name path, in characters, as its column holds it.
const LABEL_MAX: usize = 255;
/// The longest dataset name a found pin carries.
const SOURCE_MAX: usize = 64;

/// A pin a caller gives with an address.
#[derive(Debug, Clone, PartialEq)]
pub enum GivenPin {
    /// Dropped or moved by hand: exact by definition.
    Manual { latitude: f64, longitude: f64 },
    /// A candidate the address search found for the address given beside it.
    Found {
        latitude: f64,
        longitude: f64,
        /// `house`, `street` or `locality`.
        precision: String,
        /// The dataset it came from.
        source: String,
        place_confirmed: bool,
    },
}

/// What a ticket's place is chosen from.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaceSource {
    /// A site, or a location inside one. Given a location alone, the site
    /// is the one it's in.
    Site {
        site_id: Option<i32>,
        location_id: Option<i32>,
    },
    /// One of a person's addresses, read under the contact rule by the
    /// caller (`handlers::user_contact::guard_contact_access`), with its pin
    /// while the workspace's map is on and the pin stands for this text
    /// (`repository::address_pins`): placed, or settled as not found.
    PersonAddress {
        person: Uuid,
        /// `work`, `home` or `other`.
        address_type: String,
        address: AddressParts,
        pin: Option<TicketPlacePin>,
    },
    /// An address typed, or found by search, with its pin if one was given.
    Typed {
        address: AddressParts,
        pin: Option<GivenPin>,
    },
    /// A pin and nothing else.
    Pin { latitude: f64, longitude: f64 },
}

/// A place to set on a ticket.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceInput {
    pub source: PlaceSource,
    /// Someone's home, or not ("this is a business"). `None` takes the
    /// source's answer: a residential site or a home address is a home, and
    /// so is a typed address or a pin with no site.
    pub residential: Option<bool>,
}

/// What the geocoder answered for a copy's address, asked by the handler
/// before the write ([`needs_geocode`]). The write keeps it only while the
/// copy it makes still hashes as `hash` and still has no pin.
#[derive(Debug, Clone, PartialEq)]
pub struct Geocoded {
    pub hash: String,
    pub answer: GeocodeAnswer,
}

/// A ticket's place as staff read it, with whether its site has moved.
#[derive(Debug, Clone)]
pub struct PlaceView {
    pub place: TicketPlace,
    /// On an open ticket linked to a site whose address no longer hashes as
    /// the copy: when the site's address changed. The card asks whether to
    /// follow.
    pub site_moved_at: Option<DateTime<Utc>>,
}

/// The sync record of a ticket's place: ids and flags, never the address,
/// the pin or the name path. Every emit and the bootstrap send this.
pub fn sync_payload(place: &TicketPlace) -> Value {
    json!({
        "ticket_id": place.ticket_id,
        "site_id": place.site_id,
        "location_id": place.location_id,
        "origin": place.origin,
        "residential": place.residential,
        "has_point": place.latitude.is_some(),
        "precision": place.precision(),
        "updated_at": place.updated_at,
    })
}

/// A ticket's place as the REST routes give it to staff: the link, the copy
/// with its one-line address and pin, and `site_moved` when the card should
/// ask.
pub fn rest_json(view: &PlaceView) -> Value {
    let p = &view.place;
    json!({
        "ticket_id": p.ticket_id,
        "site_id": p.site_id,
        "location_id": p.location_id,
        "label": p.label,
        "street": p.street,
        "city": p.city,
        "region": p.region,
        "postal_code": p.postal_code,
        "country": p.country,
        "address": p.address_line(),
        "latitude": p.latitude,
        "longitude": p.longitude,
        "has_point": p.latitude.is_some(),
        "precision": p.precision(),
        "place_confirmed": p.geocode_place_confirmed,
        "geocode_source": p.geocode_source,
        "address_hash": p.address_hash,
        "origin": p.origin,
        "origin_type": p.origin_type,
        "origin_person_uuid": p.origin_person_uuid,
        "residential": p.residential,
        "site_moved": view.site_moved_at.map(|at| json!({ "at": at })),
        "created_by": p.created_by,
        "created_at": p.created_at,
        "updated_at": p.updated_at,
    })
}

// ---- Building the copy ------------------------------------------------------

fn optional_text(
    field: &'static str,
    value: Option<String>,
    max: usize,
) -> Result<Option<String>, PlaceError> {
    let value = trimmed(value);
    check_len(field, value.as_deref(), max)?;
    Ok(value)
}

/// `address` trimmed, blanks dropped, each part within its column.
fn clean_address(address: AddressParts) -> Result<AddressParts, PlaceError> {
    Ok(AddressParts {
        street: optional_text("street", address.street, STREET_MAX)?,
        city: optional_text("city", address.city, TOWN_MAX)?,
        region: optional_text("region", address.region, TOWN_MAX)?,
        postal_code: optional_text("postal_code", address.postal_code, POSTAL_CODE_MAX)?,
        country: optional_text("country", address.country, TOWN_MAX)?,
    })
}

/// `text` cut to `max` characters.
fn clip(text: String, max: usize) -> String {
    if text.chars().count() <= max {
        text
    } else {
        text.chars().take(max).collect()
    }
}

/// A copy of `address` with no link, no pin and no flags yet.
fn unpinned(origin: PlaceOrigin, address: &AddressParts) -> TicketPlaceCopy {
    TicketPlaceCopy {
        site_id: None,
        location_id: None,
        label: None,
        street: address.street.clone(),
        city: address.city.clone(),
        region: address.region.clone(),
        postal_code: address.postal_code.clone(),
        country: address.country.clone(),
        latitude: None,
        longitude: None,
        geocode_precision: None,
        geocode_source: None,
        geocode_place_confirmed: None,
        geocoded_at: None,
        geocoded_hash: None,
        address_hash: sites::address_fields(address).address_hash(),
        origin: origin.as_str().to_string(),
        origin_type: None,
        origin_person_uuid: None,
        residential: false,
    }
}

fn set_pin(copy: &mut TicketPlaceCopy, pin: TicketPlacePin) {
    copy.latitude = pin.latitude;
    copy.longitude = pin.longitude;
    copy.geocode_precision = pin.geocode_precision;
    copy.geocode_source = pin.geocode_source;
    copy.geocode_place_confirmed = pin.geocode_place_confirmed;
    copy.geocoded_at = pin.geocoded_at;
    copy.geocoded_hash = pin.geocoded_hash;
}

/// A pin set by hand: exact, so no precision.
fn manual_pin(latitude: f64, longitude: f64) -> TicketPlacePin {
    TicketPlacePin {
        latitude: Some(latitude),
        longitude: Some(longitude),
        geocode_precision: None,
        geocode_source: Some(MANUAL_PIN_SOURCE.to_string()),
        geocode_place_confirmed: None,
        geocoded_at: None,
        geocoded_hash: None,
    }
}

/// The site's pin, as it stands, with where it came from.
fn site_pin(site: &Site) -> TicketPlacePin {
    TicketPlacePin {
        latitude: site.latitude,
        longitude: site.longitude,
        geocode_precision: site.geocode_precision.clone(),
        geocode_source: site.geocode_source.clone(),
        geocode_place_confirmed: site.geocode_place_confirmed,
        geocoded_at: site.geocoded_at,
        geocoded_hash: site.geocoded_hash.clone(),
    }
}

/// The pin a place at `site`, and at the location whose own pin is
/// `location_pin` if any, takes: the location's own, else the site's.
fn place_pin(site: &Site, location_pin: Option<(f64, f64)>) -> TicketPlacePin {
    match location_pin {
        Some((lat, lon)) => manual_pin(lat, lon),
        None => site_pin(site),
    }
}

fn own_pin(location: &SiteLocation) -> Option<(f64, f64)> {
    location.latitude.zip(location.longitude)
}

/// The word a found pin's precision is stored as.
fn precision_key(precision: &str) -> Result<String, PlaceError> {
    match precision.trim() {
        p @ ("house" | "street" | "locality") => Ok(p.to_string()),
        _ => Err(PlaceError::Invalid {
            field: "precision",
            message: "precision is house, street or locality".into(),
        }),
    }
}

/// `copy` with the pin a caller gave beside its address.
fn give_pin(copy: &mut TicketPlaceCopy, pin: &GivenPin) -> Result<(), PlaceError> {
    match pin {
        GivenPin::Manual {
            latitude,
            longitude,
        } => {
            check_coordinates(*latitude, *longitude)?;
            set_pin(copy, manual_pin(*latitude, *longitude));
        }
        GivenPin::Found {
            latitude,
            longitude,
            precision,
            source,
            place_confirmed,
        } => {
            check_coordinates(*latitude, *longitude)?;
            let source = super::required_name("source", source, SOURCE_MAX)?;
            set_pin(
                copy,
                TicketPlacePin {
                    latitude: Some(*latitude),
                    longitude: Some(*longitude),
                    geocode_precision: Some(precision_key(precision)?),
                    geocode_source: Some(source),
                    geocode_place_confirmed: Some(*place_confirmed),
                    geocoded_at: Some(Utc::now()),
                    // Found for this text: not searched again until it changes.
                    geocoded_hash: copy.address_hash.clone(),
                },
            );
        }
    }
    Ok(())
}

/// The site `id` for a copy, when `reader` sees it, held still until the
/// write commits: a pin correction running at the same time either finishes
/// first, and the copy takes its pin, or waits, and then finds the copy.
fn site_for_copy(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Site, PlaceError> {
    sites::get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
    Ok(site_rows::table
        .find(id)
        .for_share()
        .select(Site::as_select())
        .first(conn)?)
}

/// The name path of `location` in `site`, or the site's name alone.
fn name_path(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site: &Site,
    location: Option<&SiteLocation>,
) -> Result<String, PlaceError> {
    let path = match location {
        Some(location) => {
            let rows = super::locations::tree(conn, reader, site.id, true)?;
            super::locations::name_paths(&site.name, &rows).remove(&location.id)
        }
        None => None,
    };
    Ok(clip(path.unwrap_or_else(|| site.name.clone()), LABEL_MAX))
}

/// The copy of a site, or of a location inside one: the link, the site's
/// address, the location's own pin or the site's, the name path, and the
/// site's residential answer. An archived site or location can't be chosen,
/// though a place already linked to one can be copied from it again.
fn site_copy(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: Option<i32>,
    location_id: Option<i32>,
    choosing: bool,
) -> Result<TicketPlaceCopy, PlaceError> {
    let location = match location_id {
        Some(id) => Some(super::locations::get(conn, reader, id)?.ok_or(PlaceError::NotFound)?),
        None => None,
    };
    let site_id = match (site_id, &location) {
        (Some(site), Some(location)) if location.site_id != site => {
            return Err(PlaceError::NotFound)
        }
        (Some(site), _) => site,
        (None, Some(location)) => location.site_id,
        (None, None) => return Err(PlaceError::Required("site_id")),
    };
    let site = site_for_copy(conn, reader, site_id)?;
    if choosing && site.archived_at.is_some() {
        return Err(PlaceError::Invalid {
            field: "site_id",
            message: "that site is archived".into(),
        });
    }
    if choosing && location.as_ref().is_some_and(|l| l.archived_at.is_some()) {
        return Err(PlaceError::Invalid {
            field: "location_id",
            message: "that location is archived".into(),
        });
    }
    let label = name_path(conn, reader, &site, location.as_ref())?;
    let mut copy = unpinned(PlaceOrigin::Site, &site.address_parts());
    copy.site_id = Some(site.id);
    copy.location_id = location.as_ref().map(|l| l.id);
    copy.label = Some(label);
    copy.residential = site.residential;
    copy.origin_person_uuid = if site.residential {
        site.origin_person_uuid
    } else {
        None
    };
    set_pin(
        &mut copy,
        place_pin(&site, location.as_ref().and_then(own_pin)),
    );
    Ok(copy)
}

fn resolve_with(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    input: &PlaceInput,
    choosing: bool,
) -> Result<TicketPlaceCopy, PlaceError> {
    access::require_writer(reader)?;
    let mut copy = match &input.source {
        PlaceSource::Site {
            site_id,
            location_id,
        } => site_copy(conn, reader, *site_id, *location_id, choosing)?,
        PlaceSource::PersonAddress {
            person,
            address_type,
            address,
            pin,
        } => {
            let address = clean_address(address.clone())?;
            let origin_type = match address_type.trim() {
                t @ ("work" | "home" | "other") => t.to_string(),
                _ => {
                    return Err(PlaceError::Invalid {
                        field: "address_type",
                        message: "an address is work, home or other".into(),
                    })
                }
            };
            let mut copy = unpinned(PlaceOrigin::PersonAddress, &address);
            // The address's own pin, only while it stands for the text copied.
            if let Some(pin) = pin.clone().filter(|p| {
                p.geocoded_hash.is_some()
                    && p.geocoded_hash == copy.address_hash
                    && match (p.latitude, p.longitude) {
                        (Some(lat), Some(lon)) => check_coordinates(lat, lon).is_ok(),
                        (None, None) => true,
                        _ => false,
                    }
            }) {
                set_pin(&mut copy, pin);
            }
            copy.residential = origin_type == "home";
            copy.origin_type = Some(origin_type);
            copy.origin_person_uuid = Some(*person);
            copy
        }
        PlaceSource::Typed { address, pin } => {
            let address = clean_address(address.clone())?;
            let mut copy = unpinned(PlaceOrigin::Typed, &address);
            copy.residential = true;
            if let Some(pin) = pin {
                give_pin(&mut copy, pin)?;
            }
            copy
        }
        PlaceSource::Pin {
            latitude,
            longitude,
        } => {
            check_coordinates(*latitude, *longitude)?;
            let mut copy = unpinned(PlaceOrigin::Pin, &AddressParts::default());
            copy.residential = true;
            set_pin(&mut copy, manual_pin(*latitude, *longitude));
            copy
        }
    };
    if let Some(residential) = input.residential {
        check_marker(&copy.origin, copy.origin_type.as_deref(), residential)?;
        copy.residential = residential;
    }
    if copy.site_id.is_none() && copy.address_parts().is_empty() && copy.latitude.is_none() {
        return Err(PlaceError::Empty);
    }
    Ok(copy)
}

/// Whether a place from `origin` may be marked `residential` by hand. A copy
/// of someone's home address stays a home: the person's own record says so,
/// and the erasure of their data reads the marker. Changing the address's
/// type on the person is the way to say otherwise.
fn check_marker(
    origin: &str,
    origin_type: Option<&str>,
    residential: bool,
) -> Result<(), PlaceError> {
    if !residential && origin == PlaceOrigin::PersonAddress.as_str() && origin_type == Some("home")
    {
        return Err(PlaceError::Invalid {
            field: "residential",
            message: "a copy of someone's home address stays a home; change the address's type \
                      on the person instead"
                .into(),
        });
    }
    Ok(())
}

/// The copy `input` makes, read as `reader`, without writing it: the handler
/// reads it to know whether to ask the geocoder ([`needs_geocode`]).
/// Refused as not found when the reader can't see the site or location, and
/// as empty when there is nothing to place.
pub fn resolve(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    input: &PlaceInput,
) -> Result<TicketPlaceCopy, PlaceError> {
    resolve_with(conn, reader, input, true)
}

/// Whether to ask the geocoder for `copy`'s address: it has text, no pin,
/// and no answer yet for this text (a site already tried, or found nothing).
pub fn needs_geocode(copy: &TicketPlaceCopy) -> bool {
    copy.latitude.is_none()
        && copy.address_hash.is_some()
        && copy.geocoded_hash != copy.address_hash
}

/// `copy` with the geocoder's answer, when it is for the copy's text and
/// the copy still needs one.
fn take_geocoded(copy: &mut TicketPlaceCopy, geocoded: Option<&Geocoded>) {
    let Some(geocoded) = geocoded else { return };
    if !needs_geocode(copy) || copy.address_hash.as_deref() != Some(geocoded.hash.as_str()) {
        return;
    }
    let settled = Some(geocoded.hash.clone());
    match &geocoded.answer {
        GeocodeAnswer::Pin {
            latitude,
            longitude,
            precision,
            source,
            place_confirmed,
        } => {
            if check_coordinates(*latitude, *longitude).is_err() {
                return;
            }
            set_pin(
                copy,
                TicketPlacePin {
                    latitude: Some(*latitude),
                    longitude: Some(*longitude),
                    geocode_precision: Some(precision.to_string()),
                    geocode_source: Some(clip(source.clone(), SOURCE_MAX)),
                    geocode_place_confirmed: Some(*place_confirmed),
                    geocoded_at: Some(Utc::now()),
                    geocoded_hash: settled,
                },
            );
        }
        GeocodeAnswer::NothingFound => {
            copy.geocoded_at = Some(Utc::now());
            copy.geocoded_hash = settled;
        }
    }
}

// ---- Reads ------------------------------------------------------------------

/// The ticket's place row, when `reader` sees it.
fn current(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> QueryResult<Option<TicketPlace>> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(None);
    };
    query
        .filter(ticket_places::ticket_id.eq(ticket_id))
        .select(TicketPlace::as_select())
        .first(conn)
        .optional()
}

/// When the place's site moved away from the copy, while the ticket is
/// open and nobody has answered Keep to that move; `None` otherwise.
fn site_moved_at(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    place: &TicketPlace,
) -> QueryResult<Option<DateTime<Utc>>> {
    Ok(site_move_date(conn, reader, place)?
        .filter(|moved| place.site_move_kept_at.is_none_or(|kept| kept < *moved)))
}

/// When the place's site moved away from the copy, while the ticket is
/// open, whatever anyone answered; `None` otherwise.
fn site_move_date(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    place: &TicketPlace,
) -> QueryResult<Option<DateTime<Utc>>> {
    let Some(site_id) = place.site_id else {
        return Ok(None);
    };
    let closed: bool = tickets::table
        .find(place.ticket_id)
        .select(tickets::closed_at.is_not_null())
        .first::<bool>(conn)
        .optional()?
        .unwrap_or(true);
    if closed {
        return Ok(None);
    }
    let Some(site) = sites::get(conn, reader, site_id)? else {
        return Ok(None);
    };
    if site.address_hash == place.address_hash {
        return Ok(None);
    }
    Ok(Some(site.address_changed_at.unwrap_or(site.updated_at)))
}

/// The ticket's place as `reader` sees it, with whether its site has moved.
/// `None` when it has none, or the reader can't see it: the two read the
/// same.
pub fn get(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> QueryResult<Option<PlaceView>> {
    let Some(place) = current(conn, reader, ticket_id)? else {
        return Ok(None);
    };
    let site_moved_at = site_moved_at(conn, reader, &place)?;
    Ok(Some(PlaceView {
        place,
        site_moved_at,
    }))
}

/// Whether `reader` sees any ticket's place: the `has_ticket_places`
/// capability flag.
pub fn has_ticket_places(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<bool> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(false);
    };
    Ok(query
        .select(ticket_places::ticket_id)
        .first::<i32>(conn)
        .optional()?
        .is_some())
}

/// Every ticket's place `reader` sees, as sync rows: the bootstrap
/// snapshot's.
pub fn snapshot_rows(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Value>> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(Vec::new());
    };
    Ok(query
        .order(ticket_places::ticket_id)
        .select(TicketPlace::as_select())
        .load(conn)?
        .iter()
        .map(sync_payload)
        .collect())
}

/// Where a ticket's place is, by name: the link and the name path, never
/// the address or the pin. What a place's timeline says of a ticket there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaceLink {
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
    /// The name path as chosen; `None` for an unnamed address.
    pub label: Option<String>,
}

/// The links of the places of `ticket_ids` that `reader` sees, by ticket.
pub fn links(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_ids: &[i32],
) -> QueryResult<HashMap<i32, PlaceLink>> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(HashMap::new());
    };
    if ticket_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(i32, Option<i32>, Option<i32>, Option<String>)> = query
        .filter(ticket_places::ticket_id.eq_any(ticket_ids.to_vec()))
        .select((
            ticket_places::ticket_id,
            ticket_places::site_id,
            ticket_places::location_id,
            ticket_places::label,
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(ticket_id, site_id, location_id, label)| {
            (
                ticket_id,
                PlaceLink {
                    site_id,
                    location_id,
                    label: site_id.and(label),
                },
            )
        })
        .collect())
}

// ---- Ticket list filters ----------------------------------------------------

/// What a ticket list asks of the tickets' places.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlaceFilter {
    /// Jobs at this site, wherever inside it.
    pub site_id: Option<i32>,
    /// Jobs at this location or any inside it.
    pub location_id: Option<i32>,
    /// Jobs at this address, by its hash. Staff only.
    pub address_hash: Option<String>,
}

impl PlaceFilter {
    pub fn is_empty(&self) -> bool {
        self.site_id.is_none() && self.location_id.is_none() && self.address_hash.is_none()
    }
}

/// A [`PlaceFilter`] with the location's subtree read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolvedPlaceFilter {
    site_id: Option<i32>,
    /// The location and every one inside it; empty for a location the
    /// reader can't see, which matches nothing.
    location_ids: Option<Vec<i32>>,
    address_hash: Option<String>,
}

/// Read what `filter` needs: the locations inside the one it names.
pub fn resolve_filter(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    filter: &PlaceFilter,
) -> QueryResult<ResolvedPlaceFilter> {
    let location_ids = match filter.location_id {
        None => None,
        Some(id) => Some(match super::locations::get(conn, reader, id)? {
            None => Vec::new(),
            Some(location) => match access::locations_query(reader) {
                None => Vec::new(),
                Some(query) => {
                    let rows: Vec<SiteLocation> = query
                        .filter(site_locations::site_id.eq(location.site_id))
                        .select(SiteLocation::as_select())
                        .load(conn)?;
                    super::locations::subtree(&rows, id)
                }
            },
        }),
    };
    Ok(ResolvedPlaceFilter {
        site_id: filter.site_id,
        location_ids,
        address_hash: filter
            .address_hash
            .as_deref()
            .map(str::trim)
            .filter(|h| !h.is_empty())
            .map(str::to_string),
    })
}

/// `query` narrowed to the tickets whose place matches `filter`. A reader
/// who sees no ticket's place gets no ticket, whatever the filter names, so
/// a list and its total say nothing about places they can't see.
pub fn narrow_tickets<'a>(
    query: tickets::BoxedQuery<'a, Pg>,
    reader: &PlaceReader,
    filter: &ResolvedPlaceFilter,
) -> tickets::BoxedQuery<'a, Pg> {
    let Some(mut places) = access::ticket_places_query(reader) else {
        return query.filter(sql::<Bool>("FALSE"));
    };
    if let Some(site_id) = filter.site_id {
        places = places.filter(ticket_places::site_id.eq(site_id));
    }
    if let Some(ids) = &filter.location_ids {
        places = places.filter(ticket_places::location_id.eq_any(ids.clone()));
    }
    if let Some(hash) = &filter.address_hash {
        places = places.filter(ticket_places::address_hash.eq(hash.clone()));
    }
    query.filter(tickets::id.eq_any(places.select(ticket_places::ticket_id)))
}

// ---- Writes -----------------------------------------------------------------

/// The ticket `ticket_id`, locked against other writes to it until the
/// transaction ends, when it is open. A closed ticket's place never changes.
fn lock_open_ticket(conn: &mut DbConnection, ticket_id: i32) -> Result<Ticket, PlaceError> {
    let ticket: Ticket = tickets::table
        .find(ticket_id)
        .for_no_key_update()
        .first(conn)
        .optional()?
        .ok_or(PlaceError::NotFound)?;
    if ticket.closed_at.is_some() {
        return Err(PlaceError::TicketClosed);
    }
    Ok(ticket)
}

fn emit_place(
    conn: &mut DbConnection,
    ticket: &Ticket,
    op: SyncOp,
    event_type: &'static str,
    place: &TicketPlace,
) -> QueryResult<()> {
    let groups = groups::for_ticket(conn, ticket)?;
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::TicketPlace,
            aggregate_id: place.ticket_id.to_string(),
            op,
            event_type,
            data: sync_payload(place),
            groups,
            causation_id: None,
        },
    )?;
    Ok(())
}

/// Send `places` again as `event_type`, with one read of their tickets.
fn emit_places(
    conn: &mut DbConnection,
    places: &[TicketPlace],
    op: SyncOp,
    event_type: &'static str,
) -> QueryResult<()> {
    if places.is_empty() {
        return Ok(());
    }
    let ids: Vec<i32> = places.iter().map(|p| p.ticket_id).collect();
    let tickets: Vec<Ticket> = tickets::table.filter(tickets::id.eq_any(&ids)).load(conn)?;
    let by_ticket = groups::for_tickets(conn, &tickets)?;
    for place in places {
        let Some(groups) = by_ticket.get(&place.ticket_id) else {
            continue;
        };
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::TicketPlace,
                aggregate_id: place.ticket_id.to_string(),
                op,
                event_type,
                data: if op == SyncOp::Delete {
                    json!({ "ticket_id": place.ticket_id })
                } else {
                    sync_payload(place)
                },
                groups: groups.clone(),
                causation_id: None,
            },
        )?;
    }
    Ok(())
}

/// Set the ticket's place, replacing any it had, as `input` names it, with
/// the geocoder's answer when the copy has text and no pin. The ticket must
/// be open. `actor` is recorded as the creator of a new place.
pub fn set_place(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
    input: &PlaceInput,
    geocoded: Option<&Geocoded>,
    actor: Option<Uuid>,
) -> Result<TicketPlace, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let ticket = lock_open_ticket(conn, ticket_id)?;
        let mut copy = resolve_with(conn, reader, input, true)?;
        take_geocoded(&mut copy, geocoded);
        let existed = current(conn, reader, ticket_id)?.is_some();
        let place: TicketPlace = diesel::insert_into(ticket_places::table)
            .values((
                ticket_places::ticket_id.eq(ticket_id),
                ticket_places::created_by.eq(actor),
                &copy,
            ))
            .on_conflict(ticket_places::ticket_id)
            .do_update()
            // A new copy is a new question: Keep answered the old one.
            .set((
                &copy,
                ticket_places::site_move_kept_at.eq(None::<DateTime<Utc>>),
            ))
            .returning(TicketPlace::as_returning())
            .get_result(conn)?;
        let (op, event) = if existed {
            (SyncOp::Update, CHANGED)
        } else {
            (SyncOp::Insert, ADDED)
        };
        // emit::record fires inside emit_place.
        emit_place(conn, &ticket, op, event, &place)?;
        Ok(place)
    })
}

/// The copy a requester's choice in the portal's Where field makes (P16):
/// a live site the places rule opens to them that isn't a home, or a live
/// location inside one, linked and copied as staff's picker copies it. The
/// same set `super::portal` offers and shows back. Anything else (a site
/// they can't see, an archived one, a home, an id that doesn't exist) is
/// not found, all alike. Staff and the system choose through
/// [`set_place`].
pub fn requester_copy(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: Option<i32>,
    location_id: Option<i32>,
) -> Result<TicketPlaceCopy, PlaceError> {
    if !matches!(reader, PlaceReader::Requester { .. }) {
        return Err(PlaceError::NotFound);
    }
    let copy = match site_copy(conn, reader, site_id, location_id, true) {
        Ok(copy) => copy,
        Err(PlaceError::Db(e)) => return Err(PlaceError::Db(e)),
        Err(_) => return Err(PlaceError::NotFound),
    };
    if copy.residential {
        return Err(PlaceError::NotFound);
    }
    Ok(copy)
}

/// Place a requester's own new request where they said it is, in the same
/// transaction that opens it (the portal's Where field, P16). Refused as
/// not found unless `reader` is the ticket's requester, the ticket is open
/// and has no place yet, and the choice is one [`requester_copy`] takes. No
/// geocoder: a site's copy carries the site's own pin. `actor` is recorded
/// as the place's creator.
pub fn place_new_request(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
    site_id: Option<i32>,
    location_id: Option<i32>,
    actor: Option<Uuid>,
) -> Result<TicketPlace, PlaceError> {
    let PlaceReader::Requester { user } = reader else {
        return Err(PlaceError::NotFound);
    };
    conn.transaction(|conn| {
        let ticket = lock_open_ticket(conn, ticket_id)?;
        if ticket.requester_uuid != Some(*user) {
            return Err(PlaceError::NotFound);
        }
        let placed = ticket_places::table
            .find(ticket_id)
            .select(ticket_places::ticket_id)
            .first::<i32>(conn)
            .optional()?;
        if placed.is_some() {
            return Err(PlaceError::NotFound);
        }
        let copy = requester_copy(conn, reader, site_id, location_id)?;
        let place: TicketPlace = diesel::insert_into(ticket_places::table)
            .values((
                ticket_places::ticket_id.eq(ticket_id),
                ticket_places::created_by.eq(actor),
                &copy,
            ))
            .returning(TicketPlace::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_place.
        emit_place(conn, &ticket, SyncOp::Insert, ADDED, &place)?;
        Ok(place)
    })
}

/// Take the ticket's place off. The ticket must be open. `false` when it
/// had none.
pub fn clear_place(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> Result<bool, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let ticket = lock_open_ticket(conn, ticket_id)?;
        if current(conn, reader, ticket_id)?.is_none() {
            return Ok(false);
        }
        diesel::delete(ticket_places::table.find(ticket_id)).execute(conn)?;
        let groups = groups::for_ticket(conn, &ticket)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::TicketPlace,
                aggregate_id: ticket_id.to_string(),
                op: SyncOp::Delete,
                event_type: REMOVED,
                data: json!({ "ticket_id": ticket_id }),
                groups,
                causation_id: None,
            },
        )?;
        Ok(true)
    })
}

/// What copying the ticket's place again from its site takes: the same site
/// and location, and the residential answer the place has now. Refused when
/// the place isn't linked to a site.
pub fn refresh_input(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> Result<PlaceInput, PlaceError> {
    let place = current(conn, reader, ticket_id)?.ok_or(PlaceError::NotFound)?;
    let Some(site_id) = place.site_id else {
        return Err(PlaceError::NotLinked);
    };
    Ok(PlaceInput {
        source: PlaceSource::Site {
            site_id: Some(site_id),
            location_id: place.location_id,
        },
        residential: Some(place.residential),
    })
}

/// The copy [`refresh_place`] would write, for the handler to geocode first.
pub fn refresh_copy(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> Result<TicketPlaceCopy, PlaceError> {
    let input = refresh_input(conn, reader, ticket_id)?;
    resolve_with(conn, reader, &input, false)
}

/// Copy the ticket's place again from its site: the answer Update gives when
/// the site has moved. The ticket must be open and its place linked to a
/// site, which may since have been archived. The creator stays.
pub fn refresh_place(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
    geocoded: Option<&Geocoded>,
) -> Result<TicketPlace, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let ticket = lock_open_ticket(conn, ticket_id)?;
        let input = refresh_input(conn, reader, ticket_id)?;
        let mut copy = resolve_with(conn, reader, &input, false)?;
        take_geocoded(&mut copy, geocoded);
        let place: TicketPlace = diesel::update(ticket_places::table.find(ticket_id))
            .set((
                &copy,
                ticket_places::site_move_kept_at.eq(None::<DateTime<Utc>>),
            ))
            .returning(TicketPlace::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_place.
        emit_place(conn, &ticket, SyncOp::Update, CHANGED, &place)?;
        Ok(place)
    })
}

/// Answer Keep to the site's move: the copy stays as it is, and the date of
/// the move is stored on the place, so the card stops asking every agent
/// until the site moves again. The ticket must be open and its place linked
/// to a site. With no move to answer (the site is where the copy says, or
/// Keep was answered already), nothing is written. The place is answered
/// either way, as it now reads.
pub fn keep_site_move(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> Result<PlaceView, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let ticket = lock_open_ticket(conn, ticket_id)?;
        let place = current(conn, reader, ticket_id)?.ok_or(PlaceError::NotFound)?;
        if place.site_id.is_none() {
            return Err(PlaceError::NotLinked);
        }
        // The move's own date, not now: a move made after this read and
        // before the write has a later date, and still asks.
        let Some(moved_at) = site_moved_at(conn, reader, &place)? else {
            return Ok(PlaceView {
                place,
                site_moved_at: None,
            });
        };
        let place: TicketPlace = diesel::update(ticket_places::table.find(ticket_id))
            .set(ticket_places::site_move_kept_at.eq(Some(moved_at)))
            .returning(TicketPlace::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_place.
        emit_place(conn, &ticket, SyncOp::Update, SITE_MOVE_KEPT, &place)?;
        Ok(PlaceView {
            place,
            site_moved_at: None,
        })
    })
}

/// Mark the ticket's place as someone's home, or clear the marker ("this is
/// a business"), keeping the copy as it is. The ticket must be open and its
/// place not a site's: a site's place takes the site's answer, changed on
/// the site. A copy of someone's home address stays a home
/// ([`check_marker`]). Marked as it already is, nothing is written. The
/// change goes out as [`CHANGED`], so history says the place changed and
/// never what it is.
///
/// What the marker decides for a place that isn't a site: whether erasing
/// the person it is tied to cuts it to its suburb. An address that is the
/// person's own home is cut whatever it is marked ([`tied_to`]). Requesters never see such a place, marked or not
/// (`access::requester_ticket_places_query` needs a site).
pub fn set_residential(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
    residential: bool,
) -> Result<PlaceView, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let ticket = lock_open_ticket(conn, ticket_id)?;
        let place = current(conn, reader, ticket_id)?.ok_or(PlaceError::NotFound)?;
        if place.site_id.is_some() {
            return Err(PlaceError::Invalid {
                field: "residential",
                message: "a site's place is a home when the site is one; change it on the site"
                    .into(),
            });
        }
        check_marker(&place.origin, place.origin_type.as_deref(), residential)?;
        if place.residential == residential {
            return Ok(PlaceView {
                place,
                site_moved_at: None,
            });
        }
        let place: TicketPlace = diesel::update(ticket_places::table.find(ticket_id))
            .set(ticket_places::residential.eq(residential))
            .returning(TicketPlace::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_place.
        emit_place(conn, &ticket, SyncOp::Update, CHANGED, &place)?;
        Ok(PlaceView {
            place,
            site_moved_at: None,
        })
    })
}

// ---- Placing copies on the map ----------------------------------------------

/// The open tickets whose copied address `reader` sees waiting for the
/// geocoder ([`needs_geocode`]): text, no pin, and no answer for that text.
/// Up to `limit` after ticket `after`, by ticket: the background job places
/// them (`services::location::backfill`). A closed ticket's copy is never
/// among them: it shows what was true on the day.
pub fn waiting_for_geocoder(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    after: i32,
    limit: i64,
) -> QueryResult<Vec<TicketPlace>> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(ticket_places::latitude.is_null())
        .filter(ticket_places::address_hash.is_not_null())
        .filter(ticket_places::geocoded_hash.is_distinct_from(ticket_places::address_hash))
        .filter(ticket_places::ticket_id.gt(after))
        .filter(
            ticket_places::ticket_id.eq_any(
                tickets::table
                    .filter(tickets::closed_at.is_null())
                    .select(tickets::id),
            ),
        )
        .order(ticket_places::ticket_id)
        .limit(limit)
        .select(TicketPlace::as_select())
        .load(conn)
}

/// Record what the geocoder made of the copied address of ticket
/// `ticket_id`, which hashed to `hash`, as a save would have
/// ([`take_geocoded`]'s rule). Nothing is written once the ticket is closed
/// or gone, or when its place has moved on since it was read: other text, a
/// pin (dropped by hand, or followed from its site), or an answer already
/// settled for this text. The place goes out as [`PLACED`]. Answers the
/// place when it wrote.
pub fn record_geocode(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
    hash: &str,
    answer: &GeocodeAnswer,
) -> Result<Option<TicketPlace>, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let ticket = match lock_open_ticket(conn, ticket_id) {
            Ok(ticket) => ticket,
            Err(PlaceError::NotFound | PlaceError::TicketClosed) => return Ok(None),
            Err(e) => return Err(e),
        };
        let Some(place) = current(conn, reader, ticket_id)? else {
            return Ok(None);
        };
        if place.latitude.is_some()
            || place.address_hash.as_deref() != Some(hash)
            || place.geocoded_hash.as_deref() == Some(hash)
        {
            return Ok(None);
        }
        let settled = Some(hash.to_string());
        let pin = match answer {
            GeocodeAnswer::Pin {
                latitude,
                longitude,
                precision,
                source,
                place_confirmed,
            } => {
                check_coordinates(*latitude, *longitude)?;
                TicketPlacePin {
                    latitude: Some(*latitude),
                    longitude: Some(*longitude),
                    geocode_precision: Some(precision.to_string()),
                    geocode_source: Some(clip(source.clone(), SOURCE_MAX)),
                    geocode_place_confirmed: Some(*place_confirmed),
                    geocoded_at: Some(Utc::now()),
                    geocoded_hash: settled,
                }
            }
            GeocodeAnswer::NothingFound => TicketPlacePin {
                latitude: None,
                longitude: None,
                geocode_precision: None,
                geocode_source: None,
                geocode_place_confirmed: None,
                geocoded_at: Some(Utc::now()),
                geocoded_hash: settled,
            },
        };
        // The conditions again in the write: a site's pin correction doesn't
        // take the ticket's lock, so it may have reached the copy since the
        // read.
        let placed: Option<TicketPlace> = diesel::update(
            ticket_places::table
                .find(ticket_id)
                .filter(ticket_places::latitude.is_null())
                .filter(ticket_places::address_hash.eq(hash))
                .filter(ticket_places::geocoded_hash.is_distinct_from(hash)),
        )
        .set(&pin)
        .returning(TicketPlace::as_returning())
        .get_result(conn)
        .optional()?;
        let Some(placed) = placed else {
            return Ok(None);
        };
        // emit::record fires inside emit_place.
        emit_place(conn, &ticket, SyncOp::Update, PLACED, &placed)?;
        Ok(Some(placed))
    })
}

/// How far the copied addresses of open tickets `reader` sees are placed on
/// the map: the backfill's status. Closed tickets keep what they had and
/// aren't counted.
pub fn pin_counts(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<PinCounts> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(PinCounts::default());
    };
    let rows: Vec<(Option<String>, Option<String>, Option<f64>)> = query
        .filter(
            ticket_places::ticket_id.eq_any(
                tickets::table
                    .filter(tickets::closed_at.is_null())
                    .select(tickets::id),
            ),
        )
        .select((
            ticket_places::address_hash,
            ticket_places::geocoded_hash,
            ticket_places::latitude,
        ))
        .load(conn)?;
    let mut counts = PinCounts::default();
    for (address_hash, geocoded_hash, latitude) in rows {
        counts.add(match (address_hash, latitude) {
            (None, _) => PinStatus::None,
            (Some(_), Some(_)) => PinStatus::Placed,
            (Some(hash), None) if geocoded_hash.as_deref() == Some(hash.as_str()) => {
                PinStatus::NotFound
            }
            (Some(_), None) => PinStatus::Waiting,
        });
    }
    Ok(counts)
}

// sync-audit-only: clears only the geocoder's not-found mark, which no sync payload carries; the trigger's updated_at goes out with the place's next real change
/// Forget that the packs couldn't place the copied addresses of the open
/// tickets `reader` sees, so the background job searches them again: text,
/// no pin, and an answer settled for that text. A closed ticket's place is
/// never touched. Answers how many.
pub fn retry_not_found(conn: &mut DbConnection, reader: &PlaceReader) -> Result<usize, PlaceError> {
    access::require_writer(reader)?;
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(0);
    };
    let open = || {
        tickets::table
            .filter(tickets::closed_at.is_null())
            .select(tickets::id)
    };
    let ids: Vec<i32> = query
        .filter(ticket_places::latitude.is_null())
        .filter(ticket_places::address_hash.is_not_null())
        .filter(ticket_places::geocoded_hash.eq(ticket_places::address_hash))
        .filter(ticket_places::ticket_id.eq_any(open()))
        .select(ticket_places::ticket_id)
        .load(conn)?;
    if ids.is_empty() {
        return Ok(0);
    }
    // The conditions again in the write: a ticket may have closed, or a pin
    // reached its copy, since the read.
    Ok(diesel::update(
        ticket_places::table
            .filter(ticket_places::ticket_id.eq_any(&ids))
            .filter(ticket_places::ticket_id.eq_any(open()))
            .filter(ticket_places::latitude.is_null())
            .filter(ticket_places::geocoded_hash.eq(ticket_places::address_hash)),
    )
    .set((
        ticket_places::geocoded_hash.eq(None::<String>),
        ticket_places::geocoded_at.eq(None::<DateTime<Utc>>),
    ))
    .execute(conn)?)
}

// ---- When a site or location changes ----------------------------------------

/// A page of the open tickets' places at `site_id`, by ticket, after
/// `after`; with `same_address`, only the copies whose address hashes as
/// it does (`Some(None)`: an addressless site's).
fn open_page(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    location_id: Option<i32>,
    same_address: Option<Option<String>>,
    after: i32,
) -> QueryResult<Vec<TicketPlace>> {
    let Some(mut query) = access::ticket_places_query(reader) else {
        return Ok(Vec::new());
    };
    query = query
        .filter(ticket_places::site_id.eq(site_id))
        .filter(ticket_places::ticket_id.gt(after))
        .filter(
            ticket_places::ticket_id.eq_any(
                tickets::table
                    .filter(tickets::closed_at.is_null())
                    .select(tickets::id),
            ),
        );
    if let Some(location_id) = location_id {
        query = query.filter(ticket_places::location_id.eq(location_id));
    }
    if let Some(hash) = same_address {
        // An addressless site and its copies both hash to nothing, and are
        // the same address.
        query = query.filter(ticket_places::address_hash.is_not_distinct_from(hash));
    }
    query
        .order(ticket_places::ticket_id)
        .limit(FANOUT_BATCH)
        .select(TicketPlace::as_select())
        .load(conn)
}

/// Which pin moved, and so which open tickets follow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Follow {
    /// The site's pin was set or found: its tickets take it, or their
    /// location's own. A copy placed on its own (geocoded when the site had
    /// no pin) is never left without one by this.
    SitePinned,
    /// The site's pin was cleared as wrong: its tickets lose it too, unless
    /// their location has its own.
    SiteCleared,
    /// A location's own pin was set or cleared: the tickets at that
    /// location take it, or the site's (none, when the site has none).
    Location(i32),
}

/// Follow a pin correction at `site`, as it now stands, to its open tickets
/// whose copied address is still the site's: each takes its location's own
/// pin when the location has one, else the site's. Closed tickets, and
/// copies of an address the site has since left, keep theirs. Reached in the
/// transaction of the write that moved the pin, which holds the site's lock.
/// Pages of [`FANOUT_BATCH`] tickets; each changed place goes out as
/// [`PIN_FOLLOWED`]. Answers how many changed.
pub fn follow_site_pin(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site: &Site,
    follow: Follow,
) -> Result<usize, PlaceError> {
    access::require_writer(reader)?;
    let at_location = match follow {
        Follow::Location(id) => Some(id),
        Follow::SitePinned | Follow::SiteCleared => None,
    };
    // Only a pin someone cleared takes a copy's pin away.
    let clears = follow != Follow::SitePinned;
    let Some(locations) = access::locations_query(reader) else {
        return Ok(0);
    };
    let own: HashMap<i32, (f64, f64)> = locations
        .filter(site_locations::site_id.eq(site.id))
        .filter(site_locations::latitude.is_not_null())
        .select(SiteLocation::as_select())
        .load(conn)?
        .iter()
        .filter_map(|l| own_pin(l).map(|pin| (l.id, pin)))
        .collect();
    let mut after = 0;
    let mut changed = 0;
    loop {
        let page = open_page(
            conn,
            reader,
            site.id,
            at_location,
            Some(site.address_hash.clone()),
            after,
        )?;
        let Some(last) = page.last() else { break };
        after = last.ticket_id;
        let full = page.len() as i64 == FANOUT_BATCH;
        // One statement per pin the page's places take.
        let mut moves: Vec<(TicketPlacePin, Vec<i32>)> = Vec::new();
        for place in &page {
            let want = place_pin(site, place.location_id.and_then(|l| own.get(&l).copied()));
            if TicketPlacePin::of(place) == want || (want.latitude.is_none() && !clears) {
                continue;
            }
            match moves.iter_mut().find(|(pin, _)| *pin == want) {
                Some((_, ids)) => ids.push(place.ticket_id),
                None => moves.push((want, vec![place.ticket_id])),
            }
        }
        let mut moved: Vec<TicketPlace> = Vec::new();
        for (pin, ids) in &moves {
            moved.extend(
                diesel::update(ticket_places::table.filter(ticket_places::ticket_id.eq_any(ids)))
                    .set(pin)
                    .returning(TicketPlace::as_returning())
                    .get_results::<TicketPlace>(conn)?,
            );
        }
        moved.sort_by_key(|p| p.ticket_id);
        // emit::record fires inside emit_places.
        emit_places(conn, &moved, SyncOp::Update, PIN_FOLLOWED)?;
        changed += moved.len();
        if !full {
            break;
        }
    }
    Ok(changed)
}

/// Tell each open ticket at `site` that the site's address changed: nothing
/// on the ticket is written (an address change asks), and each place goes
/// out again as [`SITE_MOVED`] so the cards that show it read it again.
/// Reached in the transaction of the edit, which holds the site's lock.
/// Pages of [`FANOUT_BATCH`] tickets. Answers how many were told.
pub fn site_moved(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site: &Site,
) -> Result<usize, PlaceError> {
    access::require_writer(reader)?;
    let mut after = 0;
    let mut told = 0;
    loop {
        let page = open_page(conn, reader, site.id, None, None, after)?;
        let Some(last) = page.last() else { break };
        after = last.ticket_id;
        // emit::record fires inside emit_places.
        emit_places(conn, &page, SyncOp::Update, SITE_MOVED)?;
        told += page.len();
        if (page.len() as i64) < FANOUT_BATCH {
            break;
        }
    }
    Ok(told)
}

/// The tickets whose place is at one of `location_ids`, read before those
/// locations are deleted.
pub fn at_locations(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    location_ids: &[i32],
) -> QueryResult<Vec<i32>> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(Vec::new());
    };
    if location_ids.is_empty() {
        return Ok(Vec::new());
    }
    query
        .filter(ticket_places::location_id.eq_any(location_ids.to_vec()))
        .select(ticket_places::ticket_id)
        .load(conn)
}

/// Send again the places of `ticket_ids`, whose location was deleted under
/// them (the foreign key cleared it). Their copies and name paths are as they
/// were, closed tickets' too.
pub fn location_deleted(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_ids: &[i32],
) -> Result<(), PlaceError> {
    access::require_writer(reader)?;
    for chunk in ticket_ids.chunks(FANOUT_BATCH as usize) {
        let Some(query) = access::ticket_places_query(reader) else {
            return Ok(());
        };
        let places: Vec<TicketPlace> = query
            .filter(ticket_places::ticket_id.eq_any(chunk.to_vec()))
            .order(ticket_places::ticket_id)
            .select(TicketPlace::as_select())
            .load(conn)?;
        // emit::record fires inside emit_places.
        emit_places(conn, &places, SyncOp::Update, LOCATION_DELETED)?;
    }
    Ok(())
}

// ---- Erasure ----------------------------------------------------------------

/// What erasure leaves of a residential copy: the suburb, region, postcode
/// and country, no street, no pin, a hash of what is left, and no tie to
/// the person. A place at one of the person's homes takes `home`, what the
/// home is called once erased; the name path of any other site stays, and an
/// unnamed address has none. `None` when nothing is left to keep: no site
/// and no text.
pub(super) fn coarsened(place: &TicketPlace, home: Option<String>) -> Option<TicketPlaceCopy> {
    let address = place.address_parts().coarsened();
    if place.site_id.is_none() && address.is_empty() {
        return None;
    }
    let mut copy = unpinned(
        PlaceOrigin::parse(&place.origin).unwrap_or(PlaceOrigin::Typed),
        &address,
    );
    copy.site_id = place.site_id;
    copy.location_id = place.location_id;
    copy.label = place.site_id.and(home.or_else(|| place.label.clone()));
    copy.origin_type = place.origin_type.clone();
    copy.origin_person_uuid = None;
    copy.residential = place.residential;
    // Settled for the text that's left: never placed again, so no pin comes
    // back to mark the street.
    copy.geocoded_at = Some(Utc::now());
    copy.geocoded_hash = copy.address_hash.clone();
    Some(copy)
}

/// The ticket places tied to `person`'s home:
///
/// - every place linked to one of `homes` (their residential sites),
///   whatever its own flag says (the site may have been marked a home after
///   the place was chosen);
/// - every copy of an address of theirs that was their home when copied, or
///   is marked one;
/// - the residential places typed or dropped, unnamed, on a ticket they
///   requested;
/// - any unnamed address among those copies and tickets that is one of their
///   home `addresses`, marked a business or not: the marker is a person's
///   guess about an address, and their own record says it is where they live.
///
/// Every workspace's `reader` reaches.
pub(super) fn tied_to(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
    homes: &[i32],
    addresses: &super::erasure::Homes,
) -> QueryResult<Vec<TicketPlace>> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok(Vec::new());
    };
    let requested = tickets::table
        .filter(tickets::requester_uuid.eq(person))
        .select(tickets::id);
    let candidates: Vec<TicketPlace> = query
        .filter(
            ticket_places::site_id
                .eq_any(homes.to_vec())
                .or(ticket_places::origin_person_uuid.eq(person))
                .or(ticket_places::site_id
                    .is_null()
                    .and(ticket_places::ticket_id.eq_any(requested))),
        )
        .order(ticket_places::ticket_id)
        .select(TicketPlace::as_select())
        .load(conn)?;
    Ok(candidates
        .into_iter()
        .filter(|p| {
            let at_their_home = p.site_id.is_some_and(|id| homes.contains(&id));
            let theirs = p.origin_person_uuid == Some(person)
                && (p.residential || p.origin_type.as_deref() == Some("home"));
            let unnamed_home =
                p.site_id.is_none() && p.origin_person_uuid.is_none() && p.residential;
            at_their_home
                || theirs
                || unnamed_home
                || (p.site_id.is_none() && addresses.hold(p.workspace_id, p))
        })
        .collect())
}

/// Coarsen `place` (see [`coarsened`]), or take it off when nothing is left,
/// and send it as [`ERASED`]. The workspace must be pinned. A closed
/// ticket's place is erased too: erasure is the one writer that may.
pub(super) fn erase(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    place: &TicketPlace,
    home: Option<String>,
) -> Result<(), PlaceError> {
    access::require_writer(reader)?;
    match coarsened(place, home) {
        Some(copy) => {
            let erased: TicketPlace = diesel::update(ticket_places::table.find(place.ticket_id))
                .set(&copy)
                .returning(TicketPlace::as_returning())
                .get_result(conn)?;
            // emit::record fires inside emit_places.
            emit_places(conn, &[erased], SyncOp::Update, ERASED)?;
        }
        None => {
            diesel::delete(ticket_places::table.find(place.ticket_id)).execute(conn)?;
            // emit::record fires inside emit_places.
            emit_places(conn, std::slice::from_ref(place), SyncOp::Delete, ERASED)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> TicketPlace {
        TicketPlace {
            ticket_id: 7,
            workspace_id: 1,
            site_id: None,
            location_id: None,
            label: Some("Jane's flat".into()),
            street: Some("12 High St".into()),
            city: Some("Windsor".into()),
            region: Some("VIC".into()),
            postal_code: Some("3181".into()),
            country: Some("Australia".into()),
            latitude: Some(-37.85),
            longitude: Some(144.99),
            geocode_precision: Some("house".into()),
            geocode_source: Some("Test G-NAF".into()),
            geocode_place_confirmed: Some(true),
            geocoded_at: Some(Utc::now()),
            geocoded_hash: Some("v1:old".into()),
            address_hash: Some("v1:old".into()),
            origin: "person_address".into(),
            origin_type: Some("home".into()),
            origin_person_uuid: Some(Uuid::nil()),
            residential: true,
            created_by: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            site_move_kept_at: None,
        }
    }

    #[test]
    fn erasure_keeps_the_suburb_and_postcode_and_nothing_else() {
        let p = place();
        let c = coarsened(&p, None).expect("a suburb is left");
        assert_eq!(c.street, None);
        assert_eq!(c.city.as_deref(), Some("Windsor"));
        assert_eq!(c.postal_code.as_deref(), Some("3181"));
        assert_eq!((c.latitude, c.longitude), (None, None));
        assert_eq!(c.geocode_source, None);
        assert_eq!(c.label, None, "an unnamed address's label goes");
        assert_eq!(c.origin_person_uuid, None);
        let whole = sites::address_fields(&p).address_hash();
        assert_ne!(c.address_hash, whole, "the old hash no longer joins");
        assert_eq!(
            c.address_hash,
            sites::address_fields(&p.address_parts().coarsened()).address_hash()
        );
        assert_eq!(
            c.geocoded_hash, c.address_hash,
            "settled: never placed again"
        );
        assert!(!needs_geocode(&c));
    }

    #[test]
    fn erasure_keeps_a_sites_name_path_and_drops_an_empty_copy() {
        let mut p = place();
        p.site_id = Some(3);
        p.label = Some("Jane's home".into());
        assert_eq!(
            coarsened(&p, None).and_then(|c| c.label).as_deref(),
            Some("Jane's home")
        );
        assert_eq!(
            coarsened(&p, Some("Home #3, Windsor".into()))
                .and_then(|c| c.label)
                .as_deref(),
            Some("Home #3, Windsor"),
            "their own home's name goes with them"
        );

        let mut pin_only = place();
        pin_only.origin = "pin".into();
        for part in [
            &mut pin_only.street,
            &mut pin_only.city,
            &mut pin_only.region,
            &mut pin_only.postal_code,
            &mut pin_only.country,
        ] {
            *part = None;
        }
        assert!(coarsened(&pin_only, None).is_none(), "nothing left to keep");
        pin_only.street = Some("12 High St".into());
        assert!(
            coarsened(&pin_only, None).is_none(),
            "a street alone goes too"
        );
    }

    #[test]
    fn a_copy_asks_the_geocoder_only_for_text_with_no_pin_and_no_answer() {
        let address = AddressParts {
            street: Some("100 St Georges Tce".into()),
            city: Some("Perth".into()),
            ..Default::default()
        };
        let mut c = unpinned(PlaceOrigin::Typed, &address);
        assert!(needs_geocode(&c));
        let hash = c.address_hash.clone().expect("hashed");

        take_geocoded(
            &mut c,
            Some(&Geocoded {
                hash: "v1:something-else".into(),
                answer: GeocodeAnswer::NothingFound,
            }),
        );
        assert!(needs_geocode(&c), "an answer for other text is dropped");

        take_geocoded(
            &mut c,
            Some(&Geocoded {
                hash: hash.clone(),
                answer: GeocodeAnswer::Pin {
                    latitude: -31.95,
                    longitude: 115.85,
                    precision: "house",
                    source: "Test G-NAF".into(),
                    place_confirmed: true,
                },
            }),
        );
        assert_eq!(c.latitude, Some(-31.95));
        assert_eq!(c.geocode_precision.as_deref(), Some("house"));
        assert_eq!(c.geocoded_hash.as_deref(), Some(hash.as_str()));
        assert!(!needs_geocode(&c));

        let mut none = unpinned(PlaceOrigin::Typed, &address);
        take_geocoded(
            &mut none,
            Some(&Geocoded {
                hash,
                answer: GeocodeAnswer::NothingFound,
            }),
        );
        assert_eq!(none.latitude, None);
        assert!(!needs_geocode(&none), "nothing found isn't searched again");

        let empty = unpinned(PlaceOrigin::Pin, &AddressParts::default());
        assert!(!needs_geocode(&empty), "no text to search");
    }

    #[test]
    fn a_given_pin_is_checked() {
        let mut c = unpinned(PlaceOrigin::Typed, &AddressParts::default());
        assert!(give_pin(
            &mut c,
            &GivenPin::Manual {
                latitude: 91.0,
                longitude: 0.0
            }
        )
        .is_err());
        assert!(give_pin(
            &mut c,
            &GivenPin::Found {
                latitude: 1.0,
                longitude: 1.0,
                precision: "rooftop".into(),
                source: "x".into(),
                place_confirmed: true,
            }
        )
        .is_err());
        give_pin(
            &mut c,
            &GivenPin::Manual {
                latitude: 1.0,
                longitude: 2.0,
            },
        )
        .expect("a pin");
        assert_eq!(c.geocode_source.as_deref(), Some(MANUAL_PIN_SOURCE));
        assert_eq!(c.geocode_precision, None, "a hand-set pin is exact");
    }

    #[test]
    fn the_sync_record_names_no_address_or_pin() {
        let payload = sync_payload(&place());
        let text = payload.to_string();
        for secret in ["High St", "Windsor", "3181", "-37.85", "144.99", "Jane"] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
        assert_eq!(payload["has_point"], true);
        assert_eq!(payload["precision"], "house");
    }

    #[test]
    fn a_long_path_is_clipped() {
        let long = "x".repeat(300);
        assert_eq!(clip(long, LABEL_MAX).chars().count(), LABEL_MAX);
        assert_eq!(clip("short".into(), LABEL_MAX), "short");
    }
}
