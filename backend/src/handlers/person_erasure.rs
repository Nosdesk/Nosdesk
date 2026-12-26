//! Erasing a person from the workspace, for its admins.
//!
//! - `GET /users/{uuid}/erasure`: what an erasure would do, or why it can't
//!   happen, and any hold on the person.
//! - `POST /users/{uuid}/erasure`: erase them now, after step-up. No grace
//!   period: the person's identity is gone when this answers.
//! - `PUT` and `DELETE /users/{uuid}/erasure-hold`: hold the person, so the
//!   workspace can't erase them, or let go.
//! - `GET /admin/erasures`: the workspace's erasures, newest first, each with
//!   its certificate.
//! - `GET` and `PUT /admin/erasure-settings`: what an erasure does with the
//!   tickets the person requested.
//!
//! The engine is `repository::person_erasure`; it erases contacts of this
//! workspace in place and refuses anyone else.

use std::sync::Arc;

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::errors::{self, ApiError};
use crate::extractors::TenantConn;
use crate::handlers::helpers;
use crate::models::WorkspaceRole;
use crate::repository::person_erasure::{self as engine, Basis, Refusal, RequestedTickets};
use crate::services::search::SearchService;
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/users/{uuid}/erasure", web::get().to(preview))
        .route("/users/{uuid}/erasure", web::post().to(erase))
        .route("/users/{uuid}/erasure-hold", web::put().to(place_hold))
        .route("/users/{uuid}/erasure-hold", web::delete().to(release_hold))
        .route("/admin/erasures", web::get().to(list_erasures))
        .route("/admin/erasure-settings", web::get().to(get_settings))
        .route("/admin/erasure-settings", web::put().to(save_settings));
}

fn internal(e: diesel::result::Error, what: &str) -> ApiError {
    tracing::error!(error = ?e, "person erasure: {what} failed");
    ApiError::Internal(format!("Failed to {what}"))
}

fn parse_person(raw: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(raw).map_err(|_| ApiError::BadRequest("Invalid UUID format".into()))
}

fn workspace_of(tc: &TenantConn) -> Result<i32, ApiError> {
    tc.workspace_id()
        .ok_or_else(|| ApiError::Internal("Workspace context missing".into()))
}

/// The answer for a person the engine refuses. Someone who isn't one of the
/// workspace's contacts is not found; anyone else is a conflict with a code
/// the app explains.
fn refused(refusal: Refusal) -> HttpResponse {
    let message = match refusal {
        Refusal::NotFound => return errors::not_found_msg("Person not found"),
        Refusal::Account => {
            "This person has a Nosdesk account beyond this workspace, so they can't be erased here yet. Remove them from the workspace instead."
        }
        Refusal::NamedElsewhere => {
            "Another workspace's records name this person, so they can't be erased here yet."
        }
        Refusal::Absorbed => "This contact was merged into an account.",
        Refusal::AlreadyErased => "This person was erased already.",
        Refusal::Held => "This person is on hold. Release the hold to erase them.",
    };
    errors::conflict_with_code(message, refusal.as_str())
}

#[derive(Serialize)]
struct PreviewResponse {
    /// Why the person can't be erased, if they can't.
    refusal: Option<Refusal>,
    preview: Option<engine::Preview>,
    hold: Option<engine::Hold>,
}

pub async fn preview(
    mut tc: TenantConn,
    req: HttpRequest,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let person = parse_person(&path)?;
    let workspace_id = workspace_of(&tc)?;
    let (outcome, hold) = tc
        .run(|conn| {
            let outcome = engine::preview(conn, workspace_id, person)?;
            let hold = engine::hold_of(conn, person)?;
            Ok((outcome, hold))
        })
        .map_err(|e| internal(e, "read the erasure"))?;
    let body = match outcome {
        Ok(preview) => PreviewResponse {
            refusal: None,
            preview: Some(preview),
            hold,
        },
        Err(Refusal::NotFound) => return Ok(refused(Refusal::NotFound)),
        Err(refusal) => PreviewResponse {
            refusal: Some(refusal),
            preview: None,
            hold,
        },
    };
    Ok(HttpResponse::Ok().json(body))
}

