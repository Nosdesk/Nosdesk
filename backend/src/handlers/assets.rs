use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::utils;
use actix_web::{http::header, web, HttpResponse, Responder};
use diesel::result::Error;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{debug, error, warn};
use uuid::Uuid;

use crate::models::{Asset, AssetGroupRef, AssetUpdate, Group, NewAsset, User};
use crate::repository;
use crate::repository::groups as groups_repo;
use crate::repository::places::PlaceReader;
use crate::services::assets::projection::{self, VisibleAttributes};
use crate::services::assets::{
    model_stamp, purchase_cost, validate_for_kind, AssetValidationError, SYNC_OWNED_ATTRIBUTE_KEYS,
};
use crate::services::imports::assets::{
    self as imports_assets, build_history_rows, write_assets_csv, write_history_csv,
};
use crate::services::search::indexing_tasks;
use crate::services::search::SearchService;

/// Which assets `auth` gets (`repository::assets::asset_sight`): staff every
/// one; a requester every one, their client's, or none, as the workspace
/// shows requesters (`site_settings.requester_asset_visibility`). A failed
/// read gets none. Hidden reads as absent: a list leaves the asset out, and
/// a route for one asset answers 404.
pub(crate) fn asset_sight_for(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
) -> repository::assets::AssetSight {
    repository::assets::asset_sight(conn, &PlaceReader::from_auth(auth)).unwrap_or_else(|e| {
        error!(error = ?e, "asset visibility unreadable; showing no asset");
        repository::assets::AssetSight::none()
    })
}

/// [`Error::NotFound`] when `auth` gets no asset at all, for a route about
/// assets in general (the status picker), so its not-found arm answers.
pub(crate) fn require_any_asset_visible(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
) -> Result<(), Error> {
    if asset_sight_for(conn, auth).sees_none() {
        Err(Error::NotFound)
    } else {
        Ok(())
    }
}

/// [`Error::NotFound`] when `auth` doesn't get asset `asset_id`, for a route
/// about one asset, so its existing not-found arm answers.
pub(crate) fn require_asset_visible(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
    asset_id: i32,
) -> Result<(), Error> {
    if asset_sight_for(conn, auth).sees_asset(conn, asset_id)? {
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// Blank the staff-only fields (notes, and each attribute the asset's kind
/// marks `staffOnly` or no longer declares) of raw asset rows for anyone but staff, by the same rule as
/// `assets_for_viewer`. For responses that embed [`Asset`] rows: a ticket, a
/// group, a profile, the export.
pub(crate) fn strip_staff_asset_fields<'a>(
    conn: &mut crate::db::DbConnection,
    assets: impl IntoIterator<Item = &'a mut Asset>,
    auth: &AuthContext,
) {
    if auth.can_handle_tickets() {
        return;
    }
    let keys = VisibleAttributes::for_reader(conn, &PlaceReader::from_auth(auth));
    strip_staff_asset_rows(assets, auth, &keys);
}

/// [`strip_staff_asset_fields`] with what the viewer gets already read.
fn strip_staff_asset_rows<'a>(
    assets: impl IntoIterator<Item = &'a mut Asset>,
    auth: &AuthContext,
    keys: &VisibleAttributes,
) {
    if auth.can_handle_tickets() {
        return;
    }
    for asset in assets {
        asset.notes = None;
        projection::row_for_viewer(asset, keys);
    }
}

/// The attributes `auth` gets: every one for staff, for anyone else those
/// their asset's kind declares and doesn't mark staff only.
fn visible_attributes(tc: &mut TenantConn, auth: &AuthContext) -> VisibleAttributes {
    if auth.can_handle_tickets() {
        return VisibleAttributes::everything();
    }
    let reader = PlaceReader::from_auth(auth);
    tc.run(|conn| Ok::<_, Error>(VisibleAttributes::for_reader(conn, &reader)))
        .unwrap_or_else(|_| VisibleAttributes::nothing())
}

