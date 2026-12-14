//! `/api/admin/regional`: the workspace's regional settings (language, time
//! zone, country, currency), resolved by [`crate::services::regional`], with
//! what each one affects in this workspace. Saving stamps the settings as
//! confirmed, changed or not.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::db::{DbConnection, Pool};
use crate::errors::ApiError;
use crate::extractors::{AuthContext, TenantConn};
use crate::models::{
    CountryOption, RegionalOptions, RegionalUpdate, SiteSettings, UpdateSiteSettings, WorkspaceRole,
};
use crate::services::regional::{self, CountrySource, CurrencySource};
use crate::utils::rbac::require_workspace_role;
use crate::utils::{countries, locale, money};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/admin/regional", web::get().to(get_regional))
        .route("/admin/regional", web::patch().to(save_regional));
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ResolvedCountry {
    pub code: String,
    pub source: CountrySource,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ResolvedCurrency {
    pub code: String,
    pub source: CurrencySource,
}

/// The calendar SLA targets are measured on, while SLA is on.
#[derive(Debug, Serialize)]
pub struct SlaCalendar {
    pub name: String,
    pub time_zone: String,
}

/// What the settings affect in this workspace, for the line beside each.
#[derive(Debug, Serialize)]
pub struct RegionalEffects {
    /// Open tickets with a due date and no time: each ends at midnight in
    /// the workspace time zone.
    pub open_bare_due_dates: i64,
    /// `None` while SLA is off.
    pub sla_calendar: Option<SlaCalendar>,
}

#[derive(Debug, Serialize)]
pub struct RegionalResponse {
    pub language: String,
    pub time_zone: String,
    pub country: Option<ResolvedCountry>,
    pub currency: Option<ResolvedCurrency>,
    /// `None` until an admin saves the settings: the values are still the
    /// ones Nosdesk started with.
    pub confirmed_at: Option<DateTime<Utc>>,
    pub confirmed_by: Option<Uuid>,
    pub effects: RegionalEffects,
    pub options: RegionalOptions,
    /// Which rates totals convert with, and the rates entered here.
    pub exchange_rates: crate::handlers::exchange_rates::RatesState,
}

/// The columns an update writes, or why it's refused.
#[derive(Debug, Default, PartialEq)]
pub struct Columns {
    default_locale: Option<String>,
    default_timezone: Option<String>,
    country_code: Option<Option<String>>,
    currency_code: Option<Option<String>>,
}

pub fn validate(u: RegionalUpdate) -> Result<Columns, ApiError> {
    let default_locale = match u.language {
        Some(tag) => {
            let tag = tag.trim();
            let found = locale::SUPPORTED_LOCALES
                .iter()
                .find(|l| l.eq_ignore_ascii_case(tag))
                .ok_or_else(|| {
                    ApiError::BadRequest(format!(
                        "'{tag}' is not a language Nosdesk ships; use one of {}",
                        locale::SUPPORTED_LOCALES.join(", ")
                    ))
                })?;
            Some((*found).to_string())
        }
        None => None,
    };
    let default_timezone = match u.time_zone {
        Some(zone) => {
            let tz = locale::parse_timezone(zone.trim()).map_err(|_| {
                ApiError::BadRequest(format!(
                    "'{}' is not an IANA time zone such as Australia/Sydney",
                    zone.trim()
                ))
            })?;
            Some(tz.name().to_string())
        }
        None => None,
    };
    let country_code = match u.country {
        Some(Some(code)) => {
            let code = code.trim().to_ascii_uppercase();
            if !countries::is_country(&code) {
                return Err(ApiError::BadRequest(format!(
                    "'{code}' is not a country; use an ISO 3166-1 alpha-2 code such as AU"
                )));
            }
            Some(Some(code))
        }
        other => other,
    };
    let currency_code = match u.currency {
        Some(Some(code)) => Some(Some(
            money::pickable_currency(&code).map_err(ApiError::BadRequest)?,
        )),
        other => other,
    };
    Ok(Columns {
        default_locale,
        default_timezone,
        country_code,
        currency_code,
    })
}

impl Columns {
    /// The settings update that saves these columns and confirms the
    /// regional settings as `by`'s.
    pub fn confirmed_by(self, by: Uuid) -> UpdateSiteSettings {
        UpdateSiteSettings {
            default_locale: self.default_locale,
            default_timezone: self.default_timezone,
            country_code: self.country_code,
            currency_code: self.currency_code,
            regional_confirmed_at: Some(Utc::now()),
            regional_confirmed_by: Some(by),
            updated_by: Some(by),
            ..Default::default()
        }
    }
}

fn internal(e: diesel::result::Error, what: &str) -> ApiError {
    tracing::error!(error = ?e, "regional settings: {what} failed");
    ApiError::Internal(format!("Failed to {what}"))
}

/// What the regional settings may be set to.
pub fn options() -> RegionalOptions {
    RegionalOptions {
        languages: locale::SUPPORTED_LOCALES.to_vec(),
        countries: countries::all()
            .map(|(code, currency)| CountryOption { code, currency })
            .collect(),
        currencies: money::current_currencies().map(|c| c.code).collect(),
    }
}

/// The settings and their effects, read in the pinned workspace.
fn read(
    conn: &mut DbConnection,
    workspace_id: i32,
    settings: &SiteSettings,
) -> diesel::QueryResult<RegionalResponse> {
    let open_bare_due_dates = crate::repository::tickets::count_open_with_bare_due_date(conn)?;
    let sla_calendar = if crate::repository::workspace_features::sla_running(conn, workspace_id)? {
        crate::repository::sla_admin::default_calendar(conn)?.map(|c| SlaCalendar {
            name: c.name,
            time_zone: c.timezone,
        })
    } else {
        None
    };
    let r = regional::resolve(settings);
    Ok(RegionalResponse {
        language: r.language,
        time_zone: r.time_zone,
        country: r
            .country
            .map(|(code, source)| ResolvedCountry { code, source }),
        currency: r
            .currency
            .map(|(code, source)| ResolvedCurrency { code, source }),
        confirmed_at: r.confirmed_at,
        confirmed_by: r.confirmed_by,
        effects: RegionalEffects {
            open_bare_due_dates,
            sla_calendar,
        },
        options: options(),
        exchange_rates: crate::handlers::exchange_rates::state(conn, settings)?,
    })
}

fn workspace_of(tc: &TenantConn) -> Result<i32, ApiError> {
    tc.workspace_id()
        .ok_or_else(|| ApiError::BadRequest("No workspace".into()))
}

pub async fn get_regional(mut tc: TenantConn, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let workspace_id = workspace_of(&tc)?;
    let body = tc
        .run(|conn| {
            let settings = crate::repository::site_settings::get_site_settings(conn)?;
            read(conn, workspace_id, &settings)
        })
        .map_err(|e| internal(e, "load regional settings"))?;
    Ok(HttpResponse::Ok().json(body))
}

/// Saves what the body names and stamps the settings confirmed by the
/// caller, so a save with nothing changed still confirms them. A new time
/// zone moves when every bare due date falls due, so the time-elapsed rules'
/// clocks are rebuilt off the request.
pub async fn save_regional(
    mut tc: TenantConn,
    req: HttpRequest,
    auth: AuthContext,
    pool: web::Data<Pool>,
    body: web::Json<RegionalUpdate>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let workspace_id = workspace_of(&tc)?;
    let update = validate(body.into_inner())?.confirmed_by(auth.user_uuid);
    let (zone_changed, body) = tc
        .run(|conn| {
            // Locked, so two saves at once can't both read the old zone and
            // both miss that it changed.
            let before = crate::repository::site_settings::get_site_settings_for_update(conn)?;
            let saved = crate::repository::site_settings::update_site_settings(conn, update)?;
            let zone_changed = saved.default_timezone != before.default_timezone;
            Ok((zone_changed, read(conn, workspace_id, &saved)?))
        })
        .map_err(|e| internal(e, "save regional settings"))?;
    if zone_changed {
        let pool = pool.get_ref().clone();
        actix_web::rt::task::spawn_blocking(move || {
            if let Err(e) = crate::services::rules::elapsed::requeue_workspace(&pool, workspace_id)
            {
                tracing::warn!(error = %e, "regional settings: time-elapsed clocks not rebuilt");
            }
        });
    }
    Ok(HttpResponse::Ok().json(body))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(json: serde_json::Value) -> RegionalUpdate {
        serde_json::from_value(json).expect("update parses")
    }

    fn refused(json: serde_json::Value) -> bool {
        validate(update(json)).is_err()
    }

    #[test]
    fn languages_are_the_ones_nosdesk_ships() {
        let c = validate(update(serde_json::json!({ "language": "en-au" }))).unwrap();
        assert_eq!(c.default_locale.as_deref(), Some("en-AU"));
        assert!(refused(serde_json::json!({ "language": "de-DE" })));
        assert!(refused(serde_json::json!({ "language": "" })));
        assert!(refused(serde_json::json!({ "language": "english" })));
    }

    #[test]
    fn time_zones_are_iana_names() {
        let c = validate(update(
            serde_json::json!({ "time_zone": "Australia/Sydney" }),
        ))
        .unwrap();
        assert_eq!(c.default_timezone.as_deref(), Some("Australia/Sydney"));
        assert!(refused(
            serde_json::json!({ "time_zone": "Pacific Standard Time" })
        ));
        assert!(refused(serde_json::json!({ "time_zone": "Asia/Atlantis" })));
        assert!(refused(serde_json::json!({ "time_zone": "" })));
    }

    #[test]
    fn countries_are_assigned_codes_and_null_clears() {
        let c = |json| validate(update(json)).map(|c| c.country_code);
        assert_eq!(
            c(serde_json::json!({ "country": "au" })).unwrap(),
            Some(Some("AU".into()))
        );
        assert_eq!(
            c(serde_json::json!({ "country": null })).unwrap(),
            Some(None)
        );
        assert_eq!(c(serde_json::json!({})).unwrap(), None);
        for bad in ["ZZ", "UK", "AUS", "", "1A"] {
            assert!(refused(serde_json::json!({ "country": bad })), "{bad}");
        }
    }

    #[test]
    fn currencies_are_current_codes() {
        let c = validate(update(serde_json::json!({ "currency": " nzd " }))).unwrap();
        assert_eq!(c.currency_code, Some(Some("NZD".into())));
        assert!(refused(serde_json::json!({ "currency": "HRK" })));
        assert!(refused(serde_json::json!({ "currency": "ZZZ" })));
    }

    #[test]
    fn unknown_fields_are_refused() {
        assert!(
            serde_json::from_value::<RegionalUpdate>(serde_json::json!({ "locale": "en-AU" }))
                .is_err()
        );
    }
}
