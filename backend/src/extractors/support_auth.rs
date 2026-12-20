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
//!   5. hands the handler a [`SupportContext`] carrying the operator actor,
//!      the clamped page (the size the log names is the size the handler
//!      serves), and the request's only way to the database. That way is
//!      `READ ONLY` for a read route and for every route under a `view`
//!      grant, decided here, so no handler can opt out; support handlers
//!      take no pool of their own (a test checks).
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

use super::platform_auth::{ActClaim, OpsClaim, SupClaim, VerifiedOps, VerifiedSupport};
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
    /// The largest page the route serves, for a paged list; `None` for a
    /// route that isn't paged.
    pub max_page: Option<i64>,
}

/// A paged route's page, clamped by the gate: page from 1, `per_page` from 1
/// to the route's `max_page`, defaulting to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub page: i64,
    pub per_page: i64,
    pub offset: i64,
}

impl Page {
    fn from_query(query: &str, max: i64) -> Self {
        let q = web::Query::<HashMap<String, String>>::from_query(query)
            .map(|q| q.into_inner())
            .unwrap_or_default();
        let num = |k: &str| q.get(k).and_then(|v| v.parse::<i64>().ok());
        let page = num("page").unwrap_or(1).max(1);
        let per_page = num("per_page").unwrap_or(max).clamp(1, max);
        Page {
            page,
            per_page,
            offset: (page - 1).saturating_mul(per_page),
        }
    }
}

