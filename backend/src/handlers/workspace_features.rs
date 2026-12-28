//! Workspace shape routes.
//!
//! - `GET   /api/workspace/features`: the effective map, `{ "sla": "shown", ... }`,
//!   for integrations and scripts. Clients read the same map from the sync
//!   meta and every delta.
//! - `GET   /api/admin/workspace/features`: each feature with its kind, the
//!   states it takes, its default and the stored choice, and the prompts the
//!   admin is shown (SLA still on the untouched Default policy). Workspace
//!   admins.
//! - `PATCH /api/admin/workspace/features`: `{ "feature": "sla", "state": "off" }`
//!   sets one feature. Workspace admins. The row's audit trigger records it.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use uuid::Uuid;

use crate::errors::ApiError;
use crate::extractors::{AuthContext, TenantConn};
use crate::models::{Feature, FeatureKind, FeatureState, WorkspaceRole};
use crate::repository::workspace_features::{self as repo, SetStateError};
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/workspace/features", web::get().to(get_features))
        .route("/admin/workspace/features", web::get().to(admin_features))
        .route("/admin/workspace/features", web::patch().to(set_feature));
}

fn workspace_of(tc: &TenantConn) -> Result<i32, ApiError> {
    tc.workspace_id()
        .ok_or_else(|| ApiError::BadRequest("This request has no workspace".into()))
}

/// GET /api/workspace/features
pub async fn get_features(
    mut tc: TenantConn,
    _auth: AuthContext,
) -> Result<HttpResponse, ApiError> {
    let workspace_id = workspace_of(&tc)?;
    match tc.run(|conn| repo::resolve(conn, workspace_id)) {
        Ok(map) => Ok(HttpResponse::Ok().json(map)),
        Err(e) => {
            error!(error = %e, "resolve workspace features failed");
            Err(ApiError::Internal(
                "Failed to read the workspace's features".into(),
            ))
        }
    }
}

/// One feature as the admin sees it.
#[derive(Debug, Serialize)]
pub struct AdminFeature {
    pub key: &'static str,
    pub kind: FeatureKind,
    pub state: FeatureState,
    pub default: FeatureState,
    pub states: &'static [FeatureState],
    /// When the stored choice was made, and by whom. Both null when the
    /// feature is on its default with no choice made.
    pub updated_at: Option<DateTime<Utc>>,
    pub updated_by: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct AdminFeatures {
    pub features: Vec<AdminFeature>,
    pub prompts: AdminPrompts,
}

/// What the admin is asked about, from facts the product can see.
#[derive(Debug, Serialize)]
pub struct AdminPrompts {
    /// SLA is on and times every ticket against the Default policy exactly
    /// as it was seeded (4 h and 24 h, Monday to Friday 9 to 5 UTC). The SLA
    /// page and the setup area offer to turn it off; nothing changes until
    /// an admin does (decision 16).
    pub sla_default_untouched: bool,
}

fn admin_view(
    conn: &mut crate::db::DbConnection,
    workspace_id: i32,
) -> diesel::QueryResult<AdminFeatures> {
    let map = repo::resolve(conn, workspace_id)?;
    let rows = repo::rows(conn, workspace_id)?;
    let features = Feature::ALL
        .into_iter()
        .filter(|feature| map.offers(*feature))
        .map(|feature| {
            let row = rows.iter().find(|r| r.feature == feature.key());
            AdminFeature {
                key: feature.key(),
                kind: feature.kind(),
                state: map.state(feature),
                default: feature.default_state(),
                states: feature.states(),
                updated_at: row.map(|r| r.updated_at),
                updated_by: row.and_then(|r| r.updated_by),
            }
        })
        .collect();
    let sla_default_untouched = map.is_running(Feature::Sla)
        && crate::repository::sla_admin::default_policy_untouched(conn)?;
    Ok(AdminFeatures {
        features,
        prompts: AdminPrompts {
            sla_default_untouched,
        },
    })
}

/// GET /api/admin/workspace/features
pub async fn admin_features(
    mut tc: TenantConn,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let workspace_id = workspace_of(&tc)?;
    match tc.run(|conn| admin_view(conn, workspace_id)) {
        Ok(view) => Ok(HttpResponse::Ok().json(view)),
        Err(e) => {
            error!(error = %e, "list workspace features failed");
            Err(ApiError::Internal(
                "Failed to read the workspace's features".into(),
            ))
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SetFeatureBody {
    pub feature: String,
    pub state: String,
}

/// PATCH /api/admin/workspace/features
pub async fn set_feature(
    mut tc: TenantConn,
    auth: AuthContext,
    body: web::Json<SetFeatureBody>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let workspace_id = workspace_of(&tc)?;
    // A feature this server doesn't offer (the map, with location off) is
    // as unknown as one that doesn't exist.
    let feature = Feature::parse(body.feature.trim())
        .filter(|f| f.offered())
        .ok_or_else(|| ApiError::BadRequest(format!("Unknown feature: {}", body.feature)))?;
    let state = FeatureState::parse(body.state.trim())
        .ok_or_else(|| ApiError::BadRequest(format!("Unknown state: {}", body.state)))?;
    let actor = auth.user_uuid;
    let written = tc.run_result(|conn| {
        let change = repo::set_state(conn, workspace_id, feature, state, Some(actor))?;
        let view = admin_view(conn, workspace_id)?;
        Ok::<_, SetStateError>((change, view))
    });
    match written {
        Ok((change, view)) => {
            if change.changed() {
                info!(
                    entity = feature.key(),
                    status = change.after.as_str(),
                    "workspace feature changed from {}",
                    change.before.as_str()
                );
            }
            Ok(HttpResponse::Ok().json(view))
        }
        Err(SetStateError::NotAllowed { feature, state }) => {
            Err(ApiError::BadRequest(format!("{feature} can't be {state}")))
        }
        Err(SetStateError::Db(e)) => {
            error!(error = %e, entity = feature.key(), "set workspace feature failed");
            Err(ApiError::Internal(
                "Failed to change the workspace's features".into(),
            ))
        }
    }
}
