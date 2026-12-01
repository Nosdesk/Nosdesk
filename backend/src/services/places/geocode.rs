//! What a site keeps of the geocoder's answer for its address.
//!
//! A site is placed only when the geocoder found exactly one place: several
//! candidates mean the address is ambiguous, and a wrong pin that looks
//! exact is the failure to avoid, so a person chooses (Move pin). An address
//! the packs can't place (not found, unreadable, a PO box) is recorded as
//! tried, so it isn't searched again until it changes. Anything that may
//! change without the address changing (geocoding off, no country settled, a
//! country with no packs yet, a search past its time budget) records
//! nothing, and the address is searched again next time.

use crate::repository::places::sites::GeocodeAnswer;
use crate::services::location::{Geocode, Outcome, Precision, Reason};

/// The word `sites.geocode_precision` stores.
fn precision_key(precision: Precision) -> &'static str {
    match precision {
        Precision::House => "house",
        Precision::Street => "street",
        Precision::Locality => "locality",
    }
}

/// What to record of `geocode`, if anything.
pub fn answer(geocode: &Geocode) -> Option<GeocodeAnswer> {
    match &geocode.outcome {
        Outcome::Found(candidates) => match candidates.as_slice() {
            [only] => Some(GeocodeAnswer::Pin {
                latitude: only.position.lat,
                longitude: only.position.lon,
                precision: precision_key(only.precision),
                source: only.source.clone(),
                place_confirmed: only.place_confirmed,
            }),
            _ => None,
        },
        Outcome::Declined(Reason::NotFound | Reason::Unreadable | Reason::PostalAddress) => {
            Some(GeocodeAnswer::NothingFound)
        }
        Outcome::Declined(
            Reason::Off
            | Reason::CountryNeeded
            | Reason::CountryNotCovered
            | Reason::UnknownCountry,
        ) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::location::{Candidate, Position};

    fn candidate(lat: f64, precision: Precision) -> Candidate {
        Candidate {
            label: "100 St Georges Terrace, Perth WA 6000".into(),
            precision,
            position: Position { lat, lon: 115.85 },
            place_confirmed: true,
            approximate: precision != Precision::House,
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

    fn declined(reason: Reason) -> Geocode {
        Geocode {
            country: None,
            country_from: None,
            outcome: Outcome::Declined(reason),
        }
    }

    #[test]
    fn one_place_is_a_pin_and_several_are_left_to_a_person() {
        assert_eq!(
            answer(&found(vec![candidate(-31.95, Precision::Street)])),
            Some(GeocodeAnswer::Pin {
                latitude: -31.95,
                longitude: 115.85,
                precision: "street",
                source: "Test G-NAF".into(),
                place_confirmed: true,
            })
        );
        assert_eq!(
            answer(&found(vec![
                candidate(-31.95, Precision::House),
                candidate(-31.96, Precision::House),
            ])),
            None
        );
    }

    #[test]
    fn only_an_answer_about_the_address_itself_is_kept() {
        for reason in [Reason::NotFound, Reason::Unreadable, Reason::PostalAddress] {
            assert_eq!(
                answer(&declined(reason)),
                Some(GeocodeAnswer::NothingFound),
                "{reason:?}"
            );
        }
        for reason in [
            Reason::Off,
            Reason::CountryNeeded,
            Reason::CountryNotCovered,
            Reason::UnknownCountry,
        ] {
            assert_eq!(answer(&declined(reason)), None, "{reason:?}");
        }
    }
}
