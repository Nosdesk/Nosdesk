//! Sites: named places with an address and a pin, or neither.
//!
//! A site is archived, never deleted: what was done there keeps naming it.
//! Its sync record (`site`) carries no notes, and no address or coordinates
//! when the site is residential, because purge can't reach `sync_actions`.
//! Staff read both over REST.

use chrono::Utc;
use diesel::dsl::sql;
use diesel::prelude::*;
use diesel::sql_types::{Bool, Integer, Text};
use diesel::QueryResult;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{check_coordinates, check_len, required_name, trimmed, PlaceError};
use super::{CODE_MAX, KIND_MAX, NOTES_MAX, SITE_NAME_MAX};
use crate::db::DbConnection;
use crate::models::{
    AddressText, NewSite, Site, SiteChanges, SitePin, SiteSource, SiteStatus, SyncAggregate,
    SyncOp, MANUAL_PIN_SOURCE,
};
use crate::schema::{site_locations, sites};
use crate::services::location::pin::{PinCounts, PinStatus};
use crate::services::location::AddressFields;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// The longest address parts and time zone, as their columns hold them. A
/// ticket's copy of an address has the same columns.
pub(super) const STREET_MAX: usize = 255;
pub(super) const TOWN_MAX: usize = 128;
pub(super) const POSTAL_CODE_MAX: usize = 32;
const TIME_ZONE_MAX: usize = 64;
const EXTERNAL_REF_MAX: usize = 255;

/// The most sites one page of a list holds.
pub const PAGE_MAX: i64 = 500;

/// A new site, as a caller gives it.
#[derive(Debug, Default)]
pub struct SiteInput {
    pub name: String,
    pub code: Option<String>,
    pub kind: Option<String>,
    /// `active` when not given.
    pub status: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub time_zone: Option<String>,
    pub notes: Option<String>,
    pub residential: bool,
    /// Whose home it is: the person the site is made from ("Name this place"
    /// on a home), or the resident someone chose. Erasing them erases it.
    pub origin_person_uuid: Option<Uuid>,
    pub external_ref: Option<String>,
    pub source: Option<SiteSource>,
    pub import_job_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    /// The client whose site it is; `None` for the workspace's own. A live
    /// client of the workspace.
    pub client_id: Option<i32>,
}

/// An edit. `None` leaves a field; `Some(None)` clears it.
#[derive(Debug, Default)]
pub struct SiteEdit {
    pub name: Option<String>,
    pub code: Option<Option<String>>,
    pub kind: Option<Option<String>>,
    pub status: Option<String>,
    pub street: Option<Option<String>>,
    pub city: Option<Option<String>>,
    pub region: Option<Option<String>>,
    pub postal_code: Option<Option<String>>,
    pub country: Option<Option<String>>,
    pub time_zone: Option<Option<String>>,
    pub notes: Option<Option<String>>,
    pub residential: Option<bool>,
    /// Another resident of a home, or none (`Some(None)`): one of the
    /// workspace's people.
    pub origin_person_uuid: Option<Option<Uuid>>,
    pub external_ref: Option<Option<String>>,
    /// Another client, or none (`Some(None)`): the workspace's own.
    pub client_id: Option<Option<i32>>,
}

/// An area of the map: west and east longitudes, south and north latitudes.
/// West greater than east crosses the antimeridian.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
}

/// Where a list page ends: the last site's name and id. Pages run by the
/// database's `lower(name)`, then id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteCursor {
    pub name: String,
    pub id: i32,
}

/// What a list asks for.
#[derive(Debug, Default)]
pub struct SiteFilter {
    /// Part of a name, code or town, in any case.
    pub q: Option<String>,
    pub status: Option<SiteStatus>,
    pub kind: Option<String>,
    pub has_pin: Option<bool>,
    pub bbox: Option<BoundingBox>,
    /// One client's sites (`Some(Some(id))`), or the workspace's own, with
    /// no client (`Some(None)`).
    pub client: Option<Option<i32>>,
    pub include_archived: bool,
    pub after: Option<SiteCursor>,
    /// At most [`PAGE_MAX`]; 100 when not given.
    pub limit: Option<i64>,
}

