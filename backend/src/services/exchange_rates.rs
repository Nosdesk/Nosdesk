//! Exchange rates: the approximate total a reader sees in their own currency
//! beside the per-currency totals.
//!
//! A converted figure is display only. It is never stored, exported, sent in
//! a webhook or read by a rule, and no stored amount is ever converted in
//! place. Conversions use the latest rate, labelled with its date.
//!
//! | Source | Rates |
//! |---|---|
//! | `ecb` | The European Central Bank's daily euro reference rates, with the workspace's own rates winning |
//! | `manual` | Only the rates the workspace's admins entered |
//! | `off` | None: totals list each currency on its own |
//!
//! A workspace that never chose follows the deployment: Nosdesk Cloud
//! converts with the reference rates, a self-hosted server makes no outbound
//! call until an admin turns them on. The fetch ([`refresh`]) runs on a
//! schedule and asks for the same public file whoever runs it, sending
//! nothing about any workspace.
//!
//! [`factor`] is the one conversion rule; `packages/core`'s
//! `exchangeRates.ts` applies the same one, and both read the case table in
//! `tests/fixtures/exchange_rates_convert.json`.

use std::future::Future;

use bigdecimal::{BigDecimal, ToPrimitive};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::models::SiteSettings;

/// The European Central Bank's euro reference rates, published on working
/// days around 16:00 CET.
pub const ECB_DAILY_URL: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";

/// The base every reference rate is quoted against.
pub const ECB_BASE: &str = "EUR";

/// A fetched rate older than this many days is labelled as not updated.
pub const STALE_AFTER_DAYS: i64 = 7;

/// How long a fetch stands before the next one: about a day, so the
/// hourly tick fetches once a day and retries within the hour after a
/// failure.
pub const REFETCH_AFTER_HOURS: i64 = 20;

/// Fetched rates are kept this long; only the latest are read.
pub const KEEP_FETCHED_DAYS: i64 = 30;

/// The largest reference-rate file read. The real one is a few kilobytes.
pub const MAX_BODY_BYTES: usize = 256 * 1024;

/// Which rates a workspace converts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Off,
    Ecb,
    Manual,
}

impl Source {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "off" => Some(Self::Off),
            "ecb" => Some(Self::Ecb),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Ecb => "ecb",
            Self::Manual => "manual",
        }
    }
}

/// What a workspace that never chose converts with: the reference rates on
/// Nosdesk Cloud, nothing on a self-hosted server.
pub fn default_source() -> Source {
    if crate::middleware::workspace_context::is_hosted() {
        Source::Ecb
    } else {
        Source::Off
    }
}

/// Which rates the workspace converts with.
pub fn source_of(settings: &SiteSettings) -> Source {
    settings
        .exchange_rates
        .as_deref()
        .and_then(Source::parse)
        .unwrap_or_else(default_source)
}

/// Where a rate came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RateSource {
    /// The reference rates.
    Ecb,
    /// Entered by one of the workspace's admins.
    Manual,
}

/// 1 `base` = `rate` `quote`, as of `date`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rate {
    pub base: String,
    pub quote: String,
    pub rate: f64,
    pub date: NaiveDate,
    pub source: RateSource,
}

/// What a conversion from one currency to another multiplies by, and the
/// date of the oldest rate it rests on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Factor {
    pub factor: f64,
    pub date: Option<NaiveDate>,
    /// Whether it rests on a fetched rate, which can go stale.
    pub fetched: bool,
}

/// How much one unit of `from` is in `to`, by the one rule:
///
/// 1. the same currency converts at 1;
/// 2. a rate the workspace entered for the pair, in either direction, wins;
/// 3. else through the euro, from the reference rates, when both currencies
///    have one (the euro has 1);
/// 4. else there is no conversion.
///
/// Entered rates never chain with each other or with fetched ones, so every
/// converted figure rests on rates someone can read off the list.
pub fn factor(rates: &[Rate], from: &str, to: &str) -> Option<Factor> {
    if from == to {
        return Some(Factor {
            factor: 1.0,
            date: None,
            fetched: false,
        });
    }
    let manual = |base: &str, quote: &str| {
        rates
            .iter()
            .find(|r| r.source == RateSource::Manual && r.base == base && r.quote == quote)
    };
    if let Some(r) = manual(from, to) {
        return Some(Factor {
            factor: r.rate,
            date: Some(r.date),
            fetched: false,
        });
    }
    if let Some(r) = manual(to, from) {
        return Some(Factor {
            factor: 1.0 / r.rate,
            date: Some(r.date),
            fetched: false,
        });
    }
    // Units of `code` per euro, and the date of that rate.
    let per_euro = |code: &str| -> Option<(f64, Option<NaiveDate>)> {
        if code == ECB_BASE {
            return Some((1.0, None));
        }
        rates
            .iter()
            .find(|r| r.source == RateSource::Ecb && r.base == ECB_BASE && r.quote == code)
            .map(|r| (r.rate, Some(r.date)))
    };
    let (from_rate, from_date) = per_euro(from)?;
    let (to_rate, to_date) = per_euro(to)?;
    let date = match (from_date, to_date) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    Some(Factor {
        factor: to_rate / from_rate,
        date,
        fetched: true,
    })
}

