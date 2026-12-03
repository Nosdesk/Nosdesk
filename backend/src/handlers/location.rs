//! Location search: free text to places on a map, from the address packs on
//! this instance (`services::location`). The text never leaves the instance,
//! and it isn't logged or kept.
//!
//! - `POST /api/location/search` takes `{ "text": "...", "country": "AU" }`,
//!   `country` optional, and answers with up to five candidates, or the reason
//!   there are none. Five at most is also what keeps the route from serving
//!   as a bulk geocoder. Agents and up; API tokens need `places:read`.
//!
//! - `GET /api/location/backfill` (workspace admins) says how far the
//!   workspace's people's addresses, sites and open tickets' places are
//!   placed on the map: counts read from the rows, and whether the
//!   background job is walking them now.
//!   It names no address and no coordinate.
//!
//! The routes exist only while the operator has turned location on
//! (`LOCATION_ENABLED`); off, it isn't mounted. A workspace whose map is off
//! (the `maps` engine) gets `off` and nothing is searched.
//!
//! A search runs in one country: the one named, else one the text ends with,
//! else the workspace's default locale's region if an admin chose it, else
//! the only country this server has packs for. The answer says which, and
//! lists the countries this instance can search, so a client can offer the
//! others.

use std::sync::Arc;

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use diesel::QueryResult;
use fluent_bundle::FluentValue;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::error;

use crate::db::DbConnection;
use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::repository::places::{sites, ticket_places, PlaceReader};
use crate::repository::{address_pins, site_settings, workspace_features};
use crate::services::location::pin::PinCounts;
use crate::services::location::{
    country_code, CountryHints, Geocode, LocationService, Outcome, Reason,
};
use crate::utils::i18n;
use crate::utils::locale::request_locale;

/// The longest text a search takes, in characters.
pub const MAX_TEXT_CHARS: usize = 256;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/location/search", web::post().to(search))
        .route("/location/backfill", web::get().to(backfill));
}

#[derive(Debug, Deserialize)]
pub struct SearchBody {
    pub text: String,
    /// An ISO code (`AU`) or an English country name.
    #[serde(default)]
    pub country: Option<String>,
}

/// The message key for a reason a search found nothing.
fn reason_key(reason: Reason) -> &'static str {
    match reason {
        Reason::PostalAddress => "location-search-postal-address",
        Reason::NotFound => "location-search-not-found",
        Reason::Unreadable => "location-search-unreadable",
        Reason::CountryNotCovered => "location-search-country-not-covered",
        Reason::CountryNeeded => "location-search-country-needed",
        Reason::UnknownCountry => "location-search-unknown-country",
        Reason::Off => "location-search-off",
    }
}