/// One page of sites by name, and where the next starts.
#[derive(Debug)]
pub struct SitePage {
    pub sites: Vec<Site>,
    pub next: Option<SiteCursor>,
}

/// A home with a street that names no resident. Erasing whoever lives there
/// finds such a home only by its address, so Places asks who that is. An
/// erased home keeps no street and is not asked about again.
fn resident_missing(site: &Site) -> bool {
    site.residential && site.origin_person_uuid.is_none() && site.street.is_some()
}

/// The sync payload of a site: no notes ever, and no address line or
/// coordinates for a residential site. The live emit and the bootstrap both
/// send this.
pub fn sync_payload(site: &Site) -> Value {
    let shown = !site.residential;
    json!({
        "id": site.id,
        "name": site.name,
        "code": site.code,
        "client_id": site.client_id,
        "kind": site.kind,
        "status": site.status,
        "residential": site.residential,
        "resident_missing": resident_missing(site),
        "time_zone": site.time_zone,
        "has_pin": site.latitude.is_some(),
        "precision": site.precision(),
        "place_confirmed": site.geocode_place_confirmed,
        "address": if shown { site.address_line() } else { None },
        "latitude": if shown { site.latitude } else { None },
        "longitude": if shown { site.longitude } else { None },
        "archived_at": site.archived_at,
        "updated_at": site.updated_at,
    })
}

/// A site as the REST routes give it to staff: the row (notes and the full
/// address included), its one-line address, whether it has a pin and how
/// close the pin is.
pub fn rest_json(site: &Site) -> Value {
    json!({
        "id": site.id,
        "name": site.name,
        "code": site.code,
        "client_id": site.client_id,
        "kind": site.kind,
        "status": site.status,
        "street": site.street,
        "city": site.city,
        "region": site.region,
        "postal_code": site.postal_code,
        "country": site.country,
        "address": site.address_line(),
        "latitude": site.latitude,
        "longitude": site.longitude,
        "has_pin": site.latitude.is_some(),
        "precision": site.precision(),
        "place_confirmed": site.geocode_place_confirmed,
        "geocode_source": site.geocode_source,
        "time_zone": site.time_zone,
        "notes": site.notes,
        "residential": site.residential,
        "origin_person_uuid": site.origin_person_uuid,
        "external_ref": site.external_ref,
        "source": site.source,
        "created_at": site.created_at,
        "created_by": site.created_by,
        "updated_at": site.updated_at,
        "archived_at": site.archived_at,
        "address_changed_at": site.address_changed_at,
    })
}

/// A site as a requester is given one of theirs (their client's, or a home
/// made from their own address): where it is and what it is called, never
/// its notes, who made it or where it came from.
pub fn requester_json(site: &Site) -> Value {
    json!({
        "id": site.id,
        "name": site.name,
        "code": site.code,
        "client_id": site.client_id,
        "kind": site.kind,
        "status": site.status,
        "street": site.street,
        "city": site.city,
        "region": site.region,
        "postal_code": site.postal_code,
        "country": site.country,
        "address": site.address_line(),
        "latitude": site.latitude,
        "longitude": site.longitude,
        "has_pin": site.latitude.is_some(),
        "precision": site.precision(),
        "place_confirmed": site.geocode_place_confirmed,
        "time_zone": site.time_zone,
        "residential": site.residential,
        "updated_at": site.updated_at,
        "archived_at": site.archived_at,
    })
}

/// A site as `reader` is given it over REST.
pub fn json_for(site: &Site, reader: &PlaceReader) -> Value {
    if reader.sees_everything() {
        rest_json(site)
    } else {
        requester_json(site)
    }
}

/// Send a site's sync record as `event_type`. A site's own edits are
/// `site.created`, `site.updated`, `site.archived` and `site.restored`, which
/// a workspace's webhooks hear (`services::webhooks::places`). What changes
/// only its pin or who sees it has its own type, since a webhook is told no
/// pin: `site.pin_changed` (set or cleared by hand), `site.placed` (the
/// geocoder's answer), `site.audience_changed` (sent again for each viewer
/// to decide anew) and `site.erased`.
// place-reader-exempt: sends the record of a site its caller already read and locked under its reader
pub(super) fn emit_site(
    conn: &mut DbConnection,
    op: SyncOp,
    event_type: &'static str,
    site: &Site,
) -> QueryResult<()> {
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::Site,
            aggregate_id: site.id.to_string(),
            op,
            event_type,
            data: sync_payload(site),
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;
    Ok(())
}

