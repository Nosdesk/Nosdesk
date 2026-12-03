//! Where an asset is and its moves over REST (location 1.2, P6):
//!
//! - `GET /api/assets/{id}/place`: where it is and usually lives, whether
//!   it is away, since when, its latest moves, and for staff its live
//!   stand-in (`standin`, on either side);
//! - `GET /api/assets/{id}/moves`: its moves, newest first (`before`, a move
//!   id, pages back; `limit`, 1 to 500);
//! - `POST /api/assets/{id}/moves`: move it (`site_id`, required, `null`
//!   for no recorded place; `location_id`; `occurred_at`, now when left
//!   out; `sets_home`; `note`; `ticket_id`);
//! - `POST /api/assets/moves`: move several (`asset_ids` and the same
//!   fields), every one or none.
//!
//! Anyone shown assets reads; what they read passes the places rule, so a
//! requester in 1.2.0 sees no place and no move. Moving is for staff, and a
//! site the mover can't see is "not found".

use actix_web::http::StatusCode;
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use tracing::error;

use crate::errors;
use crate::extractors::{AuthContext, TenantConn};
use crate::handlers::asset_timeline::move_json;
use crate::middleware::api_token::ApiTokenRequest;
use crate::models::{MoveReason, MoveSource};
use crate::repository::asset_places::{self as repo, MoveError, MoveInput, Moved, Place};
use crate::repository::places::{access, PlaceError, PlaceReader};
use crate::repository::{assets as assets_repo, ticket_visibility};

/// Where to move an asset, as a body names it. `site_id` must be there:
/// `null` is no recorded place, and a body that leaves it out is refused
/// rather than read as clearing the place.
#[derive(Debug, Default, Deserialize)]
pub struct PlaceBody {
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub site_id: Option<Option<i32>>,
    #[serde(default)]
    pub location_id: Option<i32>,
}

impl PlaceBody {
    /// The place the body names, or `None` when it names no `site_id`.
    pub fn place(&self) -> Option<Place> {
        self.site_id.map(|site_id| Place {
            site_id,
            location_id: self.location_id,
        })
    }
}

/// The refusal of a body that names no `site_id`.
pub(crate) fn site_required() -> HttpResponse {
    errors::bad_request("site_id is required; null moves the asset to no recorded place")
}

