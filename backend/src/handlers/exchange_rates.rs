//! Exchange rates, for the approximate total beside per-currency totals.
//!
//! - `GET /api/exchange-rates` (staff): the rates the workspace converts
//!   with, each with its date, for the client to convert totals for display.
//!   A staff bootstrap carries the same in `__meta__.exchange_rates`, so
//!   pooled rollups convert with the server's numbers from the start.
//! - `PUT /api/admin/exchange-rates`: which rates the workspace converts with
//!   (`off`, `ecb`, `manual`, or `null` to follow the deployment). On a
//!   self-hosted server only a platform admin chooses `ecb`, since the
//!   whole server then fetches the reference rates.
//! - `PUT` and `DELETE /api/admin/exchange-rates/manual/{base}/{quote}`: a
//!   rate an admin enters, 1 `base` = `rate` `quote`.
//!
//! The admin routes answer with the same state `GET /api/admin/regional`
//! carries. Nothing here converts a stored amount; see
//! [`crate::services::exchange_rates`].

use std::str::FromStr;

use actix_web::{web, HttpRequest, HttpResponse};
use bigdecimal::{BigDecimal, ToPrimitive};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::db::DbConnection;
use crate::errors::ApiError;
use crate::extractors::{AuthContext, TenantConn};
use crate::models::{SiteSettings, UpdateSiteSettings, WorkspaceRole};
use crate::repository::exchange_rates::{self as repo, ManualRate};
use crate::services::exchange_rates::{self as rates, Rate, Source, STALE_AFTER_DAYS};
use crate::utils::money;
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/exchange-rates", web::get().to(get_rates))
        .route("/admin/exchange-rates", web::put().to(set_source))
        .route(
            "/admin/exchange-rates/manual/{base}/{quote}",
            web::put().to(set_manual),
        )
        .route(
            "/admin/exchange-rates/manual/{base}/{quote}",
            web::delete().to(delete_manual),
        );
}

/// The rates a workspace converts with, for display.
#[derive(Debug, Serialize)]
pub struct RatesResponse {
    pub source: Source,
    /// Empty while the source is `off`, or before any rate is fetched or
    /// entered.
    pub rates: Vec<Rate>,
    /// A fetched rate older than this many days reads as not updated.
    pub stale_after_days: i64,
}

/// The exchange rates row of the regional settings.
#[derive(Debug, Serialize)]
pub struct RatesState {
    pub source: Source,
    /// Whether an admin chose `source`, or it follows the deployment.
    pub chosen: bool,
    /// What a workspace that never chose converts with here.
    pub default_source: Source,
    /// The day of the latest reference rates, and when they were fetched.
    pub fetched_on: Option<NaiveDate>,
    pub fetched_at: Option<DateTime<Utc>>,
    pub manual: Vec<ManualRate>,
    pub stale_after_days: i64,
    /// Whether only a platform admin can choose `ecb` here: on a self-hosted
    /// server, where choosing it makes the whole server fetch the rates.
    pub ecb_needs_platform_admin: bool,
}

/// Whether choosing `ecb` needs a platform admin on this deployment.
pub fn ecb_needs_platform_admin() -> bool {
    !crate::middleware::workspace_context::is_hosted()
}

/// The workspace's exchange rates state, read in the pinned workspace.
pub fn state(conn: &mut DbConnection, settings: &SiteSettings) -> diesel::QueryResult<RatesState> {
    let fetched = repo::latest_fetched(conn)?;
    Ok(RatesState {
        source: rates::source_of(settings),
        chosen: settings
            .exchange_rates
            .as_deref()
            .and_then(Source::parse)
            .is_some(),
        default_source: rates::default_source(),
        fetched_on: fetched.first().map(|r| r.date),
        fetched_at: repo::last_fetched_at(conn)?,
        manual: repo::manual_rates(conn)?,
        stale_after_days: STALE_AFTER_DAYS,
        ecb_needs_platform_admin: ecb_needs_platform_admin(),
    })
}

/// The rates the pinned workspace converts with, as `GET /api/exchange-rates`
/// and the staff bootstrap `__meta__` carry them.
pub fn rates_response(conn: &mut DbConnection) -> diesel::QueryResult<RatesResponse> {
    let settings = crate::repository::site_settings::get_site_settings(conn)?;
    let source = rates::source_of(&settings);
    Ok(RatesResponse {
        source,
        rates: repo::rates_for(conn, source)?,
        stale_after_days: STALE_AFTER_DAYS,
    })
}

fn internal(e: diesel::result::Error, what: &str) -> ApiError {
    tracing::error!(error = ?e, "exchange rates: {what} failed");
    ApiError::Internal(format!("Failed to {what}"))
}