/// An address as the geocoder and the normaliser read it: a site's, a
/// ticket's copy of one, or the parts a caller gives. Every record of an
/// address hashes through here, so a site and a ticket's copy of it hash the
/// same.
pub fn address_fields<A: AddressText + ?Sized>(place: &A) -> AddressFields {
    let parts = place.address_parts();
    AddressFields {
        street: parts.street.unwrap_or_default(),
        locality: parts.city.unwrap_or_default(),
        region: parts.region.unwrap_or_default(),
        postcode: parts.postal_code.unwrap_or_default(),
        country: parts.country,
    }
}

/// Reached in the same transaction by every write that saves a site's
/// address text, with the site as saved. The address's hash (the shared
/// normaliser's, `services::location::address`) decides whether the address
/// changed: when it did, the hash and the time are stored and the pin,
/// which marked the old address, is dropped, a pin set by hand included.
/// Spelling, case and spacing the normaliser folds change nothing. Placing
/// the new address is the handler's (`handlers::places`), once this
/// transaction commits. Answers the site and whether its address changed.
fn address_saved(conn: &mut DbConnection, site: Site) -> Result<(Site, bool), PlaceError> {
    let hash = address_fields(&site).address_hash();
    if hash == site.address_hash {
        return Ok((site, false));
    }
    let site = diesel::update(sites::table.find(site.id))
        .set((
            sites::address_hash.eq(hash),
            sites::address_changed_at.eq(Some(Utc::now())),
            &SitePin::none(),
        ))
        .returning(Site::as_returning())
        .get_result(conn)?;
    Ok((site, true))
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

fn status(value: &str) -> Result<String, PlaceError> {
    SiteStatus::parse(value.trim())
        .map(|s| s.as_str().to_string())
        .ok_or_else(|| PlaceError::Invalid {
            field: "status",
            message: "status is planned, active or closed".into(),
        })
}

fn time_zone(value: Option<String>) -> Result<Option<String>, PlaceError> {
    let value = optional_text("time_zone", value, TIME_ZONE_MAX)?;
    if let Some(zone) = &value {
        if zone.parse::<chrono_tz::Tz>().is_err() {
            return Err(PlaceError::Invalid {
                field: "time_zone",
                message: format!("{zone} isn't a time zone"),
            });
        }
    }
    Ok(value)
}

fn notes(value: Option<String>) -> Result<Option<String>, PlaceError> {
    optional_text("notes", value, NOTES_MAX)
}

impl SiteInput {
    fn validate(self) -> Result<NewSite, PlaceError> {
        Ok(NewSite {
            name: required_name("name", &self.name, SITE_NAME_MAX)?,
            code: optional_text("code", self.code, CODE_MAX)?,
            kind: optional_text("kind", self.kind, KIND_MAX)?,
            status: match self.status {
                Some(s) => status(&s)?,
                None => SiteStatus::Active.as_str().to_string(),
            },
            street: optional_text("street", self.street, STREET_MAX)?,
            city: optional_text("city", self.city, TOWN_MAX)?,
            region: optional_text("region", self.region, TOWN_MAX)?,
            postal_code: optional_text("postal_code", self.postal_code, POSTAL_CODE_MAX)?,
            country: optional_text("country", self.country, TOWN_MAX)?,
            time_zone: time_zone(self.time_zone)?,
            notes: notes(self.notes)?,
            residential: self.residential,
            origin_person_uuid: self.origin_person_uuid,
            external_ref: optional_text("external_ref", self.external_ref, EXTERNAL_REF_MAX)?,
            source: self
                .source
                .unwrap_or(SiteSource::Manual)
                .as_str()
                .to_string(),
            import_job_id: self.import_job_id,
            created_by: self.created_by,
            client_id: self.client_id,
        })
    }
}

impl SiteEdit {
    fn validate(self) -> Result<SiteChanges, PlaceError> {
        let text = |field, value: Option<Option<String>>, max| {
            value.map(|v| optional_text(field, v, max)).transpose()
        };
        Ok(SiteChanges {
            name: self
                .name
                .map(|n| required_name("name", &n, SITE_NAME_MAX))
                .transpose()?,
            code: text("code", self.code, CODE_MAX)?,
            kind: text("kind", self.kind, KIND_MAX)?,
            status: self.status.map(|s| status(&s)).transpose()?,
            street: text("street", self.street, STREET_MAX)?,
            city: text("city", self.city, TOWN_MAX)?,
            region: text("region", self.region, TOWN_MAX)?,
            postal_code: text("postal_code", self.postal_code, POSTAL_CODE_MAX)?,
            country: text("country", self.country, TOWN_MAX)?,
            time_zone: self.time_zone.map(time_zone).transpose()?,
            notes: self.notes.map(notes).transpose()?,
            residential: self.residential,
            origin_person_uuid: self.origin_person_uuid,
            external_ref: text("external_ref", self.external_ref, EXTERNAL_REF_MAX)?,
            archived_at: None,
            client_id: self.client_id,
        })
    }
}

/// Check a new site's fields as [`create`] does, writing nothing: an
/// import's dry run refuses what the commit would. A person it names, and
/// names taken by other sites, are the caller's to check.
pub fn check_input(input: SiteInput) -> Result<(), PlaceError> {
    input.validate().map(|_| ())
}

/// Check an edit's fields as [`update`] does, writing nothing.
pub fn check_edit(edit: SiteEdit) -> Result<(), PlaceError> {
    edit.validate().map(|_| ())
}

/// Refuse a person who isn't one of this workspace's people.
fn require_person(conn: &mut DbConnection, person: Uuid) -> Result<(), PlaceError> {
    let Some(workspace) = crate::sync::session::current_workspace_id(conn)? else {
        return Err(PlaceError::UnknownPerson);
    };
    if crate::repository::directory::people_among(conn, workspace, &[person])?.contains(&person) {
        Ok(())
    } else {
        Err(PlaceError::UnknownPerson)
    }
}

/// A page of the sites `reader` sees, by name.
pub fn list(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    filter: &SiteFilter,
) -> QueryResult<SitePage> {
    let Some(mut query) = access::sites_query(reader) else {
        return Ok(SitePage {
            sites: Vec::new(),
            next: None,
        });
    };
    if !filter.include_archived {
        query = query.filter(sites::archived_at.is_null());
    }
    if let Some(q) = filter.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        let pattern = format!("%{}%", crate::repository::escape_like(q));
        query = query.filter(
            sites::name
                .ilike(pattern.clone())
                .or(sites::code.ilike(pattern.clone()))
                .or(sites::city.ilike(pattern)),
        );
    }
    if let Some(status) = filter.status {
        query = query.filter(sites::status.eq(status.as_str()));
    }
    if let Some(kind) = filter.kind.as_deref() {
        query = query.filter(sites::kind.eq(kind.to_string()));
    }
    match filter.client {
        Some(Some(client)) => query = query.filter(sites::client_id.eq(client)),
        Some(None) => query = query.filter(sites::client_id.is_null()),
        None => {}
    }
    match filter.has_pin {
        Some(true) => query = query.filter(sites::latitude.is_not_null()),
        Some(false) => query = query.filter(sites::latitude.is_null()),
        None => {}
    }
    if let Some(b) = filter.bbox {
        query = query
            .filter(sites::latitude.ge(b.south))
            .filter(sites::latitude.le(b.north));
        query = if b.west <= b.east {
            query
                .filter(sites::longitude.ge(b.west))
                .filter(sites::longitude.le(b.east))
        } else {
            query.filter(sites::longitude.ge(b.west).or(sites::longitude.le(b.east)))
        };
    }
    if let Some(after) = &filter.after {
        query = query.filter(
            sql::<Bool>("(lower(sites.name), sites.id) > (lower(")
                .bind::<Text, _>(after.name.clone())
                .sql("), ")
                .bind::<Integer, _>(after.id)
                .sql(")"),
        );
    }
    let limit = filter.limit.unwrap_or(100).clamp(1, PAGE_MAX);
    let mut rows: Vec<Site> = query
        .order((sql::<Text>("lower(sites.name)"), sites::id))
        .limit(limit + 1)
        .select(Site::as_select())
        .load(conn)?;
    let next = if rows.len() as i64 > limit {
        rows.truncate(limit as usize);
        rows.last().map(|s| SiteCursor {
            name: s.name.clone(),
            id: s.id,
        })
    } else {
        None
    };
    Ok(SitePage { sites: rows, next })
}

