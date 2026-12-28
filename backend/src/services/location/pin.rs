//! Pins on people's addresses: when a pin stands, and how a response and
//! the backfill's status read it.
//!
//! - A pin is settled for one text, named by that text's address hash (the
//!   row's `geocoded_hash`). A pin settled for other text describes some
//!   other place, so it is never shown and the address is placed again.
//! - Text that hashes the same keeps its pin, a hand-set one included: a
//!   hand-set pin (`geocode_source = manual`) lasts until the text changes.
//! - What the geocoder answers is decided as for sites
//!   (`services::places::geocode::answer`): one place is a pin, several are
//!   left to a person, and an address the packs can't place is recorded as
//!   tried, so the same text isn't searched again.
//!
//! A person's address saved while location or the workspace's map is off
//! has none of this written, so the rule is read from the text as it is
//! ([`PinState::hash`]), never from a stored hash alone. Nothing here
//! touches the database.

use chrono::{DateTime, Utc};
use serde::Serialize;

use super::Precision;
use crate::models::MANUAL_PIN_SOURCE;

/// A pin as a row stores it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredPin {
    pub latitude: f64,
    pub longitude: f64,
    /// How close the geocoder got; `None` for a pin set by hand.
    pub precision: Option<Precision>,
    /// The dataset the pin came from, or [`MANUAL_PIN_SOURCE`].
    pub source: String,
    /// False when the match sits in another place than the one asked for.
    /// `None` for a pin set by hand.
    pub place_confirmed: Option<bool>,
}

/// Why a pin can't be stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PinError {
    /// Off the globe, or not a number.
    #[error("coordinates are off the map")]
    OffTheMap,
}

impl StoredPin {
    /// A pin someone set by hand at `latitude`, `longitude`.
    pub fn manual(latitude: f64, longitude: f64) -> Result<Self, PinError> {
        // A range holds no NaN or infinity, so this refuses those too.
        if !((-90.0..=90.0).contains(&latitude) && (-180.0..=180.0).contains(&longitude)) {
            return Err(PinError::OffTheMap);
        }
        Ok(Self {
            latitude,
            longitude,
            precision: None,
            source: MANUAL_PIN_SOURCE.to_string(),
            place_confirmed: None,
        })
    }

    /// A pin from a row's columns, or `None` when it has no coordinates.
    pub fn from_columns(
        latitude: Option<f64>,
        longitude: Option<f64>,
        precision: Option<&str>,
        source: Option<&str>,
        place_confirmed: Option<bool>,
    ) -> Option<Self> {
        Some(Self {
            latitude: latitude?,
            longitude: longitude?,
            precision: precision.and_then(Precision::parse),
            source: source.unwrap_or_default().to_string(),
            place_confirmed,
        })
    }

    pub fn is_manual(&self) -> bool {
        self.source == MANUAL_PIN_SOURCE
    }

    /// How close the pin is, in the words a site's pin uses: `house`,
    /// `street`, `locality`, or `manual` for one set by hand.
    pub fn precision_word(&self) -> Option<&'static str> {
        if self.is_manual() {
            return Some(MANUAL_PIN_SOURCE);
        }
        self.precision.map(Precision::as_str)
    }

    /// Whether to show the pin as approximate: coarser than a house, or not
    /// in the place asked for. A pin set by hand is where a person put it.
    pub fn approximate(&self) -> bool {
        !self.is_manual()
            && (self.precision != Some(Precision::House) || self.place_confirmed != Some(true))
    }
}

/// A row's pin, as [`next`] and [`view`] read it.
#[derive(Debug, Clone, Copy)]
pub struct PinState<'a> {
    /// The hash of the row's text as it is now; `None` when it has no
    /// address.
    pub hash: Option<&'a str>,
    /// The hash the pin, or the finding that there is none, was settled for.
    pub geocoded_hash: Option<&'a str>,
    pub has_pin: bool,
    /// When it was settled.
    pub geocoded_at: Option<DateTime<Utc>>,
}

/// What to do with a row's pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// The pin, or what was tried, is right for the text.
    Keep,
    /// No address: drop the pin and what was tried.
    Clear,
    /// Drop any pin and place the text.
    Geocode,
}

/// What to do with a row's pin.
pub fn next(state: &PinState<'_>) -> Next {
    match state.hash {
        None if state.has_pin || state.geocoded_hash.is_some() => Next::Clear,
        None => Next::Keep,
        // Never placed, or placed for other text: a hand-set pin goes too.
        Some(hash) if state.geocoded_hash != Some(hash) => Next::Geocode,
        Some(_) => Next::Keep,
    }
}

/// Where a row stands on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PinStatus {
    /// Pinned for the text as it is.
    Placed,
    /// Not placed: the geocoder hasn't answered for this text yet, or found
    /// several places and left the choice to a person.
    Waiting,
    /// Tried, and the packs can't place it.
    NotFound,
    /// No address to place.
    None,
}

/// A row's pin as a response shows it. Coordinates appear only for a pin
/// settled for the text as it is now.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PinView {
    pub status: PinStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    /// `house`, `street`, `locality`, or `manual`, as for a site.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place_confirmed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<DateTime<Utc>>,
}

impl PinView {
    fn bare(status: PinStatus) -> Self {
        Self {
            status,
            latitude: None,
            longitude: None,
            precision: None,
            place_confirmed: None,
            approximate: None,
            settled_at: None,
        }
    }
}

