//! Exchange rates: the fetched reference rates (`exchange_rates`,
//! deployment-wide, not workspace data) and the rates a workspace's admins
//! entered (`workspace_exchange_rates`, row-level secured). Only the
//! scheduled fetch writes the fetched ones, as the owner; see
//! [`crate::services::exchange_rates`].

use bigdecimal::BigDecimal;
use chrono::{DateTime, NaiveDate, Utc};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::schema::{exchange_rates, site_settings, workspace_exchange_rates};
use crate::services::exchange_rates::{rate_value, Published, Rate, RateSource, Source, ECB_BASE};

const ECB: &str = "ecb";

/// The latest day of reference rates, each as 1 euro = `rate` `quote`.
pub fn latest_fetched(conn: &mut DbConnection) -> QueryResult<Vec<Rate>> {
    let latest: Option<NaiveDate> = exchange_rates::table
        .filter(exchange_rates::source.eq(ECB))
        .select(diesel::dsl::max(exchange_rates::rate_date))
        .first(conn)?;
    let Some(day) = latest else {
        return Ok(Vec::new());
    };
    let rows: Vec<(String, String, BigDecimal)> = exchange_rates::table
        .filter(exchange_rates::source.eq(ECB))
        .filter(exchange_rates::rate_date.eq(day))
        .order(exchange_rates::quote.asc())
        .select((
            exchange_rates::base,
            exchange_rates::quote,
            exchange_rates::rate,
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(base, quote, rate)| Rate {
            base,
            quote,
            rate: rate_value(&rate),
            date: day,
            source: RateSource::Ecb,
        })
        .collect())
}

/// When this deployment last fetched the reference rates.
pub fn last_fetched_at(conn: &mut DbConnection) -> QueryResult<Option<DateTime<Utc>>> {
    exchange_rates::table
        .filter(exchange_rates::source.eq(ECB))
        .select(diesel::dsl::max(exchange_rates::fetched_at))
        .first(conn)
}

/// Whether any workspace chose the reference rates. Cross-workspace: run it
/// under a bypass context.
pub fn any_workspace_wants_ecb(conn: &mut DbConnection) -> QueryResult<bool> {
    diesel::select(diesel::dsl::exists(
        site_settings::table.filter(site_settings::exchange_rates.eq(Source::Ecb.key())),
    ))
    .get_result(conn)
}

// sync-audit-only: deployment-wide public reference rates, not workspace data; no sync client reads them and they carry no audit trigger
/// Store a day's reference rates, stamping them fetched at `now`. A day
/// already stored takes the file's rates again.
pub fn store_fetched(
    conn: &mut DbConnection,
    published: &Published,
    now: DateTime<Utc>,
) -> QueryResult<usize> {
    let rows: Vec<_> = published
        .rates
        .iter()
        .map(|(quote, rate)| {
            (
                exchange_rates::rate_date.eq(published.date),
                exchange_rates::base.eq(ECB_BASE),
                exchange_rates::quote.eq(quote.as_str()),
                exchange_rates::rate.eq(rate),
                exchange_rates::source.eq(ECB),
                exchange_rates::fetched_at.eq(now),
            )
        })
        .collect();
    diesel::insert_into(exchange_rates::table)
        .values(&rows)
        .on_conflict((
            exchange_rates::source,
            exchange_rates::rate_date,
            exchange_rates::base,
            exchange_rates::quote,
        ))
        .do_update()
        .set((
            exchange_rates::rate.eq(diesel::upsert::excluded(exchange_rates::rate)),
            exchange_rates::fetched_at.eq(diesel::upsert::excluded(exchange_rates::fetched_at)),
        ))
        .execute(conn)
}

// sync-audit-only: deployment-wide public reference rates, not workspace data
/// Forget reference rates dated before `before`.
pub fn prune_fetched(conn: &mut DbConnection, before: NaiveDate) -> QueryResult<usize> {
    diesel::delete(exchange_rates::table.filter(exchange_rates::rate_date.lt(before))).execute(conn)
}