/// The site `id`, when `reader` sees it.
pub fn get(conn: &mut DbConnection, reader: &PlaceReader, id: i32) -> QueryResult<Option<Site>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(None);
    };
    query
        .filter(sites::id.eq(id))
        .select(Site::as_select())
        .first(conn)
        .optional()
}

/// The site `id`, when `reader` may change it, locked against other writes
/// until the transaction ends.
fn locked(conn: &mut DbConnection, reader: &PlaceReader, id: i32) -> Result<Site, PlaceError> {
    access::require_writer(reader)?;
    get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
    Ok(sites::table
        .find(id)
        .for_no_key_update()
        .select(Site::as_select())
        .first(conn)?)
}

/// Make a site.
pub fn create(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    input: SiteInput,
) -> Result<Site, PlaceError> {
    access::require_writer(reader)?;
    let new = input.validate()?;
    if let Some(person) = new.origin_person_uuid {
        require_person(conn, person)?;
    }
    if let Some(client) = new.client_id {
        super::clients::require_live(conn, reader, client)?;
    }
    conn.transaction(|conn| {
        let site: Site = diesel::insert_into(sites::table)
            .values(&new)
            .returning(Site::as_returning())
            .get_result(conn)?;
        let (site, _) = address_saved(conn, site)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Insert, "site.created", &site)?;
        Ok(site)
    })
}

