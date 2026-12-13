//! A workspace's regional settings: its language, time zone, country and
//! currency. The one place that answers "which country is this workspace in"
//! and "which currency does an amount written without one take"; callers read
//! [`resolve`] rather than the `site_settings` columns.
//!
//! | Question | Order |
//! |---|---|
//! | Country | `country_code`; else the region of `default_locale` once an admin has confirmed the regional settings; else the country of the only loaded location pack; else none |
//! | Currency | `currency_code`; else the currency of the country above; else none |
//! | Language, time zone | `default_locale`, `default_timezone` as stored |
//!
//! An unconfirmed workspace still holds the `en-US` and `UTC` Nosdesk started
//! with, which nobody chose, so its locale suggests no country and no
//! currency.

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::models::SiteSettings;
use crate::utils::countries;

/// Where a workspace's country came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CountrySource {
    /// An admin chose it.
    Set,
    /// The region of the confirmed default language (`en-AU`).
    Language,
    /// The only country with location packs loaded.
    LocationPack,
}

/// Where the currency an amount without one takes came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrencySource {
    /// An admin chose it.
    Set,
    /// The country's currency.
    Country,
}

/// A workspace's regional settings, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regional {
    pub language: String,
    pub time_zone: String,
    pub country: Option<(String, CountrySource)>,
    pub currency: Option<(String, CurrencySource)>,
    pub confirmed_at: Option<DateTime<Utc>>,
    pub confirmed_by: Option<Uuid>,
}

impl Regional {
    pub fn country_code(&self) -> Option<&str> {
        self.country.as_ref().map(|(c, _)| c.as_str())
    }

    pub fn currency_code(&self) -> Option<&str> {
        self.currency.as_ref().map(|(c, _)| c.as_str())
    }

    /// The currency the country suggests, whether or not one is set.
    pub fn suggested_currency(&self) -> Option<&'static str> {
        self.country_code().and_then(countries::currency_of)
    }
}

/// The workspace's regional settings. Location packs are not part of this
/// build, so no pack names a country; see [`resolve_with_packs`].
pub fn resolve(settings: &SiteSettings) -> Regional {
    resolve_with_packs(settings, None)
}

/// [`resolve`], given the country of the only loaded location pack, if
/// exactly one country has packs.
pub fn resolve_with_packs(settings: &SiteSettings, sole_pack_country: Option<&str>) -> Regional {
    let confirmed = settings.regional_confirmed_at.is_some();
    let country = settings
        .country_code
        .as_deref()
        .map(str::trim)
        .filter(|c| countries::is_country(c))
        .map(|c| (c.to_string(), CountrySource::Set))
        .or_else(|| {
            confirmed
                .then(|| locale_region(&settings.default_locale))
                .flatten()
                .map(|c| (c, CountrySource::Language))
        })
        .or_else(|| {
            sole_pack_country
                .map(str::to_ascii_uppercase)
                .filter(|c| countries::is_country(c))
                .map(|c| (c, CountrySource::LocationPack))
        });
    let currency = settings
        .currency_code
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(|c| (c.to_string(), CurrencySource::Set))
        .or_else(|| {
            country
                .as_ref()
                .and_then(|(c, _)| countries::currency_of(c))
                .map(|c| (c.to_string(), CurrencySource::Country))
        });
    Regional {
        language: settings.default_locale.clone(),
        time_zone: settings.default_timezone.clone(),
        country,
        currency,
        confirmed_at: settings.regional_confirmed_at,
        confirmed_by: settings.regional_confirmed_by,
    }
}

/// The currency an amount written without one takes in this workspace.
pub fn workspace_currency(settings: &SiteSettings) -> Option<String> {
    resolve(settings).currency.map(|(c, _)| c)
}

/// The assigned country a BCP 47 tag names as its region (`en-AU` AU).
fn locale_region(locale: &str) -> Option<String> {
    let id = crate::utils::locale::parse_bcp47(locale).ok()?;
    let region = id.region?.as_str().to_ascii_uppercase();
    countries::is_country(&region).then_some(region)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(locale: &str) -> SiteSettings {
        let mut s = crate::services::channels::auto_ack::tests::sample_settings();
        s.default_locale = locale.to_string();
        s
    }

    fn confirmed(mut s: SiteSettings) -> SiteSettings {
        s.regional_confirmed_at = Some(Utc::now());
        s
    }

    #[test]
    fn an_unconfirmed_default_suggests_no_country_and_no_currency() {
        let r = resolve(&settings("en-US"));
        assert_eq!(r.country, None);
        assert_eq!(r.currency, None);
        assert_eq!(r.language, "en-US");
        assert_eq!(r.time_zone, "UTC");
    }

    #[test]
    fn a_chosen_country_comes_first() {
        let mut s = confirmed(settings("en-US"));
        s.country_code = Some("AU".into());
        let r = resolve_with_packs(&s, Some("NZ"));
        assert_eq!(r.country, Some(("AU".into(), CountrySource::Set)));
        assert_eq!(r.currency, Some(("AUD".into(), CurrencySource::Country)));
    }

    #[test]
    fn a_confirmed_language_names_the_country_next() {
        let s = confirmed(settings("en-GB"));
        let r = resolve_with_packs(&s, Some("NZ"));
        assert_eq!(r.country, Some(("GB".into(), CountrySource::Language)));
        assert_eq!(r.currency, Some(("GBP".into(), CurrencySource::Country)));
        // Unconfirmed, the same locale names nothing.
        assert_eq!(resolve(&settings("en-GB")).country, None);
    }

    #[test]
    fn the_only_pack_country_comes_after_the_language() {
        // Confirmed, but a language with no region.
        let s = confirmed(settings("fr"));
        let r = resolve_with_packs(&s, Some("nz"));
        assert_eq!(r.country, Some(("NZ".into(), CountrySource::LocationPack)));
        // Never confirmed: the pack still answers.
        let r = resolve_with_packs(&settings("en-US"), Some("AU"));
        assert_eq!(r.country, Some(("AU".into(), CountrySource::LocationPack)));
        assert_eq!(r.currency_code(), Some("AUD"));
        // A pack code that is no country names none.
        assert_eq!(
            resolve_with_packs(&settings("en-US"), Some("XX")).country,
            None
        );
    }

    #[test]
    fn a_set_currency_wins_over_the_country() {
        let mut s = settings("en-US");
        s.country_code = Some("AU".into());
        s.currency_code = Some("USD".into());
        let r = resolve(&s);
        assert_eq!(r.currency, Some(("USD".into(), CurrencySource::Set)));
        assert_eq!(r.suggested_currency(), Some("AUD"));
        assert_eq!(workspace_currency(&s).as_deref(), Some("USD"));
    }

    #[test]
    fn a_country_without_a_currency_suggests_none() {
        let mut s = settings("en-US");
        s.country_code = Some("AQ".into());
        assert_eq!(resolve(&s).currency, None);
    }
}
