//! What people send Nosdesk from the Help page, for the control plane's
//! operator console on Cloud (account-and-settings-1.2 plan, 7.5 and 7.6).
//!
//! Two routes under `/api/internal/v1` and its platform auth:
//!
//!   * `GET /ops/feedback?state=&limit=&offset=`: every workspace's
//!     requests, newest first, with how many nobody has read. The console's
//!     list. An ops token naming the operator (`act`) and no workspace;
//!     each read is logged with the operator and the page it returned.
//!   * `PUT /workspaces/{slug}/ops/feedback/{id}`: an operator sets one
//!     request's state and answer. An ops token naming the workspace and the
//!     operator (`act`); the write runs through `services::feedback`, the
//!     same function the self-hosted platform admin uses, which mails the
//!     answer to the person who asked.
//!
//! Self-hosted deployments 404 all of it, as the platform middleware does
//! for the whole internal surface.

use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::db::Pool;
use crate::errors::ApiError;
use crate::extractors::{OperatorAuth, OpsContext};
use crate::models::{feedback_state, BugReport};
use crate::repository::bug_reports as repo;
use crate::services::feedback::AnswerRequest;
use crate::sync::actor::ActorContext;
use crate::sync::session::with_actor_bypass_context;

/// Largest page of the list.
pub const MAX_PAGE: i64 = 200;

crate::handlers::internal_routes::internal_routes! {
    get "/ops/feedback" => list_feedback,
    put "/workspaces/{slug}/ops/feedback/{id}" => answer_feedback,
}

/// Mounted inside the `/api/internal/v1` scope.
pub fn config(cfg: &mut web::ServiceConfig) {
    routes(cfg);
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub state: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// One request in the console's list: the row and the workspace it came
/// from, by uuid and slug, so the console can mint the ops token to answer.
#[derive(Debug, Serialize)]
pub struct ListedRequest {
    #[serde(flatten)]
    pub request: BugReport,
    pub workspace_uuid: uuid::Uuid,
    pub workspace_slug: String,
}

/// `GET /api/internal/v1/ops/feedback?state=&limit=&offset=`
pub async fn list_feedback(
    operator: OperatorAuth,
    pool: web::Data<Pool>,
    query: web::Query<ListQuery>,
) -> Result<HttpResponse, ApiError> {
    let state = match query.state.as_deref() {
        Some(s) if !feedback_state::ALL.contains(&s) => {
            return Err(ApiError::BadRequest("Unknown state".into()))
        }
        other => other.map(str::to_string),
    };
    let limit = query.limit.unwrap_or(50).clamp(1, MAX_PAGE);
    let offset = query.offset.unwrap_or(0).max(0);
    let pool = pool.clone();
    let operator_id = operator.act.operator;
    let outcome = web::block(move || -> Result<_, diesel::result::Error> {
        let mut conn = pool.get().map_err(|e| {
            diesel::result::Error::QueryBuilderError(format!("pool acquire: {e}").into())
        })?;
        let actor = ActorContext::system(format!("ops:{}", operator_id));
        // cross-tenant: the operator console lists what every workspace sent Nosdesk.
        let listed =
            with_actor_bypass_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
                let rows = repo::list_recent(c, state.as_deref(), limit, offset)?;
                let unread = repo::count_unread(c)?;
                let mut out = Vec::with_capacity(rows.len());
                for request in rows {
                    let ws = crate::repository::workspaces::find_by_id(c, request.workspace_id)?;
                    if let Some(ws) = ws {
                        out.push(ListedRequest {
                            request,
                            workspace_uuid: ws.uuid,
                            workspace_slug: ws.slug,
                        });
                    }
                }
                Ok((out, unread))
            })?;
        Ok(listed)
    })
    .await
    .map_err(|_| ApiError::Internal("Read failed".into()))?;
    let (requests, unread) = outcome.map_err(ApiError::Database)?;
    let ids: Vec<i64> = requests.iter().map(|r| r.request.id).collect();
    info!(
        operator = %operator.act.operator,
        request_id = %operator.act.request_id,
        bug_report_ids = ?ids,
        "ops: feedback listed"
    );
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "requests": requests,
        "unread": unread,
    })))
}

/// `PUT /api/internal/v1/workspaces/{slug}/ops/feedback/{id}`: body
/// `{state, answer?, link?, release_version?}`, the whole answer at once.
pub async fn answer_feedback(
    ops: OpsContext,
    path: web::Path<(String, i64)>,
    body: web::Json<AnswerRequest>,
) -> Result<HttpResponse, ApiError> {
    let (_slug, request_id) = path.into_inner();
    let fallback_base = std::env::var("FRONTEND_URL").unwrap_or_default();
    let answered = ops
        .answer_feedback(request_id, body.into_inner(), fallback_base)
        .await?;
    info!(
        operator = %ops.act.operator,
        request_id = %ops.act.request_id,
        bug_report_id = answered.report.id,
        feedback_state = %answered.report.state,
        mailed = answered.mailed,
        "ops: feedback answered"
    );
    Ok(HttpResponse::Ok().json(answered.report))
}
