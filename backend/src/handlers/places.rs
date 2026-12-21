//! Places over REST: sites, the locations inside them, who to contact at a
//! site, location strings assets already carry, and the sites export.
//!
//! - `GET  /api/places/sites` (`q`, `status`, `kind`, `has_pin`,
//!   `bbox=west,south,east,north`, `client` (an id, or `none`),
//!   `include_archived`, `cursor`, `limit`): a page of sites by name, and
//!   `next_cursor`. A requester gets their client's sites and their own
//!   home, without notes or provenance (`sites::requester_json`).
//! - `POST /api/places/sites`; `GET|PATCH /api/places/sites/{id}`;
//!   `POST /api/places/sites/{id}/archive|restore`.
//! - `PUT /api/places/sites/{id}/pin` sets a pin by hand; `DELETE` drops it.
//! - `GET /api/places/sites/{id}/locations` (the tree in outline order,
//!   `include_archived`); `POST` adds one location, or many from an
//!   indented outline (`{"text": ..}`).
//! - `PATCH|DELETE /api/places/locations/{id}`; `PUT .../{id}/pin`.
//! - `GET|PUT /api/places/sites/{id}/contacts`.
//! - `GET /api/places/location-suggestions`: the location strings assets
//!   carry; `POST /api/places/sites/{id}/locations/from-text` makes
//!   locations of the chosen ones and, with `move_assets`, moves the assets
//!   carrying each into it (`repository::asset_places::place_from_text`);
//!   `POST /api/places/sites/from-text` makes a site of one, named from it,
//!   and with `move_assets` moves its assets to the site, in one
//!   transaction; `POST /api/places/sites/{id}/from-text` moves one's
//!   assets to a site that exists already, as a string that names it.
//! - `GET /api/places/sites/export`: the sites as CSV, staff only.
//! - `GET /api/places/pins` (`bbox=west,south,east,north`,
//!   `layers=sites,locations,jobs,suggested`, `client`): what a map of the workspace
//!   draws, staff only (`repository::places::pins`). Sites and jobs when
//!   `layers` isn't given. With no `bbox`, the jobs layer answers every open
//!   job's place, pinned or not, so lists read their towns from it.
//!   `suggested` answers the open jobs with no place, where their card
//!   suggests one.
//! - `GET /api/places/nearby` (`lat`, `lon`, `limit`): the pinned sites and
//!   the unnamed places with open jobs nearest a point, nearest first, staff
//!   only.
//! - `GET /api/places/sites/{id}/brief|timeline` and
//!   `GET /api/places/locations/{id}/brief|timeline`: a place's brief and
//!   timeline, staff only (`handlers::place_brief`).
//!
//! Every route reads through `repository::places` with the caller's
//! `PlaceReader`. A place the caller can't see answers exactly as one that
//! doesn't exist: the same 404 and body, and an empty list. Contacts,
//! suggestions, the export, briefs and timelines are staff's whatever the
//! reader, and every write is staff's.
//!
//! A site saved with a new address, or whose pin was cleared, is placed
//! once its write commits: while the server has location on
//! (`LOCATION_ENABLED`) and the workspace's map is on, `geocode_now` searches
//! the address within its time budget and the answer is recorded
//! (`services::places::geocode`). Otherwise, or past the budget, the site
//! keeps no pin until a backfill or a person places it.
//!
//! Once a write to a site or a location in it commits, the site's search
//! documents are written again (`indexing_tasks::spawn_reindex_site`): each
//! location's is titled by the names above it, and an archived site's go.
//! A deleted location's document goes with it. Pins change no document.

use std::sync::Arc;

use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::error;
use uuid::Uuid;

use crate::errors;
use crate::extractors::{is_api_token, AuthContext, TenantConn};
use crate::models::{Site, SiteSource, SiteStatus, MANUAL_PIN_SOURCE};
use crate::repository::places::contacts::{self, ContactInput};
use crate::repository::places::locations::{self, LocationEdit, LocationInput, Placed};
use crate::repository::places::pins::{self, OwnAddresses, PinFilter, Point};
use crate::repository::places::sites::{
    self, BoundingBox, SiteCursor, SiteEdit, SiteFilter, SiteInput,
};
use crate::repository::places::{suggestions, PlaceError, PlaceReader};
use crate::repository::ticket_visibility::VisibilityContext;
use crate::repository::{site_settings, workspace_features};
use crate::services::location::{GeocodeNow, LocationService, WorkspaceCountry};
use crate::services::places::outline::{self, OutlineError};
use crate::services::places::{export, geocode};
use crate::services::search::{indexing_tasks, SearchService};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/places/sites", web::get().to(list_sites))
        .route("/places/sites", web::post().to(create_site))
        .route("/places/sites/export", web::get().to(export_sites))
        .route("/places/sites/from-text", web::post().to(site_from_text))
        .route("/places/sites/{id:\\d+}", web::get().to(get_site))
        .route("/places/sites/{id:\\d+}", web::patch().to(update_site))
        .route(
            "/places/sites/{id:\\d+}/from-text",
            web::post().to(text_to_site),
        )
        .route(
            "/places/sites/{id:\\d+}/archive",
            web::post().to(archive_site),
        )
        .route(
            "/places/sites/{id:\\d+}/restore",
            web::post().to(restore_site),
        )
        .route("/places/sites/{id:\\d+}/pin", web::put().to(set_site_pin))
        .route(
            "/places/sites/{id:\\d+}/pin",
            web::delete().to(clear_site_pin),
        )
        .route(
            "/places/sites/{id:\\d+}/locations",
            web::get().to(list_locations),
        )
        .route(
            "/places/sites/{id:\\d+}/locations",
            web::post().to(create_locations),
        )
        .route(
            "/places/sites/{id:\\d+}/locations/from-text",
            web::post().to(locations_from_text),
        )
        .route(
            "/places/sites/{id:\\d+}/contacts",
            web::get().to(list_contacts),
        )
        .route(
            "/places/sites/{id:\\d+}/contacts",
            web::put().to(replace_contacts),
        )
        .route(
            "/places/locations/{id:\\d+}",
            web::patch().to(update_location),
        )
        .route(
            "/places/locations/{id:\\d+}",
            web::delete().to(delete_location),
        )
        .route(
            "/places/locations/{id:\\d+}/pin",
            web::put().to(set_location_pin),
        )
        .route(
            "/places/location-suggestions",
            web::get().to(location_suggestions),
        )
        .route("/places/pins", web::get().to(map_pins))
        .route("/places/nearby", web::get().to(nearby))
        .configure(crate::handlers::place_brief::config_places);
}

