//! Places: sites, the locations nested inside them, and who to contact at a
//! site. Read and written only through `repository::places`, which takes a
//! `PlaceReader` on every call.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::Serialize;
use uuid::Uuid;

use crate::schema::{site_contacts, site_locations, sites, ticket_places};

/// Where a site is in its life. Archiving is separate (`archived_at`): an
/// archived site keeps its status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteStatus {
    Planned,
    Active,
    Closed,
}

impl SiteStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Active => "active",
            Self::Closed => "closed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "planned" => Self::Planned,
            "active" => Self::Active,
            "closed" => Self::Closed,
            _ => return None,
        })
    }
}

/// How a site came to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteSource {
    /// Someone in the app.
    Manual,
    /// An API token.
    Api,
    /// A CSV import.
    Import,
}

impl SiteSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Api => "api",
            Self::Import => "import",
        }
    }
}

/// `geocode_source` for a pin someone set by hand.
pub const MANUAL_PIN_SOURCE: &str = "manual";

/// A named place: an address and a pin, or neither.
#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = sites)]
pub struct Site {
    pub id: i32,
    pub workspace_id: i32,
    pub name: String,
    pub code: Option<String>,
    pub kind: Option<String>,
    pub status: String,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_precision: Option<String>,
    pub geocode_source: Option<String>,
    pub geocode_place_confirmed: Option<bool>,
    pub geocoded_at: Option<DateTime<Utc>>,
    pub geocoded_hash: Option<String>,
    pub address_hash: Option<String>,
    pub time_zone: Option<String>,
    pub notes: Option<String>,
    pub residential: bool,
    pub origin_person_uuid: Option<Uuid>,
    pub external_ref: Option<String>,
    pub source: String,
    pub import_job_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    /// When the address text last changed (by its hash). `None` for a site
    /// whose address hasn't changed since the column arrived.
    pub address_changed_at: Option<DateTime<Utc>>,
    /// The client whose site it is; `None` for the workspace's own.
    pub client_id: Option<i32>,
}

/// An address split into its parts, as sites and ticket places hold one.
/// Every record of an address hashes through these parts
/// (`repository::places::sites::address_fields`), so a site and a ticket's
/// copy of it hash the same.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddressParts {
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

impl AddressParts {
    /// The address as one line: the street, then the town with its region
    /// and postcode, then the country. `None` with no text.
    pub fn line(&self) -> Option<String> {
        fn part(s: &Option<String>) -> Option<&str> {
            s.as_deref().map(str::trim).filter(|s| !s.is_empty())
        }
        let town: Vec<&str> = [&self.city, &self.region, &self.postal_code]
            .into_iter()
            .filter_map(part)
            .collect();
        let town = (!town.is_empty()).then(|| town.join(" "));
        let line: Vec<String> = [
            part(&self.street).map(str::to_string),
            town,
            part(&self.country).map(str::to_string),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!line.is_empty()).then(|| line.join(", "))
    }

    /// Whether there is no address text at all.
    pub fn is_empty(&self) -> bool {
        self.line().is_none()
    }

    /// The address with its street gone: the suburb, region, postcode and
    /// country, which is what erasure keeps of someone's home.
    pub fn coarsened(&self) -> Self {
        Self {
            street: None,
            ..self.clone()
        }
    }
}

/// A record that holds an address in parts.
pub trait AddressText {
    fn address_parts(&self) -> AddressParts;
}

impl AddressText for AddressParts {
    fn address_parts(&self) -> AddressParts {
        self.clone()
    }
}

impl AddressText for Site {
    fn address_parts(&self) -> AddressParts {
        AddressParts {
            street: self.street.clone(),
            city: self.city.clone(),
            region: self.region.clone(),
            postal_code: self.postal_code.clone(),
            country: self.country.clone(),
        }
    }
}

/// How close a pin is, in one word: `manual` for a pin set by hand, else the
/// geocoder's `house`, `street` or `locality`. `None` with no pin.
fn pin_precision<'a>(
    latitude: Option<f64>,
    source: Option<&str>,
    precision: Option<&'a str>,
) -> Option<&'a str> {
    latitude?;
    if source == Some(MANUAL_PIN_SOURCE) {
        return Some(MANUAL_PIN_SOURCE);
    }
    precision
}