/// The people `auth` may know of (`directory::roster`): everyone for staff.
/// A failed read knows of no one but the caller.
fn known_people(tc: &mut TenantConn, auth: &AuthContext) -> crate::repository::directory::Roster {
    use crate::repository::directory::{self, Roster};
    if auth.can_handle_tickets() {
        return Roster::Everyone;
    }
    let viewer = crate::repository::ticket_visibility::VisibilityContext::from_auth(auth);
    let Some(workspace_id) = tc.workspace_id() else {
        return Roster::Only([auth.user_uuid].into_iter().collect());
    };
    tc.run(|conn| directory::roster(conn, workspace_id, &viewer))
        .unwrap_or_else(|e| {
            error!(error = ?e, "assets: the people a requester may know of couldn't be read");
            Roster::Only([auth.user_uuid].into_iter().collect())
        })
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/assets", web::get().to(crate::handlers::get_all_devices))
        .route(
            "/assets/paginated",
            web::get().to(crate::handlers::get_paginated_devices),
        )
        .route(
            "/assets/paginated/excluding",
            web::get().to(crate::handlers::get_paginated_devices_excluding),
        )
        .route(
            "/assets/bulk",
            web::post().to(crate::handlers::bulk_devices),
        )
        .route(
            "/assets/calendar-overlay",
            web::get().to(crate::handlers::assets::calendar_overlay),
        )
        .route(
            "/assets/export",
            web::get().to(crate::handlers::export_assets),
        )
        .route(
            "/assets/locations",
            web::get().to(crate::handlers::get_asset_locations),
        )
        .route(
            "/assets/itad-vendors",
            web::get().to(crate::handlers::asset_lifecycle::list_itad_vendors),
        )
        .route(
            "/assets/statuses",
            web::get().to(crate::handlers::asset_lifecycle::list_statuses),
        )
        // Asset records and their types. Literal segments; the numeric
        // `{id:\d+}` routes below can't absorb them.
        .route(
            "/assets/record-types",
            web::get().to(crate::handlers::asset_record_types::list_for_picker),
        )
        .route(
            "/assets/record-types/catalogue",
            web::get().to(crate::handlers::asset_record_types::catalogue),
        )
        .route(
            "/assets/record-types/catalogue/{slug}",
            web::post().to(crate::handlers::asset_record_types::add_from_catalogue),
        )
        .route(
            "/assets/record-vendors",
            web::get().to(crate::handlers::asset_records::vendors),
        )
        // Records across every asset: the Records tab.
        .route(
            "/assets/records",
            web::get().to(crate::handlers::asset_record_list::list),
        )
        .route(
            "/assets/records/facets",
            web::get().to(crate::handlers::asset_record_list::facets),
        )
        .route(
            "/assets/records/export",
            web::get().to(crate::handlers::asset_record_list::export),
        )
        // Move several assets at once. Literal, so `{id:\d+}` can't take it.
        .route(
            "/assets/moves",
            web::post().to(crate::handlers::asset_places::bulk),
        )
        // Stand-ins: the swap history and a span's end. Literal, so
        // `{id:\d+}` can't take them.
        .route(
            "/assets/standins",
            web::get().to(crate::handlers::asset_standins::list),
        )
        .route(
            "/assets/standins/{sid:\\d+}/end",
            web::post().to(crate::handlers::asset_standins::end),
        )
        .route(
            "/assets/grouping-dataset",
            web::get().to(crate::handlers::assets::asset_grouping_dataset),
        )
        .route(
            "/assets/rollouts",
            web::post().to(crate::handlers::assets::create_rollout),
        )
        // Read-only kind registry for the asset create/edit
        // pickers. Technician-gated (matches asset create);
        // admin CRUD lives under /admin/asset-kinds.
        .route(
            "/asset-kinds",
            web::get().to(crate::handlers::asset_kinds::list_for_picker),
        )
        // Asset model catalog (manufacturers + models). Technician-gated CRUD.
        .route(
            "/manufacturers",
            web::get().to(crate::handlers::manufacturers::list),
        )
        .route(
            "/manufacturers",
            web::post().to(crate::handlers::manufacturers::create),
        )
        .route(
            "/manufacturers/{id:\\d+}",
            web::get().to(crate::handlers::manufacturers::get),
        )
        .route(
            "/manufacturers/{id:\\d+}",
            web::put().to(crate::handlers::manufacturers::update),
        )
        .route(
            "/manufacturers/{id:\\d+}",
            web::delete().to(crate::handlers::manufacturers::delete),
        )
        .route(
            "/asset-models",
            web::get().to(crate::handlers::asset_models::list),
        )
        .route(
            "/asset-models",
            web::post().to(crate::handlers::asset_models::create),
        )
        .route(
            "/asset-models/{id:\\d+}",
            web::get().to(crate::handlers::asset_models::get),
        )
        .route(
            "/asset-models/{id:\\d+}",
            web::put().to(crate::handlers::asset_models::update),
        )
        .route(
            "/asset-models/{id:\\d+}",
            web::delete().to(crate::handlers::asset_models::delete),
        )
        // Native asset groups: picker/list is agent-tier, CRUD is
        // admin-only (see crate::handlers::asset_groups).
        .route(
            "/asset-groups",
            web::get().to(crate::handlers::asset_groups::list_groups),
        )
        .route(
            "/asset-groups",
            web::post().to(crate::handlers::asset_groups::create_group),
        )
        .route(
            "/asset-groups/{id:\\d+}",
            web::put().to(crate::handlers::asset_groups::update_group),
        )
        .route(
            "/asset-groups/{id:\\d+}/archive",
            web::post().to(crate::handlers::asset_groups::archive_group),
        )
        .route(
            "/asset-groups/{id:\\d+}/restore",
            web::post().to(crate::handlers::asset_groups::restore_group),
        )
        .route("/assets", web::post().to(crate::handlers::create_device))
        .route(
            "/assets/empty",
            web::post().to(crate::handlers::create_empty_device),
        )
        .route(
            "/assets/{id:\\d+}/model",
            web::post().to(crate::handlers::set_asset_model),
        )
        .route(
            "/assets/{id:\\d+}/model",
            web::delete().to(crate::handlers::clear_asset_model),
        )
        .route(
            "/assets/{id:\\d+}",
            web::get().to(crate::handlers::get_device_by_id),
        )
        .route(
            "/assets/{id:\\d+}",
            web::put().to(crate::handlers::update_device),
        )
        .route(
            "/assets/{id:\\d+}",
            web::delete().to(crate::handlers::delete_device),
        )
        .route(
            "/assets/{id:\\d+}/unmanage",
            web::post().to(crate::handlers::unmanage_device),
        )
        .route(
            "/assets/{id:\\d+}/lifecycle",
            web::get().to(crate::handlers::asset_lifecycle::list_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/lifecycle",
            web::post().to(crate::handlers::asset_lifecycle::create_transition),
        )
        .route(
            "/assets/{id:\\d+}/disposal",
            web::get().to(crate::handlers::asset_lifecycle::get_disposal),
        )
        .route(
            "/assets/{id:\\d+}/record-card",
            web::get().to(crate::handlers::assets::record_card),
        )
        .route(
            "/assets/{id:\\d+}/loans",
            web::get().to(crate::handlers::asset_loans::list_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/loans",
            web::post().to(crate::handlers::asset_loans::issue),
        )
        .route(
            "/assets/{id:\\d+}/loans/{loan_id:\\d+}",
            web::patch().to(crate::handlers::asset_loans::edit),
        )
        .route(
            "/assets/{id:\\d+}/loans/{loan_id:\\d+}/return",
            web::post().to(crate::handlers::asset_loans::return_loan),
        )
        .route(
            "/assets/{id:\\d+}/records",
            web::get().to(crate::handlers::asset_records::list_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/records",
            web::post().to(crate::handlers::asset_records::create),
        )
        // The literal before `{record_id}`, which only takes digits anyway.
        .route(
            "/assets/{id:\\d+}/records/summary",
            web::get().to(crate::handlers::asset_records::summary),
        )
        .route(
            "/assets/{id:\\d+}/records/{record_id:\\d+}",
            web::get().to(crate::handlers::asset_records::get),
        )
        .route(
            "/assets/{id:\\d+}/records/{record_id:\\d+}",
            web::patch().to(crate::handlers::asset_records::update),
        )
        .route(
            "/assets/{id:\\d+}/records/{record_id:\\d+}",
            web::delete().to(crate::handlers::asset_records::delete),
        )
        .route(
            "/assets/{id:\\d+}/records/{record_id:\\d+}/media",
            web::put().to(crate::handlers::asset_records::set_media),
        )
        .route(
            "/assets/{id:\\d+}/records/{record_id:\\d+}/replacement",
            web::post().to(crate::handlers::asset_replacement::carry_over),
        )
        .route(
            "/assets/{id:\\d+}/place",
            web::get().to(crate::handlers::asset_places::place),
        )
        .route(
            "/assets/{id:\\d+}/moves",
            web::get().to(crate::handlers::asset_places::list),
        )
        .route(
            "/assets/{id:\\d+}/moves",
            web::post().to(crate::handlers::asset_places::create),
        )
        .route(
            "/assets/{id:\\d+}/standins",
            web::post().to(crate::handlers::asset_standins::start),
        )
        .route(
            "/assets/{id:\\d+}/timeline",
            web::get().to(crate::handlers::asset_timeline::list_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/media",
            web::get().to(crate::handlers::asset_media::list_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/media",
            web::post().to(crate::handlers::asset_media::upload_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/media/{media_id}",
            web::put().to(crate::handlers::asset_media::update_media),
        )
        .route(
            "/assets/{id:\\d+}/media/{media_id}",
            web::delete().to(crate::handlers::asset_media::delete_media),
        )
        .route(
            "/assets/{id:\\d+}/usage",
            web::post().to(crate::handlers::asset_usage::record),
        )
        .route(
            "/assets/{id:\\d+}/usage",
            web::get().to(crate::handlers::asset_usage::list_for_asset),
        )
        .route(
            "/assets/{id:\\d+}/audit",
            web::post().to(crate::handlers::asset_audits::record),
        )
        .route(
            "/assets/{id:\\d+}/audits",
            web::get().to(crate::handlers::asset_audits::list_for_asset),
        )
        // Native asset-group membership, assigned from the asset side.
        .route(
            "/assets/{id:\\d+}/groups",
            web::put().to(crate::handlers::asset_groups::set_asset_groups),
        )
        .route(
            "/users/{uuid}/assets",
            web::get().to(crate::handlers::get_user_devices),
        );
}

/// Map an `AssetValidationError` to a JSON HTTP response. Bad
/// kind slug or invalid attributes are 422 (the request was
/// well-formed but failed semantic validation); database
/// failures bubble up as 500.
fn asset_validation_response(err: AssetValidationError) -> HttpResponse {
    match err {
        AssetValidationError::UnknownKind(slug) => {
            warn!(kind = %slug, "Asset write rejected: unknown asset kind");
            errors::unprocessable_entity(format!("Unknown asset kind: {slug}"))
        }
        AssetValidationError::Attributes(inner) => {
            warn!(error = %inner, "Asset write rejected: invalid attributes");
            errors::unprocessable_entity(format!("Invalid asset attributes: {inner}"))
        }
        AssetValidationError::Database(e) => {
            error!(error = ?e, "Database error during asset kind validation");
            errors::internal("Failed to validate asset attributes")
        }
    }
}

// Pagination query parameters
#[derive(Deserialize)]
pub struct PaginationParams {
    page: Option<i64>,
    #[serde(rename = "pageSize")]
    page_size: Option<i64>,
    #[serde(rename = "sortField")]
    sort_field: Option<String>,
    #[serde(rename = "sortDirection")]
    sort_direction: Option<String>,
    search: Option<String>,
    /// Comma-separated lifecycle statuses (`in_service`, `in_repair`, …).
    status: Option<String>,
    /// Comma-separated named status ids; a category's default also matches
    /// its plain assets.
    status_id: Option<String>,
    warranty: Option<String>,
    location: Option<String>,
    /// Comma-separated native asset-group ids; matches assets in ANY of them.
    groups: Option<String>,
    /// Comma-separated asset kind slugs; matches assets of ANY of them.
    kind: Option<String>,
    /// Restrict the page to assets whose on-hand quantity is at
    /// or below their `low_stock_threshold`. Accepts the strings
    /// `"true"` / `"1"`; anything else is treated as off so the
    /// param can be omitted without an explicit `false`.
    #[serde(rename = "lowStock")]
    low_stock: Option<String>,
    /// An import job's id: only the assets it created and updated.
    /// Workspace admins only, like the import itself.
    import: Option<String>,
}

/// Query params for `GET /api/assets/export`. Accepts the same
/// filter keys as the paginated list so "export what I am
/// looking at" works without pagination/sort fields.
#[derive(Deserialize)]
pub struct AssetExportQuery {
    format: Option<String>,
    search: Option<String>,
    status: Option<String>,
    status_id: Option<String>,
    warranty: Option<String>,
    location: Option<String>,
    groups: Option<String>,
    #[serde(rename = "lowStock")]
    low_stock: Option<String>,
    /// As on the paginated list.
    import: Option<String>,
    /// `snapshot` (default) exports current-state rows; `history` exports the
    /// lifecycle event log (one row per transition, ticket-correlated);
    /// `records` one row per asset record (staff only); `timeline` one row
    /// per timeline entry; `moves` one row per move between places the
    /// reader may see; `standins` one row per stand-in span, the swap
    /// history (staff only).
    scope: Option<String>,
    /// `records` and `timeline`: records of this type only, by slug or id.
    /// A `records` export of one type has a column per type field.
    record_type: Option<String>,
    /// `timeline`: the sources to list, as the timeline endpoint takes them.
    sources: Option<String>,
    /// `timeline`: entries on or after this day.
    from: Option<chrono::NaiveDate>,
    /// `timeline`: entries on or before this day.
    to: Option<chrono::NaiveDate>,
}

// Paginated response
#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    data: Vec<T>,
    total: i64,
    page: i64,
    #[serde(rename = "pageSize")]
    page_size: i64,
    #[serde(rename = "totalPages")]
    total_pages: i64,
}

#[derive(Debug, Serialize)]
pub struct AssetLocationResponse {
    pub location: String,
    pub asset_count: i64,
}

// Asset response shipped over the REST API. Carries the
// universal columns plus the kind + attributes blob so the
// frontend can render kind-specific fields through the
// DynamicAttributeForm. IT-specific fields like hostname /
// warranty / Microsoft Graph IDs all live inside `attributes`
// after Pass B; no top-level keys for them here.
#[derive(Debug, Serialize)]
pub struct AssetResponse {
    pub id: i32,
    pub name: String,
    pub kind: String,
    pub attributes: serde_json::Value,
    pub serial_number: String,
    pub model: String,
    pub manufacturer: Option<String>,
    pub location: Option<String>,
    /// Staff only: left out for anyone else (see `assets_for_viewer`).
    pub notes: Option<String>,
    pub status: String,
    /// The named status inside `status`; null is the plain category.
    pub status_id: Option<i32>,
    pub primary_user_uuid: Option<String>,
    pub managed_by_user_uuid: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub purchase_date: Option<String>,
    /// What was paid, `{ amount, currency, amount_minor }`; on a
    /// stock-tracked asset the cost of one unit. Staff only: left out for
    /// anyone else (see `assets_for_viewer`).
    pub purchase_cost: Option<serde_json::Value>,
    pub asset_tag: Option<String>,
    pub quantity: Option<String>,
    pub unit: Option<String>,
    pub external_sync_source: Option<String>,
    pub low_stock_threshold: Option<String>,
    pub primary_user: Option<UserInfo>,
    /// Directory-group memberships (Intune/Entra-synced or manual).
    pub groups: Vec<GroupInfo>,
    /// Native asset groups this asset belongs to. Populated by the list and
    /// detail paths; empty elsewhere (callers that don't enrich).
    pub asset_groups: Vec<AssetGroupRef>,
    pub is_editable: bool,
    /// Linked catalog model, or null for a model-less asset.
    pub model_id: Option<i32>,
    /// Where it is and usually lives: a site and a location inside it. Null
    /// for a reader who can't see the site, who then gets no `location`
    /// text either (see `assets_for_viewer`).
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
    pub home_site_id: Option<i32>,
    pub home_location_id: Option<i32>,
    /// Whose equipment it is: a client. Null for a reader who isn't staff
    /// unless they see the site it stands at.
    pub client_id: Option<i32>,
}

/// A row of the paginated list: the asset, its open loan and its newest
/// lifecycle event. Both keys are always present, null when there is none.
#[derive(Debug, Serialize)]
pub struct AssetListItem {
    #[serde(flatten)]
    pub asset: AssetResponse,
    pub current_loan: Option<crate::models::AssetCurrentLoan>,
    pub latest_lifecycle: Option<crate::models::AssetLatestLifecycle>,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub uuid: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub avatar_url: Option<String>,
    pub avatar_thumb: Option<String>,
    /// Set when the person was erased (`name` is then empty).
    pub erased_at: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Serialize)]
pub struct GroupInfo {
    pub id: i32,
    pub uuid: String,
    pub name: String,
    pub color: Option<String>,
}

impl From<Group> for GroupInfo {
    fn from(group: Group) -> Self {
        Self {
            id: group.id,
            uuid: utils::uuid_to_string(&group.uuid),
            name: group.name,
            color: group.color,
        }
    }
}

impl AssetResponse {
    /// Pure assembly from an already-resolved `primary_user` (no DB access).
    /// Batched callers (`devices_to_responses`) build the `UserInfo` from
    /// per-page lookup maps; the single-device `from_device_and_user`
    /// wrapper resolves one user's role + email inline.
    fn from_device_and_parts(
        device: Asset,
        primary_user: Option<UserInfo>,
        groups: Vec<Group>,
    ) -> Self {
        // Editable when the row isn't owned by an external sync.
        // Pass B replaced the column-existence predicate with a
        // dedicated `external_sync_source` column so the answer
        // doesn't depend on a particular Microsoft Graph field.
        let is_editable = device.external_sync_source.is_none();
        let model_id = device.model_id;
        let purchase_cost = purchase_cost::of_asset(&device).map(|c| c.to_json());

        Self {
            id: device.id,
            name: device.name,
            kind: device.kind,
            attributes: device.attributes,
            serial_number: device.serial_number.unwrap_or_default(),
            model: device.model.unwrap_or_default(),
            manufacturer: device.manufacturer,
            location: device.location,
            notes: device.notes,
            status: device.status,
            status_id: device.status_id,
            primary_user_uuid: device
                .primary_user_uuid
                .map(|uuid| utils::uuid_to_string(&uuid)),
            managed_by_user_uuid: device
                .managed_by_user_uuid
                .map(|uuid| utils::uuid_to_string(&uuid)),
            created_at: device
                .created_at
                .format("%Y-%m-%dT%H:%M:%S%.3fZ")
                .to_string(),
            updated_at: device
                .updated_at
                .format("%Y-%m-%dT%H:%M:%S%.3fZ")
                .to_string(),
            purchase_date: device
                .purchase_date
                .map(|d| d.format("%Y-%m-%d").to_string()),
            purchase_cost,
            asset_tag: device.asset_tag,
            quantity: device.quantity.as_ref().map(|q| q.to_string()),
            unit: device.unit,
            external_sync_source: device.external_sync_source,
            low_stock_threshold: device.low_stock_threshold.as_ref().map(|q| q.to_string()),
            is_editable,
            model_id,
            site_id: device.site_id,
            location_id: device.location_id,
            home_site_id: device.home_site_id,
            home_location_id: device.home_location_id,
            client_id: device.client_id,
            primary_user,
            groups: groups.into_iter().map(GroupInfo::from).collect(),
            // Enriched by the list / detail callers; empty by default.
            asset_groups: Vec::new(),
        }
    }

    /// Single-device convenience: resolve the one user's role + primary
    /// email inline. Loops should use `devices_to_responses`, which batches
    /// those lookups across the whole page.
    pub fn from_device_and_user(
        device: Asset,
        user: Option<User>,
        groups: Vec<Group>,
        conn: &mut crate::db::DbConnection,
    ) -> Self {
        let primary_user = user.map(|u| resolve_asset_user(&u, conn));
        Self::from_device_and_parts(device, primary_user, groups)
    }
}

// Build the embedded primary-user view from a user row and its already
// resolved workspace role + primary email. No DB access.
fn asset_user_info(u: &User, role: String, email: String) -> UserInfo {
    UserInfo {
        uuid: utils::uuid_to_string(&u.uuid),
        name: u.name.clone(),
        email,
        role,
        avatar_url: u.avatar_url.clone(),
        avatar_thumb: u.avatar_thumb.clone(),
        erased_at: u.erased_at,
    }
}

// Resolve one user's workspace role + primary email (two per-user queries).
// Batched list assembly uses `workspace_roles_batch` / `get_primary_emails_batch`
// instead; this is only for the single-device path.
fn resolve_asset_user(u: &User, conn: &mut crate::db::DbConnection) -> UserInfo {
    let role = repository::user_helpers::workspace_role(conn, u.uuid)
        .map(|r| r.as_str().to_string())
        .unwrap_or_else(|| crate::models::WorkspaceRole::Member.as_str().to_string());
    let email = crate::repository::addresses::mail_address_here(conn, u.uuid)
        .ok()
        .flatten()
        .unwrap_or_else(|| u.name.clone());
    asset_user_info(u, role, email)
}

/// Assets as `auth` may see them. Staff get them whole. Anyone else gets no
/// notes, none of the attributes `keys` keeps back (`staff_only_keys`), and no
/// place of a site they can't see (nor the text of an asset at one).
/// The people an asset names reach them only when `known` holds them
/// (`directory::roster`): the embedded primary user then goes through
/// `sync::user_projection`, as the user routes do (of someone else, the name
/// and avatar), and an open loan keeps its borrower's name. Anyone else
/// stays a key (`primary_user_uuid`, `borrower_user_uuid`) with no name.
/// `body` is one asset, a list of them, or a page (`data`).
fn assets_for_viewer(
    body: impl Serialize,
    auth: &AuthContext,
    keys: &VisibleAttributes,
    known: &crate::repository::directory::Roster,
) -> serde_json::Value {
    let mut body = serde_json::to_value(body).unwrap_or(serde_json::Value::Null);
    if auth.can_handle_tickets() {
        return body;
    }
    let viewer = crate::sync::user_projection::Viewer {
        uuid: auth.user_uuid,
        is_staff: false,
    };
    let assets: Vec<&mut serde_json::Value> =
        if body.get("data").is_some_and(serde_json::Value::is_array) {
            body["data"].as_array_mut().into_iter().flatten().collect()
        } else if body.is_array() {
            body.as_array_mut().into_iter().flatten().collect()
        } else {
            vec![&mut body]
        };
    for asset in assets {
        if let Some(fields) = asset.as_object_mut() {
            fields.remove("notes");
        }
        projection::for_viewer(asset, keys);
        let admitted = |value: &serde_json::Value| {
            value
                .as_str()
                .and_then(|u| Uuid::parse_str(u).ok())
                .is_some_and(|u| known.admits(&u))
        };
        if let Some(user) = asset.get_mut("primary_user") {
            if admitted(&user["uuid"]) {
                crate::sync::user_projection::value_for_viewer(user, viewer);
            } else {
                *user = serde_json::Value::Null;
            }
        }
        if let Some(loan) = asset.get_mut("current_loan").filter(|l| l.is_object()) {
            if !admitted(&loan["borrower_user_uuid"]) {
                loan["borrower_name"] = serde_json::Value::Null;
            }
        }
    }
    body
}

// Helper function to get user by UUID
fn get_user_by_uuid(conn: &mut crate::db::DbConnection, uuid: &Uuid) -> Option<User> {
    use crate::repository;
    repository::get_user_by_uuid(uuid, conn).ok()
}

// Convert a page of devices to responses, batching every per-device lookup
// (native groups, directory groups, primary user, workspace role, primary
// email) into one query each rather than issuing them per row.
fn devices_to_responses(
    conn: &mut crate::db::DbConnection,
    devices: Vec<Asset>,
) -> Vec<AssetResponse> {
    let ids: Vec<i32> = devices.iter().map(|d| d.id).collect();
    let mut native_groups =
        crate::repository::asset_groups::group_refs_for_assets(conn, &ids).unwrap_or_default();
    let mut directory_groups = groups_repo::get_groups_for_devices(conn, &ids).unwrap_or_default();

    let user_uuids: Vec<Uuid> = devices.iter().filter_map(|d| d.primary_user_uuid).collect();
    let user_map = crate::repository::users::get_user_map_by_uuids_with_persona(&user_uuids, conn)
        .unwrap_or_default();
    let role_map = repository::user_helpers::workspace_roles_batch(&user_uuids, conn);
    let email_map =
        crate::repository::addresses::mail_addresses_here(conn, &user_uuids).unwrap_or_default();

    devices
        .into_iter()
        .map(|device| {
            let groups = directory_groups.remove(&device.id).unwrap_or_default();
            let asset_groups = native_groups.remove(&device.id).unwrap_or_default();
            let primary_user = device
                .primary_user_uuid
                .and_then(|uuid| user_map.get(&uuid))
                .map(|u| {
                    let role = role_map
                        .get(&u.uuid)
                        .map(|r| r.as_str().to_string())
                        .unwrap_or_else(|| {
                            crate::models::WorkspaceRole::Member.as_str().to_string()
                        });
                    let email = email_map
                        .get(&u.uuid)
                        .cloned()
                        .unwrap_or_else(|| u.name.clone());
                    asset_user_info(u, role, email)
                });
            let mut resp = AssetResponse::from_device_and_parts(device, primary_user, groups);
            resp.asset_groups = asset_groups;
            resp
        })
        .collect()
}

/// Calendar overlay query: a date window the caller is rendering.
#[derive(Debug, Deserialize)]
pub struct CalendarOverlayParams {
    /// ISO date or datetime, inclusive. Treated as the lower bound
    /// of the visible calendar window.
    pub start: String,
    /// ISO date or datetime, inclusive. Upper bound.
    pub end: String,
}

/// One overlay entry for the calendar. Today only carries warranty
/// expiries; OS support cutoffs and scheduled maintenance get
/// their own `kind` variants once those data sources land.
#[derive(Debug, Serialize)]
pub struct CalendarOverlayEntry {
    pub kind: &'static str,
    pub date: String,
    pub device_id: i32,
    pub device_name: String,
    pub label: String,
}

/// `GET /api/devices/calendar-overlay?start=YYYY-MM-DD&end=YYYY-MM-DD`
///
/// Returns warranty-expiry overlays for the given window. The
/// calendar view fetches one window per visible month and renders
/// each entry as a badge in the day cell so device events are
/// visible alongside ticket due dates.
pub async fn calendar_overlay(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<CalendarOverlayParams>,
) -> impl Responder {
    use chrono::NaiveDate;

    let parse = |s: &str| -> Option<NaiveDate> {
        // Accept YYYY-MM-DD or full RFC3339 (drop the time part).
        if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
            return Some(d);
        }
        s.split('T')
            .next()
            .and_then(|head| NaiveDate::parse_from_str(head, "%Y-%m-%d").ok())
    };
    let start = match parse(&query.start) {
        Some(d) => d,
        None => return errors::bad_request("start must be an ISO date"),
    };
    let end = match parse(&query.end) {
        Some(d) => d,
        None => return errors::bad_request("end must be an ISO date"),
    };
    if end < start {
        return errors::bad_request("end must be on or after start");
    }

    // warranty_end_date moved into the attributes JSONB in
    // Pass B; the calendar overlay reads it via JSON path and
    // ::date-casts so the start/end window comparison stays in
    // SQL. NULLIF guards the empty-string case (jsonb_strip_nulls
    // would normally remove the key, but a hand-written row
    // could leave one in).
    #[derive(diesel::QueryableByName)]
    struct WarrantyOverlayRow {
        #[diesel(sql_type = diesel::sql_types::Int4)]
        id: i32,
        #[diesel(sql_type = diesel::sql_types::Text)]
        name: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        kind: String,
        #[diesel(sql_type = diesel::sql_types::Date)]
        warranty_end_date: NaiveDate,
        #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Int4>)]
        client_id: Option<i32>,
    }
    let rows: Result<Vec<WarrantyOverlayRow>, Error> = tc.run(|conn| {
        use diesel::RunQueryDsl;
        let sight = asset_sight_for(conn, &auth);
        if sight.sees_none() {
            return Ok(Vec::new());
        }
        let mut rows: Vec<WarrantyOverlayRow> = diesel::sql_query(
            "SELECT id, name, kind, NULLIF(attributes->>'warranty_end_date','')::date AS warranty_end_date, client_id \
             FROM assets \
             WHERE NULLIF(attributes->>'warranty_end_date','')::date BETWEEN $1 AND $2",
        )
        .bind::<diesel::sql_types::Date, _>(start)
        .bind::<diesel::sql_types::Date, _>(end)
        .load(conn)?;
        sight.retain(&mut rows, |row| row.client_id);
        Ok(rows)
    });
    // The date is an attribute: only where the viewer's kind shows it.
    let visible = visible_attributes(&mut tc, &auth);

    match rows {
        Ok(rows) => {
            let entries: Vec<CalendarOverlayEntry> = rows
                .into_iter()
                .filter(|row| visible.shows(&row.kind, "warranty_end_date"))
                .map(|row| CalendarOverlayEntry {
                    kind: "warranty_expiry",
                    date: row.warranty_end_date.format("%Y-%m-%d").to_string(),
                    device_id: row.id,
                    device_name: row.name.clone(),
                    label: format!("Warranty ends: {}", row.name),
                })
                .collect();
            HttpResponse::Ok().json(entries)
        }
        Err(e) => {
            error!(error = ?e, "Database error loading calendar overlays");
            errors::internal("Failed to load calendar overlays")
        }
    }
}

use crate::services::assets::bucketing::{classify_os, classify_warranty_window};

/// A full asset row augmented with the server-derived planning buckets.
/// Flattens `AssetResponse` so the inventory list renders the same
/// columns it always does, and adds `os_family` / `warranty_window` so
/// the client groups by a stable key rather than re-deriving the OS /
/// warranty heuristics. Compliance grouping reads
/// `attributes.compliance_state` directly (already a categorical value),
/// so it needs no derived field.
#[derive(Debug, Serialize)]
pub struct AssetGroupingRow {
    #[serde(flatten)]
    pub asset: AssetResponse,
    /// 'windows' | 'macos' | 'linux' | 'ios' | 'android' | 'other'.
    pub os_family: &'static str,
    /// 'expired' | 'expiring_30d' | 'expiring_90d' | 'active' | 'unknown'.
    pub warranty_window: &'static str,
}

/// `GET /api/assets/grouping-dataset` — the complete set of assets
/// matching the current inventory list filters, each tagged with the
/// derived planning buckets. The inventory list switches to this source
/// when a planning axis (OS family / warranty window / compliance) is
/// active so group counts and "select all in a bucket" are fleet-true
/// rather than reflecting only the rows scrolled into view. Same filter
/// keys as the paginated list; RLS scopes rows to the workspace.
pub async fn asset_grouping_dataset(
    mut tc: TenantConn,
    query: web::Query<AssetExportQuery>,
    auth: AuthContext,
) -> impl Responder {
    use crate::services::assets::it_attrs;

    if !auth.can_handle_tickets() {
        return errors::forbidden("Forbidden: technicians and administrators only");
    }

    let import = match import_param(query.import.as_deref(), &auth) {
        Ok(v) => v,
        Err(e) => return e.response(),
    };

    let result = tc.run(move |conn| {
        let ids = match import {
            Some(job) => Some(import_asset_ids(conn, job)?),
            None => None,
        };
        let filters = repository::assets::AssetListFilters {
            search: query.search.as_deref(),
            warranty: query.warranty.as_deref(),
            location: query.location.as_deref(),
            status: query.status.as_deref(),
            status_id: query.status_id.as_deref(),
            groups: query.groups.as_deref(),
            low_stock_only: matches!(query.low_stock.as_deref(), Some("true") | Some("1")),
            ids: ids.as_deref(),
            // Staff only.
            visible: None,
        };
        let devices = repository::assets::list_for_export(conn, filters)?;
        let today = chrono::Utc::now().date_naive();
        // Build the responses in one batched pass, then derive the grouping
        // buckets from each response's retained `attributes`.
        let rows: Vec<AssetGroupingRow> = devices_to_responses(conn, devices)
            .into_iter()
            .map(|asset| {
                let os_family = classify_os(it_attrs::operating_system(&asset.attributes));
                let warranty_window =
                    classify_warranty_window(it_attrs::warranty_end_date(&asset.attributes), today);
                AssetGroupingRow {
                    asset,
                    os_family,
                    warranty_window,
                }
            })
            .collect();
        Ok::<_, Error>(rows)
    });

    match result {
        Ok(rows) => HttpResponse::Ok().json(rows),
        Err(e) => {
            error!(error = ?e, "asset grouping dataset load failed");
            errors::internal("Failed to load assets")
        }
    }
}

/// Request body for `POST /api/assets/rollouts`. Mints a rollout project
/// and one ticket per selected device, each ticket linked to its asset.
#[derive(Debug, Deserialize)]
pub struct CreateRolloutBody {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Initial workflow state every rollout ticket starts in.
    pub workflow_state_id: i32,
    #[serde(default)]
    pub priority: Option<crate::models::TicketPriority>,
    /// Exact device ids to roll out. The client selects these from the
    /// complete grouping dataset, so the set is authoritative.
    pub asset_ids: Vec<i32>,
}

#[derive(Debug, Serialize)]
pub struct CreateRolloutResponse {
    pub project_id: i32,
    pub ticket_count: usize,
}

/// `POST /api/assets/rollouts` — the planner-to-projects handoff. Creates
/// a project, then for every selected asset a ticket (linked to the
/// project and to the asset) in one transaction, so a partial failure
/// never leaves a half-built rollout. Agent-gated like ticket creation.
pub async fn create_rollout(
    mut tc: TenantConn,
    body: web::Json<CreateRolloutBody>,
    auth: AuthContext,
) -> impl Responder {
    use crate::services::assets::rollout::{self, RolloutSpec};

    if !auth.can_handle_tickets() {
        return errors::forbidden("Forbidden: technicians and administrators only");
    }
    let body = body.into_inner();

    let name = body.name.trim().to_string();
    if name.is_empty() || name.len() > 255 {
        return errors::bad_request("name must be 1 to 255 characters");
    }
    if body.asset_ids.is_empty() {
        return errors::bad_request("Select at least one device for the rollout");
    }
    // Bound the batch so a runaway selection can't open thousands of
    // tickets in one synchronous request.
    const MAX_ROLLOUT_DEVICES: usize = 500;
    if body.asset_ids.len() > MAX_ROLLOUT_DEVICES {
        return errors::bad_request(format!(
            "A rollout can cover at most {MAX_ROLLOUT_DEVICES} devices at once"
        ));
    }

    // Dedup while preserving order so a doubled id doesn't double-ticket.
    let mut seen = std::collections::HashSet::new();
    let asset_ids: Vec<i32> = body
        .asset_ids
        .into_iter()
        .filter(|id| seen.insert(*id))
        .collect();

    let spec = RolloutSpec {
        name,
        description: body
            .description
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        workflow_state_id: body.workflow_state_id,
        priority: body.priority.unwrap_or_default(),
        asset_ids,
    };

    let result = tc.run(move |conn| rollout::create_rollout(conn, spec));

    match result {
        Ok(r) => HttpResponse::Created().json(CreateRolloutResponse {
            project_id: r.project_id,
            ticket_count: r.ticket_count,
        }),
        Err(Error::DatabaseError(diesel::result::DatabaseErrorKind::ForeignKeyViolation, _)) => {
            errors::bad_request("Unknown workflow state")
        }
        Err(e) => {
            error!(error = ?e, "rollout creation failed");
            errors::internal("Failed to create rollout")
        }
    }
}

/// Get all devices
pub async fn get_all_devices(mut tc: TenantConn, auth: AuthContext) -> impl Responder {
    let result = tc.run(|conn| {
        let sight = asset_sight_for(conn, &auth);
        if sight.sees_none() {
            return Ok(Vec::new());
        }
        let mut devices = repository::get_all_devices(conn)?;
        sight.retain(&mut devices, |a| a.client_id);
        Ok(devices_to_responses(conn, devices))
    });

    match result {
        Ok(device_responses) => HttpResponse::Ok().json(assets_for_viewer(
            device_responses,
            &auth,
            &visible_attributes(&mut tc, &auth),
            &known_people(&mut tc, &auth),
        )),
        Err(e) => {
            error!(error = ?e, "Database error getting all devices");
            errors::internal("Failed to get devices")
        }
    }
}

/// `GET /api/assets/export` — CSV download of workspace assets.
/// Honors the same filters as the paginated list.
///
/// **Workspace isolation.** Row scoping does NOT come from a
/// handler-level `WorkspaceContext` parameter — it comes from the
/// same path as `get_paginated_devices`: auth middleware pins the
/// request actor to the resolved workspace (`RequestContext.actor
/// .workspace_id`), `TenantConn::run` sets the `app.workspace_id`
/// Postgres GUC inside a transaction, and the `assets_workspace_
/// isolation` RLS policy filters rows. No manual `WHERE workspace_id
/// = …` in the repository; see `list_for_export`'s doc comment.
/// If the actor is not workspace-pinned we fail closed (403) rather
/// than running an unscoped query (RLS would return zero rows, but
/// an explicit gate makes the contract obvious).
///
/// Access: any authenticated workspace member, not technician-
/// gated. Deliberate product choice: assets are workspace-readable
/// (same gate as the list/detail views), and export is a bulk read
/// of data the caller can already page through, so notes are staff
/// only here too. Tighten here only if assets later become
/// role-restricted at the list layer.
pub async fn export_assets(
    mut tc: TenantConn,
    auth: AuthContext,
    req: actix_web::HttpRequest,
    query: web::Query<AssetExportQuery>,
) -> impl Responder {
    let ticket_details = crate::handlers::asset_timeline::reads_tickets(&req);
    let Some(workspace_id) = tc.workspace_id() else {
        return errors::forbidden("Export requires a resolved workspace context for this request");
    };

    let format = query.format.as_deref().unwrap_or("csv");
    if format != "csv" && format != "json" {
        return errors::bad_request("format must be csv or json");
    }
    let scope = match query.scope.as_deref() {
        Some("history") => ExportScope::History,
        Some("records") => ExportScope::Records,
        Some("timeline") => ExportScope::Timeline,
        Some("moves") => ExportScope::Moves,
        Some("standins") => ExportScope::Standins,
        _ => ExportScope::Snapshot,
    };
    let mut sources = match crate::handlers::asset_timeline::parse_sources(query.sources.as_deref())
    {
        Ok(s) => s,
        Err(message) => return errors::bad_request(message),
    };
    // Field changes are the audit log's: the export carries them only when
    // `sources` names them.
    if query.sources.as_deref().is_none_or(|s| s.trim().is_empty()) {
        sources.remove(&repository::asset_timeline::Source::Field);
    }
    let reads_audit = crate::handlers::asset_timeline::reads_audit(&req);
    if let Err(message) = crate::handlers::asset_timeline::check_window(query.from, query.to) {
        return errors::bad_request(message);
    }

    let import = match import_param(query.import.as_deref(), &auth) {
        Ok(v) => v,
        Err(e) => return e.response(),
    };
    let visible = visible_attributes(&mut tc, &auth);

    let export_result = tc.run(|conn| {
        let ids = match import {
            Some(job) => Some(import_asset_ids(conn, job)?),
            None => None,
        };
        let filters = repository::assets::AssetListFilters {
            search: query.search.as_deref(),
            status: query.status.as_deref(),
            status_id: query.status_id.as_deref(),
            warranty: query.warranty.as_deref(),
            location: query.location.as_deref(),
            groups: query.groups.as_deref(),
            low_stock_only: matches!(query.low_stock.as_deref(), Some("true") | Some("1")),
            ids: ids.as_deref(),
            visible: Some(&visible),
        };
        let sight = asset_sight_for(conn, &auth);
        let mut rows = if sight.sees_none() {
            Vec::new()
        } else {
            repository::assets::list_for_export(conn, filters)?
        };
        sight.retain(&mut rows, |a| a.client_id);
        let ids: Vec<i32> = rows.iter().map(|a| a.id).collect();
        let extra = match scope {
            ExportScope::Snapshot => ExportExtra::None,
            // History exports the lifecycle log for the same filtered assets.
            ExportScope::History => {
                ExportExtra::History(repository::asset_lifecycle::history_for_export(conn, &ids)?)
            }
            ExportScope::Records => {
                records_export(conn, &auth, &ids, query.record_type.as_deref())?
            }
            ExportScope::Moves => {
                let sight = crate::repository::places::access::site_sight(
                    conn,
                    &PlaceReader::from_auth(&auth),
                )?;
                ExportExtra::Moves(crate::repository::asset_places::moves_for_export(
                    conn, &sight, &ids,
                )?)
            }
            // The swap history is staff's: anyone else gets the columns.
            ExportScope::Standins if !auth.can_handle_tickets() => ExportExtra::Standins {
                spans: Vec::new(),
                named: HashMap::new(),
            },
            ExportScope::Standins => {
                let sight = crate::repository::places::access::site_sight(
                    conn,
                    &PlaceReader::from_auth(&auth),
                )?;
                let spans = crate::repository::asset_standins::for_export(conn, &sight, &ids)?;
                let named = crate::repository::asset_standins::named_assets(conn, &spans)?;
                ExportExtra::Standins { spans, named }
            }
            ExportScope::Timeline => {
                // Only staff see records, so only theirs read the type.
                let types = if auth.can_handle_tickets() {
                    crate::handlers::asset_timeline::type_filter(
                        conn,
                        query.record_type.as_deref(),
                    )?
                } else {
                    crate::handlers::asset_timeline::TypeFilter::Any
                };
                let filter = crate::handlers::asset_timeline::filter_for(
                    sources, &types, query.from, query.to,
                );
                // Field changes are the audit log's, as many as were
                // written: past the cap, the export asks for a narrower
                // window rather than reading them all.
                if reads_audit
                    && filter
                        .sources
                        .contains(&repository::asset_timeline::Source::Field)
                {
                    let only_fields = repository::asset_timeline::TimelineFilter {
                        sources: std::collections::HashSet::from([
                            repository::asset_timeline::Source::Field,
                        ]),
                        ..filter.clone()
                    };
                    let viewer = crate::handlers::asset_timeline::viewer(conn, &auth, true)?;
                    let probe = repository::asset_timeline::page(
                        conn,
                        &ids,
                        &viewer,
                        &only_fields,
                        None,
                        Some(FIELD_EXPORT_CAP),
                    )?;
                    if probe.next.is_some() {
                        return Ok((rows, ExportExtra::TooManyFieldChanges, String::new()));
                    }
                }
                let mut entries =
                    timeline_entries(conn, &auth, &ids, &filter, ticket_details, reads_audit)?;
                // By asset, as the records export is, each asset's newest
                // first: a sort that keeps the timeline's order within one.
                entries.sort_by_key(|e| e.key.asset_id);
                ExportExtra::Timeline(entries)
            }
        };
        let slug = repository::workspaces::find_by_id(conn, workspace_id)
            .ok()
            .flatten()
            .map(|w| w.slug)
            .unwrap_or_else(|| "workspace".to_string());
        Ok((rows, extra, slug))
    });

    let (mut rows, mut extra, slug) = match export_result {
        Ok(v) => v,
        Err(e) => {
            error!(error = ?e, "Database error exporting assets");
            return errors::internal("Failed to export assets");
        }
    };
    // The CSV keeps its `notes` column, blank, so a re-import still parses.
    strip_staff_asset_rows(&mut rows, &auth, &visible);
    // History keeps its columns too, blank where the timeline is staff only.
    if let ExportExtra::History(events) = &mut extra {
        crate::handlers::asset_lifecycle::strip_staff_lifecycle_fields(events, &auth);
    }

    if matches!(extra, ExportExtra::TooManyFieldChanges) {
        return errors::bad_request(format!(
            "More than {FIELD_EXPORT_CAP} field changes fall in this export; narrow it with from and to"
        ));
    }
    let kind = match &extra {
        ExportExtra::TooManyFieldChanges => "asset-timeline",
        ExportExtra::None => "assets",
        ExportExtra::History(_) => "asset-history",
        ExportExtra::Records { .. } => "asset-records",
        ExportExtra::Timeline(_) => "asset-timeline",
        ExportExtra::Moves(_) => "asset-moves",
        ExportExtra::Standins { .. } => "asset-standins",
    };
    // The snapshot's `status_label` column and the timeline's status details
    // name each named status.
    let status_labels: HashMap<i32, String> = match &extra {
        ExportExtra::None | ExportExtra::Timeline(_) => {
            match tc.run(|conn| repository::asset_statuses::list(conn, true)) {
                Ok(statuses) => statuses.into_iter().map(|s| (s.id, s.label)).collect(),
                Err(e) => {
                    error!(error = ?e, "Database error exporting assets");
                    return errors::internal("Failed to export assets");
                }
            }
        }
        _ => HashMap::new(),
    };
    let by_id: HashMap<i32, &Asset> = rows.iter().map(|a| (a.id, a)).collect();
    let json = format == "json";
    let built: Result<Vec<u8>, String> = match extra {
        // Answered as a refusal above.
        ExportExtra::TooManyFieldChanges => Err("too many field changes".to_string()),
        ExportExtra::None if json => serde_json::to_vec(&rows).map_err(|e| e.to_string()),
        ExportExtra::None => {
            // The place columns name the sites the reader sees, which the
            // rows' projection has already kept to.
            let reader = PlaceReader::from_auth(&auth);
            let columns = tc.run(|conn| {
                Ok::<_, Error>((
                    imports_assets::ExportHeaders::workspace(conn)?,
                    crate::repository::places::placing::directory(conn, &reader)?,
                ))
            });
            let (headers, places) = match columns {
                Ok(columns) => columns,
                Err(e) => {
                    error!(error = ?e, "Database error exporting assets");
                    return errors::internal("Failed to export assets");
                }
            };
            write_assets_csv(&rows, &status_labels, &headers, &places).map_err(|e| e.to_string())
        }
        ExportExtra::Moves(moves) => {
            let headers = crate::services::assets::moves_export::headers();
            let cells = crate::services::assets::moves_export::rows(&moves, &by_id);
            if json {
                serde_json::to_vec(&imports_assets::cells_json(&headers, &cells))
                    .map_err(|e| e.to_string())
            } else {
                imports_assets::write_cells_csv(&headers, &cells).map_err(|e| e.to_string())
            }
        }
        ExportExtra::Standins { spans, named } => {
            let headers = crate::services::assets::standins_export::headers();
            let cells =
                crate::services::assets::standins_export::rows(&spans, &named, chrono::Utc::now());
            if json {
                serde_json::to_vec(&imports_assets::cells_json(&headers, &cells))
                    .map_err(|e| e.to_string())
            } else {
                imports_assets::write_cells_csv(&headers, &cells).map_err(|e| e.to_string())
            }
        }
        ExportExtra::History(events) if json => {
            serde_json::to_vec(&build_history_rows(&rows, &events)).map_err(|e| e.to_string())
        }
        ExportExtra::History(events) => {
            write_history_csv(&rows, &events).map_err(|e| e.to_string())
        }
        ExportExtra::Records {
            records,
            record_type,
            lookups,
        } => {
            let lookups = imports_assets::RecordExportLookups {
                assets: by_id,
                types: lookups.types,
                emails: lookups.emails,
                ticket_numbers: lookups.ticket_numbers,
                tags: lookups.tags,
                tz: lookups.tz,
            };
            let headers = imports_assets::record_export_headers(record_type.as_ref());
            let cells = imports_assets::build_record_rows(&records, record_type.as_ref(), &lookups);
            if json {
                serde_json::to_vec(&imports_assets::cells_json(&headers, &cells))
                    .map_err(|e| e.to_string())
            } else {
                imports_assets::write_cells_csv(&headers, &cells).map_err(|e| e.to_string())
            }
        }
        ExportExtra::Timeline(entries) => {
            let rows =
                crate::handlers::asset_timeline::export_rows(&entries, &by_id, &status_labels);
            if json {
                serde_json::to_vec(&crate::handlers::asset_timeline::export_rows_json(&rows))
                    .map_err(|e| e.to_string())
            } else {
                imports_assets::write_timeline_csv(&rows).map_err(|e| e.to_string())
            }
        }
    };
    let (content_type, ext) = if json {
        ("application/json; charset=utf-8", "json")
    } else {
        ("text/csv; charset=utf-8", "csv")
    };
    let body = match built {
        Ok(v) => v,
        Err(e) => {
            error!(error = %e, "Failed to serialize asset export");
            return errors::internal("Failed to build asset export");
        }
    };

    let date = chrono::Utc::now().format("%Y%m%d");
    let filename = format!("{kind}-{slug}-{date}.{ext}");
    HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, content_type))
        .insert_header((
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        ))
        .body(body)
}

/// Which rows an asset export holds.
#[derive(Debug, Clone, Copy)]
enum ExportScope {
    Snapshot,
    History,
    Records,
    Timeline,
    Moves,
    Standins,
}

/// What the records export reads besides the assets and records.
pub(crate) struct RecordLookups {
    pub(crate) types: HashMap<i32, crate::models::AssetRecordType>,
    pub(crate) emails: HashMap<Uuid, String>,
    pub(crate) ticket_numbers: HashMap<i32, i32>,
    pub(crate) tags: HashMap<i32, String>,
    pub(crate) tz: chrono_tz::Tz,
}

/// What an export holds besides the assets.
enum ExportExtra {
    None,
    History(Vec<crate::models::AssetLifecycleEvent>),
    Records {
        records: Vec<crate::models::AssetRecord>,
        /// The one type exported, when `record_type` named one.
        record_type: Option<crate::models::AssetRecordType>,
        lookups: RecordLookups,
    },
    Timeline(Vec<crate::handlers::asset_timeline::Projected>),
    /// The moves of the exported assets the reader may see.
    Moves(Vec<crate::models::AssetMove>),
    /// The stand-in spans of the exported assets, and both sides' names.
    Standins {
        spans: Vec<crate::models::AssetStandin>,
        named: HashMap<i32, crate::repository::asset_timeline::AssetRef>,
    },
    /// The timeline export named field changes and there are more than
    /// [`FIELD_EXPORT_CAP`] of them in its window.
    TooManyFieldChanges,
}

/// The most field changes a timeline export carries; past it the export
/// asks for a narrower `from` and `to`.
const FIELD_EXPORT_CAP: i64 = 10_000;

/// The records of `asset_ids` and what their cells name. Records are staff
/// only: anyone else gets the template's columns and no rows, the same
/// whatever `record_type` names, so the export tells them nothing of the
/// workspace's types.
fn records_export(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
    asset_ids: &[i32],
    record_type: Option<&str>,
) -> Result<ExportExtra, Error> {
    use crate::handlers::asset_timeline::{type_filter, TypeFilter};
    let tz = repository::asset_records::workspace_timezone(conn)?;
    if !auth.can_handle_tickets() {
        return Ok(ExportExtra::Records {
            records: Vec::new(),
            record_type: None,
            lookups: RecordLookups {
                types: HashMap::new(),
                emails: HashMap::new(),
                ticket_numbers: HashMap::new(),
                tags: HashMap::new(),
                tz,
            },
        });
    }
    // The type to read records of: `Some(None)` for every type, `None` when
    // `record_type` names no type.
    let (record_type, records_of) = match type_filter(conn, record_type)? {
        TypeFilter::Any => (None, Some(None)),
        TypeFilter::Only(t) => {
            let id = t.id;
            (Some(t), Some(Some(id)))
        }
        TypeFilter::Unknown => (None, None),
    };
    let records = match records_of {
        Some(type_id) => repository::asset_timeline::records_for_export(conn, asset_ids, type_id)?,
        None => Vec::new(),
    };
    let lookups = record_lookups(conn, &records, tz)?;
    Ok(ExportExtra::Records {
        records,
        record_type,
        lookups,
    })
}

/// The types, people, tickets and replacement tags `records`' export cells
/// name.
pub(crate) fn record_lookups(
    conn: &mut crate::db::DbConnection,
    records: &[crate::models::AssetRecord],
    tz: chrono_tz::Tz,
) -> Result<RecordLookups, Error> {
    let types: HashMap<i32, crate::models::AssetRecordType> =
        repository::asset_record_types::list(conn, true)?
            .into_iter()
            .map(|t| (t.id, t))
            .collect();
    let people: Vec<Uuid> = records
        .iter()
        .flat_map(|r| [r.performed_by_uuid, r.holder_uuid])
        .flatten()
        .collect();
    let emails = crate::repository::addresses::mail_addresses_here(conn, &people)?;
    let tickets: Vec<i32> = records.iter().filter_map(|r| r.ticket_id).collect();
    let ticket_numbers = repository::asset_timeline::ticket_numbers(conn, &tickets)?;
    let replacements: Vec<i32> = records
        .iter()
        .filter_map(|r| r.replacement_asset_id)
        .collect();
    let tags = repository::asset_timeline::asset_tags(conn, &replacements)?;
    Ok(RecordLookups {
        types,
        emails,
        ticket_numbers,
        tags,
        tz,
    })
}

/// Every timeline entry of `asset_ids` as `auth` may see it, newest first;
/// tickets by id alone unless `ticket_details`.
fn timeline_entries(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
    asset_ids: &[i32],
    filter: &repository::asset_timeline::TimelineFilter,
    ticket_details: bool,
    reads_audit: bool,
) -> Result<Vec<crate::handlers::asset_timeline::Projected>, Error> {
    let viewer = crate::handlers::asset_timeline::viewer(conn, auth, reads_audit)?;
    let page = repository::asset_timeline::page(conn, asset_ids, &viewer, filter, None, None)?;
    crate::handlers::asset_timeline::project(conn, auth, page.entries, ticket_details)
}

/// `GET /api/assets/{id}/record-card`: the asset's timeline as a CSV, one
/// row per entry, as the caller may see it (offboarding, disposal and
/// dispute evidence). Any member shown assets.
pub async fn record_card(
    mut tc: TenantConn,
    auth: AuthContext,
    req: actix_web::HttpRequest,
    path: web::Path<i32>,
) -> impl Responder {
    let asset_id = path.into_inner();
    let ticket_details = crate::handlers::asset_timeline::reads_tickets(&req);
    let result = tc.run(|conn| {
        require_asset_visible(conn, &auth, asset_id)?;
        let asset = repository::get_device_by_id(conn, asset_id)?;
        // The card is the asset's history, not its audit trail: no field
        // changes.
        let entries = timeline_entries(
            conn,
            &auth,
            &[asset_id],
            &repository::asset_timeline::TimelineFilter::default(),
            ticket_details,
            false,
        )?;
        let labels: HashMap<i32, String> = repository::asset_statuses::list(conn, true)?
            .into_iter()
            .map(|s| (s.id, s.label))
            .collect();
        Ok((asset, entries, labels))
    });
    let (asset, entries, labels) = match result {
        Ok(v) => v,
        Err(diesel::result::Error::NotFound) => {
            return errors::not_found_msg(format!("Asset {asset_id} not found"));
        }
        Err(e) => {
            error!(asset_id, error = ?e, "Database error building asset record card");
            return errors::internal("Failed to build asset record card");
        }
    };
    let by_id = HashMap::from([(asset.id, &asset)]);
    let rows = crate::handlers::asset_timeline::export_rows(&entries, &by_id, &labels);
    let body = match imports_assets::write_timeline_csv(&rows) {
        Ok(bytes) => bytes,
        Err(e) => {
            error!(asset_id, error = ?e, "Failed to serialize asset record card CSV");
            return errors::internal("Failed to build asset record card");
        }
    };
    let tag = asset.asset_tag.as_deref().unwrap_or("asset");
    let date = chrono::Utc::now().format("%Y%m%d");
    let filename = format!("record-card-{tag}-{date}.csv");
    HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, "text/csv; charset=utf-8"))
        .insert_header((
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        ))
        .body(body)
}

