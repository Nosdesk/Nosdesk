//! `support_auth`: the product's one enforcement point for Nosdesk support
//! (docs/plans/support-access.md §7).
//!
//! The control plane holds the customer's grant and signs a 60-second
//! assertion for each call. [`super::platform_auth_middleware`] verifies the
//! signature and the claims' shape for the support surface; the gate here
//! then, before any support handler runs:
//!
//!   1. requires the verified support claims (fails closed without them);
//!   2. resolves `{slug}` and requires it to be the grant's workspace, else
//!      404;
//!   3. requires the route's class to be allowed by the grant's scope and
//!      origin, else 403;
//!   4. pins the workspace and commits the customer-visible
//!      `support_access_log` row; if that insert fails, so does the call
//!      (a replayed token fails here, on its request id);
//!   5. hands the handler a [`SupportContext`] carrying the operator actor.
//!
//! Every support route is registered through [`support_route`], which takes
//! the route's [`SupportRoute`] (class, tool, target) as a required value:
//! a route without a class does not compile. There is no grant table in the
//! product, so there is nothing to drift: each call carries its own proof.

use std::collections::HashMap;
use std::future::{ready, Ready};

use actix_web::body::BoxBody;
use actix_web::dev::{Payload, ServiceRequest, ServiceResponse};
use actix_web::middleware::{from_fn, Next};
use actix_web::{web, Error, FromRequest, HttpMessage, HttpRequest};
use diesel::prelude::*;
use tracing::{error, warn};
use uuid::Uuid;

use super::platform_auth::{ActClaim, SupClaim, VerifiedOps, VerifiedSupport};
use crate::db::{DbConnection, Pool};
use crate::errors::{self, ApiError};
use crate::models::NewSupportAccessLogEntry;
use crate::repository::{support_access, workspaces};
use crate::sync::actor::ActorContext;
use crate::sync::session::with_actor_context;

/// What a support route does, declared when it is registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportClass {
    /// Metadata reads: ids, enums, numbers, masked addresses.
    Read,
    /// Reads that return customer text. Needs the fenced text handling of
    /// slice 3, so no grant allows it yet.
    ReadText,
    /// A named, typed change (scope `fix`).
    Change,
}

impl SupportClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ReadText => "read_text",
            Self::Change => "change",
        }
    }

    fn is_read(self) -> bool {
        matches!(self, Self::Read | Self::ReadText)
    }
}

/// A support route's declaration: its path inside the support scope, its
/// class, and what the access log names it.
#[derive(Debug)]
pub struct SupportRoute {
    /// Path relative to `/workspaces/{slug}/support`, such as `/tickets`.
    pub path: &'static str,
    pub class: SupportClass,
    /// The tool name logged, such as `tickets.list`.
    pub tool: &'static str,
    /// What the call is about, such as `ticket` or `person`.
    pub target_kind: &'static str,
    /// The path parameter that names one target, if the route has one.
    pub target_param: Option<&'static str>,
}

/// Whether a grant of `scope` from `origin` allows a route of `class`.
///
/// `view` reads metadata; `fix` reads metadata and makes typed changes.
/// `read_text` is refused for every grant in slice 1: customer text waits
/// for the fence and text handling of slice 3. Break-glass is slice 2, so
/// that origin opens nothing yet.
pub fn class_allowed(origin: &str, scope: &str, class: SupportClass) -> bool {
    matches!(
        (origin, scope, class),
        ("granted", "view", SupportClass::Read)
            | ("granted", "fix", SupportClass::Read | SupportClass::Change)
    )
}

/// Register one support route behind the gate. The only way to add a
/// route under the support scope.
pub fn support_route(
    cfg: &mut web::ServiceConfig,
    spec: &'static SupportRoute,
    route: actix_web::Route,
) {
    cfg.service(
        web::resource(spec.path)
            .wrap(from_fn(move |req: ServiceRequest, next: Next<BoxBody>| {
                support_gate(spec, req, next)
            }))
            .route(route),
    );
}