impl Site {
    /// The address as one line: the street, then the town with its region
    /// and postcode, then the country. `None` for a site with no address.
    pub fn address_line(&self) -> Option<String> {
        self.address_parts().line()
    }

    /// How close the pin is, in one word: `manual` for a pin set by hand,
    /// else the geocoder's `house`, `street` or `locality`. `None` with no
    /// pin.
    pub fn precision(&self) -> Option<&str> {
        pin_precision(
            self.latitude,
            self.geocode_source.as_deref(),
            self.geocode_precision.as_deref(),
        )
    }
}

#[derive(Debug, Insertable)]
#[diesel(table_name = sites)]
pub struct NewSite {
    pub name: String,
    pub code: Option<String>,
    pub kind: Option<String>,
    pub status: String,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub time_zone: Option<String>,
    pub notes: Option<String>,
    pub residential: bool,
    pub origin_person_uuid: Option<Uuid>,
    pub external_ref: Option<String>,
    pub source: String,
    pub import_job_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub client_id: Option<i32>,
}

/// An edit to a site. `None` leaves a column; `Some(None)` clears it.
#[derive(Debug, Default, AsChangeset)]
#[diesel(table_name = sites)]
pub struct SiteChanges {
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
    pub origin_person_uuid: Option<Option<Uuid>>,
    pub external_ref: Option<Option<String>>,
    pub archived_at: Option<Option<DateTime<Utc>>>,
    pub client_id: Option<Option<i32>>,
}

impl SiteChanges {
    /// Whether the edit changes nothing (Diesel refuses an empty `SET`).
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.code.is_none()
            && self.kind.is_none()
            && self.status.is_none()
            && self.street.is_none()
            && self.city.is_none()
            && self.region.is_none()
            && self.postal_code.is_none()
            && self.country.is_none()
            && self.time_zone.is_none()
            && self.notes.is_none()
            && self.residential.is_none()
            && self.origin_person_uuid.is_none()
            && self.external_ref.is_none()
            && self.archived_at.is_none()
            && self.client_id.is_none()
    }
}

/// A site's pin and where it came from, written together.
#[derive(Debug, AsChangeset)]
#[diesel(table_name = sites, treat_none_as_null = true)]
pub struct SitePin {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_precision: Option<String>,
    pub geocode_source: Option<String>,
    pub geocode_place_confirmed: Option<bool>,
    pub geocoded_at: Option<DateTime<Utc>>,
    pub geocoded_hash: Option<String>,
}

impl SitePin {
    /// No pin.
    pub fn none() -> Self {
        Self {
            latitude: None,
            longitude: None,
            geocode_precision: None,
            geocode_source: None,
            geocode_place_confirmed: None,
            geocoded_at: None,
            geocoded_hash: None,
        }
    }

    /// A pin someone set by hand: exact by definition, so no precision.
    pub fn manual(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude: Some(latitude),
            longitude: Some(longitude),
            geocode_source: Some(MANUAL_PIN_SOURCE.to_string()),
            ..Self::none()
        }
    }
}