/// Get distinct non-empty asset locations for filters and form suggestions.
pub async fn get_asset_locations(mut tc: TenantConn, auth: AuthContext) -> impl Responder {
    let sites = visible_attributes(&mut tc, &auth).location_text_sites();
    match tc.run(|conn| {
        let sight = asset_sight_for(conn, &auth);
        if sight.sees_none() {
            return Ok(Vec::new());
        }
        crate::repository::assets::list_asset_locations(
            conn,
            sites.as_deref(),
            sight.owners().as_deref(),
        )
    }) {
        Ok(locations) => HttpResponse::Ok().json(
            locations
                .into_iter()
                .map(|row| AssetLocationResponse {
                    location: row.location,
                    asset_count: row.asset_count,
                })
                .collect::<Vec<_>>(),
        ),
        Err(e) => {
            error!(error = ?e, "Database error getting asset locations");
            errors::internal("Failed to get asset locations")
        }
    }
}

/// The import job `?import=` names, for a workspace admin; a bad id is
/// 400 and anyone else 403, since import jobs are admin-only.
fn import_param(raw: Option<&str>, auth: &AuthContext) -> Result<Option<Uuid>, ImportParamError> {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else {
        return Ok(None);
    };
    if !auth.is_workspace_admin() {
        return Err(ImportParamError::Forbidden);
    }
    Uuid::parse_str(raw)
        .map(Some)
        .map_err(|_| ImportParamError::BadId)
}