/// Erase the person now. The body is the caller's step-up credential
/// (`{ password }` or `{ mfa_code }`), as for deleting a user. Every refusal
/// comes first, so nobody confirms it's them for an erasure that can't
/// happen.
pub async fn erase(
    mut tc: TenantConn,
    req: HttpRequest,
    path: web::Path<String>,
    pool: web::Data<crate::db::Pool>,
    storage: web::Data<Arc<dyn crate::utils::storage::Storage>>,
    search: web::Data<Arc<SearchService>>,
    body: Option<web::Json<crate::models::StepUpCredential>>,
) -> Result<HttpResponse, ApiError> {
    let claims = require_workspace_role(&req, WorkspaceRole::Admin)?;
    let person = parse_person(&path)?;
    let workspace_id = workspace_of(&tc)?;
    let caller_uuid = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::Unauthorized("Authentication required".into()))?;
    if caller_uuid == person {
        return Err(ApiError::BadRequest("You cannot erase yourself".into()));
    }
    if let Err(refusal) = tc
        .run(|conn| engine::preview(conn, workspace_id, person))
        .map_err(|e| internal(e, "read the erasure"))?
    {
        return Ok(refused(refusal));
    }

    let mut conn = helpers::db_conn(&pool)?;
    helpers::pin_request_workspace(&req, &mut conn);
    let caller = crate::repository::get_user_by_uuid(&caller_uuid, &mut conn)
        .map_err(|_| ApiError::Unauthorized("Authentication required".into()))?;
    let credential = body.map(web::Json::into_inner).unwrap_or_default();
    crate::handlers::auth::verify_step_up(
        &mut conn,
        &req,
        &claims,
        &caller,
        &credential,
        "Confirm with your password or 2FA code to erase this person",
    )
    .await?;
    drop(conn);

    let erased = match tc
        .run(|conn| {
            engine::erase_in_place(
                conn,
                workspace_id,
                person,
                Some(caller_uuid),
                Basis::WorkspaceAction,
            )
        })
        .map_err(|e| internal(e, "erase the person"))?
    {
        Ok(erased) => erased,
        Err(refusal) => return Ok(refused(refusal)),
    };
    crate::services::person_erasure::finish(
        pool.get_ref(),
        &erased,
        storage.get_ref().clone(),
        Some(search.get_ref().as_ref()),
    )
    .await;
    Ok(HttpResponse::Ok().json(json!({
        "id": erased.ledger_id,
        "certificate": erased.certificate,
    })))
}

#[derive(Debug, Deserialize)]
pub struct HoldBody {
    pub reason: String,
}

pub async fn place_hold(
    mut tc: TenantConn,
    req: HttpRequest,
    path: web::Path<String>,
    body: web::Json<HoldBody>,
) -> Result<HttpResponse, ApiError> {
    let claims = require_workspace_role(&req, WorkspaceRole::Admin)?;
    let person = parse_person(&path)?;
    let workspace_id = workspace_of(&tc)?;
    let reason = body.reason.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Err(ApiError::BadRequest(
            "Say why the person is held, in up to 500 characters".into(),
        ));
    }
    let placed_by = Uuid::parse_str(&claims.sub).ok();
    let held = tc
        .run(|conn| {
            // Only someone the workspace could erase can be held.
            match engine::preview(conn, workspace_id, person)? {
                Err(Refusal::NotFound | Refusal::AlreadyErased) => Ok(None),
                _ => engine::place_hold(conn, person, reason, placed_by).map(Some),
            }
        })
        .map_err(|e| internal(e, "hold the person"))?;
    match held {
        Some(hold) => Ok(HttpResponse::Ok().json(hold)),
        None => Ok(errors::not_found_msg("Person not found")),
    }
}

pub async fn release_hold(
    mut tc: TenantConn,
    req: HttpRequest,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let person = parse_person(&path)?;
    let released = tc
        .run(|conn| engine::release_hold(conn, person))
        .map_err(|e| internal(e, "release the hold"))?;
    if released {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Ok(errors::not_found_msg("No hold on this person"))
    }
}

pub async fn list_erasures(mut tc: TenantConn, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let rows = tc
        .run(engine::list_erasures)
        .map_err(|e| internal(e, "list erasures"))?;
    Ok(HttpResponse::Ok().json(rows))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErasureSettings {
    /// What an erasure does with the tickets the person requested.
    pub requested_tickets: RequestedTickets,
}

pub async fn get_settings(mut tc: TenantConn, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let requested_tickets = tc
        .run(engine::requested_tickets_setting)
        .map_err(|e| internal(e, "load erasure settings"))?;
    Ok(HttpResponse::Ok().json(ErasureSettings { requested_tickets }))
}

pub async fn save_settings(
    mut tc: TenantConn,
    req: HttpRequest,
    auth: crate::extractors::AuthContext,
    body: web::Json<ErasureSettings>,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let update = crate::models::UpdateSiteSettings {
        erasure_requested_tickets: Some(body.requested_tickets.as_str().to_string()),
        updated_by: Some(auth.user_uuid),
        ..Default::default()
    };
    let saved = tc
        .run(|conn| crate::repository::site_settings::update_site_settings(conn, update))
        .map_err(|e| internal(e, "save erasure settings"))?;
    Ok(HttpResponse::Ok().json(ErasureSettings {
        requested_tickets: RequestedTickets::parse(&saved.erasure_requested_tickets)
            .unwrap_or(RequestedTickets::Keep),
    }))
}
