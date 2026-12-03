//! Maps and address search as this server and workspace have them, and what
//! they credit (location 1.2, P21).
//!
//! - `GET /api/location/credits` (agents and up): what every map and address
//!   search on this server credits. The tile host and archive version, and
//!   each address pack searched, with its notice and licences. The credits
//!   page, which every map's credit links to, reads it. Requesters see no map
//!   (the portal has none), so they get none of this.
//! - `GET /api/admin/places` (workspace admins): Admin > Places. Whether this
//!   server draws maps (`LOCATION_ENABLED`), where tiles come from, the packs
//!   searched and the ones skipped, the country a search with nothing else to
//!   go on runs in, and how far the workspace's map has placed its people's
//!   addresses, sites and open tickets' places.
//! - `POST /api/admin/places/backfill/retry` (workspace admins): search again
//!   what the packs couldn't place, as after a new pack is added. Answers how
//!   many were forgotten, with the page's fresh read.
//!
//! Mounted whether or not location is on, so Admin > Places can say it is
//! off: then the reads answer with location off and nothing else, and the
//! retry is refused. Settings are read at startup; none is changed here.

use std::sync::Arc;

use actix_web::{web, HttpResponse};
use diesel::Connection;
use serde::Serialize;
use serde_json::json;
use tracing::{error, info};

use crate::db::DbConnection;
use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::handlers::location::{backfill_status, BackfillStatus};
use crate::repository::places::{sites, ticket_places, PlaceError, PlaceReader};
use crate::repository::{address_pins, site_settings, workspace_features};
use crate::services::location::{
    DefaultCountry, LocationService, PackInfo, PacksFolder, SkippedPack,
};
use crate::utils::map_tiles::MapTiles;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/location/credits", web::get().to(credits))
        .route("/admin/places", web::get().to(admin_places))
        .route(
            "/admin/places/backfill/retry",
            web::post().to(retry_backfill),
        );
}

/// Where tiles come from, while location is on.
#[derive(Debug, Clone, Serialize)]
pub struct TilesView {
    /// The URL tile paths are built on; `None` when tiles are off (a blank
    /// `TILE_BASE`).
    pub base: Option<String>,
    /// The archive version tile URLs carry.
    pub archive_version: String,
    /// Whether `base` is Nosdesk's own tile host, which Nosdesk's privacy
    /// policy covers.
    pub nosdesk_host: bool,
}

fn tiles_view(tiles: Option<&MapTiles>) -> Option<TilesView> {
    let tiles = tiles.filter(|t| t.enabled())?;
    let base = tiles.tile_base().map(|b| b.base().to_string());
    Some(TilesView {
        nosdesk_host: tiles
            .tile_base()
            .is_some_and(|b| b.origin() == crate::utils::map_tiles::DEFAULT_TILE_BASE),
        base,
        archive_version: tiles.archive_version().unwrap_or_default().to_string(),
    })
}

/// What maps and address search on this server credit.
#[derive(Debug, Serialize)]
pub struct Credits {
    pub location_enabled: bool,
    pub tiles: Option<TilesView>,
    /// Every pack searched, with its notice. Empty while location is off.
    pub packs: Vec<PackInfo>,
}

/// GET /api/location/credits
pub async fn credits(
    auth: AuthContext,
    location: web::Data<Arc<LocationService>>,
    tiles: Option<web::Data<MapTiles>>,
) -> HttpResponse {
    if !auth.can_handle_tickets() {
        return errors::forbidden("Forbidden: technicians and administrators only");
    }
    let enabled = location.is_enabled();
    HttpResponse::Ok().json(Credits {
        location_enabled: enabled,
        tiles: tiles_view(tiles.as_ref().map(|t| t.get_ref())),
        packs: if enabled {
            location.geocoder().packs().to_vec()
        } else {
            Vec::new()
        },
    })
}

/// Admin > Places, as one read.
#[derive(Debug, Serialize)]
pub struct AdminPlaces {
    /// `LOCATION_ENABLED`. Off, everything below is empty.
    pub location_enabled: bool,
    pub tiles: Option<TilesView>,
    /// `None` while location is off.
    pub packs_folder: Option<PacksFolder>,
    pub packs: Vec<PackInfo>,
    pub skipped: Vec<SkippedPack>,
    /// The country a search with nothing else to go on runs in; `None` when
    /// it would ask.
    pub default_country: Option<DefaultCountry>,
    /// `None` while location is off.
    pub backfill: Option<BackfillStatus>,
}