/// Why `?import=` was refused.
enum ImportParamError {
    Forbidden,
    BadId,
}

impl ImportParamError {
    fn response(self) -> HttpResponse {
        match self {
            Self::Forbidden => errors::forbidden("Filtering by import requires workspace admin"),
            Self::BadId => errors::bad_request("import must be an import job id"),
        }
    }
}

/// The assets an import created and updated, from the record ids the job
/// keeps for the life of the workspace. None for a job that isn't an asset
/// import here or wrote nothing.
fn import_asset_ids(conn: &mut crate::db::DbConnection, job: Uuid) -> Result<Vec<i32>, Error> {
    use crate::services::imports::{RecordId, RecordIds};
    let ids: RecordIds = repository::imports::record_ids(conn, job, "assets")?
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    Ok(ids
        .created
        .into_iter()
        .chain(ids.updated)
        .filter_map(|id| match id {
            RecordId::Int(id) => Some(id),
            RecordId::Uuid(_) => None,
        })
        .collect())
}

// Get paginated devices
pub async fn get_paginated_devices(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<PaginationParams>,
) -> impl Responder {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(25).clamp(1, 100);
    let keys = visible_attributes(&mut tc, &auth);
    let sort_field = query.sort_field.clone();
    let sort_direction = query.sort_direction.clone();
    let search = query.search.clone();
    let status = query.status.clone();
    let warranty = query.warranty.clone();
    let location = query.location.clone();
    let groups = query.groups.clone();
    let kind = query.kind.clone();
    let low_stock = matches!(query.low_stock.as_deref(), Some("true") | Some("1"));
    let import = match import_param(query.import.as_deref(), &auth) {
        Ok(v) => v,
        Err(e) => return e.response(),
    };

    let result = tc.run(|conn| {
        let sight = asset_sight_for(conn, &auth);
        if sight.sees_none() {
            return Ok((Vec::new(), 0));
        }
        let ids = match import {
            Some(job) => Some(import_asset_ids(conn, job)?),
            None => None,
        };
        let (devices, total) = repository::get_paginated_devices(
            conn,
            page,
            page_size,
            sort_field,
            sort_direction,
            search,
            status,
            query.status_id.as_deref(),
            warranty,
            location,
            groups,
            kind,
            low_stock,
            ids.as_deref(),
            &keys,
            &sight,
        )?;
        let mut extras = Vec::with_capacity(devices.len());
        let devices: Vec<Asset> = devices
            .into_iter()
            .map(|row| {
                extras.push((row.current_loan, row.latest_lifecycle));
                row.asset
            })
            .collect();
        let rows: Vec<AssetListItem> = devices_to_responses(conn, devices)
            .into_iter()
            .zip(extras)
            .map(|(asset, (current_loan, mut latest_lifecycle))| {
                // The open loan is kept whole: the loan ledger shows anyone
                // who has the asset and when. The event is reduced as the
                // lifecycle timeline reduces it.
                if !auth.can_handle_tickets() {
                    if let Some(event) = latest_lifecycle.as_mut() {
                        event.reason = None;
                        event.actor_uuid = None;
                        event.actor_name = None;
                    }
                }
                AssetListItem {
                    asset,
                    current_loan,
                    latest_lifecycle,
                }
            })
            .collect();
        Ok((rows, total))
    });

    match result {
        Ok((rows, total)) => {
            let total_pages = (total as f64 / page_size as f64).ceil() as i64;
            let response = PaginatedResponse {
                data: rows,
                total,
                page,
                page_size,
                total_pages,
            };
            HttpResponse::Ok().json(assets_for_viewer(
                response,
                &auth,
                &keys,
                &known_people(&mut tc, &auth),
            ))
        }
        Err(e) => {
            error!(error = ?e, "Database error getting paginated devices");
            errors::internal("Failed to get devices")
        }
    }
}