/// Whether a rate is above zero.
pub fn is_positive(rate: &BigDecimal) -> bool {
    rate.sign() == bigdecimal::num_bigint::Sign::Plus
}

/// A rate as the `numeric(24, 10)` columns hold it: rounded half to even to
/// 10 places. `None` when that is zero, or 10^14 or more, which the column
/// can't hold.
pub fn stored_rate(rate: &BigDecimal) -> Option<BigDecimal> {
    let scaled = rate.with_scale_round(10, bigdecimal::RoundingMode::HalfEven);
    let fits = scaled < BigDecimal::from(100_000_000_000_000_i64);
    (is_positive(&scaled) && fits).then_some(scaled)
}

/// A stored rate as a float for display arithmetic.
pub fn rate_value(rate: &BigDecimal) -> f64 {
    rate.to_f64().unwrap_or(0.0)
}

/// A day's reference rates: 1 euro = each rate in its currency.
#[derive(Debug, Clone, PartialEq)]
pub struct Published {
    pub date: NaiveDate,
    pub rates: Vec<(String, BigDecimal)>,
}

/// Read the reference-rate file: the dated `Cube` and the `Cube` per
/// currency inside it. Matched on local names and attributes, so neither
/// the namespaces nor the quote style matter. A currency Nosdesk doesn't
/// know, a rate that isn't a positive number, and a second day are left
/// out; a file with no day or no rates is refused.
pub fn parse_ecb(xml: &[u8]) -> Result<Published, String> {
    use quick_xml::events::Event;
    use quick_xml::reader::Reader;
    use std::str::FromStr;

    let mut reader = Reader::from_reader(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut date: Option<NaiveDate> = None;
    let mut rates: Vec<(String, BigDecimal)> = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Err(e) => return Err(format!("not XML: {e}")),
            Ok(Event::Eof) => break,
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let raw_name = e.name();
                let name: &str = raw_name.as_ref();
                if name.rsplit(':').next() != Some("Cube") {
                    buf.clear();
                    continue;
                }
                let mut time = None;
                let mut currency = None;
                let mut rate = None;
                for attr in e.attributes().with_checks(false) {
                    let attr = attr.map_err(|err| format!("attribute: {err}"))?;
                    let key: &str = attr.key.as_ref();
                    let value = attr
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|err| format!("attribute value: {err}"))?
                        .trim()
                        .to_string();
                    match key.rsplit(':').next() {
                        Some("time") => time = Some(value),
                        Some("currency") => currency = Some(value),
                        Some("rate") => rate = Some(value),
                        _ => {}
                    }
                }
                if let Some(time) = time {
                    if date.is_some() {
                        // Only the first day: the daily file holds one.
                        break;
                    }
                    date = Some(
                        NaiveDate::parse_from_str(&time, "%Y-%m-%d")
                            .map_err(|_| format!("'{time}' is not a day"))?,
                    );
                } else if let (Some(code), Some(rate), true) = (currency, rate, date.is_some()) {
                    let code = code.to_ascii_uppercase();
                    let known = crate::utils::money::currency(&code).is_some();
                    let parsed = BigDecimal::from_str(&rate)
                        .ok()
                        .and_then(|r| stored_rate(&r));
                    if let (true, Some(parsed)) = (known && code != ECB_BASE, parsed) {
                        if !rates.iter().any(|(c, _)| *c == code) {
                            rates.push((code, parsed));
                        }
                    }
                }
            }
            _ => {}
        }
        buf.clear();
    }
    let date = date.ok_or("no dated rates")?;
    if rates.is_empty() {
        return Err("no rates".into());
    }
    Ok(Published { date, rates })
}