/// Edit a site. A new address (by its hash) drops the pin, which marked the
/// old address, and asks each open ticket at the site whether to follow
/// (`ticket_places::site_moved`); nothing on a ticket changes until someone
/// answers. Turning a site residential, or back, sends its locations' own
/// pins again with or without their coordinates. A new client, or turning
/// it into a home, clears where anyone works who no longer fits the site
/// (`work_sites::clear_unfit_at`), in the same transaction: this is the one
/// writer of a site's client and marker. An edit that changes nothing
/// writes nothing.
pub fn update(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    edit: SiteEdit,
) -> Result<Site, PlaceError> {
    access::require_writer(reader)?;
    let changes = edit.validate()?;
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if changes.is_empty() {
            return Ok(before);
        }
        if let Some(Some(client)) = changes.client_id {
            if before.client_id != Some(client) {
                super::clients::require_live(conn, reader, client)?;
            }
        }
        if let Some(Some(person)) = changes.origin_person_uuid {
            if before.origin_person_uuid != Some(person) {
                require_person(conn, person)?;
            }
        }
        let site: Site = diesel::update(sites::table.find(id))
            .set(&changes)
            .returning(Site::as_returning())
            .get_result(conn)?;
        let (site, moved) = address_saved(conn, site)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.updated", &site)?;
        if site.client_id != before.client_id
            || site.residential != before.residential
            || site.origin_person_uuid != before.origin_person_uuid
        {
            // Who sees the site changed: its locations go out again, so a
            // viewer who now sees it gets them and one who no longer does
            // drops them. A home's pins stay out of the pool either way.
            super::locations::resend(conn, reader, id, site.residential)?;
            // Who may work here changed too: no one works at a home, and a
            // client's site only its own people and those with no client.
            super::work_sites::clear_unfit_at(conn, reader, &site)?;
        }
        if moved {
            super::ticket_places::site_moved(conn, reader, &site)?;
        }
        Ok(site)
    })
}

/// Archive a site: it leaves pickers and the tree and keeps its history.
/// Archiving an archived site changes nothing.
pub fn archive(conn: &mut DbConnection, reader: &PlaceReader, id: i32) -> Result<Site, PlaceError> {
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if before.archived_at.is_some() {
            return Ok(before);
        }
        let site: Site = diesel::update(sites::table.find(id))
            .set(sites::archived_at.eq(Some(Utc::now())))
            .returning(Site::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.archived", &site)?;
        Ok(site)
    })
}