#[derive(Debug, Deserialize)]
pub struct MoveBody {
    #[serde(flatten)]
    pub to: PlaceBody,
    #[serde(default)]
    pub occurred_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub sets_home: bool,
    #[serde(default)]
    pub note: Option<String>,
    /// The job the move was for.
    #[serde(default)]
    pub ticket_id: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct BulkMoveBody {
    pub asset_ids: Vec<i32>,
    #[serde(flatten)]
    pub details: MoveBody,
}

#[derive(Debug, Deserialize)]
pub struct MovesQuery {
    #[serde(default)]
    pub before: Option<i32>,
    #[serde(default)]
    pub limit: Option<i64>,
}

/// What wrote a move over HTTP: an API token, or someone in the app.
fn source_of(req: &HttpRequest) -> MoveSource {
    if req.extensions().get::<ApiTokenRequest>().is_some() {
        MoveSource::Api
    } else {
        MoveSource::Manual
    }
}

fn forbidden() -> HttpResponse {
    errors::forbidden("Forbidden: Only technicians and administrators can move assets")
}

/// The status and body for each refused move.
pub(crate) fn move_error(e: MoveError) -> HttpResponse {
    let unprocessable = |code: &str, message: &str| {
        errors::with_fields(
            StatusCode::UNPROCESSABLE_ENTITY,
            code,
            message,
            serde_json::json!({}),
        )
    };
    match e {
        MoveError::AssetNotFound => errors::not_found_msg("Asset not found"),
        MoveError::Place(PlaceError::NotFound) => errors::not_found_msg("Place not found"),
        MoveError::Place(PlaceError::Invalid { field, message }) => errors::with_fields(
            StatusCode::UNPROCESSABLE_ENTITY,
            "PLACE_ARCHIVED",
            message,
            json!({ "field": field }),
        ),
        MoveError::Place(other) => {
            error!(error = ?other, "unexpected place refusal for an asset move");
            errors::internal("Failed to move the asset")
        }
        MoveError::LocationWithoutSite => {
            unprocessable("LOCATION_WITHOUT_SITE", "A location is named with its site")
        }
        MoveError::TooEarly => unprocessable("MOVE_TOO_EARLY", "A move can't be before 1900"),
        MoveError::InFuture => {
            unprocessable("MOVE_IN_FUTURE", "A move can't be more than a day ahead")
        }
        MoveError::NoteTooLong => {
            unprocessable("NOTE_TOO_LONG", "The note is longer than 10,000 characters")
        }
        MoveError::BulkSize => unprocessable("BULK_SIZE", "Move between 1 and 500 assets at once"),
        MoveError::Db(e) => {
            error!(error = ?e, "failed to move an asset");
            errors::internal("Failed to move the asset")
        }
    }
}

/// The asset after a move, whole: only staff move assets.
fn asset_json(moved: &Moved) -> serde_json::Value {
    serde_json::to_value(&moved.asset).unwrap_or_default()
}

/// The ticket a move names, when the mover can see it.
fn check_ticket(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
    ticket_id: Option<i32>,
) -> Result<(), Refused> {
    let Some(id) = ticket_id else {
        return Ok(());
    };
    let ctx = ticket_visibility::VisibilityContext::from_auth(auth);
    if ticket_visibility::visible_ticket_ids(conn, &ctx, &[id])?.contains(&id) {
        Ok(())
    } else {
        Err(Refused::TicketNotFound(id))
    }
}

/// The move a body asks for; `None` when it names no `site_id`.
fn input_from(
    body: &MoveBody,
    asset_id: i32,
    source: MoveSource,
    auth: &AuthContext,
) -> Option<MoveInput> {
    Some(MoveInput {
        occurred_at: body.occurred_at,
        sets_home: body.sets_home,
        note: body.note.clone(),
        ticket_id: body.ticket_id,
        source,
        recorded_by: Some(auth.user_uuid),
        ..MoveInput::new(asset_id, body.to.place()?, MoveReason::Move)
    })
}

/// The asset's live stand-in span, for staff: the one standing in for it
/// (`role` `original`), else the one it stands in on (`standin`), when the
/// reader sees the span's site.
fn live_standin(
    conn: &mut crate::db::DbConnection,
    auth: &AuthContext,
    reader: &PlaceReader,
    asset_id: i32,
) -> diesel::QueryResult<serde_json::Value> {
    use crate::repository::asset_standins as standins;
    if !auth.can_handle_tickets() {
        return Ok(serde_json::Value::Null);
    }
    let (span, role) = match standins::live_for_original(conn, asset_id)? {
        Some(s) => (s, "original"),
        None => match standins::live_for_standin(conn, asset_id)? {
            Some(s) => (s, "standin"),
            None => return Ok(serde_json::Value::Null),
        },
    };
    if !standins::sees_span(&access::site_sight(conn, reader)?, &span) {
        return Ok(serde_json::Value::Null);
    }
    let named = standins::named_assets(conn, std::slice::from_ref(&span))?;
    Ok(crate::handlers::asset_standins::entry_data(
        &span,
        named.get(&span.original_asset_id),
        span.standin_asset_id.and_then(|id| named.get(&id)),
        Some(role),
        true,
    ))
}

/// `GET /api/assets/{id}/place`.
pub async fn place(mut tc: TenantConn, auth: AuthContext, path: web::Path<i32>) -> HttpResponse {
    let asset_id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    match tc.run(|conn| {
        crate::handlers::assets::require_asset_visible(conn, &auth, asset_id)?;
        let asset = assets_repo::get_device_by_id(conn, asset_id)?;
        let standin = live_standin(conn, &auth, &reader, asset_id)?;
        Ok((repo::whereabouts(conn, &reader, &asset)?, standin))
    }) {
        Ok((w, standin)) => HttpResponse::Ok().json(json!({
            "asset_id": w.asset_id,
            "current": w.current,
            "usual": w.usual,
            "away": w.away,
            "since": w.since,
            "moves": w.moves.iter().map(move_json).collect::<Vec<_>>(),
            "standin": standin,
        })),
        Err(diesel::result::Error::NotFound) => errors::not_found_msg("Asset not found"),
        Err(e) => {
            error!(asset_id, error = ?e, "failed to read an asset's place");
            errors::internal("Failed to read the asset's place")
        }
    }
}

/// `GET /api/assets/{id}/moves`.
pub async fn list(
    mut tc: TenantConn,
    auth: AuthContext,
    path: web::Path<i32>,
    query: web::Query<MovesQuery>,
) -> HttpResponse {
    let asset_id = path.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    let limit = query.limit.unwrap_or(100);
    match tc.run(|conn| {
        crate::handlers::assets::require_asset_visible(conn, &auth, asset_id)?;
        assets_repo::get_device_by_id(conn, asset_id)?;
        let sight = access::site_sight(conn, &reader)?;
        repo::moves_for_asset(conn, &sight, asset_id, query.before, limit)
    }) {
        Ok(moves) => HttpResponse::Ok().json(json!({
            "moves": moves.iter().map(move_json).collect::<Vec<_>>(),
        })),
        Err(diesel::result::Error::NotFound) => errors::not_found_msg("Asset not found"),
        Err(e) => {
            error!(asset_id, error = ?e, "failed to list an asset's moves");
            errors::internal("Failed to list the asset's moves")
        }
    }
}

/// Why a move route answered without moving.
enum Refused {
    /// The move names a ticket the mover can't see, or none.
    TicketNotFound(i32),
    /// A bulk move names an asset that isn't there.
    AssetNotFound(i32),
    Move(MoveError),
}

impl From<MoveError> for Refused {
    fn from(e: MoveError) -> Self {
        Refused::Move(e)
    }
}

impl From<diesel::result::Error> for Refused {
    fn from(e: diesel::result::Error) -> Self {
        Refused::Move(MoveError::Db(e))
    }
}

fn answer(result: Result<HttpResponse, Refused>) -> HttpResponse {
    match result {
        Ok(r) => r,
        Err(Refused::TicketNotFound(id)) => errors::with_fields(
            StatusCode::UNPROCESSABLE_ENTITY,
            "TICKET_NOT_FOUND",
            "No such ticket",
            json!({ "ticket_id": id }),
        ),
        Err(Refused::AssetNotFound(id)) => errors::with_fields(
            StatusCode::NOT_FOUND,
            "ASSET_NOT_FOUND",
            "Asset not found",
            json!({ "asset_id": id }),
        ),
        Err(Refused::Move(e)) => move_error(e),
    }
}

/// `POST /api/assets/{id}/moves`: 201 with the move and the asset, or 200
/// with no move when the asset is already there.
pub async fn create(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<MoveBody>,
) -> HttpResponse {
    if !auth.can_handle_tickets() {
        return forbidden();
    }
    let asset_id = path.into_inner();
    let body = body.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    let Some(input) = input_from(&body, asset_id, source_of(&req), &auth) else {
        return site_required();
    };
    answer(tc.run_result(|conn| -> Result<HttpResponse, Refused> {
        check_ticket(conn, &auth, body.ticket_id)?;
        let moved = repo::move_asset(conn, &reader, input)?;
        let status = if moved.written.is_some() {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        };
        Ok(HttpResponse::build(status).json(json!({
            "move": moved.written.as_ref().map(move_json),
            "asset": asset_json(&moved),
        })))
    }))
}

/// `POST /api/assets/moves`: every asset moves, or none does; the refusal
/// names the asset it came from (`asset_id`).
pub async fn bulk(
    mut tc: TenantConn,
    auth: AuthContext,
    req: HttpRequest,
    body: web::Json<BulkMoveBody>,
) -> HttpResponse {
    if !auth.can_handle_tickets() {
        return forbidden();
    }
    let BulkMoveBody { asset_ids, details } = body.into_inner();
    let reader = PlaceReader::from_auth(&auth);
    let Some(template) = input_from(&details, 0, source_of(&req), &auth) else {
        return site_required();
    };
    answer(tc.run_result(|conn| -> Result<HttpResponse, Refused> {
        check_ticket(conn, &auth, details.ticket_id)?;
        match repo::move_assets(conn, &reader, &asset_ids, &template) {
            Ok(moved) => Ok(HttpResponse::Ok().json(json!({
                "moved": moved
                    .iter()
                    .filter_map(|m| m.written.as_ref().map(|w| w.asset_id))
                    .collect::<Vec<_>>(),
                "already_there": moved
                    .iter()
                    .filter(|m| m.written.is_none())
                    .map(|m| m.asset.id)
                    .collect::<Vec<_>>(),
            }))),
            Err(repo::BulkRefusal {
                asset_id: Some(asset_id),
                error: MoveError::AssetNotFound,
            }) => Err(Refused::AssetNotFound(asset_id)),
            Err(refused) => Err(Refused::Move(refused.error)),
        }
    }))
}