/// The one answer for a place that doesn't exist or that the caller can't
/// see.
pub(crate) fn not_found() -> HttpResponse {
    errors::not_found_msg("Place not found")
}

fn unprocessable(code: &str, message: impl Into<String>, extra: Value) -> HttpResponse {
    errors::with_fields(StatusCode::UNPROCESSABLE_ENTITY, code, message, extra)
}

fn conflict(code: &str, message: impl Into<String>) -> HttpResponse {
    errors::with_fields(StatusCode::CONFLICT, code, message, json!({}))
}

/// The status and body for each of the repository's refusals, here and on
/// a ticket's place (`handlers::ticket_places`).
pub(crate) fn place_error(e: PlaceError) -> HttpResponse {
    match e {
        PlaceError::NotFound => not_found(),
        PlaceError::NameTaken => conflict("NAME_TAKEN", "Another place here already has that name"),
        PlaceError::CodeTaken => conflict("CODE_TAKEN", "Another site already has that code"),
        PlaceError::ExternalRefTaken => conflict(
            "EXTERNAL_REF_TAKEN",
            "Another site already has that external reference",
        ),
        PlaceError::Required(field) => unprocessable(
            "REQUIRED",
            format!("{field} can't be empty"),
            json!({ "field": field }),
        ),
        PlaceError::TooLong { field, max } => unprocessable(
            "TOO_LONG",
            format!("{field} is longer than {max} characters"),
            json!({ "field": field, "max": max }),
        ),
        PlaceError::Invalid { field, message } => {
            unprocessable("INVALID", message, json!({ "field": field }))
        }
        PlaceError::ParentElsewhere => unprocessable(
            "PARENT_ELSEWHERE",
            "A location's parent is in its own site",
            json!({}),
        ),
        PlaceError::Cycle => {
            unprocessable("CYCLE", "A location can't sit inside itself", json!({}))
        }
        PlaceError::TooDeep => unprocessable(
            "TOO_DEEP",
            "Locations nest at most eight levels deep",
            json!({}),
        ),
        PlaceError::UnknownPerson => unprocessable(
            "UNKNOWN_PERSON",
            "That person isn't one of this workspace's people",
            json!({}),
        ),
        PlaceError::TicketClosed => conflict(
            "TICKET_CLOSED",
            "A closed ticket keeps the place it had; reopen it to change the place",
        ),
        PlaceError::Empty => unprocessable(
            "EMPTY",
            "A place needs a site, an address or a pin",
            json!({}),
        ),
        PlaceError::NotLinked => conflict(
            "NOT_LINKED",
            "This place isn't a site, so there is nothing to update it from",
        ),
        PlaceError::Db(e) => {
            error!(error = ?e, "place request failed");
            errors::internal("Failed to process the place")
        }
    }
}

fn reader(auth: &AuthContext) -> PlaceReader {
    PlaceReader::from_auth(auth)
}

/// The search index a place write updates, when the app has one.
pub(crate) type Search = Option<web::Data<Arc<SearchService>>>;

/// After a write to a site or a location in it commits: the site's search
/// document and its locations', each titled by the names above it, are
/// written again, or taken out once archived.
fn reindex_site(search: &Search, site_id: i32) {
    if let Some(search) = search {
        indexing_tasks::spawn_reindex_site(search.get_ref().clone(), site_id);
    }
}

/// The geocoder, when the server has location on.
pub(crate) type Location = Option<web::Data<Arc<LocationService>>>;

/// The workspace's country while location is on for the server and
/// the workspace's map is on: the last country hint for `geocode_now`.
/// `None` when either is off, or the read fails.
pub(crate) fn geocoding_country<'a>(
    tc: &mut TenantConn,
    location: &'a Location,
) -> Option<(&'a LocationService, Option<WorkspaceCountry>)> {
    let location = location.as_ref().filter(|l| l.is_enabled())?;
    let workspace_id = tc.workspace_id()?;
    let read = tc.run(|conn| {
        if !workspace_features::maps_on(conn, workspace_id)? {
            return Ok(None);
        }
        Ok(Some(site_settings::workspace_country(conn)?))
    });
    match read {
        Ok(Some(country)) => Some((location.get_ref().as_ref(), country)),
        Ok(None) => None,
        Err(e) => {
            error!(error = %e, "placing an address could not read the workspace's map");
            None
        }
    }
}

