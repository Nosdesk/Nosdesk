//! Which country a search runs in.
//!
//! A search reads one country's packs, so the country is settled first, from
//! the strongest hint there is: the caller naming one, the country of the
//! address being placed (the row's `country`), a country written at the end
//! of the text, then the workspace's own country as its regional settings give
//! it (`services::regional`).
//! With none of those, a server with one country's packs searches that
//! country (`Geocoder::search`); one with several asks. A hint that names a country with no packs here
//! is not passed over for a weaker one: searching the wrong country finds
//! confident wrong answers ("Perth" is in Western Australia and in New York).

use serde::Serialize;

use crate::services::regional::CountrySource;

/// A workspace's country, and what in its regional settings gave it.
pub type WorkspaceCountry = (String, CountrySource);

/// What a search can go on to pick its country, strongest first. Each is
/// optional; text a person typed can name its own country too.
#[derive(Debug, Clone, Default)]
pub struct CountryHints {
    /// Named by the caller, such as a request's `country`: an ISO code
    /// (`AU`, `NZL`) or an English name.
    pub explicit: Option<String>,
    /// The country field of the address being placed (the row's
    /// `country`), as stored. Free text from a form or a directory; one
    /// that doesn't read as a country is passed over.
    pub address: Option<String>,
    /// The workspace's country, as its regional settings give it
    /// (`site_settings::workspace_country`): the last hint.
    pub workspace: Option<WorkspaceCountry>,
}

/// Where the country a search ran in came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CountryFrom {
    /// The caller named it.
    Request,
    /// The address's own country field.
    Address,
    /// The text ended with it ("..., New Zealand").
    Text,
    /// The country in the workspace's regional settings.
    Regional,
    /// The region of the workspace's language, once an admin confirmed its
    /// regional settings.
    Locale,
    /// The only country this server has packs for, with nothing else to go
    /// on.
    OnlyCountry,
}

/// The outcome of [`choose`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Choice {
    /// An ISO 3166 alpha-2 code, uppercase.
    Country(String, CountryFrom),
    /// The caller named a country this can't read.
    Unreadable,
    /// Nothing said which country.
    Unknown,
}

/// The country to search for `text`, from the strongest hint present.
pub(super) fn choose(text: &str, hints: &CountryHints) -> Choice {
    if let Some(named) = hints
        .explicit
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return match country_code(named) {
            Some(code) => Choice::Country(code, CountryFrom::Request),
            None => Choice::Unreadable,
        };
    }
    if let Some(code) = hints.address.as_deref().and_then(country_code) {
        return Choice::Country(code, CountryFrom::Address);
    }
    if let Some(code) = named_at_end(text) {
        return Choice::Country(code.to_string(), CountryFrom::Text);
    }
    match &hints.workspace {
        Some((code, source)) => Choice::Country(
            code.clone(),
            match source {
                CountrySource::Set => CountryFrom::Regional,
                CountrySource::Language => CountryFrom::Locale,
                CountrySource::LocationPack => CountryFrom::OnlyCountry,
            },
        ),
        None => Choice::Unknown,
    }
}

/// Names of the countries packs cover, uppercase, with their codes. Used both
/// for a country field and for the end of typed text, so nothing here may
/// also be the name of a place inside another country.
const NAMES: &[(&str, &str)] = &[
    ("AUSTRALIA", "AU"),
    ("NEW ZEALAND", "NZ"),
    ("AOTEAROA", "NZ"),
    ("AOTEAROA NEW ZEALAND", "NZ"),
    ("CANADA", "CA"),
    ("USA", "US"),
    ("UNITED STATES", "US"),
    ("UNITED STATES OF AMERICA", "US"),
    ("UK", "GB"),
    ("UNITED KINGDOM", "GB"),
    ("GREAT BRITAIN", "GB"),
];

/// Parts of the United Kingdom, which a country field may hold. Not read from
/// the end of typed text: Wales and England are also towns elsewhere.
const UK_NATIONS: &[&str] = &["ENGLAND", "SCOTLAND", "WALES", "NORTHERN IRELAND"];

/// Three-letter codes of the countries packs cover.
const ALPHA3: &[(&str, &str)] = &[
    ("AUS", "AU"),
    ("NZL", "NZ"),
    ("CAN", "CA"),
    ("USA", "US"),
    ("GBR", "GB"),
];

/// Uppercase, dots dropped and spaces collapsed: "U.S.A." reads as "USA".
fn fold(text: &str) -> String {
    text.split_whitespace()
        .map(|w| w.replace('.', ""))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase()
}