/// A named spot inside a site.
#[derive(Debug, Clone, Queryable, Selectable, Identifiable, Serialize)]
#[diesel(table_name = site_locations)]
pub struct SiteLocation {
    pub id: i32,
    #[serde(skip)]
    pub workspace_id: i32,
    pub site_id: i32,
    pub parent_id: Option<i32>,
    pub name: String,
    pub kind: Option<String>,
    pub depth: i16,
    pub sort_order: i32,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: Option<String>,
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

/// A new location. Its depth is the database's to set.
#[derive(Debug, Insertable)]
#[diesel(table_name = site_locations)]
pub struct NewSiteLocation {
    pub site_id: i32,
    pub parent_id: Option<i32>,
    pub name: String,
    pub kind: Option<String>,
    pub sort_order: i32,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: Option<String>,
    pub created_by: Option<Uuid>,
}

/// An edit to a location. `None` leaves a column; `Some(None)` clears it.
#[derive(Debug, Default, AsChangeset)]
#[diesel(table_name = site_locations)]
pub struct SiteLocationChanges {
    pub parent_id: Option<Option<i32>>,
    pub name: Option<String>,
    pub kind: Option<Option<String>>,
    pub sort_order: Option<i32>,
    pub notes: Option<Option<String>>,
}

impl SiteLocationChanges {
    /// Whether the edit changes nothing (Diesel refuses an empty `SET`).
    pub fn is_empty(&self) -> bool {
        self.parent_id.is_none()
            && self.name.is_none()
            && self.kind.is_none()
            && self.sort_order.is_none()
            && self.notes.is_none()
    }
}

/// A location's own pin, or none (it then reads as the site's).
#[derive(Debug, AsChangeset)]
#[diesel(table_name = site_locations, treat_none_as_null = true)]
pub struct SiteLocationPin {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

/// Someone to contact at a site, with a role and an order.
#[derive(Debug, Clone, Queryable, Selectable, Identifiable, Serialize)]
#[diesel(table_name = site_contacts)]
pub struct SiteContact {
    pub id: i32,
    #[serde(skip)]
    pub workspace_id: i32,
    pub site_id: i32,
    pub user_uuid: Uuid,
    pub role: Option<String>,
    pub priority: i16,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

#[derive(Debug, Insertable)]
#[diesel(table_name = site_contacts)]
pub struct NewSiteContact {
    pub site_id: i32,
    pub user_uuid: Uuid,
    pub role: Option<String>,
    pub priority: i16,
    pub created_by: Option<Uuid>,
}

/// What a ticket's place was chosen from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceOrigin {
    /// A site, or a location inside one: linked, and its address copied.
    Site,
    /// One of a person's addresses, copied.
    PersonAddress,
    /// An address typed or found by search.
    Typed,
    /// A pin dropped on the map, with no address.
    Pin,
}

impl PlaceOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Site => "site",
            Self::PersonAddress => "person_address",
            Self::Typed => "typed",
            Self::Pin => "pin",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "site" => Self::Site,
            "person_address" => Self::PersonAddress,
            "typed" => Self::Typed,
            "pin" => Self::Pin,
            _ => return None,
        })
    }
}

/// A ticket's place: the link to a site and a location inside it, when it is
/// one, and the copy of the address, pin and name path as they were chosen.
#[derive(Debug, Clone, Queryable, Selectable)]
#[diesel(table_name = ticket_places)]
pub struct TicketPlace {
    pub ticket_id: i32,
    pub workspace_id: i32,
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
    pub label: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_precision: Option<String>,
    pub geocode_source: Option<String>,
    pub geocode_place_confirmed: Option<bool>,
    pub geocoded_at: Option<DateTime<Utc>>,
    pub geocoded_hash: Option<String>,
    pub address_hash: Option<String>,
    pub origin: String,
    pub origin_type: Option<String>,
    pub origin_person_uuid: Option<Uuid>,
    pub residential: bool,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The date of the site's move someone answered Keep to: the card stops
    /// asking every agent until the site moves again. Any new copy clears it.
    pub site_move_kept_at: Option<DateTime<Utc>>,
}

impl AddressText for TicketPlace {
    fn address_parts(&self) -> AddressParts {
        AddressParts {
            street: self.street.clone(),
            city: self.city.clone(),
            region: self.region.clone(),
            postal_code: self.postal_code.clone(),
            country: self.country.clone(),
        }
    }
}

impl TicketPlace {
    /// The copied address as one line, `None` with no text.
    pub fn address_line(&self) -> Option<String> {
        self.address_parts().line()
    }

    /// How close the copied pin is: `manual`, `house`, `street` or
    /// `locality`, `None` with no pin.
    pub fn precision(&self) -> Option<&str> {
        pin_precision(
            self.latitude,
            self.geocode_source.as_deref(),
            self.geocode_precision.as_deref(),
        )
    }
}