/// Place `site` from its address, after the write that saved it committed:
/// only with location on for the server and the workspace's map on, for an
/// address with text, no pin set by hand, and no answer yet. Answers the
/// site as it now stands; a search or write that fails leaves it unplaced.
async fn place_saved(
    tc: &mut TenantConn,
    location: &Location,
    reader: &PlaceReader,
    site: Site,
) -> Site {
    let Some(hash) = site.address_hash.clone() else {
        return site;
    };
    if site.geocode_source.as_deref() == Some(MANUAL_PIN_SOURCE)
        || site.geocoded_hash.as_deref() == Some(hash.as_str())
    {
        return site;
    }
    let Some((location, country)) = geocoding_country(tc, location) else {
        return site;
    };
    let answer = match location
        .geocode_now(sites::address_fields(&site), country)
        .await
    {
        Ok(GeocodeNow::Done(found)) => geocode::answer(&found),
        Ok(GeocodeNow::Pending) => None,
        Err(e) => {
            error!(error = %e, "placing a site failed");
            None
        }
    };
    let Some(answer) = answer else {
        return site;
    };
    let id = site.id;
    match tc.run_result(|conn| sites::record_geocode(conn, reader, id, &hash, answer)) {
        Ok(Some(placed)) => placed,
        Ok(None) => site,
        Err(e) => {
            error!(error = ?e, "recording a site's place failed");
            site
        }
    }
}

/// What wrote a site over HTTP: an API token, or someone in the app.
pub(crate) fn source_of(req: &HttpRequest) -> SiteSource {
    if is_api_token(req) {
        SiteSource::Api
    } else {
        SiteSource::Manual
    }
}

fn encode_cursor(cursor: &SiteCursor) -> Option<String> {
    serde_json::to_vec(cursor)
        .ok()
        .map(|json| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(json))
}