/// How `state` and its stored `pin` read in a response.
pub fn view(state: &PinState<'_>, pin: Option<&StoredPin>) -> PinView {
    let Some(hash) = state.hash else {
        return PinView::bare(PinStatus::None);
    };
    if state.geocoded_hash != Some(hash) {
        return PinView::bare(PinStatus::Waiting);
    }
    match pin {
        Some(pin) => PinView {
            status: PinStatus::Placed,
            latitude: Some(pin.latitude),
            longitude: Some(pin.longitude),
            precision: pin.precision_word(),
            place_confirmed: pin.place_confirmed,
            approximate: Some(pin.approximate()),
            settled_at: state.geocoded_at,
        },
        None => PinView {
            settled_at: state.geocoded_at,
            ..PinView::bare(PinStatus::NotFound)
        },
    }
}

/// How far a workspace's addresses (or sites) are placed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct PinCounts {
    /// Rows with an address to place.
    pub total: usize,
    pub placed: usize,
    pub waiting: usize,
    pub not_found: usize,
}

impl PinCounts {
    /// Count one row.
    pub fn add(&mut self, status: PinStatus) {
        match status {
            PinStatus::None => return,
            PinStatus::Placed => self.placed += 1,
            PinStatus::Waiting => self.waiting += 1,
            PinStatus::NotFound => self.not_found += 1,
        }
        self.total += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state<'a>(hash: Option<&'a str>, geocoded: Option<&'a str>, has_pin: bool) -> PinState<'a> {
        PinState {
            hash,
            geocoded_hash: geocoded,
            has_pin,
            geocoded_at: None,
        }
    }

    #[test]
    fn new_text_is_placed() {
        assert_eq!(next(&state(Some("v1:a"), None, false)), Next::Geocode);
    }

    #[test]
    fn changed_text_drops_any_pin_and_places_again() {
        // A geocoded pin, and a hand-set one: both describe the old text.
        assert_eq!(
            next(&state(Some("v1:b"), Some("v1:a"), true)),
            Next::Geocode
        );
    }

    #[test]
    fn text_that_hashes_the_same_keeps_its_pin_or_what_was_tried() {
        assert_eq!(next(&state(Some("v1:a"), Some("v1:a"), true)), Next::Keep);
        assert_eq!(next(&state(Some("v1:a"), Some("v1:a"), false)), Next::Keep);
    }

    #[test]
    fn no_address_clears_whatever_was_settled() {
        assert_eq!(next(&state(None, Some("v1:a"), true)), Next::Clear);
        assert_eq!(next(&state(None, Some("v1:a"), false)), Next::Clear);
        assert_eq!(next(&state(None, None, false)), Next::Keep);
    }

    #[test]
    fn a_hand_set_pin_is_exact_and_must_be_on_the_map() {
        let manual = StoredPin::manual(-31.9, 115.8).expect("on the map");
        assert!(manual.is_manual());
        assert!(!manual.approximate());
        assert_eq!(manual.precision_word(), Some("manual"));
        for (lat, lon) in [
            (91.0, 0.0),
            (0.0, -180.5),
            (f64::NAN, 0.0),
            (0.0, f64::INFINITY),
        ] {
            assert_eq!(StoredPin::manual(lat, lon), Err(PinError::OffTheMap));
        }
        assert!(StoredPin::manual(-90.0, 180.0).is_ok());
    }

    #[test]
    fn a_street_or_an_unconfirmed_place_is_approximate() {
        let found = |precision, confirmed| {
            StoredPin::from_columns(
                Some(-31.9),
                Some(115.8),
                Some(precision),
                Some("Test G-NAF"),
                Some(confirmed),
            )
            .expect("a pin")
        };
        assert!(!found("house", true).approximate());
        assert!(found("street", true).approximate());
        assert!(found("house", false).approximate());
        assert_eq!(found("street", true).precision_word(), Some("street"));
    }

    #[test]
    fn a_response_shows_coordinates_only_for_the_text_as_it_is() {
        let pin = StoredPin::manual(-31.9, 115.8).expect("pin");
        let placed = view(&state(Some("v1:a"), Some("v1:a"), true), Some(&pin));
        assert_eq!(placed.status, PinStatus::Placed);
        assert_eq!(placed.latitude, Some(-31.9));
        assert_eq!(placed.precision, Some("manual"));

        let stale = view(&state(Some("v1:b"), Some("v1:a"), true), Some(&pin));
        assert_eq!(stale.status, PinStatus::Waiting);
        assert_eq!(stale.latitude, None);

        assert_eq!(
            view(&state(None, None, false), None).status,
            PinStatus::None
        );
        assert_eq!(
            view(&state(Some("v1:a"), Some("v1:a"), false), None).status,
            PinStatus::NotFound
        );
    }

    #[test]
    fn counts_leave_out_rows_with_no_address() {
        let mut counts = PinCounts::default();
        for status in [
            PinStatus::Placed,
            PinStatus::Waiting,
            PinStatus::NotFound,
            PinStatus::None,
        ] {
            counts.add(status);
        }
        assert_eq!(
            counts,
            PinCounts {
                total: 3,
                placed: 1,
                waiting: 1,
                not_found: 1
            }
        );
    }
}