/// Get a single device by ID
pub async fn get_device_by_id(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> impl Responder {
    let device_id = path.into_inner();

    let result = tc.run(|conn| {
        require_asset_visible(conn, &auth, device_id)?;
        let device = repository::get_device_by_id(conn, device_id)?;
        let user = device
            .primary_user_uuid
            .as_ref()
            .and_then(|uuid| get_user_by_uuid(conn, uuid));
        let groups = groups_repo::get_groups_for_device(conn, device_id).unwrap_or_default();
        debug!(
            device_id,
            group_count = groups.len(),
            "Fetched groups for device"
        );
        let mut resp = AssetResponse::from_device_and_user(device, user, groups, conn);
        resp.asset_groups =
            crate::repository::asset_groups::group_refs_for_assets(conn, &[device_id])
                .unwrap_or_default()
                .remove(&device_id)
                .unwrap_or_default();
        Ok(resp)
    });

    match result {
        Ok(device_response) => HttpResponse::Ok().json(assets_for_viewer(
            device_response,
            &auth,
            &visible_attributes(&mut tc, &auth),
            &known_people(&mut tc, &auth),
        )),
        Err(e) => match e {
            Error::NotFound => errors::not_found_msg(format!("Asset {device_id} not found")),
            _ => {
                error!(device_id, error = ?e, "Database error getting device");
                errors::internal(format!("Failed to get device {device_id}"))
            }
        },
    }
}

/// Get devices for a specific user
pub async fn get_user_devices(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<String>,
) -> impl Responder {
    let user_uuid_str = path.into_inner();

    // Parse UUID from string
    let user_uuid = match utils::parse_uuid(&user_uuid_str) {
        Ok(uuid) => uuid,
        Err(_) => return errors::bad_request("Invalid UUID format"),
    };

    let result = tc.run(|conn| {
        let sight = asset_sight_for(conn, &auth);
        if sight.sees_none() {
            return Ok(Vec::new());
        }
        let mut devices = crate::repository::assets::get_devices_for_user(conn, &user_uuid)?;
        sight.retain(&mut devices, |a| a.client_id);
        Ok(devices_to_responses(conn, devices))
    });

    match result {
        Ok(device_responses) => HttpResponse::Ok().json(assets_for_viewer(
            device_responses,
            &auth,
            &visible_attributes(&mut tc, &auth),
            &known_people(&mut tc, &auth),
        )),
        Err(e) => {
            error!(user_uuid = %user_uuid_str, error = ?e, "Error getting devices for user");
            errors::internal(format!("Failed to get devices for user {user_uuid_str}"))
        }
    }
}

/// `POST /assets`: the asset's fields, and the status it starts in.
#[derive(Debug, Deserialize)]
pub struct CreateAssetBody {
    #[serde(flatten)]
    pub asset: NewAsset,
    /// A status key; omitted, `in_service`. Any status a new asset may start
    /// in (not `on_loan` or `disposed`, which a loan and a disposal set).
    #[serde(default)]
    pub status: Option<String>,
    /// A named status to start in, inside `status` when both are given.
    #[serde(default)]
    pub status_id: Option<i32>,
    /// What was paid, `{ amount, currency? }`; the workspace currency when
    /// the code is left out. On a stock-tracked asset, one unit's cost.
    #[serde(default)]
    pub purchase_cost: Option<serde_json::Value>,
}

/// `PUT /assets/{id}`: the fields to change, and the purchase cost, which
/// `null` clears.
#[derive(Debug, Default, Deserialize)]
pub struct UpdateAssetBody {
    #[serde(flatten)]
    pub update: AssetUpdate,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub purchase_cost: Option<Option<serde_json::Value>>,
}

/// A body's purchase cost in minor units, its code filled from the
/// workspace currency, or the 400 that says why it isn't one.
fn read_purchase_cost(
    tc: &mut TenantConn,
    value: &serde_json::Value,
) -> Result<purchase_cost::PurchaseCost, Box<HttpResponse>> {
    let currency = tc
        .run(repository::site_settings::workspace_currency)
        .map_err(|_| Box::new(errors::internal("Failed to read the workspace currency")))?;
    purchase_cost::read(value, currency.as_deref()).map_err(|e| Box::new(errors::bad_request(e)))
}

/// Create a new device (technician or admin only). A status other than the
/// default, or a named status, writes the asset's first lifecycle event,
/// from no status.
pub async fn create_device(
    mut tc: TenantConn,
    auth: AuthContext,
    body: web::Json<CreateAssetBody>,
    search_service: web::Data<Arc<SearchService>>,
) -> impl Responder {
    if !auth.can_handle_tickets() {
        return errors::forbidden(
            "Forbidden: Only technicians and administrators can create devices",
        );
    }

    let CreateAssetBody {
        asset: mut new_device,
        status,
        status_id,
        purchase_cost,
    } = body.into_inner();
    if let Some(value) = purchase_cost.filter(|v| !v.is_null()) {
        match read_purchase_cost(&mut tc, &value) {
            Ok(cost) => {
                new_device.purchase_cost_minor = Some(cost.minor);
                new_device.purchase_cost_currency = Some(cost.currency);
            }
            Err(refused) => return *refused,
        }
    }
    let status = match status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => None,
        Some(raw) => match crate::models::AssetStatus::from_str_opt(raw) {
            None => return errors::bad_request(format!("Unknown asset status '{raw}'")),
            Some(s)
                if status_id.is_none()
                    && s.as_str() == crate::models::AssetStatus::default_str() =>
            {
                None
            }
            Some(s) => match crate::services::assets::status_rules::check_initial(s) {
                Ok(()) => Some(s),
                Err(r) => return crate::handlers::asset_lifecycle::refusal_response(r),
            },
        },
    };

    // Validate kind/attributes coherence. Mirror the tickets-style
    // nested Result pattern so the inner validator's HttpResponse
    // bubbles cleanly while still running inside the txn.
    let kind = new_device.kind.clone();
    let attributes = new_device.attributes.clone();
    let validation: Result<Result<serde_json::Value, AssetValidationError>, diesel::result::Error> =
        tc.run(|conn| Ok(validate_for_kind(conn, &kind, &attributes, None)));
    match validation {
        Ok(Ok(attributes)) => new_device.attributes = attributes,
        Ok(Err(e)) => return asset_validation_response(e),
        Err(_) => return errors::internal("Failed to validate asset"),
    }

    // The asset's user is one of this workspace's people.
    if let Some(user) = new_device.primary_user_uuid {
        if let Some(refused) = refuse_unknown_person(&mut tc, user) {
            return refused;
        }
    }

    let actor = auth.user_uuid;
    use crate::repository::asset_lifecycle::{self as lifecycle, MoveError};
    let result = tc.run_result(|conn| -> Result<_, MoveError> {
        let device = match (status, status_id) {
            (None, None) => repository::create_device(conn, new_device)?,
            (status, status_id) => {
                let status = match (status, status_id) {
                    (Some(status), _) => status,
                    // A named status alone names its category too; one of
                    // another category's is refused by the create.
                    (None, id) => {
                        let id = id.unwrap_or_default();
                        repository::asset_statuses::get(conn, id)?
                            .and_then(|s| s.category())
                            .ok_or(MoveError::UnknownNamedStatus(id))?
                    }
                };
                let first = lifecycle::FirstEvent {
                    reason: None,
                    metadata: json!({}),
                    actor_uuid: Some(actor),
                };
                lifecycle::create_named(conn, new_device, None, status, status_id, Some(first))?.0
            }
        };
        let user = device
            .primary_user_uuid
            .as_ref()
            .and_then(|uuid| get_user_by_uuid(conn, uuid));
        // Newly created device has no groups yet
        let device_response =
            AssetResponse::from_device_and_user(device.clone(), user, vec![], conn);
        Ok((device, device_response))
    });

    match result {
        Ok((device, device_response)) => {
            // Index the new device in search
            indexing_tasks::spawn_index_device(search_service.get_ref().clone(), device);

            // The new asset reaches clients through the sync pool (the
            // repository write emits `asset.created`); no discrete SSE.
            HttpResponse::Created().json(device_response)
        }
        Err(MoveError::Refused(r)) => crate::handlers::asset_lifecycle::refusal_response(r),
        Err(MoveError::UnknownNamedStatus(id)) => {
            errors::bad_request(format!("Unknown asset status id {id}"))
        }
        Err(MoveError::Db(e)) => {
            error!(error = ?e, "Database error creating device");
            errors::internal("Failed to create device")
        }
    }
}