/// The ISO 3166 alpha-2 code for a country as a person or a directory wrote
/// it: any two-letter code, a covered country's three-letter code, or a
/// covered country's English name. `None` when it reads as none of these.
/// `UK` is `GB`, as ISO has it.
pub fn country_code(text: &str) -> Option<String> {
    let folded = fold(text);
    if folded.len() == 2 && folded.bytes().all(|b| b.is_ascii_uppercase()) {
        return Some(if folded == "UK" { "GB".into() } else { folded });
    }
    if UK_NATIONS.contains(&folded.as_str()) {
        return Some("GB".into());
    }
    ALPHA3
        .iter()
        .chain(NAMES)
        .find(|(name, _)| *name == folded)
        .map(|(_, code)| (*code).to_string())
}

/// The country typed text ends with, as its own comma-separated part:
/// "1 Queen St, Auckland, New Zealand". Codes aren't read here, as `CA` at
/// the end of an American address is California.
fn named_at_end(text: &str) -> Option<&'static str> {
    let (_, last) = text.rsplit_once(',')?;
    let last = fold(last);
    NAMES
        .iter()
        .find(|(name, _)| *name == last)
        .map(|(_, code)| *code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hints(explicit: Option<&str>, address: Option<&str>, set: Option<&str>) -> CountryHints {
        CountryHints {
            explicit: explicit.map(String::from),
            address: address.map(String::from),
            workspace: set.map(|c| (c.to_string(), CountrySource::Set)),
        }
    }

    #[test]
    fn codes_and_names_read_as_alpha2() {
        for (text, code) in [
            ("AU", "AU"),
            ("au", "AU"),
            (" nz ", "NZ"),
            ("NZL", "NZ"),
            ("Australia", "AU"),
            ("new  zealand", "NZ"),
            ("U.S.A.", "US"),
            ("United States of America", "US"),
            ("UK", "GB"),
            ("u.k.", "GB"),
            ("Scotland", "GB"),
            ("GBR", "GB"),
            ("DE", "DE"),
        ] {
            assert_eq!(country_code(text).as_deref(), Some(code), "{text}");
        }
        for text in ["", "Narnia", "Germany", "A", "1A", "Perth"] {
            assert_eq!(country_code(text), None, "{text}");
        }
    }

    #[test]
    fn only_a_trailing_name_counts_in_text() {
        assert_eq!(
            named_at_end("1 Queen St, Auckland, New Zealand"),
            Some("NZ")
        );
        assert_eq!(named_at_end("1 Main St, Springfield, IL, USA"), Some("US"));
        // A state code is not a country.
        assert_eq!(named_at_end("1 Main St, Los Angeles, CA"), None);
        // A state named after the country is not the country.
        assert_eq!(
            named_at_end("100 St Georges Tce, Perth, Western Australia"),
            None
        );
        // A whole entry with no comma is not read as a country.
        assert_eq!(named_at_end("Australia"), None);
        // A town elsewhere named for a UK nation is left alone.
        assert_eq!(named_at_end("12 Main St, Wales"), None);
    }

    #[test]
    fn the_strongest_hint_wins() {
        let typed = "1 Queen St, Auckland, New Zealand";
        assert_eq!(
            choose(typed, &hints(Some("AU"), Some("Canada"), Some("US"))),
            Choice::Country("AU".into(), CountryFrom::Request)
        );
        assert_eq!(
            choose(typed, &hints(None, Some("Canada"), Some("US"))),
            Choice::Country("CA".into(), CountryFrom::Address)
        );
        assert_eq!(
            choose(typed, &hints(None, Some("n/a"), Some("US"))),
            Choice::Country("NZ".into(), CountryFrom::Text)
        );
        assert_eq!(
            choose("1 Queen St", &hints(None, Some("n/a"), Some("AU"))),
            Choice::Country("AU".into(), CountryFrom::Regional)
        );
        assert_eq!(
            choose("1 Queen St", &hints(None, None, None)),
            Choice::Unknown
        );
        // Where the workspace's own country came from is kept.
        for (source, from) in [
            (CountrySource::Set, CountryFrom::Regional),
            (CountrySource::Language, CountryFrom::Locale),
        ] {
            let hints = CountryHints {
                workspace: Some(("GB".into(), source)),
                ..CountryHints::default()
            };
            assert_eq!(
                choose("1 Queen St", &hints),
                Choice::Country("GB".into(), from)
            );
        }
    }

    #[test]
    fn a_named_country_that_cannot_be_read_is_not_passed_over() {
        assert_eq!(
            choose("1 Queen St", &hints(Some("Narnia"), None, Some("AU"))),
            Choice::Unreadable
        );
        // Blank is the same as not naming one.
        assert_eq!(
            choose("1 Queen St", &hints(Some("  "), None, Some("AU"))),
            Choice::Country("AU".into(), CountryFrom::Regional)
        );
    }
}
