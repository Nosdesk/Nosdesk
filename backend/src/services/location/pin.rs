//! Pins: where a record's address sits on the map, and when to look again.
//!
//! Every record that keeps an address and a pin (people's addresses now,
//! sites next) follows one rule, decided here:
//!
//! - a pin is settled for one text, named by that text's address hash (the
//!   record's `geocoded_hash`). A pin settled for other text describes some
//!   other place, so it is never shown, and the record is placed again;
//! - text that hashes the same keeps its pin, a hand-set one included. A
//!   hand-set pin (`geocode_source = manual`) lasts until the text changes;
//! - finding nothing is settled too, so the same text isn't searched again,
//!   until the workspace turns its map on again ([`next`]'s `retry_before`).
//!
//! A caller reads the record's state into [`PinState`], asks [`next`] what to
//! do, places the address with [`geocode_now`] (on save, within the 300 ms
//! budget) or [`geocode_within`] (the background job), and stores what comes
//! back. Nothing here touches the database or knows where a pin is kept.

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::Serialize;
use tracing::warn;

use super::{
    AddressFields, Geocode, GeocodeNow, LocationService, Outcome, Precision, Reason,
    GEOCODE_NOW_BUDGET,
};

/// `geocode_source` for a pin someone set by hand.
pub const MANUAL_SOURCE: &str = "manual";

/// The longest `geocode_source` a record keeps.
pub const SOURCE_MAX_CHARS: usize = 64;

/// A pin as a record stores it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredPin {
    pub latitude: f64,
    pub longitude: f64,
    /// How close the geocoder got; `None` for a pin set by hand.
    pub precision: Option<Precision>,
    /// The dataset the pin came from, or [`MANUAL_SOURCE`].
    pub source: String,
    /// False when the match is in another place than the one asked for, or
    /// the text matched more than one place. `None` for a pin set by hand.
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
            source: MANUAL_SOURCE.to_string(),
            place_confirmed: None,
        })
    }

    /// A pin from a record's columns, or `None` when it has no coordinates.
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
        self.source == MANUAL_SOURCE
    }

    /// Whether to show the pin as approximate: coarser than a house, not in
    /// the place asked for, or one of several matches. A pin set by hand is
    /// where a person put it.
    pub fn approximate(&self) -> bool {
        !self.is_manual()
            && (self.precision != Some(Precision::House) || self.place_confirmed != Some(true))
    }
}

/// What a geocode settled for an address's text.
#[derive(Debug, Clone, PartialEq)]
pub enum Settled {
    Placed(StoredPin),
    /// Searched, and nothing to pin: not found, a PO box, text that can't be
    /// read, or a country with no packs here.
    NotFound,
}

/// What a geocode settled, or `None` when it didn't really search (the
/// server's packs are gone): try again later rather than record nothing.
///
/// More than one candidate means the text matched several places. The best
/// is kept, marked unconfirmed, so it shows as approximate until someone
/// moves it.
pub fn settle(geocode: &Geocode) -> Option<Settled> {
    match &geocode.outcome {
        Outcome::Found(candidates) => Some(match candidates.first() {
            Some(best) => Settled::Placed(StoredPin {
                latitude: best.position.lat,
                longitude: best.position.lon,
                precision: Some(best.precision),
                source: best.source.chars().take(SOURCE_MAX_CHARS).collect(),
                place_confirmed: Some(best.place_confirmed && candidates.len() == 1),
            }),
            None => Settled::NotFound,
        }),
        Outcome::Declined(Reason::Off) => None,
        Outcome::Declined(_) => Some(Settled::NotFound),
    }
}

/// A record's pin, as [`next`] reads it.
#[derive(Debug, Clone, Copy)]
pub struct PinState<'a> {
    /// The hash of the record's text now; `None` when it has no address.
    pub hash: Option<&'a str>,
    /// The hash the pin, or the finding that there is none, was settled for.
    pub geocoded_hash: Option<&'a str>,
    pub has_pin: bool,
    /// When it was settled.
    pub geocoded_at: Option<DateTime<Utc>>,
}

/// What to do with a record's pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// The pin, or its absence, is right for the text.
    Keep,
    /// No address: drop the pin and what it was settled for.
    Clear,
    /// Drop any pin and place the text.
    Geocode,
}

