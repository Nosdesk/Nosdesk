//! Nosdesk support's routes into one customer workspace, for the control
//! plane (docs/plans/support-access.md §3, §7; ops-mcp.md Tier A and B).
//!
//! Three surfaces, all under `/api/internal/v1` and its platform auth:
//!
//!   * `/workspaces/{slug}/support/*`: per-record metadata under a customer
//!     grant. Each route is registered through
//!     [`crate::extractors::support_auth::support_route`], so the support
//!     gate checks the grant, pins the workspace and writes the access log
//!     before the handler runs.
//!   * `/workspaces/{slug}/ops/setup`: Tier A, numbers and enums only, no
//!     grant. Needs an operator token (`act`), never a grant.
//!   * `/workspaces/{slug}/support-access-log`: the customer's own record,
//!     read by the control plane for its dashboard. An ordinary
//!     provisioning token: the reader is the customer, not the operator.
//!
//! Self-hosted deployments 404 all of it, as the platform middleware does
//! for the whole internal surface.

use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::json;
use tracing::{error, info};
use uuid::Uuid;

use crate::db::{DbConnection, Pool};
use crate::errors::ApiError;
use crate::extractors::support_auth::{support_route, BlockError, SupportClass, SupportRoute};
use crate::extractors::{OpsContext, PlatformAuth, SupportContext};
use crate::repository::{support_access, workspaces};
use crate::sync::actor::ActorContext;
use crate::sync::session::with_actor_context;

/// Largest page a support list returns.
pub const MAX_PAGE: i64 = 50;
/// Largest page of the access log.
pub const MAX_LOG_PAGE: i64 = 200;

/// `GET /support/tickets`: the workspace's tickets, metadata only.
pub static TICKETS: SupportRoute = SupportRoute {
    path: "/tickets",
    class: SupportClass::Read,
    tool: "tickets.list",
    target_kind: "ticket",
    target_param: None,
    max_page: Some(MAX_PAGE),
};

/// `GET /support/people`: the workspace's members, masked.
pub static PEOPLE: SupportRoute = SupportRoute {
    path: "/people",
    class: SupportClass::Read,
    tool: "people.list",
    target_kind: "person",
    target_param: None,
    max_page: Some(MAX_PAGE),
};

/// `GET /support/channels`: each channel's id, kind, state and times. Per
/// channel, so it needs a grant; `ops/setup` only counts them.
pub static CHANNELS: SupportRoute = SupportRoute {
    path: "/channels",
    class: SupportClass::Read,
    tool: "channels.list",
    target_kind: "channel",
    target_param: None,
    max_page: None,
};

/// Every support route, for the tests that walk them.
pub static SUPPORT_ROUTES: &[&SupportRoute] = &[&TICKETS, &PEOPLE, &CHANNELS];

/// Mounted inside the `/api/internal/v1` scope, beside the provisioning
/// routes, so the platform middleware's surface rules cover it.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/workspaces/{slug}/support").configure(support_config));
    routes(cfg);
}

// The routes outside the support scope: Tier A and the customer's log.
crate::handlers::internal_routes::internal_routes! {
    get "/workspaces/{slug}/ops/setup" => ops_setup,
    get "/workspaces/{slug}/support-access-log" => support_access_log,
}

/// The support routes, each through the gate. Support handlers take a
/// [`SupportContext`] and no pool: the context is their only way to the
/// database (a test checks).
pub fn support_config(cfg: &mut web::ServiceConfig) {
    support_route(cfg, &TICKETS, web::get().to(list_tickets));
    support_route(cfg, &PEOPLE, web::get().to(list_people));
    support_route(cfg, &CHANNELS, web::get().to(list_channels));
}

/// `GET /api/internal/v1/workspaces/{slug}/support/tickets?page=&per_page=`
pub async fn list_tickets(ctx: SupportContext) -> Result<HttpResponse, ApiError> {
    let page = ctx.page();
    let ws = ctx.workspace_id;
    let (tickets, total) = ctx
        .run(move |c| support_access::tickets_page(c, ws, page.offset, page.per_page))
        .await?;
    Ok(HttpResponse::Ok().json(json!({
        "workspace_uuid": ctx.workspace_uuid,
        "page": page.page,
        "per_page": page.per_page,
        "total": total,
        "tickets": tickets,
    })))
}

/// `GET /api/internal/v1/workspaces/{slug}/support/people?page=&per_page=`
pub async fn list_people(ctx: SupportContext) -> Result<HttpResponse, ApiError> {
    let page = ctx.page();
    let ws = ctx.workspace_id;
    let (people, total) = ctx
        .run(move |c| support_access::people_page(c, ws, page.offset, page.per_page))
        .await?;
    Ok(HttpResponse::Ok().json(json!({
        "workspace_uuid": ctx.workspace_uuid,
        "page": page.page,
        "per_page": page.per_page,
        "total": total,
        "people": people,
    })))
}