/// A rate the workspace's admins entered: 1 `base` = `rate` `quote`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ManualRate {
    pub base: String,
    pub quote: String,
    pub rate: f64,
    pub updated_at: DateTime<Utc>,
    pub updated_by: Option<Uuid>,
}

impl ManualRate {
    pub fn as_rate(&self) -> Rate {
        Rate {
            base: self.base.clone(),
            quote: self.quote.clone(),
            rate: self.rate,
            date: self.updated_at.date_naive(),
            source: RateSource::Manual,
        }
    }
}

/// The pinned workspace's entered rates, by pair.
pub fn manual_rates(conn: &mut DbConnection) -> QueryResult<Vec<ManualRate>> {
    let rows: Vec<(String, String, BigDecimal, DateTime<Utc>, Option<Uuid>)> =
        workspace_exchange_rates::table
            .order((
                workspace_exchange_rates::base.asc(),
                workspace_exchange_rates::quote.asc(),
            ))
            .select((
                workspace_exchange_rates::base,
                workspace_exchange_rates::quote,
                workspace_exchange_rates::rate,
                workspace_exchange_rates::updated_at,
                workspace_exchange_rates::updated_by,
            ))
            .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(base, quote, rate, updated_at, updated_by)| ManualRate {
            base,
            quote,
            rate: rate_value(&rate),
            updated_at,
            updated_by,
        })
        .collect())
}

// sync-audit-only: workspace configuration covered by the audit_log trigger on workspace_exchange_rates; sync clients don't subscribe
/// Enter 1 `base` = `rate` `quote` for the pinned workspace. The pair read
/// the other way round is replaced, so a pair has one rate.
pub fn set_manual(
    conn: &mut DbConnection,
    base: &str,
    quote: &str,
    rate: &BigDecimal,
    by: Uuid,
) -> QueryResult<()> {
    conn.transaction(|conn| {
        diesel::delete(
            workspace_exchange_rates::table
                .filter(workspace_exchange_rates::base.eq(quote))
                .filter(workspace_exchange_rates::quote.eq(base)),
        )
        .execute(conn)?;
        diesel::insert_into(workspace_exchange_rates::table)
            .values((
                workspace_exchange_rates::base.eq(base),
                workspace_exchange_rates::quote.eq(quote),
                workspace_exchange_rates::rate.eq(rate),
                workspace_exchange_rates::updated_by.eq(by),
            ))
            .on_conflict((
                workspace_exchange_rates::workspace_id,
                workspace_exchange_rates::base,
                workspace_exchange_rates::quote,
            ))
            .do_update()
            .set((
                workspace_exchange_rates::rate.eq(rate),
                workspace_exchange_rates::updated_at.eq(diesel::dsl::now),
                workspace_exchange_rates::updated_by.eq(by),
            ))
            .execute(conn)?;
        Ok(())
    })
}

// sync-audit-only: workspace configuration covered by the audit_log trigger on workspace_exchange_rates; sync clients don't subscribe
/// Remove the pinned workspace's rate for the pair, either way round.
/// Returns how many it removed.
pub fn delete_manual(conn: &mut DbConnection, base: &str, quote: &str) -> QueryResult<usize> {
    diesel::delete(
        workspace_exchange_rates::table.filter(
            (workspace_exchange_rates::base
                .eq(base)
                .and(workspace_exchange_rates::quote.eq(quote)))
            .or(workspace_exchange_rates::base
                .eq(quote)
                .and(workspace_exchange_rates::quote.eq(base))),
        ),
    )
    .execute(conn)
}

/// The rates the pinned workspace converts with under `source`: the latest
/// reference rates with `ecb`, and the entered ones with `ecb` or `manual`.
pub fn rates_for(conn: &mut DbConnection, source: Source) -> QueryResult<Vec<Rate>> {
    let mut rates = match source {
        Source::Ecb => latest_fetched(conn)?,
        Source::Off | Source::Manual => Vec::new(),
    };
    if source != Source::Off {
        rates.extend(manual_rates(conn)?.iter().map(ManualRate::as_rate));
    }
    Ok(rates)
}