/// Whether a call under `scope` to a route of `class` runs read-only. Every
/// read is, and everything under a `view` grant is, whatever the route
/// declares.
pub fn read_only(scope: &str, class: SupportClass) -> bool {
    class.is_read() || scope != "fix"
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
    let gate_pool = pool.clone();
    let slug = req.match_info().get("slug").unwrap_or_default().to_string();
    let target_id = spec
        .target_param
        .and_then(|p| req.match_info().get(p))
        .map(str::to_string);
    let page = spec
        .max_page
        .map(|max| Page::from_query(req.query_string(), max));
    let page_size = page.and_then(|p| i32::try_from(p.per_page).ok());

    // 2-4 run on the blocking pool: workspace, class, log row.
    let class_ok = class_allowed(&sup.origin, &sup.scope, spec.class);
    let (act_c, sup_c) = (act.clone(), sup.clone());
    let outcome = web::block(move || -> Result<(i32, i64), GateRefusal> {
        let mut conn = gate_pool.get().map_err(|e| {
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
        let log_seq = with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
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
        Ok((workspace.id, log_seq))
    })
    .await
    .map_err(|_| errors::internal_error("Support access check failed"))?;

    let (workspace_id, log_seq) = match outcome {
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
    let read_only = read_only(&sup.scope, spec.class);
    req.extensions_mut().insert(SupportContext {
        workspace_id,
        workspace_uuid: sup.workspace_uuid,
        grant: sup.grant,
        act,
        sup,
        class: spec.class,
        actor,
        log_seq,
        page,
        read_only,
        pool,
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

/// What a support handler gets: the pinned workspace, the verified claims,
/// the operator actor, the clamped page and its only database access.
/// Extracting it outside a gated route fails 401.
#[derive(Clone)]
pub struct SupportContext {
    pub workspace_id: i32,
    pub workspace_uuid: Uuid,
    pub grant: Uuid,
    pub act: ActClaim,
    pub sup: SupClaim,
    pub class: SupportClass,
    pub actor: ActorContext,
    /// The access log row's `seq`, written for this call.
    pub log_seq: i64,
    page: Option<Page>,
    /// Set by the gate from the grant's scope and the route's class.
    read_only: bool,
    pool: web::Data<Pool>,
}

impl std::fmt::Debug for SupportContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SupportContext")
            .field("workspace_id", &self.workspace_id)
            .field("grant", &self.grant)
            .field("class", &self.class)
            .field("log_seq", &self.log_seq)
            .field("page", &self.page)
            .field("read_only", &self.read_only)
            .finish()
    }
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
    /// The page the gate clamped and logged. A paged route always has one;
    /// any other gets the first page of one row.
    pub fn page(&self) -> Page {
        self.page.unwrap_or(Page {
            page: 1,
            per_page: 1,
            offset: 0,
        })
    }

    /// Run `f` on a connection pinned to the grant's workspace as the
    /// operator: the support handler's only database access. The
    /// transaction is `READ ONLY` whenever the gate said so (every read
    /// route, every route under a `view` grant), so a handler that writes
    /// fails rather than changing anything.
    pub async fn run<T, F>(&self, f: F) -> Result<T, ApiError>
    where
        F: FnOnce(&mut DbConnection) -> QueryResult<T> + Send + 'static,
        T: Send + 'static,
    {
        let pool = self.pool.clone();
        let actor = self.actor.clone();
        let read_only = self.read_only;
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

/// What an ops (Tier A) handler gets: the operator's verified attribution,
/// the one workspace the token names, a read-only way to it ([`Self::run`]),
/// and one recorded write, the answer to a Help page request
/// ([`Self::answer_feedback`]). Extracting it outside the ops surface fails
/// 401.
#[derive(Clone)]
pub struct OpsContext {
    pub act: ActClaim,
    pub ops: OpsClaim,
    slug: String,
    pool: Option<web::Data<Pool>>,
}

impl FromRequest for OpsContext {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(
            req.extensions()
                .get::<VerifiedOps>()
                .map(|v| OpsContext {
                    act: v.act.clone(),
                    ops: v.ops.clone(),
                    slug: req.match_info().get("slug").unwrap_or_default().to_string(),
                    pool: req.app_data::<web::Data<Pool>>().cloned(),
                })
                .ok_or_else(|| {
                    warn!("OpsContext extracted without a verified ops token");
                    errors::unauthorized_error("Unauthorized")
                }),
        )
    }
}

impl OpsContext {
    /// Run `f` on the token's workspace, read-only, pinned as a system actor
    /// named for the operator: the ops handler's only database access. 404
    /// when `{slug}` isn't the workspace the token names, as a grant's
    /// wrong workspace is.
    pub async fn run<T, F>(&self, f: F) -> Result<(crate::models::Workspace, T), ApiError>
    where
        F: FnOnce(&mut DbConnection, i32) -> QueryResult<T> + Send + 'static,
        T: Send + 'static,
    {
        let pool = self
            .pool
            .clone()
            .ok_or_else(|| ApiError::Internal("Database unavailable".into()))?;
        let slug = self.slug.clone();
        let expected = self.ops.workspace_uuid;
        let actor = ActorContext::system(format!("ops:{}", self.act.operator));
        let outcome = web::block(move || -> Result<_, BlockError> {
            let mut conn = pool.get().map_err(|_| BlockError::Pool)?;
            let workspace = workspaces::find_by_slug(&mut conn, &slug)
                .map_err(BlockError::Db)?
                .filter(|w| w.uuid == expected)
                .ok_or_else(|| BlockError::NotFound("Workspace not found".into()))?;
            let actor = actor.with_workspace(workspace.id);
            let ws = workspace.id;
            let value = with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
                diesel::sql_query("SET TRANSACTION READ ONLY").execute(c)?;
                f(c, ws)
            })
            .map_err(BlockError::Db)?;
            Ok((workspace, value))
        })
        .await
        .map_err(|_| ApiError::Internal("Ops read failed".into()))?;
        outcome.map_err(ApiError::from)
    }

    /// The ops surface's one write: an operator sets the state and answer of
    /// a request someone sent Nosdesk from the token's workspace
    /// (`services::feedback`). Pinned as a system actor named for the
    /// operator; 404 when `{slug}` isn't the token's workspace or the request
    /// isn't in it. Ops reads stay read-only through [`Self::run`].
    pub async fn answer_feedback(
        &self,
        request_id: i64,
        answer: crate::services::feedback::AnswerRequest,
        fallback_base: String,
    ) -> Result<crate::services::feedback::Answered, ApiError> {
        let pool = self
            .pool
            .clone()
            .ok_or_else(|| ApiError::Internal("Database unavailable".into()))?;
        let slug = self.slug.clone();
        let expected = self.ops.workspace_uuid;
        let actor = ActorContext::system(format!("ops:{}", self.act.operator));
        use crate::services::feedback::FeedbackError;
        let outcome = web::block(move || -> Result<_, FeedbackError> {
            let mut conn = pool.get().map_err(|e| {
                FeedbackError::Db(diesel::result::Error::QueryBuilderError(
                    format!("pool acquire: {e}").into(),
                ))
            })?;
            // A token for another workspace finds no request here.
            let workspace = workspaces::find_by_slug(&mut conn, &slug)?
                .filter(|w| w.uuid == expected)
                .ok_or(FeedbackError::NotFound)?;
            let actor = actor.with_workspace(workspace.id);
            let ws = workspace.id;
            with_actor_context(&mut conn, &actor, |c| {
                crate::services::feedback::set_state_and_answer(
                    c,
                    ws,
                    request_id,
                    answer,
                    &fallback_base,
                )
            })
        })
        .await
        .map_err(|_| ApiError::Internal("Ops write failed".into()))?;
        outcome.map_err(ApiError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_is_read_only_for_every_route() {
        use SupportClass::*;
        for class in [Read, ReadText, Change] {
            assert!(read_only("view", class));
            assert!(read_only("", class));
        }
        assert!(read_only("fix", Read));
        assert!(!read_only("fix", Change));
    }

    #[test]
    fn the_page_is_clamped_to_the_route() {
        let p = Page::from_query("page=0&per_page=500", 50);
        assert_eq!((p.page, p.per_page, p.offset), (1, 50, 0));
        let p = Page::from_query("page=3&per_page=20", 50);
        assert_eq!((p.page, p.per_page, p.offset), (3, 20, 40));
        let p = Page::from_query("per_page=-4&page=x", 50);
        assert_eq!((p.page, p.per_page), (1, 1));
        assert_eq!(Page::from_query("", 50).per_page, 50);
    }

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