/// `GET /api/internal/v1/workspaces/{slug}/support/channels`
pub async fn list_channels(ctx: SupportContext) -> Result<HttpResponse, ApiError> {
    let ws = ctx.workspace_id;
    let channels = ctx.run(move |c| support_access::channels(c, ws)).await?;
    Ok(HttpResponse::Ok().json(json!({
        "workspace_uuid": ctx.workspace_uuid,
        "channels": channels,
    })))
}

/// Run a read on `slug`'s workspace, pinned as `actor` (its workspace set
/// here), in a read-only transaction. 404 for an unknown or archived slug.
async fn pinned_read<T, F>(
    pool: &web::Data<Pool>,
    slug: String,
    actor: ActorContext,
    f: F,
) -> Result<(crate::models::Workspace, T), ApiError>
where
    F: FnOnce(&mut DbConnection, i32) -> diesel::QueryResult<T> + Send + 'static,
    T: Send + 'static,
{
    let pool = pool.clone();
    let outcome = web::block(move || -> Result<_, BlockError> {
        let mut conn = pool.get().map_err(|_| BlockError::Pool)?;
        let workspace = workspaces::find_by_slug(&mut conn, &slug)
            .map_err(BlockError::Db)?
            .ok_or_else(|| BlockError::NotFound(format!("workspace '{slug}' not found")))?;
        let actor = actor.with_workspace(workspace.id);
        let ws = workspace.id;
        let value = with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            use diesel::RunQueryDsl;
            diesel::sql_query("SET TRANSACTION READ ONLY").execute(c)?;
            f(c, ws)
        })
        .map_err(BlockError::Db)?;
        Ok((workspace, value))
    })
    .await
    .map_err(|_| ApiError::Internal("Read failed".into()))?;
    outcome.map_err(ApiError::from)
}

/// `GET /api/internal/v1/workspaces/{slug}/ops/setup`: the workspace's
/// setup in counts and enums (ops-mcp.md `ops_workspace_setup`). No grant,
/// so no ids, times or customer text and no access log row; the call is
/// traced with the operator's attribution. The token names the one
/// workspace it may read.
pub async fn ops_setup(ops: OpsContext) -> Result<HttpResponse, ApiError> {
    let (workspace, setup) = ops.run(support_access::workspace_setup).await?;
    info!(
        operator = %ops.act.operator,
        request_id = %ops.act.request_id,
        workspace_id = workspace.id,
        "ops: workspace setup read"
    );
    Ok(HttpResponse::Ok().json(json!({
        "workspace_uuid": workspace.uuid,
        "slug": workspace.slug,
        "members_by_role": setup.members_by_role,
        "removed_members": setup.removed_members,
        "tickets_by_state_category": setup.tickets_by_state_category,
        "channels_by_kind": setup.channels_by_kind,
        "rules": setup.rules,
        "email_suppressions": setup.email_suppressions,
    })))
}

#[derive(Debug, Deserialize)]
pub struct LogQuery {
    pub grant: Option<Uuid>,
    pub before: Option<i64>,
    pub limit: Option<i64>,
}

/// `GET /api/internal/v1/workspaces/{slug}/support-access-log?grant=&before=&limit=`:
/// the customer's support access log, newest first, for the control
/// plane's dashboard. Rows are named and paged by their per-workspace
/// `seq`; `before` takes one.
pub async fn support_access_log(
    _: PlatformAuth,
    pool: web::Data<Pool>,
    path: web::Path<String>,
    query: web::Query<LogQuery>,
) -> Result<HttpResponse, ApiError> {
    let slug = path.into_inner();
    let limit = query.limit.unwrap_or(100).clamp(1, MAX_LOG_PAGE);
    let (grant, before) = (query.grant, query.before);
    let actor = ActorContext::system("support:access_log");
    let (workspace, entries) = pinned_read(&pool, slug, actor, move |c, ws| {
        support_access::list_log(c, ws, grant, before, limit)
    })
    .await
    .inspect_err(|e| {
        if matches!(e, ApiError::Internal(_) | ApiError::Database(_)) {
            error!(error = %e, "support access log read failed");
        }
    })?;
    let next_before = (entries.len() as i64 == limit)
        .then(|| entries.last().map(|e| e.seq))
        .flatten();
    Ok(HttpResponse::Ok().json(json!({
        "workspace_uuid": workspace.uuid,
        "entries": entries,
        "next_before": next_before,
    })))
}

#[cfg(test)]
mod tests {
    /// A support handler's only way to the database is its
    /// [`SupportContext`](crate::extractors::SupportContext), which the gate
    /// made read-only where the grant or route says so. A handler that also
    /// took a pool could open a writable connection of its own.
    #[test]
    fn support_handlers_take_no_pool() {
        let src = include_str!("internal_support.rs");
        let mut checked = 0;
        for chunk in src.split("pub async fn ").skip(1) {
            let signature = chunk.split('{').next().unwrap_or_default();
            if signature.contains("SupportContext") {
                checked += 1;
                assert!(
                    !signature.contains("Pool") && !signature.contains("DbConnection"),
                    "a support handler takes a pool: {signature}"
                );
            }
        }
        assert_eq!(
            checked,
            super::SUPPORT_ROUTES.len(),
            "one handler per route"
        );
    }
}