/// Bring an archived site back. Refused when a live site has taken its name.
pub fn restore(conn: &mut DbConnection, reader: &PlaceReader, id: i32) -> Result<Site, PlaceError> {
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if before.archived_at.is_none() {
            return Ok(before);
        }
        let site: Site = diesel::update(sites::table.find(id))
            .set(sites::archived_at.eq(None::<chrono::DateTime<Utc>>))
            .returning(Site::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.restored", &site)?;
        Ok(site)
    })
}

/// Set a site's pin by hand. It is exact by definition and lasts until the
/// address text changes. The correction follows, in the same transaction, to
/// the site's open tickets whose copied address is still the site's
/// (`ticket_places::follow_site_pin`).
pub fn set_pin(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    latitude: f64,
    longitude: f64,
) -> Result<Site, PlaceError> {
    check_coordinates(latitude, longitude)?;
    conn.transaction(|conn| {
        locked(conn, reader, id)?;
        let site: Site = diesel::update(sites::table.find(id))
            .set(&SitePin::manual(latitude, longitude))
            .returning(Site::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.pin_changed", &site)?;
        super::ticket_places::follow_site_pin(
            conn,
            reader,
            &site,
            super::ticket_places::Follow::SitePinned,
        )?;
        Ok(site)
    })
}

/// Drop a site's pin, and what the geocoder tried for this address, so the
/// handler places it again from the address while the workspace's map is
/// on; otherwise the site has no pin. The site's open tickets whose copied
/// address is still the site's lose the pin with it: a pin someone cleared
/// as wrong mustn't send a technician there.
pub fn clear_pin(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Site, PlaceError> {
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if before.latitude.is_none()
            && before.geocode_source.is_none()
            && before.geocoded_hash.is_none()
        {
            return Ok(before);
        }
        let site: Site = diesel::update(sites::table.find(id))
            .set(&SitePin::none())
            .returning(Site::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.pin_changed", &site)?;
        super::ticket_places::follow_site_pin(
            conn,
            reader,
            &site,
            super::ticket_places::Follow::SiteCleared,
        )?;
        Ok(site)
    })
}

/// What the geocoder made of a site's address.
#[derive(Debug, Clone, PartialEq)]
pub enum GeocodeAnswer {
    /// One place, unambiguous.
    Pin {
        latitude: f64,
        longitude: f64,
        /// `house`, `street` or `locality`.
        precision: &'static str,
        /// The dataset it came from.
        source: String,
        /// False when it sits in another suburb or postcode than asked.
        place_confirmed: bool,
    },
    /// Nothing to place: the address isn't tried again until it changes or
    /// someone clears the pin.
    NothingFound,
}

/// Record what the geocoder made of the address hashed `hash`. Nothing is
/// written when the site has moved on since (another address, or a pin set
/// by hand) or already has an answer for this address. A pin found follows
/// to the site's open tickets whose copied address is still the site's.
/// Answers the site when it wrote.
pub fn record_geocode(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    hash: &str,
    answer: GeocodeAnswer,
) -> Result<Option<Site>, PlaceError> {
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if before.address_hash.as_deref() != Some(hash)
            || before.geocode_source.as_deref() == Some(MANUAL_PIN_SOURCE)
            || before.geocoded_hash.as_deref() == Some(hash)
        {
            return Ok(None);
        }
        let pin = match answer {
            GeocodeAnswer::Pin {
                latitude,
                longitude,
                precision,
                source,
                place_confirmed,
            } => {
                check_coordinates(latitude, longitude)?;
                SitePin {
                    latitude: Some(latitude),
                    longitude: Some(longitude),
                    geocode_precision: Some(precision.to_string()),
                    geocode_source: Some(source),
                    geocode_place_confirmed: Some(place_confirmed),
                    geocoded_at: Some(Utc::now()),
                    geocoded_hash: Some(hash.to_string()),
                }
            }
            GeocodeAnswer::NothingFound => SitePin {
                geocoded_at: Some(Utc::now()),
                geocoded_hash: Some(hash.to_string()),
                ..SitePin::none()
            },
        };
        let site: Site = diesel::update(sites::table.find(id))
            .set(&pin)
            .returning(Site::as_returning())
            .get_result(conn)?;
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.placed", &site)?;
        if site.latitude.is_some() {
            super::ticket_places::follow_site_pin(
                conn,
                reader,
                &site,
                super::ticket_places::Follow::SitePinned,
            )?;
        }
        Ok(Some(site))
    })
}