fn decode_cursor(s: &str) -> Option<SiteCursor> {
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(s.as_bytes())
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// `west,south,east,north` as a box, every edge in range.
fn parse_bbox(s: &str) -> Option<BoundingBox> {
    let parts: Vec<f64> = s
        .split(',')
        .map(|p| p.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .ok()?;
    let [west, south, east, north] = parts.as_slice() else {
        return None;
    };
    let lon = |v: f64| v.is_finite() && (-180.0..=180.0).contains(&v);
    let lat = |v: f64| v.is_finite() && (-90.0..=90.0).contains(&v);
    (lon(*west) && lon(*east) && lat(*south) && lat(*north) && south <= north).then_some(
        BoundingBox {
            west: *west,
            south: *south,
            east: *east,
            north: *north,
        },
    )
}

#[derive(Debug, Deserialize)]
pub struct SiteListQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    /// A client's id, or `none` for the workspace's own sites.
    #[serde(default)]
    pub client: Option<String>,
    #[serde(default)]
    pub has_pin: Option<bool>,
    #[serde(default)]
    pub bbox: Option<String>,
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `GET /api/places/sites`
pub async fn list_sites(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<SiteListQuery>,
) -> HttpResponse {
    let query = query.into_inner();
    let status = match query.status.as_deref() {
        None => None,
        Some(s) => match SiteStatus::parse(s) {
            Some(status) => Some(status),
            None => return errors::bad_request("status is planned, active or closed"),
        },
    };
    let bbox = match query.bbox.as_deref() {
        None => None,
        Some(b) => match parse_bbox(b) {
            Some(bbox) => Some(bbox),
            None => return errors::bad_request("bbox is west,south,east,north in degrees"),
        },
    };
    let after = match query.cursor.as_deref() {
        None => None,
        Some(c) => match decode_cursor(c) {
            Some(cursor) => Some(cursor),
            None => return errors::bad_request("cursor isn't one this list gave"),
        },
    };
    let client = match query.client.as_deref().map(str::trim) {
        None | Some("") => None,
        Some("none") => Some(None),
        Some(c) => match c.parse::<i32>() {
            Ok(id) => Some(Some(id)),
            Err(_) => return errors::bad_request("client is a client's id, or none"),
        },
    };
    let filter = SiteFilter {
        q: query.q,
        status,
        kind: query.kind,
        has_pin: query.has_pin,
        bbox,
        client,
        include_archived: query.include_archived,
        after,
        limit: query.limit,
    };
    let reader = reader(&auth);
    match tc.run(|conn| sites::list(conn, &reader, &filter)) {
        Ok(page) => HttpResponse::Ok().json(json!({
            "sites": page.sites.iter().map(|s| sites::json_for(s, &reader)).collect::<Vec<_>>(),
            "next_cursor": page.next.as_ref().and_then(encode_cursor),
        })),
        Err(e) => place_error(e.into()),
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateSiteBody {
    pub name: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub street: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub time_zone: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub residential: bool,
    #[serde(default)]
    pub origin_person_uuid: Option<Uuid>,
    #[serde(default)]
    pub external_ref: Option<String>,
    /// The client whose site it is; none for the workspace's own.
    #[serde(default)]
    pub client_id: Option<i32>,
}

/// `POST /api/places/sites`: 201 with the site.
pub async fn create_site(
    req: HttpRequest,
    mut tc: TenantConn,
    auth: AuthContext,
    location: Location,
    search: Search,
    body: web::Json<CreateSiteBody>,
) -> HttpResponse {
    let b = body.into_inner();
    let input = SiteInput {
        name: b.name,
        code: b.code,
        kind: b.kind,
        status: b.status,
        street: b.street,
        city: b.city,
        region: b.region,
        postal_code: b.postal_code,
        country: b.country,
        time_zone: b.time_zone,
        notes: b.notes,
        residential: b.residential,
        origin_person_uuid: b.origin_person_uuid,
        external_ref: b.external_ref,
        source: Some(source_of(&req)),
        import_job_id: None,
        created_by: Some(auth.user_uuid),
        client_id: b.client_id,
    };
    let reader = reader(&auth);
    match tc.run_result(|conn| sites::create(conn, &reader, input)) {
        Ok(site) => {
            reindex_site(&search, site.id);
            let site = place_saved(&mut tc, &location, &reader, site).await;
            HttpResponse::Created().json(sites::rest_json(&site))
        }
        Err(e) => place_error(e),
    }
}

/// `GET /api/places/sites/{id}`
pub async fn get_site(mut tc: TenantConn, auth: AuthContext, path: web::Path<i32>) -> HttpResponse {
    let id = path.into_inner();
    let reader = reader(&auth);
    match tc.run(|conn| sites::get(conn, &reader, id)) {
        Ok(Some(site)) => HttpResponse::Ok().json(sites::json_for(&site, &reader)),
        Ok(None) => not_found(),
        Err(e) => place_error(e.into()),
    }
}

/// An edit: a field left out keeps its value, and `null` clears one that
/// may be empty.
#[derive(Debug, Deserialize)]
pub struct UpdateSiteBody {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub code: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub kind: Option<Option<String>>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub street: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub city: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub region: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub postal_code: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub country: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub time_zone: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub notes: Option<Option<String>>,
    #[serde(default)]
    pub residential: Option<bool>,
    /// Whose home it is, or `null` for nobody named.
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub origin_person_uuid: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub external_ref: Option<Option<String>>,
    /// Another client, or `null` for the workspace's own.
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub client_id: Option<Option<i32>>,
}

/// `PATCH /api/places/sites/{id}`
pub async fn update_site(
    mut tc: TenantConn,
    auth: AuthContext,
    location: Location,
    search: Search,
    path: web::Path<i32>,
    body: web::Json<UpdateSiteBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let b = body.into_inner();
    let edit = SiteEdit {
        name: b.name,
        code: b.code,
        kind: b.kind,
        status: b.status,
        street: b.street,
        city: b.city,
        region: b.region,
        postal_code: b.postal_code,
        country: b.country,
        time_zone: b.time_zone,
        notes: b.notes,
        residential: b.residential,
        origin_person_uuid: b.origin_person_uuid,
        external_ref: b.external_ref,
        client_id: b.client_id,
    };
    let reader = reader(&auth);
    match tc.run_result(|conn| sites::update(conn, &reader, id, edit)) {
        Ok(site) => {
            reindex_site(&search, site.id);
            let site = place_saved(&mut tc, &location, &reader, site).await;
            HttpResponse::Ok().json(sites::rest_json(&site))
        }
        Err(e) => place_error(e),
    }
}

/// `POST /api/places/sites/{id}/archive`
pub async fn archive_site(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = reader(&auth);
    match tc.run_result(|conn| sites::archive(conn, &reader, id)) {
        Ok(site) => {
            reindex_site(&search, site.id);
            HttpResponse::Ok().json(sites::rest_json(&site))
        }
        Err(e) => place_error(e),
    }
}

/// `POST /api/places/sites/{id}/restore`
pub async fn restore_site(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = reader(&auth);
    match tc.run_result(|conn| sites::restore(conn, &reader, id)) {
        Ok(site) => {
            reindex_site(&search, site.id);
            HttpResponse::Ok().json(sites::rest_json(&site))
        }
        Err(e) => place_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct PinBody {
    pub latitude: f64,
    pub longitude: f64,
}

/// `PUT /api/places/sites/{id}/pin`: a pin set by hand.
pub async fn set_site_pin(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<PinBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let PinBody {
        latitude,
        longitude,
    } = body.into_inner();
    let reader = reader(&auth);
    match tc.run_result(|conn| sites::set_pin(conn, &reader, id, latitude, longitude)) {
        Ok(site) => HttpResponse::Ok().json(sites::rest_json(&site)),
        Err(e) => place_error(e),
    }
}

/// `DELETE /api/places/sites/{id}/pin`: back to the geocoded pin, placed
/// again from the address while the workspace's map is on.
pub async fn clear_site_pin(
    mut tc: TenantConn,
    auth: AuthContext,
    location: Location,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = reader(&auth);
    match tc.run_result(|conn| sites::clear_pin(conn, &reader, id)) {
        Ok(site) => {
            let site = place_saved(&mut tc, &location, &reader, site).await;
            HttpResponse::Ok().json(sites::rest_json(&site))
        }
        Err(e) => place_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct TreeQuery {
    #[serde(default)]
    pub include_archived: bool,
}

/// `GET /api/places/sites/{id}/locations`: the site's locations in outline
/// order (each location, then the ones inside it).
pub async fn list_locations(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    query: web::Query<TreeQuery>,
) -> HttpResponse {
    let site_id = path.into_inner();
    let include_archived = query.include_archived;
    let reader = reader(&auth);
    match tc.run_result(|conn| locations::tree(conn, &reader, site_id, include_archived)) {
        Ok(rows) => HttpResponse::Ok().json(json!({
            "locations": rows.iter().map(|l| locations::json_for(l, &reader)).collect::<Vec<_>>(),
        })),
        Err(e) => place_error(e),
    }
}

/// One location, or an indented outline of many (`text`).
#[derive(Debug, Deserialize)]
pub struct CreateLocationsBody {
    #[serde(default)]
    pub parent_id: Option<i32>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub sort_order: Option<i32>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
}

fn placed_json(placed: &Placed) -> Value {
    let mut out = locations::rest_json(&placed.location);
    if let Value::Object(map) = &mut out {
        map.insert("created".into(), json!(placed.created));
    }
    out
}

/// `POST /api/places/sites/{id}/locations`: with `name`, 201 and the
/// location; with `text`, an outline, 201 and every location it names
/// (`created` false for one already there).
pub async fn create_locations(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
    body: web::Json<CreateLocationsBody>,
) -> HttpResponse {
    let site_id = path.into_inner();
    let b = body.into_inner();
    let reader = reader(&auth);
    let created_by = Some(auth.user_uuid);
    match (b.name, b.text) {
        (Some(name), None) => {
            let input = LocationInput {
                parent_id: b.parent_id,
                name,
                kind: b.kind,
                sort_order: b.sort_order,
                latitude: b.latitude,
                longitude: b.longitude,
                notes: b.notes,
                created_by,
            };
            match tc.run_result(|conn| locations::create(conn, &reader, site_id, input)) {
                Ok(location) => {
                    reindex_site(&search, site_id);
                    HttpResponse::Created().json(locations::rest_json(&location))
                }
                Err(e) => place_error(e),
            }
        }
        (None, Some(text)) => {
            let nodes = match outline::parse(&text) {
                Ok(nodes) => nodes,
                Err(OutlineError::Empty) => {
                    return place_error(PlaceError::Required("text"));
                }
                Err(OutlineError::TooManyLines) => {
                    return unprocessable(
                        "TOO_MANY_LINES",
                        format!("An outline has at most {} lines", outline::MAX_LINES),
                        json!({ "max": outline::MAX_LINES }),
                    );
                }
                Err(OutlineError::TooDeep { line }) => {
                    return unprocessable(
                        "TOO_DEEP",
                        "Locations nest at most eight levels deep",
                        json!({ "line": line }),
                    );
                }
            };
            let parent_id = b.parent_id;
            match tc.run_result(|conn| {
                locations::create_outline(conn, &reader, site_id, parent_id, &nodes, created_by)
            }) {
                Ok(placed) => {
                    reindex_site(&search, site_id);
                    HttpResponse::Created().json(json!({
                        "locations": placed.iter().map(placed_json).collect::<Vec<_>>(),
                    }))
                }
                Err(e) => place_error(e),
            }
        }
        _ => errors::bad_request("Give a location's name, or text with one per line"),
    }
}

#[derive(Debug, Deserialize)]
pub struct FromTextBody {
    pub texts: Vec<String>,
    #[serde(default)]
    pub parent_id: Option<i32>,
    /// Also move the assets carrying each string into its location, as
    /// their usual place. Assets already at a site stay where they are.
    #[serde(default)]
    pub move_assets: bool,
}

/// Why making locations from text stopped: the places rule, or a move.
enum FromTextRefusal {
    Place(PlaceError),
    Move(crate::repository::asset_places::MoveError),
}

impl From<PlaceError> for FromTextRefusal {
    fn from(e: PlaceError) -> Self {
        FromTextRefusal::Place(e)
    }
}

impl From<diesel::result::Error> for FromTextRefusal {
    fn from(e: diesel::result::Error) -> Self {
        FromTextRefusal::Place(PlaceError::Db(e))
    }
}

/// Whether the request's credential may move assets, as the asset side's
/// own move route asks. Sessions and unnarrowed tokens may; a token
/// narrowed to `places:write` may not.
fn moves_assets(req: &HttpRequest) -> bool {
    use actix_web::HttpMessage;
    req.extensions()
        .get::<crate::models::Claims>()
        .is_some_and(|c| {
            crate::middleware::token_scope::claims_may_call(
                c,
                &actix_web::http::Method::POST,
                "/api/assets/1/moves",
            )
        })
}

/// `POST /api/places/sites/{id}/locations/from-text`: a location for each
/// chosen string, with the assets that carry it and, with `move_assets`,
/// the ones moved there. Moving them needs a credential that may move
/// assets.
pub async fn locations_from_text(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    search: Search,
    path: web::Path<i32>,
    body: web::Json<FromTextBody>,
) -> HttpResponse {
    let site_id = path.into_inner();
    let FromTextBody {
        texts,
        parent_id,
        move_assets,
    } = body.into_inner();
    if move_assets && !moves_assets(&req) {
        return errors::forbidden("This credential can't move assets");
    }
    let reader = reader(&auth);
    let created_by = Some(auth.user_uuid);
    match tc.run_result(|conn| -> Result<_, FromTextRefusal> {
        let made = suggestions::from_text(conn, &reader, site_id, parent_id, &texts, created_by)?;
        let mut moved = Vec::with_capacity(made.len());
        for m in &made {
            moved.push(if move_assets {
                crate::repository::asset_places::place_from_text(
                    conn,
                    &reader,
                    site_id,
                    Some(m.placed.location.id),
                    &m.asset_ids,
                    created_by,
                )
                .map_err(FromTextRefusal::Move)?
            } else {
                Vec::new()
            });
        }
        Ok((made, moved))
    }) {
        Ok((made, moved)) => {
            reindex_site(&search, site_id);
            HttpResponse::Created().json(json!({
                "locations": made
                    .iter()
                    .zip(moved)
                    .map(|(m, moved)| json!({
                        "text": m.text,
                        "location": locations::rest_json(&m.placed.location),
                        "created": m.placed.created,
                        "asset_ids": m.asset_ids,
                        "moved_asset_ids": moved,
                    }))
                    .collect::<Vec<_>>(),
            }))
        }
        Err(FromTextRefusal::Place(e)) => place_error(e),
        Err(FromTextRefusal::Move(e)) => crate::handlers::asset_places::move_error(e),
    }
}

/// A site made from a string assets carry: named from the string unless
/// `name` says otherwise, with an address and a pin as a new site takes
/// them.
#[derive(Debug, Deserialize)]
pub struct SiteFromTextBody {
    pub text: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub street: Option<String>,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub postal_code: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    #[serde(default)]
    pub residential: bool,
    /// The client whose site it is; none for the workspace's own.
    #[serde(default)]
    pub client_id: Option<i32>,
    /// A pin set by hand, exact as Move pin's.
    #[serde(default)]
    pub pin: Option<PinBody>,
    /// Also move the assets carrying the string to the site, as their usual
    /// place. Assets already at a site stay where they are.
    #[serde(default)]
    pub move_assets: bool,
}

/// `POST /api/places/sites/from-text`: 201 with the site, the assets that
/// carry the string and, with `move_assets`, the ones moved there. The site
/// and the moves commit together: a move refused leaves no site. Moving
/// needs a credential that may move assets.
pub async fn site_from_text(
    req: HttpRequest,
    mut tc: TenantConn,
    auth: AuthContext,
    location: Location,
    search: Search,
    body: web::Json<SiteFromTextBody>,
) -> HttpResponse {
    let b = body.into_inner();
    if b.move_assets && !moves_assets(&req) {
        return errors::forbidden("This credential can't move assets");
    }
    let input = SiteInput {
        name: b.name.unwrap_or_default(),
        street: b.street,
        city: b.city,
        region: b.region,
        postal_code: b.postal_code,
        country: b.country,
        residential: b.residential,
        client_id: b.client_id,
        source: Some(source_of(&req)),
        created_by: Some(auth.user_uuid),
        ..SiteInput::default()
    };
    let pin = b.pin.map(|p| (p.latitude, p.longitude));
    let reader = reader(&auth);
    let created_by = Some(auth.user_uuid);
    let text = b.text;
    let move_assets = b.move_assets;
    match tc.run_result(|conn| -> Result<_, FromTextRefusal> {
        let made = suggestions::site_from_text(conn, &reader, &text, input, pin)?;
        let moved = if move_assets {
            crate::repository::asset_places::place_from_text(
                conn,
                &reader,
                made.site.id,
                None,
                &made.asset_ids,
                created_by,
            )
            .map_err(FromTextRefusal::Move)?
        } else {
            Vec::new()
        };
        Ok((made, moved))
    }) {
        Ok((made, moved)) => {
            reindex_site(&search, made.site.id);
            let site = place_saved(&mut tc, &location, &reader, made.site).await;
            HttpResponse::Created().json(json!({
                "text": made.text,
                "site": sites::rest_json(&site),
                "asset_ids": made.asset_ids,
                "moved_asset_ids": moved,
            }))
        }
        Err(FromTextRefusal::Place(e)) => place_error(e),
        Err(FromTextRefusal::Move(e)) => crate::handlers::asset_places::move_error(e),
    }
}

/// A string assets carry, whose assets go to a site that exists already.
#[derive(Debug, Deserialize)]
pub struct TextToSiteBody {
    pub text: String,
}

/// `POST /api/places/sites/{id}/from-text`: the assets at no site that
/// carry the string move to the site itself, as their usual place (reason
/// `from_text`), as they would to a site made from it. For a string that
/// already names a site, which `sites/from-text` refuses as a taken name.
/// 200 with the site, the assets that carry the string and the ones moved.
/// It always moves, so it needs a credential that may move assets; a
/// requester reads it as a site that doesn't exist.
pub async fn text_to_site(
    req: HttpRequest,
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<TextToSiteBody>,
) -> HttpResponse {
    if !moves_assets(&req) {
        return errors::forbidden("This credential can't move assets");
    }
    let site_id = path.into_inner();
    let text = body.into_inner().text;
    let reader = reader(&auth);
    let recorded_by = Some(auth.user_uuid);
    match tc.run_result(|conn| -> Result<_, FromTextRefusal> {
        let found = suggestions::to_site(conn, &reader, site_id, &text)?;
        let moved = crate::repository::asset_places::place_from_text(
            conn,
            &reader,
            site_id,
            None,
            &found.asset_ids,
            recorded_by,
        )
        .map_err(FromTextRefusal::Move)?;
        Ok((found, moved))
    }) {
        Ok((found, moved)) => HttpResponse::Ok().json(json!({
            "text": found.text,
            "site": sites::rest_json(&found.site),
            "asset_ids": found.asset_ids,
            "moved_asset_ids": moved,
        })),
        Err(FromTextRefusal::Place(e)) => place_error(e),
        Err(FromTextRefusal::Move(e)) => crate::handlers::asset_places::move_error(e),
    }
}

/// An edit to a location. `"parent_id": null` moves it to the top of its
/// site.
#[derive(Debug, Deserialize)]
pub struct UpdateLocationBody {
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub parent_id: Option<Option<i32>>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub kind: Option<Option<String>>,
    #[serde(default)]
    pub sort_order: Option<i32>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub notes: Option<Option<String>>,
}

/// `PATCH /api/places/locations/{id}`
pub async fn update_location(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
    body: web::Json<UpdateLocationBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let b = body.into_inner();
    let edit = LocationEdit {
        parent_id: b.parent_id,
        name: b.name,
        kind: b.kind,
        sort_order: b.sort_order,
        notes: b.notes,
    };
    let reader = reader(&auth);
    match tc.run_result(|conn| locations::update(conn, &reader, id, edit)) {
        Ok(location) => {
            reindex_site(&search, location.site_id);
            HttpResponse::Ok().json(locations::rest_json(&location))
        }
        Err(e) => place_error(e),
    }
}

/// `DELETE /api/places/locations/{id}`: the location and the ones inside
/// it, and their ids.
pub async fn delete_location(
    mut tc: TenantConn,
    auth: AuthContext,
    search: Search,
    path: web::Path<i32>,
) -> HttpResponse {
    let id = path.into_inner();
    let reader = reader(&auth);
    match tc.run_result(|conn| locations::delete(conn, &reader, id)) {
        Ok(deleted) => {
            if let Some(search) = &search {
                indexing_tasks::spawn_delete_site_locations(
                    search.get_ref().clone(),
                    deleted.clone(),
                );
            }
            HttpResponse::Ok().json(json!({ "deleted": deleted }))
        }
        Err(e) => place_error(e),
    }
}

/// A location's own pin; both `null` clears it.
#[derive(Debug, Deserialize)]
pub struct LocationPinBody {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

/// `PUT /api/places/locations/{id}/pin`
pub async fn set_location_pin(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<LocationPinBody>,
) -> HttpResponse {
    let id = path.into_inner();
    let b = body.into_inner();
    let coordinates = match (b.latitude, b.longitude) {
        (Some(lat), Some(lon)) => Some((lat, lon)),
        (None, None) => None,
        _ => return errors::bad_request("A pin has both a latitude and a longitude, or neither"),
    };
    let reader = reader(&auth);
    match tc.run_result(|conn| locations::set_pin(conn, &reader, id, coordinates)) {
        Ok(location) => HttpResponse::Ok().json(locations::rest_json(&location)),
        Err(e) => place_error(e),
    }
}

/// `GET /api/places/sites/{id}/contacts`
pub async fn list_contacts(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> HttpResponse {
    let site_id = path.into_inner();
    let reader = reader(&auth);
    match tc.run_result(|conn| contacts::list(conn, &reader, site_id)) {
        Ok(list) => HttpResponse::Ok().json(json!({ "contacts": list })),
        Err(e) => place_error(e),
    }
}

#[derive(Debug, Deserialize)]
pub struct ContactBody {
    pub user_uuid: Uuid,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub priority: Option<i16>,
}

#[derive(Debug, Deserialize)]
pub struct ReplaceContactsBody {
    pub contacts: Vec<ContactBody>,
}

/// `PUT /api/places/sites/{id}/contacts`: the site's whole list, in order.
pub async fn replace_contacts(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<ReplaceContactsBody>,
) -> HttpResponse {
    let site_id = path.into_inner();
    let wanted: Vec<ContactInput> = body
        .into_inner()
        .contacts
        .into_iter()
        .map(|c| ContactInput {
            user_uuid: c.user_uuid,
            role: c.role,
            priority: c.priority,
        })
        .collect();
    let reader = reader(&auth);
    let created_by = Some(auth.user_uuid);
    match tc.run_result(|conn| contacts::replace(conn, &reader, site_id, wanted, created_by)) {
        Ok(list) => HttpResponse::Ok().json(json!({ "contacts": list })),
        Err(e) => place_error(e),
    }
}

/// `GET /api/places/location-suggestions`
pub async fn location_suggestions(mut tc: TenantConn, auth: AuthContext) -> HttpResponse {
    let reader = reader(&auth);
    match tc.run(|conn| suggestions::location_suggestions(conn, &reader)) {
        Ok(list) => HttpResponse::Ok().json(json!({ "suggestions": list })),
        Err(e) => place_error(e.into()),
    }
}

/// `GET /api/places/sites/export`: every site as CSV, archived ones marked.
/// Staff only: it carries notes and residential addresses.
pub async fn export_sites(mut tc: TenantConn, auth: AuthContext) -> HttpResponse {
    if !auth.can_handle_tickets() {
        return not_found();
    }
    let reader = reader(&auth);
    let rows = match tc.run(|conn| sites::export_rows(conn, &reader)) {
        Ok(rows) => rows,
        Err(e) => return place_error(e.into()),
    };
    let body = match export::csv(&rows) {
        Ok(body) => body,
        Err(e) => {
            error!(error = %e, "failed to build the sites export");
            return errors::internal("Failed to build the sites export");
        }
    };
    let date = chrono::Utc::now().format("%Y%m%d");
    HttpResponse::Ok()
        .insert_header(("X-Export-Rows", rows.len().to_string()))
        .insert_header((header::CONTENT_TYPE, "text/csv; charset=utf-8"))
        .insert_header((
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"sites-{date}.csv\""),
        ))
        .body(body)
}

#[derive(Debug, Deserialize)]
pub struct PinsQuery {
    #[serde(default)]
    pub bbox: Option<String>,
    #[serde(default)]
    pub layers: Option<String>,
    /// A client's id, or `none` for the workspace's own places.
    #[serde(default)]
    pub client: Option<String>,
}

/// The layers a map asked for by name.
#[derive(Debug, Default, PartialEq, Eq)]
struct Layers {
    sites: bool,
    locations: bool,
    jobs: bool,
    suggested: bool,
}

/// `sites,locations,jobs,suggested` as the layers a map asked for; `None`
/// for a name that isn't one.
fn parse_layers(s: &str) -> Option<Layers> {
    let mut layers = Layers::default();
    for layer in s.split(',').map(str::trim).filter(|l| !l.is_empty()) {
        match layer {
            "sites" => layers.sites = true,
            "locations" => layers.locations = true,
            "jobs" => layers.jobs = true,
            "suggested" => layers.suggested = true,
            _ => return None,
        }
    }
    Some(layers)
}

/// Whose own address `auth` may be suggested, by the rule its contact
/// details are read under (`user_contact::guard_contact_access`). An API
/// token's places scope reads none.
fn own_addresses(auth: &AuthContext) -> OwnAddresses {
    if auth.workspace_binding.is_some() {
        OwnAddresses::None
    } else if auth.is_workspace_admin() {
        OwnAddresses::Anyone
    } else {
        OwnAddresses::Requesters
    }
}

/// `GET /api/places/pins`: what a map of the workspace draws. Anyone but
/// staff is answered with every layer empty, as a workspace with no places
/// answers.
pub async fn map_pins(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<PinsQuery>,
) -> HttpResponse {
    let query = query.into_inner();
    let mut filter = PinFilter::default();
    if let Some(b) = query.bbox.as_deref() {
        match parse_bbox(b) {
            Some(bbox) => filter.bbox = Some(bbox),
            None => return errors::bad_request("bbox is west,south,east,north in degrees"),
        }
    }
    if let Some(layers) = query.layers.as_deref() {
        match parse_layers(layers) {
            Some(layers) => {
                filter.sites = layers.sites;
                filter.locations = layers.locations;
                filter.jobs = layers.jobs;
                filter.suggested = layers.suggested.then(|| own_addresses(&auth));
            }
            None => return errors::bad_request("layers are sites, locations, jobs and suggested"),
        }
    }
    match query.client.as_deref().map(str::trim) {
        None | Some("") => {}
        Some("none") => filter.client = Some(None),
        Some(id) => match id.parse::<i32>() {
            Ok(id) => filter.client = Some(Some(id)),
            Err(_) => return errors::bad_request("client is a client's id, or none"),
        },
    }
    let reader = reader(&auth);
    let viewer = VisibilityContext::from_auth(&auth);
    match tc.run(|conn| pins::pins(conn, &reader, &viewer, &filter)) {
        Ok(found) => HttpResponse::Ok().json(found),
        Err(e) => place_error(e.into()),
    }
}

#[derive(Debug, Deserialize)]
pub struct NearbyQuery {
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `GET /api/places/nearby`: the places nearest a point. Anyone but staff
/// is answered with none.
pub async fn nearby(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<NearbyQuery>,
) -> HttpResponse {
    let NearbyQuery { lat, lon, limit } = query.into_inner();
    if let Err(e) = crate::repository::places::check_point(lat, lon) {
        return place_error(e);
    }
    let reader = reader(&auth);
    let viewer = VisibilityContext::from_auth(&auth);
    let point = Point {
        latitude: lat,
        longitude: lon,
    };
    match tc.run(|conn| pins::nearby(conn, &reader, &viewer, point, limit)) {
        Ok(found) => HttpResponse::Ok().json(found),
        Err(e) => place_error(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_are_named_and_an_unknown_one_is_refused() {
        let none = Layers::default;
        assert_eq!(
            parse_layers("sites,jobs"),
            Some(Layers {
                sites: true,
                jobs: true,
                ..none()
            })
        );
        assert_eq!(
            parse_layers(" locations ,suggested"),
            Some(Layers {
                locations: true,
                suggested: true,
                ..none()
            })
        );
        assert_eq!(parse_layers(""), Some(none()));
        assert_eq!(parse_layers("sites,people"), None);
    }

    #[test]
    fn a_bounding_box_reads_four_edges_in_range() {
        assert_eq!(
            parse_bbox("144.9,-37.9,145.1,-37.7"),
            Some(BoundingBox {
                west: 144.9,
                south: -37.9,
                east: 145.1,
                north: -37.7
            })
        );
        // Across the antimeridian.
        assert!(parse_bbox("170,-50,-170,-30").is_some());
        assert_eq!(parse_bbox("1,2,3"), None);
        assert_eq!(parse_bbox("0,10,1,5"), None, "south above north");
        assert_eq!(parse_bbox("0,0,200,1"), None);
        assert_eq!(parse_bbox("a,b,c,d"), None);
    }

    #[test]
    fn a_cursor_round_trips_and_garbage_is_refused() {
        let cursor = SiteCursor {
            name: "head office".into(),
            id: 12,
        };
        let encoded = encode_cursor(&cursor).expect("encoded");
        assert_eq!(decode_cursor(&encoded), Some(cursor));
        assert_eq!(decode_cursor("not base64!!"), None);
        assert_eq!(decode_cursor("aGVsbG8"), None);
    }
}