/// The gate, in the order the module docs give.
async fn support_gate(
    spec: &'static SupportRoute,
    req: ServiceRequest,
    next: Next<BoxBody>,
) -> Result<ServiceResponse<BoxBody>, Error> {
    // 1. Verified support claims, from the platform middleware only.
    let Some(VerifiedSupport { act, sup }) = req.extensions().get::<VerifiedSupport>().cloned()
    else {
        warn!("support route reached without verified support claims");
        return Err(errors::unauthorized_error("Unauthorized"));
    };
    let pool = req
        .app_data::<web::Data<Pool>>()
        .cloned()
        .ok_or_else(|| errors::internal_error("Database unavailable"))?;
    let slug = req.match_info().get("slug").unwrap_or_default().to_string();
    let target_id = spec
        .target_param
        .and_then(|p| req.match_info().get(p))
        .map(str::to_string);
    let page_size = web::Query::<HashMap<String, String>>::from_query(req.query_string())
        .ok()
        .and_then(|q| q.get("per_page").and_then(|v| v.parse::<i32>().ok()));

    // 2-4 run on the blocking pool: workspace, class, log row.
    let class_ok = class_allowed(&sup.origin, &sup.scope, spec.class);
    let (act_c, sup_c) = (act.clone(), sup.clone());
    let outcome = web::block(move || -> Result<(i32, i64), GateRefusal> {
        let mut conn = pool.get().map_err(|e| {
            error!(error = %e, "support gate: db pool exhausted");
            GateRefusal::Internal
        })?;
        let workspace = workspaces::find_by_slug(&mut conn, &slug)
            .map_err(|e| {
                error!(error = %e, "support gate: workspace lookup failed");
                GateRefusal::Internal
            })?
            .filter(|w| w.uuid == sup_c.workspace_uuid)
            .ok_or(GateRefusal::WrongWorkspace)?;
        if !class_ok {
            return Err(GateRefusal::Scope);
        }
        let actor = ActorContext::operator(sup_c.grant, workspace.id);
        let entry = NewSupportAccessLogEntry {
            grant_id: sup_c.grant,
            session_id: act_c.session,
            origin: sup_c.origin.clone(),
            cp_operator_id: act_c.operator,
            operator_label: act_c.operator_label.clone(),
            channel: act_c.channel.clone(),
            class: spec.class.as_str().to_string(),
            tool: spec.tool.to_string(),
            target_kind: spec.target_kind.to_string(),
            target_id,
            page_size,
            text_included: false,
            reason: sup_c.reason.clone(),
            cp_request_id: act_c.request_id,
        };
        let log_id = with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            support_access::insert_log_entry(c, &entry)
        })
        .map_err(|e| match e {
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                _,
            ) => GateRefusal::Replayed,
            other => {
                error!(error = %other, "support gate: access log insert failed");
                GateRefusal::Internal
            }
        })?;
        Ok((workspace.id, log_id))
    })
    .await
    .map_err(|_| errors::internal_error("Support access check failed"))?;

    let (workspace_id, log_id) = match outcome {
        Ok(v) => v,
        Err(refusal) => {
            warn!(
                tool = spec.tool,
                refusal = refusal.as_str(),
                "support call refused"
            );
            return Err(refusal.into_error());
        }
    };

    // 5. The operator actor, for the handler.
    let actor = ActorContext::operator(sup.grant, workspace_id);
    req.extensions_mut().insert(SupportContext {
        workspace_id,
        workspace_uuid: sup.workspace_uuid,
        grant: sup.grant,
        act,
        sup,
        class: spec.class,
        actor,
        log_id,
    });
    next.call(req).await
}

/// Why the gate refused a call.
enum GateRefusal {
    WrongWorkspace,
    Scope,
    Replayed,
    Internal,
}