/// A ticket place as a write leaves it: the link and the copy. The creator
/// is written once, beside it.
#[derive(Debug, Clone, PartialEq, Insertable, AsChangeset)]
#[diesel(table_name = ticket_places, treat_none_as_null = true)]
pub struct TicketPlaceCopy {
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
    pub label: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_precision: Option<String>,
    pub geocode_source: Option<String>,
    pub geocode_place_confirmed: Option<bool>,
    pub geocoded_at: Option<DateTime<Utc>>,
    pub geocoded_hash: Option<String>,
    pub address_hash: Option<String>,
    pub origin: String,
    pub origin_type: Option<String>,
    pub origin_person_uuid: Option<Uuid>,
    pub residential: bool,
}

impl AddressText for TicketPlaceCopy {
    fn address_parts(&self) -> AddressParts {
        AddressParts {
            street: self.street.clone(),
            city: self.city.clone(),
            region: self.region.clone(),
            postal_code: self.postal_code.clone(),
            country: self.country.clone(),
        }
    }
}

impl TicketPlaceCopy {
    /// How close the copied pin is, as [`TicketPlace::precision`] says it.
    pub fn precision(&self) -> Option<&str> {
        pin_precision(
            self.latitude,
            self.geocode_source.as_deref(),
            self.geocode_precision.as_deref(),
        )
    }
}

/// A ticket place's pin and where it came from, written together: what a
/// site's pin correction moves.
#[derive(Debug, Clone, PartialEq, AsChangeset)]
#[diesel(table_name = ticket_places, treat_none_as_null = true)]
pub struct TicketPlacePin {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub geocode_precision: Option<String>,
    pub geocode_source: Option<String>,
    pub geocode_place_confirmed: Option<bool>,
    pub geocoded_at: Option<DateTime<Utc>>,
    pub geocoded_hash: Option<String>,
}

impl TicketPlacePin {
    /// The pin `place` holds now.
    pub fn of(place: &TicketPlace) -> Self {
        Self {
            latitude: place.latitude,
            longitude: place.longitude,
            geocode_precision: place.geocode_precision.clone(),
            geocode_source: place.geocode_source.clone(),
            geocode_place_confirmed: place.geocode_place_confirmed,
            geocoded_at: place.geocoded_at,
            geocoded_hash: place.geocoded_hash.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site() -> Site {
        Site {
            id: 1,
            workspace_id: 1,
            name: "Head office".into(),
            code: None,
            kind: None,
            status: "active".into(),
            street: Some("14 Church St".into()),
            city: Some("Richmond".into()),
            region: Some("VIC".into()),
            postal_code: Some("3121".into()),
            country: Some("Australia".into()),
            latitude: None,
            longitude: None,
            geocode_precision: None,
            geocode_source: None,
            geocode_place_confirmed: None,
            geocoded_at: None,
            geocoded_hash: None,
            address_hash: None,
            time_zone: None,
            notes: None,
            residential: false,
            origin_person_uuid: None,
            external_ref: None,
            source: "manual".into(),
            import_job_id: None,
            created_at: Utc::now(),
            created_by: None,
            updated_at: Utc::now(),
            archived_at: None,
            address_changed_at: None,
            client_id: None,
        }
    }

    #[test]
    fn the_address_reads_as_one_line() {
        let mut s = site();
        assert_eq!(
            s.address_line().as_deref(),
            Some("14 Church St, Richmond VIC 3121, Australia")
        );
        s.street = Some("  ".into());
        s.region = None;
        s.country = None;
        assert_eq!(s.address_line().as_deref(), Some("Richmond 3121"));
        s.city = None;
        s.postal_code = None;
        assert_eq!(s.address_line(), None, "a site with no fixed address");
    }

    #[test]
    fn precision_names_a_hand_set_pin() {
        let mut s = site();
        assert_eq!(s.precision(), None, "no pin");
        s.latitude = Some(-37.8);
        s.longitude = Some(145.0);
        s.geocode_source = Some(MANUAL_PIN_SOURCE.into());
        assert_eq!(s.precision(), Some("manual"));
        s.geocode_source = Some("au-gnaf".into());
        s.geocode_precision = Some("street".into());
        assert_eq!(s.precision(), Some("street"));
    }

    #[test]
    fn statuses_round_trip() {
        for status in [SiteStatus::Planned, SiteStatus::Active, SiteStatus::Closed] {
            assert_eq!(SiteStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(SiteStatus::parse("archived"), None);
    }
}