/// Mint an empty asset and return it (technician or admin only).
///
/// Mirrors `POST /tickets/empty`: creation is a one-click action that
/// drops the user onto the asset's detail page, where they fill in the
/// name, type, and any optional properties inline. The row starts as a
/// `generic` kind with a placeholder name; everything else is added on
/// the detail surface, so there is no separate create form.
pub async fn create_empty_device(
    mut tc: TenantConn,
    auth: AuthContext,
    search_service: web::Data<Arc<SearchService>>,
) -> impl Responder {
    if !auth.can_handle_tickets() {
        return errors::forbidden(
            "Forbidden: Only technicians and administrators can create assets",
        );
    }

    let new_device = NewAsset {
        name: "New asset".to_string(),
        serial_number: None,
        manufacturer: None,
        model: None,
        location: None,
        notes: None,
        primary_user_uuid: None,
        purchase_date: None,
        asset_tag: None,
        kind: "generic".to_string(),
        attributes: serde_json::json!({}),
        quantity: None,
        unit: None,
        external_sync_source: None,
        low_stock_threshold: None,
        created_by: None,
        purchase_cost_minor: None,
        purchase_cost_currency: None,
    };

    let result = tc.run(|conn| {
        let device = repository::create_device(conn, new_device)?;
        let device_response =
            AssetResponse::from_device_and_user(device.clone(), None, vec![], conn);
        Ok((device, device_response))
    });

    match result {
        Ok((device, device_response)) => {
            indexing_tasks::spawn_index_device(search_service.get_ref().clone(), device);
            HttpResponse::Created().json(device_response)
        }
        Err(e) => {
            error!(error = ?e, "Database error creating empty asset");
            errors::internal("Failed to create asset")
        }
    }
}