impl GateRefusal {
    fn as_str(&self) -> &'static str {
        match self {
            Self::WrongWorkspace => "wrong_workspace",
            Self::Scope => "scope",
            Self::Replayed => "replayed",
            Self::Internal => "internal",
        }
    }

    fn into_error(self) -> Error {
        match self {
            // The same answer as an unknown slug: a grant reveals nothing
            // about any other workspace.
            Self::WrongWorkspace => errors::not_found_error("Workspace not found"),
            Self::Scope => errors::forbidden_error("The grant's scope does not allow this"),
            Self::Replayed => {
                ApiError::Conflict("This support token was already used".into()).into()
            }
            Self::Internal => errors::internal_error("Support access check failed"),
        }
    }
}

/// What a support handler gets: the pinned workspace, the verified claims
/// and the operator actor. Extracting it outside a gated route fails 401.
#[derive(Debug, Clone)]
pub struct SupportContext {
    pub workspace_id: i32,
    pub workspace_uuid: Uuid,
    pub grant: Uuid,
    pub act: ActClaim,
    pub sup: SupClaim,
    pub class: SupportClass,
    pub actor: ActorContext,
    /// The access log row written for this call.
    pub log_id: i64,
}

impl FromRequest for SupportContext {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(
            req.extensions()
                .get::<SupportContext>()
                .cloned()
                .ok_or_else(|| {
                    warn!("SupportContext extracted on a route the support gate does not wrap");
                    errors::unauthorized_error("Unauthorized")
                }),
        )
    }
}

impl SupportContext {
    /// Run `f` on a connection pinned to the grant's workspace as the
    /// operator. On a read route the transaction is `READ ONLY`, so a
    /// handler that writes fails rather than changing anything.
    pub async fn run<T, F>(&self, pool: &web::Data<Pool>, f: F) -> Result<T, ApiError>
    where
        F: FnOnce(&mut DbConnection) -> QueryResult<T> + Send + 'static,
        T: Send + 'static,
    {
        let pool = pool.clone();
        let actor = self.actor.clone();
        let read_only = self.class.is_read();
        let outcome = web::block(move || -> Result<T, BlockError> {
            let mut conn = pool.get().map_err(|_| BlockError::Pool)?;
            with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
                if read_only {
                    diesel::sql_query("SET TRANSACTION READ ONLY").execute(c)?;
                }
                f(c)
            })
            .map_err(BlockError::Db)
        })
        .await
        .map_err(|_| ApiError::Internal("Support read failed".into()))?;
        outcome.map_err(ApiError::from)
    }
}

/// A failure inside a blocking DB closure, `Send` so it crosses
/// `web::block`; turned into an [`ApiError`] outside it.
pub enum BlockError {
    Pool,
    Db(diesel::result::Error),
    NotFound(String),
}

impl From<BlockError> for ApiError {
    fn from(e: BlockError) -> Self {
        match e {
            BlockError::Pool => ApiError::Internal("Database connection failed".into()),
            BlockError::Db(e) => ApiError::Database(e),
            BlockError::NotFound(m) => ApiError::NotFoundMsg(m),
        }
    }
}

/// What an ops (Tier A) handler gets: the operator's verified attribution.
/// Extracting it outside the ops surface fails 401.
#[derive(Debug, Clone)]
pub struct OpsContext {
    pub act: ActClaim,
}

impl FromRequest for OpsContext {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(
            req.extensions()
                .get::<VerifiedOps>()
                .map(|v| OpsContext { act: v.act.clone() })
                .ok_or_else(|| {
                    warn!("OpsContext extracted without a verified ops token");
                    errors::unauthorized_error("Unauthorized")
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_reads_metadata_only_and_fix_adds_changes() {
        use SupportClass::*;
        assert!(class_allowed("granted", "view", Read));
        assert!(!class_allowed("granted", "view", ReadText));
        assert!(!class_allowed("granted", "view", Change));
        assert!(class_allowed("granted", "fix", Read));
        assert!(class_allowed("granted", "fix", Change));
        assert!(!class_allowed("granted", "fix", ReadText));
        // Break-glass is slice 2; nothing opens for it, or for an unknown
        // origin or scope.
        for class in [Read, ReadText, Change] {
            assert!(!class_allowed("break_glass", "view", class));
            assert!(!class_allowed("granted", "admin", class));
            assert!(!class_allowed("", "", class));
        }
    }
}