/// What to do with a record's pin. `retry_before` is when the workspace last
/// turned its map on: text that found nothing before then is searched again,
/// since the packs may have changed. `None` keeps every settled answer.
pub fn next(state: &PinState<'_>, retry_before: Option<DateTime<Utc>>) -> Next {
    let Some(hash) = state.hash else {
        return if state.has_pin || state.geocoded_hash.is_some() {
            Next::Clear
        } else {
            Next::Keep
        };
    };
    if state.geocoded_hash != Some(hash) {
        // Never placed, or placed for other text: a hand-set pin goes too.
        return Next::Geocode;
    }
    if state.has_pin {
        return Next::Keep;
    }
    match (retry_before, state.geocoded_at) {
        (Some(since), Some(at)) if at < since => Next::Geocode,
        _ => Next::Keep,
    }
}

/// Place `address` within [`GEOCODE_NOW_BUDGET`], as it's saved. `None` when
/// there is no answer yet (past the budget, location off, or the search
/// failed): the background job places the record.
pub async fn geocode_now(
    location: &LocationService,
    address: AddressFields,
    locale: Option<String>,
) -> Option<Settled> {
    geocode_within(location, address, locale, GEOCODE_NOW_BUDGET).await
}

/// [`geocode_now`] with a budget of the caller's.
pub async fn geocode_within(
    location: &LocationService,
    address: AddressFields,
    locale: Option<String>,
    budget: Duration,
) -> Option<Settled> {
    if !location.is_enabled() {
        return None;
    }
    match location.geocode_within(address, locale, budget).await {
        Ok(GeocodeNow::Done(geocode)) => settle(&geocode),
        Ok(GeocodeNow::Pending) => None,
        Err(e) => {
            warn!(error = %e, "placing an address on the map failed");
            None
        }
    }
}

/// Where a record stands on the map, for a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PinStatus {
    /// Pinned for the text as it is.
    Placed,
    /// Not placed yet: the text is new, or changed, and the geocoder hasn't
    /// answered.
    Waiting,
    /// Searched, and nowhere to pin.
    NotFound,
    /// No address to place.
    None,
}

/// A record's pin as a response shows it. Coordinates appear only for a pin
/// settled for the text as it is now.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PinView {
    pub status: PinStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precision: Option<Precision>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place_confirmed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approximate: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<DateTime<Utc>>,
}