/// Rebuild a sync-owned asset's attributes from the existing row,
/// overlaying only the user-owned keys from `incoming`. Sync-owned keys
/// keep their existing values no matter what the client sent, so a
/// synced asset can never have its Graph-managed fields changed here.
fn overlay_user_attributes(
    existing: &serde_json::Value,
    incoming: Option<&serde_json::Value>,
) -> serde_json::Value {
    let mut merged = existing.as_object().cloned().unwrap_or_default();
    if let Some(obj) = incoming.and_then(|v| v.as_object()) {
        for (key, value) in obj {
            if !SYNC_OWNED_ATTRIBUTE_KEYS.contains(&key.as_str()) {
                merged.insert(key.clone(), value.clone());
            }
        }
    }
    serde_json::Value::Object(merged)
}

/// Refuse `user` unless they are one of this workspace's people. Accounts
/// are shared across workspaces, so a uuid alone could name anyone in the
/// deployment; a stranger reads as an unknown user, as a uuid no account has.
fn refuse_unknown_person(tc: &mut TenantConn, user: Uuid) -> Option<HttpResponse> {
    match tc.run(|conn| crate::repository::directory::is_person_here(conn, user)) {
        Ok(true) => None,
        Ok(false) => Some(errors::bad_request("Unknown user")),
        Err(_) => Some(errors::internal("Failed to check the user")),
    }
}

/// Update a device (technician or admin only)
pub async fn update_device(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    device_update: web::Json<UpdateAssetBody>,
    search_service: web::Data<Arc<SearchService>>,
) -> impl Responder {
    let device_id = path.into_inner();
    let UpdateAssetBody {
        update: device_update,
        purchase_cost,
    } = device_update.into_inner();

    // Check role - only technicians and admins can update devices
    if !auth.can_handle_tickets() {
        return errors::forbidden(
            "Forbidden: Only technicians and administrators can update devices",
        );
    }

    // Check if device is editable (not synced from Microsoft Graph)
    let existing_device = match tc.run(|conn| repository::get_device_by_id(conn, device_id)) {
        Ok(device) => device,
        Err(e) => {
            return match e {
                Error::NotFound => errors::not_found_msg(format!("Asset {device_id} not found")),
                _ => {
                    error!(device_id, error = ?e, "Database error getting device");
                    errors::internal(format!("Failed to get device {device_id}"))
                }
            }
        }
    };

    // Assets owned by an external sync (Intune / Entra) are managed by
    // Microsoft Graph: their columns and sync-owned attribute keys are
    // read-only here. We still allow edits to user-owned attribute keys
    // (e.g. warranty) that the sync never writes. To keep that safe no
    // matter what the client sends, re-scope a synced asset's update to
    // attributes only, rebuilt from the existing row with just the
    // non-sync keys overlaid.
    let mut update_data = if existing_device.external_sync_source.is_some() {
        let incoming = device_update;
        AssetUpdate {
            attributes: Some(overlay_user_attributes(
                &existing_device.attributes,
                incoming.attributes.as_ref(),
            )),
            // managed_by is Nosdesk-local custody, not owned by the sync, so it
            // stays settable even on externally-synced assets.
            managed_by_user_uuid: incoming.managed_by_user_uuid,
            ..Default::default()
        }
    } else {
        device_update
    };

    // The purchase cost is Nosdesk's own, never the sync's, so it is
    // settable on a synced asset too. The pair is written together.
    match purchase_cost {
        None => {}
        Some(None) => {
            update_data.purchase_cost_minor = Some(None);
            update_data.purchase_cost_currency = Some(None);
        }
        Some(Some(value)) => match read_purchase_cost(&mut tc, &value) {
            Ok(cost) => {
                update_data.purchase_cost_minor = Some(Some(cost.minor));
                update_data.purchase_cost_currency = Some(Some(cost.currency));
            }
            Err(refused) => return *refused,
        },
    }

    // The asset's user and manager are this workspace's people.
    for (new, old) in [
        (
            update_data.primary_user_uuid,
            existing_device.primary_user_uuid,
        ),
        (
            update_data.managed_by_user_uuid,
            existing_device.managed_by_user_uuid,
        ),
    ] {
        if let Some(Some(user)) = new.filter(|n| *n != old) {
            if let Some(refused) = refuse_unknown_person(&mut tc, user) {
                return refused;
            }
        }
    }

    // Model assignment goes through POST /assets/{id}/model, which stamps
    // the manufacturer/model/kind/specs. Never let model_id ride the
    // generic update un-stamped.
    update_data.model_id = None;

    // The model sets a linked asset's kind, and this route never changes
    // the model, so a linked asset keeps its kind here. Change the kind by
    // stamping another model or clearing it on /assets/{id}/model.
    if existing_device.model_id.is_some()
        && update_data
            .kind
            .as_deref()
            .is_some_and(|kind| kind != existing_device.kind)
    {
        return errors::conflict(
            "This asset takes its kind from its model; change or clear the model instead",
        );
    }

    // Validate kind/attributes coherence if either is being
    // changed. Updates that only touch IT-desk columns don't
    // hit the registry at all.
    if update_data.kind.is_some() || update_data.attributes.is_some() {
        let effective_kind = update_data
            .kind
            .clone()
            .unwrap_or_else(|| existing_device.kind.clone());
        let effective_attributes = update_data
            .attributes
            .clone()
            .unwrap_or_else(|| existing_device.attributes.clone());
        // Under another kind every reference is the new kind's to check.
        let previous =
            (effective_kind == existing_device.kind).then_some(&existing_device.attributes);
        let validation: Result<
            Result<serde_json::Value, AssetValidationError>,
            diesel::result::Error,
        > = tc.run(|conn| {
            Ok(validate_for_kind(
                conn,
                &effective_kind,
                &effective_attributes,
                previous,
            ))
        });
        match validation {
            Ok(Ok(attributes)) => {
                if update_data.attributes.is_some() {
                    update_data.attributes = Some(attributes);
                }
            }
            Ok(Err(e)) => return asset_validation_response(e),
            Err(_) => return errors::internal("Failed to validate asset"),
        }
    }

    // The write runs in its OWN transaction, with nothing else inside it. A
    // failure assembling the response below (e.g. an enrichment read against a
    // drifted schema) must never be able to abort and silently roll this back:
    // an aborted transaction turns the implicit COMMIT into a ROLLBACK that
    // still looks like success, so the client's change would vanish with a 200.
    let device = match tc.run(|conn| repository::update_device(conn, device_id, update_data)) {
        Ok(device) => device,
        Err(e) => {
            return match e {
                Error::NotFound => errors::not_found_msg(format!("Asset {device_id} not found")),
                _ => {
                    error!(device_id, error = ?e, "Database error updating device");
                    errors::internal(format!("Failed to update device {device_id}"))
                }
            }
        }
    };

    // Re-index in search. The update reaches clients through the sync pool (the
    // repository write emits `asset.updated`); no discrete SSE.
    indexing_tasks::spawn_index_device(search_service.get_ref().clone(), device.clone());

    // Assemble the response from the committed row in a SEPARATE transaction.
    // Enrichment reads propagate their errors (no silent `unwrap_or_default`),
    // but because the write already committed, a failure here only costs the
    // enrichment, never the write.
    let response = tc.run(|conn| {
        let user = device
            .primary_user_uuid
            .as_ref()
            .and_then(|uuid| get_user_by_uuid(conn, uuid));
        let groups = groups_repo::get_groups_for_device(conn, device_id)?;
        Ok::<_, Error>(AssetResponse::from_device_and_user(
            device.clone(),
            user,
            groups,
            conn,
        ))
    });

    match response {
        Ok(device_response) => HttpResponse::Ok().json(device_response),
        Err(e) => {
            warn!(device_id, error = ?e, "Asset updated, but enriching the response failed; returning a minimal response");
            // The write is durable. Return the saved row without the enrichment
            // reads that just failed (no owner, no groups) so the client still
            // sees its change reflected.
            match tc.run(|conn| {
                Ok::<_, Error>(AssetResponse::from_device_and_user(
                    device.clone(),
                    None,
                    Vec::new(),
                    conn,
                ))
            }) {
                Ok(minimal) => HttpResponse::Ok().json(minimal),
                Err(_) => errors::internal(format!(
                    "Asset {device_id} updated, but the response could not be built"
                )),
            }
        }
    }
}

/// Delete a device (admin only)
pub async fn delete_device(
    mut tc: TenantConn,
    auth: AuthContext,
    search_service: web::Data<Arc<SearchService>>,
    path: web::Path<i32>,
) -> impl Responder {
    if !auth.is_workspace_admin() {
        return errors::forbidden("Forbidden: Only administrators can delete devices");
    }

    let device_id = path.into_inner();

    match tc.run(|conn| repository::delete_device(conn, device_id, Some(search_service.get_ref())))
    {
        Ok(rows_affected) => {
            if rows_affected > 0 {
                // Search index removal is fired by the
                // AssetDeletedObserver inside `delete_device`. The
                // deletion reaches clients through the sync pool (the
                // repository write emits `asset.deleted`); no discrete
                // SSE.

                HttpResponse::Ok().json(json!({
                    "message": format!("Asset {} deleted successfully", device_id)
                }))
            } else {
                errors::not_found_msg(format!("Asset {device_id} not found"))
            }
        }
        Err(e) => {
            error!(device_id, error = ?e, "Database error deleting device");
            errors::internal(format!("Failed to delete device {device_id}"))
        }
    }
}