fn admin_view(
    conn: &mut DbConnection,
    auth: &AuthContext,
    location: &LocationService,
    tiles: Option<&MapTiles>,
    workspace_id: i32,
) -> diesel::QueryResult<AdminPlaces> {
    if !location.is_enabled() {
        return Ok(AdminPlaces {
            location_enabled: false,
            tiles: None,
            packs_folder: None,
            packs: Vec::new(),
            skipped: Vec::new(),
            default_country: None,
            backfill: None,
        });
    }
    let geocoder = location.geocoder();
    let locale = site_settings::workspace_default_locale(conn)?;
    Ok(AdminPlaces {
        location_enabled: true,
        tiles: tiles_view(tiles),
        packs_folder: Some(geocoder.folder()),
        packs: geocoder.packs().to_vec(),
        skipped: geocoder.skipped().to_vec(),
        default_country: geocoder.default_country(locale.as_deref()),
        backfill: Some(backfill_status(conn, auth, location, workspace_id)?),
    })
}

/// GET /api/admin/places
pub async fn admin_places(
    auth: AuthContext,
    mut tc: TenantConn,
    location: web::Data<Arc<LocationService>>,
    tiles: Option<web::Data<MapTiles>>,
) -> HttpResponse {
    if !auth.is_workspace_admin() {
        return errors::forbidden("Forbidden: workspace administrators only");
    }
    let Some(workspace_id) = tc.workspace_id() else {
        return errors::not_found_msg("No such API route");
    };
    let tiles = tiles.as_ref().map(|t| t.get_ref());
    match tc.run(|conn| admin_view(conn, &auth, &location, tiles, workspace_id)) {
        Ok(view) => HttpResponse::Ok().json(view),
        Err(e) => {
            error!(error = %e, "reading Admin > Places failed");
            errors::internal("Failed to read the workspace's places settings")
        }
    }
}

/// Why a retry didn't run.
enum RetryError {
    MapOff,
    Place(PlaceError),
}

impl From<diesel::result::Error> for RetryError {
    fn from(e: diesel::result::Error) -> Self {
        Self::Place(e.into())
    }
}

impl From<PlaceError> for RetryError {
    fn from(e: PlaceError) -> Self {
        Self::Place(e)
    }
}

/// POST /api/admin/places/backfill/retry
pub async fn retry_backfill(
    auth: AuthContext,
    mut tc: TenantConn,
    location: web::Data<Arc<LocationService>>,
    tiles: Option<web::Data<MapTiles>>,
) -> HttpResponse {
    if !auth.is_workspace_admin() {
        return errors::forbidden("Forbidden: workspace administrators only");
    }
    if !location.is_enabled() {
        return errors::conflict_with_code(
            "Maps and address search are off on this server",
            "location_off",
        );
    }
    let Some(workspace_id) = tc.workspace_id() else {
        return errors::not_found_msg("No such API route");
    };
    let tiles = tiles.as_ref().map(|t| t.get_ref());
    let done = tc.run_result(|conn| {
        conn.transaction(|conn| {
            if !workspace_features::maps_on(conn, workspace_id)? {
                return Err(RetryError::MapOff);
            }
            let reader = PlaceReader::from_auth(&auth);
            let retried = address_pins::retry_not_found(conn)?
                + sites::retry_not_found(conn, &reader)?
                + ticket_places::retry_not_found(conn, &reader)?;
            Ok(retried)
        })
    });
    let retried = match done {
        Ok(retried) => retried,
        Err(RetryError::MapOff) => {
            return errors::conflict_with_code("The map is off for this workspace", "maps_off");
        }
        Err(RetryError::Place(e)) => {
            error!(error = ?e, "searching again what the map couldn't place failed");
            return errors::internal("Failed to search the places again");
        }
    };
    location.pin_work().retry(workspace_id);
    info!(count = retried, "map places to search again");
    match tc.run(|conn| admin_view(conn, &auth, &location, tiles, workspace_id)) {
        Ok(view) => HttpResponse::Ok().json(json!({ "retried": retried, "places": view })),
        Err(e) => {
            error!(error = %e, "reading Admin > Places failed");
            errors::internal("Failed to read the workspace's places settings")
        }
    }
}