/// `GET /api/exchange-rates`.
pub async fn get_rates(mut tc: TenantConn, auth: AuthContext) -> Result<HttpResponse, ApiError> {
    if !auth.can_handle_tickets() {
        return Err(ApiError::Forbidden("Exchange rates are for staff".into()));
    }
    let body = tc
        .run(rates_response)
        .map_err(|e| internal(e, "load exchange rates"))?;
    Ok(HttpResponse::Ok().json(body))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceBody {
    /// `null` follows the deployment.
    pub source: Option<String>,
}

/// `PUT /api/admin/exchange-rates`.
pub async fn set_source(
    mut tc: TenantConn,
    req: HttpRequest,
    auth: AuthContext,
    body: web::Json<SourceBody>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let source = match body.into_inner().source {
        None => None,
        Some(raw) => Some(Source::parse(raw.trim()).ok_or_else(|| {
            ApiError::BadRequest(format!(
                "'{}' is not a rates source; use off, ecb or manual",
                raw.trim()
            ))
        })?),
    };
    if source == Some(Source::Ecb) && ecb_needs_platform_admin() && !auth.is_platform_admin() {
        return Err(ApiError::Forbidden(
            "On this server only its owner turns on the European Central Bank's rates, \
             because the whole server then fetches them"
                .into(),
        ));
    }
    let column = source.map(|s| s.key().to_string());
    let update = UpdateSiteSettings {
        exchange_rates: Some(column),
        updated_by: Some(auth.user_uuid),
        ..Default::default()
    };
    let body = tc
        .run(|conn| {
            let saved = crate::repository::site_settings::update_site_settings(conn, update)?;
            state(conn, &saved)
        })
        .map_err(|e| internal(e, "save the exchange rates source"))?;
    Ok(HttpResponse::Ok().json(body))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualBody {
    /// How many `quote` one `base` buys: a decimal string or a number.
    pub rate: serde_json::Value,
}

/// The largest rate an admin can enter, far past any real one.
const MAX_RATE: i64 = 1_000_000_000;

/// The pair's codes as current currencies, or why not.
fn pair(base: &str, quote: &str) -> Result<(String, String), ApiError> {
    let base = money::pickable_currency(base).map_err(ApiError::BadRequest)?;
    let quote = money::pickable_currency(quote).map_err(ApiError::BadRequest)?;
    if base == quote {
        return Err(ApiError::BadRequest(
            "A rate converts between two different currencies".into(),
        ));
    }
    Ok((base, quote))
}

/// A rate as entered: a positive decimal with `.` as the mark, rounded half
/// to even to the 10 places a rate keeps.
pub fn read_rate(raw: &serde_json::Value) -> Result<BigDecimal, ApiError> {
    let text = match raw {
        serde_json::Value::String(s) => s.trim().to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    let refused = || {
        ApiError::BadRequest(format!(
            "'{text}' is not a rate; use a positive number such as 1.52"
        ))
    };
    if text.is_empty() || text.contains(['e', 'E']) {
        return Err(refused());
    }
    let rate = BigDecimal::from_str(&text).map_err(|_| refused())?;
    let too_large = rate.to_f64().is_none_or(|r| r > MAX_RATE as f64);
    if !rates::is_positive(&rate) || too_large {
        return Err(refused());
    }
    rates::stored_rate(&rate).ok_or_else(refused)
}

/// `PUT /api/admin/exchange-rates/manual/{base}/{quote}`.
pub async fn set_manual(
    mut tc: TenantConn,
    req: HttpRequest,
    auth: AuthContext,
    path: web::Path<(String, String)>,
    body: web::Json<ManualBody>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let (base, quote) = path.into_inner();
    let (base, quote) = pair(&base, &quote)?;
    let rate = read_rate(&body.rate)?;
    let body = tc
        .run(|conn| {
            repo::set_manual(conn, &base, &quote, &rate, auth.user_uuid)?;
            let settings = crate::repository::site_settings::get_site_settings(conn)?;
            state(conn, &settings)
        })
        .map_err(|e| internal(e, "save the exchange rate"))?;
    Ok(HttpResponse::Ok().json(body))
}

/// `DELETE /api/admin/exchange-rates/manual/{base}/{quote}`.
pub async fn delete_manual(
    mut tc: TenantConn,
    req: HttpRequest,
    path: web::Path<(String, String)>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let (base, quote) = path.into_inner();
    let (base, quote) = pair(&base, &quote)?;
    let (removed, body) = tc
        .run(|conn| {
            let removed = repo::delete_manual(conn, &base, &quote)?;
            let settings = crate::repository::site_settings::get_site_settings(conn)?;
            Ok((removed, state(conn, &settings)?))
        })
        .map_err(|e| internal(e, "remove the exchange rate"))?;
    if removed == 0 {
        return Err(ApiError::NotFoundMsg(format!(
            "No rate is entered for {base} and {quote}"
        )));
    }
    Ok(HttpResponse::Ok().json(body))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rates_are_positive_decimals() {
        assert_eq!(
            read_rate(&json!("1.52")).unwrap().to_string(),
            "1.5200000000"
        );
        assert_eq!(read_rate(&json!(0.65)).unwrap().to_string(), "0.6500000000");
        assert_eq!(
            read_rate(&json!(" 160 ")).unwrap().to_string(),
            "160.0000000000"
        );
        assert_eq!(
            read_rate(&json!("0.00012345678999")).unwrap().to_string(),
            "0.0001234568"
        );
        for bad in [
            json!("0"),
            json!("-1"),
            json!("1,52"),
            json!("abc"),
            json!(""),
            json!("1e3"),
            json!("0.00000000001"),
            json!("10000000000"),
            json!(null),
            json!(true),
        ] {
            assert!(read_rate(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn pairs_are_two_current_currencies() {
        assert_eq!(
            pair("usd", "AUD").unwrap(),
            ("USD".to_string(), "AUD".to_string())
        );
        assert!(pair("USD", "usd").is_err());
        assert!(pair("HRK", "AUD").is_err());
        assert!(pair("ZZZ", "AUD").is_err());
    }
}
