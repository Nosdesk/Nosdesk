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
//!
//! [`resolve_in`] answers for a [`Context`]: what is known beyond the
//! workspace's own settings. Today that is only the workspace's
//! surroundings; the job's place and the person's place join it as later
//! layers, so callers already pass one. `packages/core`'s
//! `regionalService.ts` gives the same answers, and both read the case
//! table in `tests/fixtures/regional_resolve.json`.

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

/// What the resolver knows beyond the workspace's settings. Empty is the
/// workspace alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Deserialize), serde(deny_unknown_fields))]
pub struct Context {
    /// The country of the only loaded location pack, if exactly one
    /// country has packs.
    pub sole_pack_country: Option<String>,
}

/// The workspace's regional settings alone. An address search falls back to
/// the only loaded location pack itself (`services::location`); what a
/// server has loaded sets no workspace's currency.
pub fn resolve(settings: &SiteSettings) -> Regional {
    resolve_in(settings, &Context::default())
}

/// [`resolve`], given the country of the only loaded location pack, if
/// exactly one country has packs.
pub fn resolve_with_packs(settings: &SiteSettings, sole_pack_country: Option<&str>) -> Regional {
    resolve_in(
        settings,
        &Context {
            sole_pack_country: sole_pack_country.map(str::to_string),
        },
    )
}

/// The workspace's regional settings in `context`.
pub fn resolve_in(settings: &SiteSettings, context: &Context) -> Regional {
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
            context
                .sole_pack_country
                .as_deref()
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
/// Always the workspace alone, whatever a client knows of the job's place:
/// a client that knows more sends the code, and an older one that shows
/// the workspace currency stores what it showed.
pub fn workspace_currency(settings: &SiteSettings) -> Option<String> {
    resolve(settings).currency.map(|(c, _)| c)
}

/// The currency a person reads totals in: their preference, else the
/// workspace currency. Display only: it never decides the currency an
/// amount is entered or stored in.
pub fn display_currency(preference: Option<&str>, workspace: Option<&str>) -> Option<String> {
    [preference, workspace]
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|c| !c.is_empty())
        .map(str::to_string)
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

    /// The shared case table, which the client's suite reads too
    /// (`frontend/src/utils/__tests__/regionalResolve.spec.ts`).
    #[test]
    fn the_resolver_gives_the_shared_answers() {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Workspace {
            language: String,
            confirmed: bool,
            country_code: Option<String>,
            currency_code: Option<String>,
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Case {
            name: String,
            workspace: Workspace,
            context: Context,
            country: serde_json::Value,
            currency: serde_json::Value,
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Display {
            name: String,
            preference: Option<String>,
            workspace: Option<String>,
            display: Option<String>,
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Table {
            #[allow(dead_code)]
            about: String,
            countries: std::collections::BTreeMap<String, Option<String>>,
            cases: Vec<Case>,
            display: Vec<Display>,
        }
        let table: Table =
            serde_json::from_str(include_str!("../../tests/fixtures/regional_resolve.json"))
                .expect("regional_resolve.json");
        assert!(!table.cases.is_empty());

        // The client reads countries from the table, so it must agree with
        // ours and hold every country a case names.
        for (code, currency) in &table.countries {
            assert!(countries::is_country(code), "{code} is no country");
            assert_eq!(
                countries::currency_of(code),
                currency.as_deref(),
                "{code}'s currency"
            );
        }
        let named = |code: &str| {
            let code = code.trim();
            assert!(
                !countries::is_country(code) || table.countries.contains_key(code),
                "the table's countries lack {code}"
            );
        };

        let answer = |pair: Option<(String, serde_json::Value)>| match pair {
            Some((code, source)) => serde_json::json!({ "code": code, "source": source }),
            None => serde_json::Value::Null,
        };
        for c in table.cases {
            let mut s = settings(&c.workspace.language);
            s.regional_confirmed_at = c.workspace.confirmed.then(Utc::now);
            s.country_code = c.workspace.country_code.clone();
            s.currency_code = c.workspace.currency_code.clone();
            for code in [&c.workspace.country_code, &c.context.sole_pack_country]
                .into_iter()
                .flatten()
            {
                named(&code.to_ascii_uppercase());
            }
            if let Some(region) = locale_region(&c.workspace.language) {
                named(&region);
            }
            let r = resolve_in(&s, &c.context);
            let country = r
                .country
                .map(|(code, source)| (code, serde_json::to_value(source).unwrap()));
            let currency = r
                .currency
                .map(|(code, source)| (code, serde_json::to_value(source).unwrap()));
            assert_eq!(answer(country), c.country, "{}: country", c.name);
            assert_eq!(answer(currency), c.currency, "{}: currency", c.name);
        }
        assert!(!table.display.is_empty());
        for d in table.display {
            assert_eq!(
                display_currency(d.preference.as_deref(), d.workspace.as_deref()),
                d.display,
                "{}",
                d.name
            );
        }
    }

    #[test]
    fn an_amount_without_a_currency_takes_the_workspace_alone() {
        // A pack country in the context never reaches the currency an
        // amount without one takes: that is the workspace's settings.
        let s = settings("en-US");
        assert_eq!(
            resolve_with_packs(&s, Some("AU")).currency_code(),
            Some("AUD")
        );
        assert_eq!(workspace_currency(&s), None);
    }

    #[test]
    fn a_country_without_a_currency_suggests_none() {
        let mut s = settings("en-US");
        s.country_code = Some("AQ".into());
        assert_eq!(resolve(&s).currency, None);
    }
}