/// Unmanage a device (remove Intune/Entra IDs to make it editable) - admin only
pub async fn unmanage_device(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
) -> impl Responder {
    let device_id = path.into_inner();

    // Only admins can unmanage devices
    if !auth.is_workspace_admin() {
        return errors::forbidden("Forbidden: Only administrators can unmanage devices");
    }

    // Check if device exists
    let existing_device = match tc.run(|conn| repository::get_device_by_id(conn, device_id)) {
        Ok(device) => device,
        Err(e) => {
            return match e {
                Error::NotFound => errors::not_found_msg(format!("Asset {device_id} not found")),
                _ => {
                    error!(device_id, error = ?e, "Database error getting device");
                    errors::internal(format!("Failed to get device {device_id}"))
                }
            }
        }
    };

    // Asset must be sync-owned to unmanage; otherwise it's
    // already manually editable. `external_sync_source` is the
    // post-Pass-B replacement for the column-existence predicate.
    if existing_device.external_sync_source.is_none() {
        return errors::bad_request("Asset is not managed by Microsoft Graph: This device is already manually managed and doesn't need to be unmanaged.");
    }

    // Clearing `external_sync_source` flips the asset back to
    // manually-managed. The IT attribute keys (intune_device_id,
    // entra_device_id, microsoft_device_id) stay in attributes
    // as historical breadcrumbs; the admin can edit them through
    // the asset form like any other attribute.
    let update_data = crate::models::AssetUpdate {
        external_sync_source: Some(None),
        ..Default::default()
    };

    // Write in its own transaction (see `update_device`: response-assembly
    // reads must not be able to abort and silently roll back the write).
    let device = match tc.run(|conn| repository::update_device(conn, device_id, update_data)) {
        Ok(device) => device,
        Err(e) => {
            error!(device_id, error = ?e, "Database error unmanaging device");
            return errors::internal(format!("Failed to unmanage device {device_id}"));
        }
    };

    let response = tc.run(|conn| {
        let user = device
            .primary_user_uuid
            .as_ref()
            .and_then(|uuid| get_user_by_uuid(conn, uuid));
        let groups = groups_repo::get_groups_for_device(conn, device_id)?;
        Ok::<_, Error>(AssetResponse::from_device_and_user(
            device.clone(),
            user,
            groups,
            conn,
        ))
    });
    match response {
        Ok(resp) => HttpResponse::Ok().json(resp),
        Err(e) => {
            warn!(device_id, error = ?e, "Asset unmanaged, but enriching the response failed; returning a minimal response");
            match tc.run(|conn| {
                Ok::<_, Error>(AssetResponse::from_device_and_user(
                    device.clone(),
                    None,
                    Vec::new(),
                    conn,
                ))
            }) {
                Ok(minimal) => HttpResponse::Ok().json(minimal),
                Err(_) => errors::internal(format!(
                    "Asset {device_id} unmanaged, but the response could not be built"
                )),
            }
        }
    }
}

/// Get paginated devices excluding specific IDs
pub async fn get_paginated_devices_excluding(
    mut tc: TenantConn,
    auth: AuthContext,
    query: web::Query<PaginationParams>,
    exclude_query: web::Query<HashMap<String, String>>,
) -> impl Responder {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);

    // Parse exclude_ids from comma-separated string
    let exclude_ids: Vec<i32> = exclude_query
        .get("excludeIds")
        .map(|ids_str| {
            ids_str
                .split(',')
                .filter_map(|id| id.trim().parse::<i32>().ok())
                .collect()
        })
        .unwrap_or_default();

    let search = query.search.clone();

    let result = tc.run(|conn| {
        let sight = asset_sight_for(conn, &auth);
        if sight.sees_none() {
            return Ok((Vec::new(), 0));
        }
        let (devices, total_count) =
            crate::repository::assets::get_paginated_devices_excluding_ids(
                conn,
                page,
                page_size,
                search.as_deref(),
                &exclude_ids,
                &sight,
            )?;
        let device_responses = devices_to_responses(conn, devices);
        Ok((device_responses, total_count))
    });

    match result {
        Ok((device_responses, total_count)) => {
            let total_pages = ((total_count as f64) / (page_size as f64)).ceil() as i64;
            let response = PaginatedResponse {
                data: device_responses,
                page,
                page_size,
                total: total_count,
                total_pages,
            };
            HttpResponse::Ok().json(assets_for_viewer(
                response,
                &auth,
                &visible_attributes(&mut tc, &auth),
                &known_people(&mut tc, &auth),
            ))
        }
        Err(e) => {
            error!(error = ?e, "Error getting paginated devices");
            errors::internal("Failed to get devices")
        }
    }
}

// Bulk device operations request
#[derive(Debug, Deserialize)]
pub struct BulkDeviceActionRequest {
    action: String,
    ids: Vec<i32>,
}

/// Perform bulk operations on devices (admin only)
pub async fn bulk_devices(
    mut tc: TenantConn,
    auth: AuthContext,
    search_service: web::Data<Arc<SearchService>>,
    body: web::Json<BulkDeviceActionRequest>,
) -> impl Responder {
    // Only admins can perform bulk operations
    if !auth.is_workspace_admin() {
        return errors::forbidden(
            "Forbidden: Only administrators can perform bulk device operations",
        );
    }

    let action = body.action.as_str();
    let ids = &body.ids;

    if ids.is_empty() {
        return errors::bad_request("Bad Request: No device IDs provided");
    }

    match action {
        "delete" => {
            let mut deleted = 0;
            for id in ids {
                let id = *id;
                let search = search_service.get_ref().clone();
                match tc.run(|conn| repository::delete_device(conn, id, Some(&search))) {
                    Ok(rows) => {
                        deleted += rows;
                        // Search index removal is fired by the
                        // AssetDeletedObserver inside `delete_device`. The
                        // deletion reaches clients through the sync pool
                        // (`asset.deleted`); no discrete SSE.
                    }
                    Err(e) => {
                        error!(device_id = id, error = ?e, "Error deleting device in bulk operation");
                    }
                }
            }

            HttpResponse::Ok().json(json!({ "affected": deleted }))
        }

        _ => errors::bad_request_with_code(
            format!("Unknown action: {action}"),
            "backend-error-bad-request",
        ),
    }
}

// === Asset model catalog: stamp-on-assignment ================

#[derive(Debug, serde::Deserialize)]
pub struct SetModelBody {
    pub model_id: i32,
}

/// `POST /api/assets/{id}/model` — stamp a catalog model onto an asset:
/// copy the model's manufacturer, model name, kind, and default specs
/// (no-clobber) onto the row and link `model_id`. Copy-at-assignment, so
/// later edits to the model never rewrite this asset. Refused on synced
/// assets (Graph owns those fields).
pub async fn set_asset_model(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    body: web::Json<SetModelBody>,
    search_service: web::Data<Arc<SearchService>>,
) -> impl Responder {
    if !auth.can_handle_tickets() {
        return errors::forbidden("Forbidden: Only technicians and administrators can edit assets");
    }
    let asset_id = path.into_inner();
    let model_id = body.into_inner().model_id;

    let existing = match tc.run(|conn| repository::get_device_by_id(conn, asset_id)) {
        Ok(d) => d,
        Err(Error::NotFound) => {
            return errors::not_found_msg(format!("Asset {asset_id} not found"))
        }
        Err(e) => {
            error!(asset_id, error = ?e, "load asset for model stamp");
            return errors::internal("Failed to load asset");
        }
    };
    if existing.external_sync_source.is_some() {
        return errors::forbidden("Cannot set a model on an asset synced from Microsoft Graph.");
    }

    let model = match tc.run(move |conn| crate::repository::asset_models::get(conn, model_id)) {
        Ok(m) => m,
        Err(Error::NotFound) => {
            return errors::unprocessable_entity(format!("Unknown asset model: {model_id}"))
        }
        Err(e) => {
            error!(model_id, error = ?e, "load model for stamp");
            return errors::internal("Failed to load asset model");
        }
    };
    let manufacturer_id = model.manufacturer_id;
    let manufacturer =
        match tc.run(move |conn| crate::repository::manufacturers::get(conn, manufacturer_id)) {
            Ok(m) => m,
            Err(e) => {
                error!(manufacturer_id, error = ?e, "load manufacturer for stamp");
                return errors::internal("Failed to load manufacturer");
            }
        };

    let mut stamp = model_stamp::stamp(&existing.attributes, &model, &manufacturer.name);

    // The stamped (kind, attributes) pair must be valid, or we'd write an
    // asset that fails its own kind's schema.
    let kind = stamp.kind.clone();
    let attrs_for_validation = stamp.attributes.clone();
    // Under another kind every reference is the new kind's to check.
    let previous = (stamp.kind == existing.kind).then(|| existing.attributes.clone());
    match tc.run(move |conn| {
        Ok::<_, Error>(validate_for_kind(
            conn,
            &kind,
            &attrs_for_validation,
            previous.as_ref(),
        ))
    }) {
        Ok(Ok(attributes)) => stamp.attributes = attributes,
        Ok(Err(e)) => return asset_validation_response(e),
        Err(_) => return errors::internal("Failed to validate asset"),
    }

    apply_asset_update_response(&mut tc, asset_id, stamp.into_update(), &search_service)
}

/// `DELETE /api/assets/{id}/model` — unlink the catalog model. The
/// stamped manufacturer/model/kind snapshot stays on the asset; only the
/// link is cleared, so it becomes a model-less one-off.
pub async fn clear_asset_model(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    search_service: web::Data<Arc<SearchService>>,
) -> impl Responder {
    if !auth.can_handle_tickets() {
        return errors::forbidden("Forbidden: Only technicians and administrators can edit assets");
    }
    let asset_id = path.into_inner();

    let existing = match tc.run(|conn| repository::get_device_by_id(conn, asset_id)) {
        Ok(d) => d,
        Err(Error::NotFound) => {
            return errors::not_found_msg(format!("Asset {asset_id} not found"))
        }
        Err(e) => {
            error!(asset_id, error = ?e, "load asset for model clear");
            return errors::internal("Failed to load asset");
        }
    };
    if existing.external_sync_source.is_some() {
        return errors::forbidden("Cannot edit an asset synced from Microsoft Graph.");
    }

    let update = AssetUpdate {
        model_id: Some(None),
        updated_at: Some(chrono::Utc::now().naive_utc()),
        ..Default::default()
    };
    apply_asset_update_response(&mut tc, asset_id, update, &search_service)
}

/// Apply an `AssetUpdate` and render the full asset response, reindexing
/// for search. Shared by the model stamp/clear endpoints.
fn apply_asset_update_response(
    tc: &mut TenantConn,
    asset_id: i32,
    update: AssetUpdate,
    search_service: &web::Data<Arc<SearchService>>,
) -> HttpResponse {
    // Write in its own transaction (see `update_device`: response-assembly
    // reads must not be able to abort and silently roll back the write).
    let device = match tc.run(|conn| repository::update_device(conn, asset_id, update)) {
        Ok(device) => device,
        Err(e) => {
            error!(asset_id, error = ?e, "apply asset update");
            return errors::internal("Failed to update asset");
        }
    };
    indexing_tasks::spawn_index_device(search_service.get_ref().clone(), device.clone());

    let response = tc.run(|conn| {
        let user = device
            .primary_user_uuid
            .as_ref()
            .and_then(|uuid| get_user_by_uuid(conn, uuid));
        let groups = groups_repo::get_groups_for_device(conn, asset_id)?;
        Ok::<_, Error>(AssetResponse::from_device_and_user(
            device.clone(),
            user,
            groups,
            conn,
        ))
    });
    match response {
        Ok(resp) => HttpResponse::Ok().json(resp),
        Err(e) => {
            warn!(asset_id, error = ?e, "Asset updated, but enriching the response failed; returning a minimal response");
            match tc.run(|conn| {
                Ok::<_, Error>(AssetResponse::from_device_and_user(
                    device.clone(),
                    None,
                    Vec::new(),
                    conn,
                ))
            }) {
                Ok(minimal) => HttpResponse::Ok().json(minimal),
                Err(_) => errors::internal("Asset updated, but the response could not be built"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::overlay_user_attributes;
    use serde_json::json;

    #[test]
    fn overlay_keeps_sync_keys_and_applies_user_keys() {
        // A synced device: sync owns intune_device_id / hostname; the
        // user is editing warranty_status and trying to spoof hostname.
        let existing = json!({
            "intune_device_id": "abc-123",
            "hostname": "LAPTOP-1",
            "warranty_status": "Unknown",
        });
        let incoming = json!({
            "intune_device_id": "HACKED",   // sync-owned -> must be ignored
            "hostname": "HACKED",           // sync-owned -> must be ignored
            "warranty_status": "Active",    // user-owned -> applied
            "warranty_end_date": "2027-01-01", // new user key -> applied
        });

        let merged = overlay_user_attributes(&existing, Some(&incoming));

        assert_eq!(merged["intune_device_id"], "abc-123");
        assert_eq!(merged["hostname"], "LAPTOP-1");
        assert_eq!(merged["warranty_status"], "Active");
        assert_eq!(merged["warranty_end_date"], "2027-01-01");
    }

    #[test]
    fn overlay_with_no_incoming_is_identity() {
        let existing = json!({ "intune_device_id": "abc-123", "warranty_status": "Active" });
        let merged = overlay_user_attributes(&existing, None);
        assert_eq!(merged, existing);
    }
}