/// Live sites `reader` sees whose address waits for the geocoder: hashed,
/// with no answer for that hash and no pin set by hand. Up to `limit` after
/// `after_id`, by id: the background job places them
/// (`services::location::backfill`).
pub fn waiting_for_geocoder(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    after_id: i32,
    limit: i64,
) -> QueryResult<Vec<Site>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(sites::archived_at.is_null())
        .filter(sites::address_hash.is_not_null())
        .filter(sites::geocoded_hash.is_distinct_from(sites::address_hash))
        .filter(sites::geocode_source.is_distinct_from(MANUAL_PIN_SOURCE))
        .filter(sites::id.gt(after_id))
        .order(sites::id.asc())
        .limit(limit)
        .select(Site::as_select())
        .load(conn)
}

// sync-audit-only: clears only the geocoder's not-found mark, which no sync payload carries; the trigger's updated_at goes out with the site's next real change
/// Forget that the packs couldn't place the live sites `reader` sees, so
/// the background job searches them again: an address, no pin, and an
/// answer settled for that address. A pin set by hand is left alone.
/// Answers how many.
pub fn retry_not_found(conn: &mut DbConnection, reader: &PlaceReader) -> Result<usize, PlaceError> {
    access::require_writer(reader)?;
    let Some(query) = access::sites_query(reader) else {
        return Ok(0);
    };
    let ids: Vec<i32> = query
        .filter(sites::archived_at.is_null())
        .filter(sites::address_hash.is_not_null())
        .filter(sites::latitude.is_null())
        .filter(sites::geocode_source.is_null())
        .filter(sites::geocoded_hash.eq(sites::address_hash))
        .select(sites::id)
        .load(conn)?;
    if ids.is_empty() {
        return Ok(0);
    }
    // The conditions again in the write: a pin may have been set since.
    Ok(diesel::update(
        sites::table
            .filter(sites::id.eq_any(&ids))
            .filter(sites::latitude.is_null())
            .filter(sites::geocode_source.is_null())
            .filter(sites::geocoded_hash.eq(sites::address_hash)),
    )
    .set((
        sites::geocoded_hash.eq(None::<String>),
        sites::geocoded_at.eq(None::<chrono::DateTime<Utc>>),
    ))
    .execute(conn)?)
}

/// How far the live sites `reader` sees are placed on the map: the
/// backfill's status. A pin always marks the address as it is, since a new
/// address drops it.
pub fn pin_counts(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<PinCounts> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(PinCounts::default());
    };
    let rows: Vec<(Option<String>, Option<String>, Option<f64>)> = query
        .filter(sites::archived_at.is_null())
        .select((sites::address_hash, sites::geocoded_hash, sites::latitude))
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

/// Whether `reader` sees a live site: the `has_sites` capability flag.
pub fn has_sites(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<bool> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(false);
    };
    Ok(query
        .filter(sites::archived_at.is_null())
        .select(sites::id)
        .first::<i32>(conn)
        .optional()?
        .is_some())
}