/// How `state` and its stored `pin` read in a response.
pub fn view(state: &PinState<'_>, pin: Option<&StoredPin>) -> PinView {
    let bare = |status| PinView {
        status,
        latitude: None,
        longitude: None,
        precision: None,
        place_confirmed: None,
        approximate: None,
        manual: None,
        settled_at: None,
    };
    let Some(hash) = state.hash else {
        return bare(PinStatus::None);
    };
    if state.geocoded_hash != Some(hash) {
        return bare(PinStatus::Waiting);
    }
    match pin {
        Some(pin) => PinView {
            status: PinStatus::Placed,
            latitude: Some(pin.latitude),
            longitude: Some(pin.longitude),
            precision: pin.precision,
            place_confirmed: pin.place_confirmed,
            approximate: Some(pin.approximate()),
            manual: Some(pin.is_manual()),
            settled_at: state.geocoded_at,
        },
        None => PinView {
            settled_at: state.geocoded_at,
            ..bare(PinStatus::NotFound)
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::location::{Candidate, Position};

    fn at(rfc3339: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(rfc3339)
            .expect("a time")
            .with_timezone(&Utc)
    }

    fn state<'a>(hash: Option<&'a str>, geocoded: Option<&'a str>, has_pin: bool) -> PinState<'a> {
        PinState {
            hash,
            geocoded_hash: geocoded,
            has_pin,
            geocoded_at: Some(at("2026-12-01T00:00:00Z")),
        }
    }

    fn candidate(precision: Precision, confirmed: bool) -> Candidate {
        Candidate {
            label: "100 St Georges Terrace, Perth WA 6000".into(),
            precision,
            position: Position {
                lat: -31.95448,
                lon: 115.85782,
            },
            place_confirmed: confirmed,
            approximate: precision != Precision::House || !confirmed,
            source: "Test G-NAF".into(),
            locality: "Perth".into(),
            postcode: "6000".into(),
            region: "WA".into(),
            country: "AU".into(),
        }
    }

    fn found(candidates: Vec<Candidate>) -> Geocode {
        Geocode {
            country: Some("AU".into()),
            country_from: None,
            outcome: Outcome::Found(candidates),
        }
    }

    #[test]
    fn new_text_is_placed() {
        assert_eq!(next(&state(Some("v1:a"), None, false), None), Next::Geocode);
    }

    #[test]
    fn changed_text_drops_any_pin_and_places_again() {
        // A geocoded pin, and a hand-set one: both describe the old text.
        assert_eq!(
            next(&state(Some("v1:b"), Some("v1:a"), true), None),
            Next::Geocode
        );
    }

    #[test]
    fn text_that_hashes_the_same_keeps_its_pin() {
        assert_eq!(
            next(&state(Some("v1:a"), Some("v1:a"), true), None),
            Next::Keep
        );
        // Even when the map was turned on again since.
        assert_eq!(
            next(
                &state(Some("v1:a"), Some("v1:a"), true),
                Some(at("2026-12-02T00:00:00Z"))
            ),
            Next::Keep
        );
    }

    #[test]
    fn nothing_found_is_searched_again_only_after_the_map_is_turned_on_again() {
        let declined = state(Some("v1:a"), Some("v1:a"), false);
        assert_eq!(next(&declined, None), Next::Keep);
        assert_eq!(
            next(&declined, Some(at("2026-11-01T00:00:00Z"))),
            Next::Keep,
            "settled after the map came on"
        );
        assert_eq!(
            next(&declined, Some(at("2026-12-02T00:00:00Z"))),
            Next::Geocode,
            "settled before the map came on again"
        );
    }

    #[test]
    fn no_address_clears_whatever_was_settled() {
        assert_eq!(next(&state(None, Some("v1:a"), true), None), Next::Clear);
        assert_eq!(next(&state(None, Some("v1:a"), false), None), Next::Clear);
        assert_eq!(next(&state(None, None, false), None), Next::Keep);
    }

    #[test]
    fn a_house_found_once_is_exact() {
        let settled = settle(&found(vec![candidate(Precision::House, true)]));
        let Some(Settled::Placed(pin)) = settled else {
            panic!("placed: {settled:?}");
        };
        assert_eq!(pin.precision, Some(Precision::House));
        assert_eq!(pin.place_confirmed, Some(true));
        assert_eq!(pin.source, "Test G-NAF");
        assert!(!pin.approximate());
        assert!(!pin.is_manual());
    }

    #[test]
    fn several_matches_keep_the_best_as_approximate() {
        let settled = settle(&found(vec![
            candidate(Precision::House, true),
            candidate(Precision::House, true),
        ]));
        let Some(Settled::Placed(pin)) = settled else {
            panic!("placed: {settled:?}");
        };
        assert_eq!(pin.place_confirmed, Some(false));
        assert!(pin.approximate());
    }

    #[test]
    fn a_street_is_approximate_and_a_hand_set_pin_is_not() {
        let Some(Settled::Placed(street)) =
            settle(&found(vec![candidate(Precision::Street, true)]))
        else {
            panic!("placed");
        };
        assert!(street.approximate());
        let manual = StoredPin::manual(-31.9, 115.8).expect("on the map");
        assert!(manual.is_manual());
        assert!(!manual.approximate());
        assert_eq!(manual.precision, None);
    }

    #[test]
    fn declines_are_settled_except_when_nothing_searched() {
        for reason in [
            Reason::NotFound,
            Reason::PostalAddress,
            Reason::Unreadable,
            Reason::CountryNotCovered,
            Reason::CountryNeeded,
        ] {
            let g = Geocode {
                country: None,
                country_from: None,
                outcome: Outcome::Declined(reason),
            };
            assert_eq!(settle(&g), Some(Settled::NotFound), "{reason:?}");
        }
        assert_eq!(settle(&Geocode::off()), None);
    }

    #[test]
    fn a_hand_set_pin_must_be_on_the_map() {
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
    fn a_response_shows_coordinates_only_for_the_text_as_it_is() {
        let pin = StoredPin::manual(-31.9, 115.8).expect("pin");
        let placed = view(&state(Some("v1:a"), Some("v1:a"), true), Some(&pin));
        assert_eq!(placed.status, PinStatus::Placed);
        assert_eq!(placed.latitude, Some(-31.9));
        assert_eq!(placed.manual, Some(true));

        let stale = view(&state(Some("v1:b"), Some("v1:a"), true), Some(&pin));
        assert_eq!(stale.status, PinStatus::Waiting);
        assert_eq!(stale.latitude, None);

        let none = view(&state(None, None, false), None);
        assert_eq!(none.status, PinStatus::None);
        let not_found = view(&state(Some("v1:a"), Some("v1:a"), false), None);
        assert_eq!(not_found.status, PinStatus::NotFound);
    }
}