/// POST /api/location/search
pub async fn search(
    auth: AuthContext,
    mut tc: TenantConn,
    location: web::Data<Arc<LocationService>>,
    body: web::Json<SearchBody>,
    req: HttpRequest,
) -> HttpResponse {
    // Off for this server: answer as the unmounted route would.
    if !location.is_enabled() {
        return errors::not_found_msg("No such API route");
    }
    let locale = request_locale(&req);
    if !auth.can_handle_tickets() {
        return errors::forbidden("Forbidden: technicians and administrators only");
    }

    let text = body.text.trim();
    if text.is_empty() {
        return errors::bad_request_with_code(
            i18n::tr(&locale, "location-search-text-required"),
            "text_required",
        );
    }
    if text.chars().count() > MAX_TEXT_CHARS {
        return errors::bad_request_with_code(
            i18n::tr_with(
                &locale,
                "location-search-text-too-long",
                &[("max", FluentValue::from(MAX_TEXT_CHARS))],
            ),
            "text_too_long",
        );
    }
    let explicit = body
        .country
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty());
    if explicit.is_some_and(|c| country_code(c).is_none()) {
        return errors::bad_request_with_code(
            i18n::tr(&locale, reason_key(Reason::UnknownCountry)),
            "unknown_country",
        );
    }

    // The workspace's map: with it off, nothing is geocoded for the
    // workspace. Its default locale is the weakest country hint, read only
    // when nothing stronger was given.
    let workspace_id = tc.workspace_id();
    let read = tc.run(|conn| {
        let maps_on = match workspace_id {
            Some(ws) => workspace_features::maps_on(conn, ws)?,
            None => false,
        };
        let workspace_locale = if maps_on && explicit.is_none() {
            site_settings::workspace_default_locale(conn)?
        } else {
            None
        };
        Ok((maps_on, workspace_locale))
    });
    let (maps_on, workspace_locale) = match read {
        Ok(read) => read,
        Err(e) => {
            error!(error = %e, "location search could not read the workspace's map setting");
            return errors::internal(i18n::tr(&locale, "backend-error-search-failed"));
        }
    };

    let result = if maps_on {
        let hints = CountryHints {
            explicit: explicit.map(str::to_string),
            address: None,
            locale: workspace_locale,
        };
        match location.search(text.to_string(), hints).await {
            Ok(result) => result,
            Err(e) => {
                error!(error = %e, "location search failed");
                return errors::internal(i18n::tr(&locale, "backend-error-search-failed"));
            }
        }
    } else {
        Geocode::off()
    };

    let (status, candidates, reason) = match result.outcome {
        Outcome::Found(candidates) => ("found", candidates, None),
        Outcome::Declined(reason) => ("declined", Vec::new(), Some(reason)),
    };
    HttpResponse::Ok().json(json!({
        "status": status,
        "candidates": candidates,
        "reason": reason,
        "message": reason.map(|r| i18n::tr(&locale, reason_key(r))),
        "country": result.country,
        "country_from": result.country_from,
        "countries": location.geocoder().countries(),
    }))
}

/// How far a workspace's map has placed its people's addresses, sites and
/// open tickets' places. Counts only: no address and no coordinate.
#[derive(Debug, Clone, Serialize)]
pub struct BackfillStatus {
    /// The workspace's map (the `maps` engine).
    pub maps_on: bool,
    /// Packs are loaded, so there is something to search with.
    pub geocoding: bool,
    pub addresses: PinCounts,
    pub sites: PinCounts,
    pub open_tickets: PinCounts,
    /// This process is walking the workspace now.
    pub walking: bool,
    /// When this process's last finished walk started.
    pub walked_at: Option<DateTime<Utc>>,
}

/// The backfill's status for `workspace_id`, read as `auth` (a workspace
/// admin, who sees every place). The caller checks the role.
pub fn backfill_status(
    conn: &mut DbConnection,
    auth: &AuthContext,
    location: &LocationService,
    workspace_id: i32,
) -> QueryResult<BackfillStatus> {
    let maps_on = workspace_features::maps_on(conn, workspace_id)?;
    let addresses = address_pins::counts(conn)?;
    let reader = PlaceReader::from_auth(auth);
    let sites = sites::pin_counts(conn, &reader)?;
    let open_tickets = ticket_places::pin_counts(conn, &reader)?;
    let walk = location.pin_work().progress(workspace_id);
    Ok(BackfillStatus {
        maps_on,
        geocoding: location.geocoder().is_on(),
        addresses,
        sites,
        open_tickets,
        walking: walk.walking,
        walked_at: walk.walked_at,
    })
}

/// GET /api/location/backfill
pub async fn backfill(
    auth: AuthContext,
    mut tc: TenantConn,
    location: web::Data<Arc<LocationService>>,
) -> HttpResponse {
    // Off for this server: answer as the unmounted route would.
    if !location.is_enabled() {
        return errors::not_found_msg("No such API route");
    }
    if !auth.is_workspace_admin() {
        return errors::forbidden("Forbidden: workspace administrators only");
    }
    let Some(workspace_id) = tc.workspace_id() else {
        return errors::not_found_msg("No such API route");
    };
    match tc.run(|conn| backfill_status(conn, &auth, &location, workspace_id)) {
        Ok(status) => HttpResponse::Ok().json(status),
        Err(e) => {
            error!(error = %e, "reading the map's backfill failed");
            errors::internal("Failed to read how far the map has got")
        }
    }
}