/// Whether `reader` sees a live location in a live site: the
/// `has_site_locations` capability flag.
pub fn has_site_locations(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<bool> {
    let (Some(sites_q), Some(locations_q)) =
        (access::sites_query(reader), access::locations_query(reader))
    else {
        return Ok(false);
    };
    let live_sites = sites_q
        .filter(sites::archived_at.is_null())
        .select(sites::id);
    Ok(locations_q
        .filter(site_locations::archived_at.is_null())
        .filter(site_locations::site_id.eq_any(live_sites))
        .select(site_locations::id)
        .first::<i32>(conn)
        .optional()?
        .is_some())
}

/// Send again every non-residential site with no client, after the
/// workspace's first client closed them to requesters (decision A8): each
/// viewer's sync decides each row anew, so a requester's pool drops them.
/// Their locations go with them (a client drops a site's locations with
/// it).
pub(super) fn resend_unassigned(
    conn: &mut DbConnection,
    reader: &PlaceReader,
) -> Result<(), PlaceError> {
    access::require_writer(reader)?;
    let rows: Vec<Site> = sites::table
        .filter(sites::client_id.is_null())
        .filter(sites::residential.eq(false))
        .order(sites::id)
        .select(Site::as_select())
        .load(conn)?;
    for site in &rows {
        // emit::record fires inside emit_site.
        emit_site(conn, SyncOp::Update, "site.audience_changed", site)?;
    }
    Ok(())
}

/// Every site `reader` sees, archived ones too, as sync rows: the bootstrap
/// snapshot's.
pub fn snapshot_rows(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Value>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    Ok(query
        .order(sites::id)
        .select(Site::as_select())
        .load(conn)?
        .iter()
        .map(sync_payload)
        .collect())
}

/// A site as the export writes it: the site and its client's name.
#[derive(Debug, Clone)]
pub struct ExportSite {
    pub site: Site,
    /// The name of the client whose site it is; `None` for the workspace's
    /// own.
    pub client: Option<String>,
    /// The mail address of the person whose home it is.
    pub resident: Option<String>,
}

/// Every site for the staff export, archived ones too, by name, each with
/// its client's name and its resident's address. Anyone but staff gets none: the export carries notes
/// and residential addresses.
pub fn export_rows(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<ExportSite>> {
    if !reader.sees_everything() {
        return Ok(Vec::new());
    }
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    let rows: Vec<Site> = query
        .order((sql::<Text>("lower(sites.name)"), sites::id))
        .select(Site::as_select())
        .load(conn)?;
    // Archived clients too: an archived client's sites keep its name.
    let names: std::collections::HashMap<i32, String> = super::clients::list(conn, reader, true)?
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect();
    let residents: Vec<Uuid> = rows.iter().filter_map(|s| s.origin_person_uuid).collect();
    let addresses = crate::repository::addresses::mail_addresses_here(conn, &residents)?;
    Ok(rows
        .into_iter()
        .map(|site| ExportSite {
            resident: site
                .origin_person_uuid
                .and_then(|p| addresses.get(&p).cloned()),
            client: site.client_id.and_then(|id| names.get(&id).cloned()),
            site,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_is_trimmed_and_checked() {
        let new = SiteInput {
            name: "  Head office ".into(),
            code: Some(" ".into()),
            time_zone: Some("Australia/Melbourne".into()),
            ..Default::default()
        }
        .validate()
        .expect("valid");
        assert_eq!(new.name, "Head office");
        assert_eq!(new.code, None, "a blank code is no code");
        assert_eq!(new.status, "active");
        assert_eq!(new.source, "manual");

        for (input, field) in [
            (
                SiteInput {
                    name: "  ".into(),
                    ..Default::default()
                },
                "name",
            ),
            (
                SiteInput {
                    name: "A".into(),
                    status: Some("archived".into()),
                    ..Default::default()
                },
                "status",
            ),
            (
                SiteInput {
                    name: "A".into(),
                    time_zone: Some("Mars/Olympus".into()),
                    ..Default::default()
                },
                "time_zone",
            ),
            (
                SiteInput {
                    name: "A".into(),
                    code: Some("x".repeat(33)),
                    ..Default::default()
                },
                "code",
            ),
        ] {
            let refused = input.validate().expect_err(field);
            let named = match refused {
                PlaceError::Required(f) => f,
                PlaceError::Invalid { field, .. } => field,
                PlaceError::TooLong { field, .. } => field,
                other => panic!("{other:?}"),
            };
            assert_eq!(named, field);
        }
    }

    #[test]
    fn an_edit_of_nothing_is_empty() {
        let changes = SiteEdit::default().validate().expect("valid");
        assert!(changes.is_empty());
        let changes = SiteEdit {
            notes: Some(None),
            ..Default::default()
        }
        .validate()
        .expect("valid");
        assert!(!changes.is_empty());
    }
}
