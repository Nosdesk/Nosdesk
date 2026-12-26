//! Places: sites, the locations nested inside them, who to contact at a
//! site (location 1.2, P5), the place a ticket's job is at (P7) and the one
//! its card suggests while it has none ([`ticket_suggestion`]), and the
//! clients the workspace serves, whose sites their people see (P14,
//! [`clients`]), and what a requester sees of them in the portal (P16,
//! [`portal`]).
//!
//! Every function here takes a [`PlaceReader`], reads and writes, so the one
//! rule in [`access`] answers every exit: the REST routes, the sync snapshot,
//! the delta and live stream, the capability flags, the export and search
//! ([`search`]). The place tables are named nowhere else
//! (`tests/it/places_reader_lint.rs`), and a function here that takes a
//! connection takes a reader too.
//!
//! **Geocoding.** Nothing here geocodes. A site stores its address text, the
//! normaliser's `address_hash` and a pin set by hand or recorded from the
//! geocoder's answer ([`sites::record_geocode`]); the handlers ask the
//! geocoder once a write commits. A ticket's place takes the geocoder's
//! answer in the same write ([`ticket_places::Geocoded`]).
//!
//! **Erasure.** [`erasure::purge_person`] coarsens what an erasure must not
//! keep of a person's home: the sites that are their home, the ticket places
//! tied to it, and the names it left on both. Purge and the erasure in place
//! both run it.
//!
//! **Webhooks.** [`webhooks`] decides what a workspace's webhooks are told
//! of a place: ids and names, and nothing of a home but its id.
//!
//! **Where someone works.** [`work_sites`] sets the site on a person's
//! profile and decides which sites may be one.

pub mod access;
pub mod clients;
pub mod contacts;
pub mod erasure;
pub mod locations;
pub mod pins;
pub mod placing;
pub mod portal;
pub mod search;
pub mod sites;
pub mod suggestions;
pub mod ticket_places;
pub mod ticket_suggestion;
pub mod webhooks;
pub mod work_sites;

pub use access::{PlaceReader, SiteSight};

use diesel::result::{DatabaseErrorKind, Error};

/// Why a place write was refused.
#[derive(Debug)]
pub enum PlaceError {
    /// No such place, or one the reader can't see. The two read the same.
    NotFound,
    /// Another live site, or location under the same parent, has the name.
    NameTaken,
    /// Another site has the code.
    CodeTaken,
    /// Another site has the external reference.
    ExternalRefTaken,
    /// A field that can't be empty was.
    Required(&'static str),
    /// Longer than its column holds, in characters.
    TooLong {
        field: &'static str,
        max: usize,
    },
    /// A value its field doesn't take.
    Invalid {
        field: &'static str,
        message: String,
    },
    /// A location's parent is in another site.
    ParentElsewhere,
    /// A location would sit inside itself.
    Cycle,
    /// Locations nest at most eight levels deep.
    TooDeep,
    /// A person who isn't one of this workspace's people.
    UnknownPerson,
    /// A closed ticket's place never changes: it shows what was true on the
    /// day.
    TicketClosed,
    /// A place needs a site, some address text or a pin.
    Empty,
    /// The ticket's place isn't linked to a site, so there is nothing to
    /// follow.
    NotLinked,
    Db(Error),
}

impl PlaceError {
    /// As a database error, for a caller that answers nothing else: an
    /// erasure, whose transaction a refusal undoes.
    pub fn into_db(self) -> Error {
        match self {
            Self::Db(e) => e,
            other => {
                Error::QueryBuilderError(format!("erasing the person's places: {other:?}").into())
            }
        }
    }
}

impl From<Error> for PlaceError {
    fn from(e: Error) -> Self {
        // The database's own refusals, by constraint, for writes that race
        // the checks made before them.
        if let Error::DatabaseError(kind, info) = &e {
            let constraint = info.constraint_name().unwrap_or_default();
            match (kind, constraint) {
                (DatabaseErrorKind::UniqueViolation, "sites_name_key")
                | (DatabaseErrorKind::UniqueViolation, "site_locations_name_key") => {
                    return Self::NameTaken
                }
                (DatabaseErrorKind::UniqueViolation, "sites_code_key") => return Self::CodeTaken,
                (DatabaseErrorKind::UniqueViolation, "sites_external_ref_key") => {
                    return Self::ExternalRefTaken
                }
                (_, "site_locations_parent_site") | (_, "site_locations_parent_site_fkey") => {
                    return Self::ParentElsewhere
                }
                (_, "site_locations_cycle") => return Self::Cycle,
                (_, "site_locations_depth") => return Self::TooDeep,
                _ => {}
            }
        }
        Self::Db(e)
    }
}

/// The longest site name, location name, code and kind, in characters.
pub const SITE_NAME_MAX: usize = 200;
pub const LOCATION_NAME_MAX: usize = 120;
pub const CODE_MAX: usize = 32;
pub const KIND_MAX: usize = 32;
/// How deep locations nest inside a site, the top level being 1. The tree
/// guard (`site_locations_tree_guard`) refuses anything deeper.
pub const LOCATION_DEPTH_MAX: usize = 8;
/// The longest note, in characters.
pub const NOTES_MAX: usize = 10_000;

/// `value` trimmed, or `None` when nothing is left.
pub(crate) fn trimmed(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Refuse `value` when it's longer than `max` characters.
pub(crate) fn check_len(
    field: &'static str,
    value: Option<&str>,
    max: usize,
) -> Result<(), PlaceError> {
    if value.is_some_and(|v| v.chars().count() > max) {
        return Err(PlaceError::TooLong { field, max });
    }
    Ok(())
}

/// A required name: trimmed, not empty, no longer than `max`.
pub(crate) fn required_name(
    field: &'static str,
    value: &str,
    max: usize,
) -> Result<String, PlaceError> {
    let name = value.trim().to_string();
    if name.is_empty() {
        return Err(PlaceError::Required(field));
    }
    check_len(field, Some(&name), max)?;
    Ok(name)
}

/// A pin's coordinates, both finite and in range.
pub(crate) fn check_coordinates(latitude: f64, longitude: f64) -> Result<(), PlaceError> {
    if !latitude.is_finite() || !(-90.0..=90.0).contains(&latitude) {
        return Err(PlaceError::Invalid {
            field: "latitude",
            message: "latitude is between -90 and 90".into(),
        });
    }
    if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
        return Err(PlaceError::Invalid {
            field: "longitude",
            message: "longitude is between -180 and 180".into(),
        });
    }
    Ok(())
}

/// A point a caller names: [`check_coordinates`] for code outside this
/// module.
pub fn check_point(latitude: f64, longitude: f64) -> Result<(), PlaceError> {
    check_coordinates(latitude, longitude)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_trimmed_and_required() {
        assert_eq!(
            required_name("name", "  Studio B ", 120).ok().as_deref(),
            Some("Studio B")
        );
        assert!(matches!(
            required_name("name", "   ", 120),
            Err(PlaceError::Required("name"))
        ));
        assert!(matches!(
            required_name("name", &"x".repeat(121), 120),
            Err(PlaceError::TooLong { max: 120, .. })
        ));
        assert_eq!(trimmed(Some("  ".into())), None);
    }

    #[test]
    fn coordinates_are_checked() {
        assert!(check_coordinates(-37.8, 145.0).is_ok());
        assert!(check_coordinates(90.0, -180.0).is_ok());
        assert!(check_coordinates(91.0, 0.0).is_err());
        assert!(check_coordinates(0.0, 181.0).is_err());
        assert!(check_coordinates(f64::NAN, 0.0).is_err());
    }
}