/// Read the reference-rate file over the egress-safe client, at most
/// [`MAX_BODY_BYTES`] of it.
pub async fn fetch_ecb() -> anyhow::Result<Vec<u8>> {
    use anyhow::Context;
    let client = crate::utils::safe_http::client(std::time::Duration::from_secs(30))
        .context("build the HTTP client")?;
    let mut response = client
        .get(ECB_DAILY_URL)
        .send()
        .await
        .context("request the reference rates")?
        .error_for_status()
        .context("the reference rates")?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.context("read the reference rates")? {
        if body.len() + chunk.len() > MAX_BODY_BYTES {
            anyhow::bail!("the reference-rate file is larger than {MAX_BODY_BYTES} bytes");
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// What one [`refresh`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refreshed {
    /// No workspace converts with the reference rates here.
    NotWanted,
    /// The last fetch is recent enough.
    Fresh,
    /// Stored the rates of `date`.
    Stored { date: NaiveDate, count: usize },
}

/// Fetch and store the reference rates when this deployment wants them and
/// the last fetch is about a day old. `fetch` returns the file's bytes: the
/// scheduler passes [`fetch_ecb`], tests a fixture. Runs cross-workspace
/// (whether any workspace wants the rates); the rates are not workspace
/// data.
pub async fn refresh<F, Fut>(
    pool: &crate::db::Pool,
    now: DateTime<Utc>,
    fetch: F,
) -> anyhow::Result<Refreshed>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = anyhow::Result<Vec<u8>>>,
{
    use crate::repository::exchange_rates as repo;
    use anyhow::Context;

    let hosted = crate::middleware::workspace_context::is_hosted();
    // cross-tenant: whether any workspace converts with the reference rates,
    // and when this deployment last fetched them.
    let (wanted, last) =
        crate::sync::session::background_run(pool, "scheduler:exchange_rates", |conn| {
            let wanted = hosted || repo::any_workspace_wants_ecb(conn)?;
            Ok((wanted, repo::last_fetched_at(conn)?))
        })
        .context("read whether the reference rates are wanted")?;
    if !wanted {
        return Ok(Refreshed::NotWanted);
    }
    if last.is_some_and(|at| now - at < chrono::Duration::hours(REFETCH_AFTER_HOURS)) {
        return Ok(Refreshed::Fresh);
    }
    let body = fetch().await?;
    let published = parse_ecb(&body).map_err(|e| anyhow::anyhow!("reference rates: {e}"))?;
    let keep_from = published.date - chrono::Duration::days(KEEP_FETCHED_DAYS);
    let count = published.rates.len();
    // cross-tenant: the reference rates belong to the deployment, not to any
    // workspace, and only the owner writes them.
    crate::sync::session::background_run(pool, "scheduler:exchange_rates", |conn| {
        repo::store_fetched(conn, &published, now)?;
        repo::prune_fetched(conn, keep_from)
    })
    .context("store the reference rates")?;
    Ok(Refreshed::Stored {
        date: published.date,
        count,
    })
}

/// Whether a fetched rate of `date` is old enough to say so, on `today`.
pub fn is_stale(date: NaiveDate, today: NaiveDate) -> bool {
    (today - date).num_days() > STALE_AFTER_DAYS
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("../../tests/fixtures/ecb_eurofxref_daily.xml");

    #[test]
    fn the_reference_file_reads_its_day_and_rates() {
        let p = parse_ecb(FIXTURE).expect("fixture parses");
        assert_eq!(p.date, NaiveDate::from_ymd_opt(2026, 12, 11).unwrap());
        let usd = p.rates.iter().find(|(c, _)| c == "USD").expect("USD");
        assert_eq!(usd.1.to_string(), "1.0512000000");
        let aud = p.rates.iter().find(|(c, _)| c == "AUD").expect("AUD");
        assert_eq!(rate_value(&aud.1), 1.6431);
        // Every code is a currency Nosdesk knows and never the base.
        assert!(p
            .rates
            .iter()
            .all(|(c, _)| crate::utils::money::currency(c).is_some() && c != "EUR"));
        assert_eq!(p.rates.len(), 29);
    }

    #[test]
    fn namespaces_and_quote_style_do_not_matter() {
        let xml = br#"<Envelope><Cube><Cube time="2026-01-02"><Cube currency="usd" rate=" 1.10 "/></Cube></Cube></Envelope>"#;
        let p = parse_ecb(xml).unwrap();
        assert_eq!(p.date, NaiveDate::from_ymd_opt(2026, 1, 2).unwrap());
        assert_eq!(p.rates.len(), 1);
        assert_eq!(p.rates[0].0, "USD");
    }

    #[test]
    fn bad_rates_and_unknown_codes_are_left_out() {
        let xml = br#"<Cube><Cube time='2026-01-02'>
            <Cube currency='USD' rate='0'/>
            <Cube currency='GBP' rate='-1'/>
            <Cube currency='ZZZ' rate='2'/>
            <Cube currency='JPY' rate='abc'/>
            <Cube currency='EUR' rate='1'/>
            <Cube currency='CHF' rate='0.00000000004'/>
            <Cube currency='INR' rate='100000000000000'/>
            <Cube currency='NZD' rate='1.8'/>
            <Cube currency='NZD' rate='9'/>
        </Cube></Cube>"#;
        let p = parse_ecb(xml).unwrap();
        assert_eq!(p.rates.len(), 1);
        assert_eq!(p.rates[0].0, "NZD");
        assert_eq!(rate_value(&p.rates[0].1), 1.8);
    }

    #[test]
    fn stored_rates_round_half_even_and_fit_the_column() {
        let stored = |raw: &str| stored_rate(&raw.parse().unwrap()).map(|r| r.to_plain_string());
        assert_eq!(stored("0.00012345678999").as_deref(), Some("0.0001234568"));
        assert_eq!(stored("0.00000000005").as_deref(), None);
        assert_eq!(stored("0.00000000015").as_deref(), Some("0.0000000002"));
        assert_eq!(
            stored("99999999999999.9999999999").as_deref(),
            Some("99999999999999.9999999999")
        );
        assert_eq!(stored("100000000000000"), None);
        assert_eq!(stored("-1"), None);
    }

    #[test]
    fn a_file_without_a_day_or_rates_is_refused() {
        assert!(parse_ecb(b"<Cube><Cube currency='USD' rate='1'/></Cube>").is_err());
        assert!(parse_ecb(b"<Cube><Cube time='2026-01-02'></Cube></Cube>").is_err());
        assert!(
            parse_ecb(b"<Cube time='not a day'><Cube currency='USD' rate='1'/></Cube>").is_err()
        );
        assert!(parse_ecb(b"<html>Service unavailable</html>").is_err());
        assert!(parse_ecb(b"<<<").is_err());
    }

    #[test]
    fn sources_read_and_default_by_deployment() {
        for s in [Source::Off, Source::Ecb, Source::Manual] {
            assert_eq!(Source::parse(s.key()), Some(s));
        }
        assert_eq!(Source::parse("ECB"), None);
        let mut settings = crate::services::channels::auto_ack::tests::sample_settings();
        settings.exchange_rates = Some("manual".into());
        assert_eq!(source_of(&settings), Source::Manual);
    }

    #[test]
    fn staleness_counts_whole_days() {
        let d = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        assert!(!is_stale(d(3), d(10)));
        assert!(is_stale(d(2), d(10)));
    }

    /// The conversion rule, as the client applies it too.
    #[test]
    fn factors_follow_the_shared_case_table() {
        #[derive(Deserialize)]
        struct Case {
            name: String,
            from: String,
            to: String,
            /// `null` when there is no conversion.
            factor: Option<f64>,
            date: Option<NaiveDate>,
            fetched: Option<bool>,
        }
        #[derive(Deserialize)]
        struct Table {
            rates: Vec<Rate>,
            cases: Vec<Case>,
        }
        let table: Table = serde_json::from_str(include_str!(
            "../../tests/fixtures/exchange_rates_convert.json"
        ))
        .expect("exchange_rates_convert.json");
        assert!(!table.cases.is_empty());
        for case in &table.cases {
            let got = factor(&table.rates, &case.from, &case.to);
            match (got, case.factor) {
                (None, None) => {}
                (Some(f), Some(want)) => {
                    assert!(
                        (f.factor - want).abs() < 1e-9 * want.abs().max(1.0),
                        "{}: factor {} not {want}",
                        case.name,
                        f.factor
                    );
                    assert_eq!(f.date, case.date, "{}: date", case.name);
                    if let Some(fetched) = case.fetched {
                        assert_eq!(f.fetched, fetched, "{}: fetched", case.name);
                    }
                }
                (got, want) => panic!("{}: got {got:?}, want {want:?}", case.name),
            }
        }
    }
}
