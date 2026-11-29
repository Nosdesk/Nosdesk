//! Admin endpoints for SLA policies + working calendars.
//!
//! - `GET    /api/admin/sla/policies` — list every policy.
//! - `POST   /api/admin/sla/policies` — create a policy.
//! - `PATCH  /api/admin/sla/policies/{id}` — replace fields on
//!   the policy. Body is the full shape; missing fields clear.
//! - `DELETE /api/admin/sla/policies/{id}` — drop the row.
//! - `GET    /api/admin/sla/policies/matches` — per-policy match
//!   counts (total, on-track, at-risk, breached, paused) for the
//!   open tickets in the workspace. Drives the live state pills on
//!   the policy list.
//! - `GET    /api/sla/workspace-summary` — non-admin (technician+
//!   gated): the same scan rolled up to a single workspace total.
//!   Drives the dashboard SLA health widget.
//! - `GET    /api/admin/sla/calendars` — list calendars.
//! - `POST   /api/admin/sla/calendars` — create.
//! - `PATCH  /api/admin/sla/calendars/{id}` — update.
//! - `DELETE /api/admin/sla/calendars/{id}` — drop.
//! - `GET    /api/admin/sla/calendars/{id}/holidays` — list dates.
//! - `POST   /api/admin/sla/calendars/{id}/holidays` — add one.
//! - `DELETE /api/admin/sla/holidays/{id}` — remove one.
//! - `GET    /api/tickets/{id}/sla/explain` — non-admin: why a
//!   ticket currently has the SLA pill it does. Surfaces the matched
//!   policy + calendar + per-state pause flag so the user can audit
//!   the engine's decision without leaving the ticket view.
//!
//! All writes gate on admin via the AuthContext.

use actix_web::{web, HttpRequest, HttpResponse, Responder};
use diesel::prelude::*;
use serde::Serialize;
use tracing::error;

use crate::errors::{self, ApiError};
use crate::extractors::{AuthContext, TenantConn, TicketAccess};
use crate::models::{SlaPolicy, Ticket, WorkflowState, WorkspaceRole};
use crate::repository::sla_admin::{
    self, SlaPolicyBody, WorkingCalendarBody, WorkingCalendarHolidayBody,
};
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/admin/sla/policies",
        web::get().to(crate::handlers::sla::list_policies),
    )
    .route(
        "/admin/sla/policies",
        web::post().to(crate::handlers::sla::create_policy),
    )
    // Static path must precede /{id} so "matches" isn't parsed as an id.
    .route(
        "/admin/sla/policies/matches",
        web::get().to(crate::handlers::sla::policy_match_counts),
    )
    .route(
        "/admin/sla/policies/{id}",
        web::patch().to(crate::handlers::sla::update_policy),
    )
    .route(
        "/admin/sla/policies/{id}",
        web::delete().to(crate::handlers::sla::delete_policy),
    )
    .route(
        "/admin/sla/calendars",
        web::get().to(crate::handlers::sla::list_calendars),
    )
    .route(
        "/admin/sla/calendars",
        web::post().to(crate::handlers::sla::create_calendar),
    )
    .route(
        "/admin/sla/calendars/{id}",
        web::patch().to(crate::handlers::sla::update_calendar),
    )
    .route(
        "/admin/sla/calendars/{id}",
        web::delete().to(crate::handlers::sla::delete_calendar),
    )
    .route(
        "/admin/sla/calendars/{id}/holidays",
        web::get().to(crate::handlers::sla::list_holidays),
    )
    .route(
        "/admin/sla/calendars/{id}/holidays",
        web::post().to(crate::handlers::sla::create_holiday),
    )
    .route(
        "/admin/sla/holidays/{id}",
        web::delete().to(crate::handlers::sla::delete_holiday),
    )
    .route(
        "/tickets/{id}/sla/explain",
        web::get().to(crate::handlers::sla::explain_for_ticket),
    )
    .route(
        "/sla/workspace-summary",
        web::get().to(crate::handlers::sla::workspace_summary),
    );
}

/// Run an SLA configuration write and, in the same transaction, restamp the
/// workspace's open tickets so their targets follow the change.
fn with_restamp<T>(
    conn: &mut crate::db::DbConnection,
    workspace_id: Option<i32>,
    write: impl FnOnce(&mut crate::db::DbConnection) -> QueryResult<T>,
) -> QueryResult<T> {
    conn.transaction(|conn| {
        let written = write(conn)?;
        if let Some(workspace_id) = workspace_id {
            crate::services::sla::restamp_open_tickets(conn, workspace_id)?;
        }
        Ok(written)
    })
}

// ---- Policies ----

pub async fn list_policies(mut tc: TenantConn, _auth: AuthContext) -> impl Responder {
    match tc.run(sla_admin::list_policies) {
        Ok(rows) => HttpResponse::Ok().json(rows),
        Err(e) => {
            error!(error = %e, "list sla policies failed");
            errors::internal("Failed to list SLA policies")
        }
    }
}

pub async fn create_policy(
    mut tc: TenantConn,
    body: web::Json<SlaPolicyBody>,
    auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let actor_uuid = auth.user_uuid;
    let body = body
        .into_inner()
        .with_checked_priority()
        .map_err(|m| ApiError::BadRequest(m.into()))?;
    body.check_targets()
        .map_err(|m| ApiError::BadRequest(m.into()))?;
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::create_policy(conn, body, Some(actor_uuid))
        })
    });
    match written {
        Ok(policy) => Ok(HttpResponse::Created().json(policy)),
        Err(e) => {
            error!(error = %e, "create sla policy failed");
            Err(ApiError::Internal("Failed to create SLA policy".into()))
        }
    }
}

pub async fn update_policy(
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<SlaPolicyBody>,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let id = path.into_inner();
    let body = body.into_inner();
    body.check_targets()
        .map_err(|m| ApiError::BadRequest(m.into()))?;
    // A filter saved before saving checked it may come back unchanged (the app
    // resends the whole policy to toggle its default): keep it as it is.
    // Reading it leniently already makes it match nothing.
    let stored = tc
        .run(|conn| sla_admin::stored_priority_filter(conn, id))
        .map_err(|_| ApiError::Internal("Failed to load SLA policy".into()))?;
    let body = if stored.is_some() && body.priority_filter == stored {
        body
    } else {
        body.with_checked_priority()
            .map_err(|m| ApiError::BadRequest(m.into()))?
    };
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::update_policy(conn, id, body)
        })
    });
    match written {
        Ok(policy) => Ok(HttpResponse::Ok().json(policy)),
        Err(e) => {
            error!(error = %e, id, "update sla policy failed");
            Err(ApiError::Internal("Failed to update SLA policy".into()))
        }
    }
}

pub async fn delete_policy(
    mut tc: TenantConn,
    path: web::Path<i32>,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let id = path.into_inner();
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::delete_policy(conn, id)
        })
    });
    match written {
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(e) => {
            error!(error = %e, id, "delete sla policy failed");
            Err(ApiError::Internal("Failed to delete SLA policy".into()))
        }
    }
}

// ---- Calendars ----

pub async fn list_calendars(mut tc: TenantConn, _auth: AuthContext) -> impl Responder {
    match tc.run(sla_admin::list_calendars) {
        Ok(rows) => HttpResponse::Ok().json(rows),
        Err(e) => {
            error!(error = %e, "list calendars failed");
            errors::internal("Failed to list working calendars")
        }
    }
}

pub async fn create_calendar(
    mut tc: TenantConn,
    body: web::Json<WorkingCalendarBody>,
    auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let actor_uuid = auth.user_uuid;
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::create_calendar(conn, body.into_inner(), Some(actor_uuid))
        })
    });
    match written {
        Ok(cal) => Ok(HttpResponse::Created().json(cal)),
        Err(e) => {
            error!(error = %e, "create calendar failed");
            Err(ApiError::Internal(
                "Failed to create working calendar".into(),
            ))
        }
    }
}

pub async fn update_calendar(
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<WorkingCalendarBody>,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let id = path.into_inner();
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::update_calendar(conn, id, body.into_inner())
        })
    });
    match written {
        Ok(cal) => Ok(HttpResponse::Ok().json(cal)),
        Err(e) => {
            error!(error = %e, id, "update calendar failed");
            Err(ApiError::Internal(
                "Failed to update working calendar".into(),
            ))
        }
    }
}

pub async fn delete_calendar(
    mut tc: TenantConn,
    path: web::Path<i32>,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let id = path.into_inner();
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::delete_calendar(conn, id)
        })
    });
    match written {
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(e) => {
            error!(error = %e, id, "delete calendar failed");
            Err(ApiError::Internal(
                "Failed to delete working calendar".into(),
            ))
        }
    }
}

// ---- Holidays ----

pub async fn list_holidays(
    mut tc: TenantConn,
    path: web::Path<i32>,
    _auth: AuthContext,
) -> impl Responder {
    let calendar_id = path.into_inner();
    match tc.run(|conn| sla_admin::list_holidays(conn, calendar_id)) {
        Ok(rows) => HttpResponse::Ok().json(rows),
        Err(e) => {
            error!(error = %e, calendar_id, "list holidays failed");
            errors::internal("Failed to list holidays")
        }
    }
}

pub async fn create_holiday(
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<WorkingCalendarHolidayBody>,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let calendar_id = path.into_inner();
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::create_holiday(conn, calendar_id, body.into_inner())
        })
    });
    match written {
        Ok(row) => Ok(HttpResponse::Created().json(row)),
        Err(diesel::result::Error::DatabaseError(
            diesel::result::DatabaseErrorKind::UniqueViolation,
            _,
        )) => Err(ApiError::BadRequest(
            "Holiday already exists for that date".into(),
        )),
        Err(e) => {
            error!(error = %e, calendar_id, "create holiday failed");
            Err(ApiError::Internal("Failed to create holiday".into()))
        }
    }
}

pub async fn delete_holiday(
    mut tc: TenantConn,
    path: web::Path<i32>,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let id = path.into_inner();
    let workspace_id = tc.workspace_id();
    let written = tc.run(|conn| {
        with_restamp(conn, workspace_id, |conn| {
            sla_admin::delete_holiday(conn, id)
        })
    });
    match written {
        Ok(_) => Ok(HttpResponse::NoContent().finish()),
        Err(e) => {
            error!(error = %e, id, "delete holiday failed");
            Err(ApiError::Internal("Failed to delete holiday".into()))
        }
    }
}

// ---- Live match counts ----

/// Upper bound on the ticket set the per-policy scan walks per call.
/// At 10k tickets the in-memory loop is still milliseconds, and the
/// counts stay useful as approximations above that. A workspace that
/// regularly hits this should move to materialised counts.
const POLICY_MATCH_SCAN_LIMIT: i64 = 10_000;

/// GET /api/admin/sla/policies/matches. Returns a map from policy
/// id to counts. Delegates to `services::sla::scan_open_ticket_buckets`
/// so the per-policy admin view and the workspace dashboard widget
/// share the same scan and bucketing rules.
///
/// Every configured policy counts, SLA on or off, so an admin can set
/// policies up before turning SLA on.
pub async fn policy_match_counts(mut tc: TenantConn, _auth: AuthContext) -> impl Responder {
    let result = tc.run(|conn| {
        crate::services::sla::scan_open_ticket_buckets_of(
            conn,
            POLICY_MATCH_SCAN_LIMIT,
            crate::repository::sla::PolicySet::Configured,
        )
    });
    match result {
        Ok(scan) => HttpResponse::Ok().json(scan.by_policy),
        Err(e) => {
            error!(error = %e, "policy match counts failed");
            errors::internal("Failed to compute policy match counts")
        }
    }
}

/// GET /api/sla/workspace-summary. Workspace-wide roll-up of the
/// same per-policy scan: total open tickets covered by any policy,
/// partitioned by pill state. Gated to technicians + admins so the
/// dashboard widget can show "3 breached, 7 at risk" at a glance
/// without exposing workspace-level urgency to end-users.
pub async fn workspace_summary(
    mut tc: TenantConn,
    _auth: AuthContext,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Agent)?;
    let result = tc
        .run(|conn| crate::services::sla::scan_open_ticket_buckets(conn, POLICY_MATCH_SCAN_LIMIT));
    match result {
        Ok(scan) => Ok(HttpResponse::Ok().json(scan.workspace_total)),
        Err(e) => {
            error!(error = %e, "sla workspace summary failed");
            Err(ApiError::Internal(
                "Failed to compute SLA workspace summary".into(),
            ))
        }
    }
}

// ---- Explain ("why this SLA?") ----

#[derive(Debug, Serialize)]
pub struct SlaExplain {
    /// Matched policy, or `None` when nothing matched and there's no
    /// workspace default (no pill renders client-side either).
    pub policy: Option<SlaExplainPolicy>,
    pub state: SlaExplainState,
    /// The ticket isn't timed (`services::sla::timing`): its SLA was removed
    /// or it was imported, or it predates SLA being turned back on. No policy
    /// applies to it until someone turns its SLA on.
    pub untimed: bool,
}

#[derive(Debug, Serialize)]
pub struct SlaExplainPolicy {
    pub id: i32,
    pub name: String,
    pub is_default: bool,
    /// When true the matched policy grants NO SLA — the popover explains why the
    /// ticket has no timer despite a policy matching.
    pub no_sla: bool,
    /// `"created"` or `"activated"` — when this policy's clock starts.
    pub clock_start: String,
    pub target_response_minutes: Option<i32>,
    pub target_resolution_minutes: Option<i32>,
    pub calendar: Option<SlaExplainCalendar>,
    /// Filters the matcher saw as a hit. Empty when the policy is the
    /// workspace default with no filters set.
    pub matched_filters: Vec<SlaExplainFilter>,
}

#[derive(Debug, Serialize)]
pub struct SlaExplainCalendar {
    pub id: i32,
    pub name: String,
    pub timezone: String,
}

#[derive(Debug, Serialize)]
pub struct SlaExplainState {
    /// The clock isn't counting: the state pauses it, or the ticket
    /// finished (as 1.1.11 and older clients read it).
    pub paused: bool,
    /// The ticket finished, so the clock stopped. Wins over `paused`.
    pub stopped: bool,
    pub state_name: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SlaExplainFilter {
    Priority { value: String },
    Category { id: i32, name: String },
    AssigneeGroup { id: i32, name: String },
}

/// GET /api/tickets/{id}/sla/explain. Visibility-gated by `TicketAccess`;
/// the matcher runs inside the user's tenant connection so RLS keeps
/// cross-workspace visibility off.
pub async fn explain_for_ticket(mut tc: TenantConn, access: TicketAccess) -> impl Responder {
    let ticket_id = access.ticket_id;
    let result: Result<Option<SlaExplain>, diesel::result::Error> =
        tc.run(|conn| {
            use crate::schema::{groups, ticket_categories, tickets, workflow_states};

            let ticket: Ticket = match tickets::table.find(ticket_id).first::<Ticket>(conn) {
                Ok(t) => t,
                Err(diesel::result::Error::NotFound) => return Ok(None),
                Err(e) => return Err(e),
            };

            let state: WorkflowState = workflow_states::table
                .find(ticket.workflow_state_id)
                .first(conn)?;

            // The engine's policies: none with SLA off, so nothing matches.
            let on_since =
                crate::repository::workspace_features::sla_on_since(conn, ticket.workspace_id)?;
            let untimed = crate::services::sla::is_untimed(&ticket, on_since);
            // An untimed ticket has no policy; with SLA off there are none.
            let policies: Vec<SlaPolicy> = if untimed {
                Vec::new()
            } else {
                crate::repository::sla::policies_in_force(conn, ticket.workspace_id)?
            };
            let group_ids = ticket
                .assignee_uuid
                .and_then(|u| crate::repository::groups::get_group_ids_for_user(conn, &u).ok())
                .unwrap_or_default();

            let explain_policy = crate::services::sla::pick_policy(&policies, &ticket, &group_ids)
                .map(|policy| {
                    // The calendar the engine measures on, which is the
                    // workspace default when the policy names none.
                    let calendar = crate::services::sla::load_calendar_for_policy(conn, policy)
                        .map(|(c, _)| SlaExplainCalendar {
                            id: c.id,
                            name: c.name,
                            timezone: c.timezone,
                        });

                    // Translate the filters the matcher accepted into typed
                    // entries so the frontend can render them with local
                    // copy + links rather than parsing strings.
                    let mut matched_filters: Vec<SlaExplainFilter> = Vec::new();
                    if let Some(ref p) = policy.priority_filter {
                        matched_filters.push(SlaExplainFilter::Priority {
                            value: explain_priority(p),
                        });
                    }
                    if let Some(cid) = policy.category_id_filter {
                        let name = ticket_categories::table
                            .find(cid)
                            .select(ticket_categories::name)
                            .first::<String>(conn)
                            .unwrap_or_else(|_| format!("#{cid}"));
                        matched_filters.push(SlaExplainFilter::Category { id: cid, name });
                    }
                    if let Some(gid) = policy.assignee_group_id_filter {
                        let name = groups::table
                            .find(gid)
                            .select(groups::name)
                            .first::<String>(conn)
                            .unwrap_or_else(|_| format!("#{gid}"));
                        matched_filters.push(SlaExplainFilter::AssigneeGroup { id: gid, name });
                    }

                    SlaExplainPolicy {
                        id: policy.id,
                        name: policy.name.clone(),
                        is_default: policy.is_default,
                        no_sla: policy.no_sla,
                        clock_start: policy.clock_start.clone(),
                        target_response_minutes: policy.target_response_minutes,
                        target_resolution_minutes: policy.target_resolution_minutes,
                        calendar,
                        matched_filters,
                    }
                });

            // The state's own effect: its pause flag, or stopped for a
            // finished ticket. A created-clock policy ignores the pause flag,
            // so in a pausing state this says paused while that policy's pill
            // keeps counting.
            let clock = crate::services::sla::StateClock::of(&state);
            Ok(Some(SlaExplain {
                policy: explain_policy,
                untimed,
                state: SlaExplainState {
                    // INTERIM(SLA clock enum on the wire, until app 1.2.0): a
                    // finished ticket says paused too, for 1.1.11 and older apps.
                    paused: clock != crate::services::sla::StateClock::Running,
                    stopped: clock == crate::services::sla::StateClock::Stopped,
                    state_name: state.name,
                },
            }))
        });

    match result {
        Ok(Some(explain)) => HttpResponse::Ok().json(explain),
        Ok(None) => errors::not_found_msg("Ticket not found"),
        Err(e) => {
            error!(error = %e, ticket_id, "sla explain failed");
            errors::internal("Failed to load SLA explain")
        }
    }
}

/// A stored priority filter as the explain view names it: by the priority it
/// means ("normal" is medium), or as stored when it names none.
fn explain_priority(filter: &str) -> String {
    crate::models::TicketPriority::parse(filter)
        .map_or_else(|| filter.to_string(), |p| p.as_str().to_string())
}

#[cfg(test)]
mod tests {
    //! Permission-boundary tests. Unlike most admin handlers, SLA
    //! endpoints gate via the `AuthContext` extractor (which queries
    //! the DB for the user's role rather than reading it from claims
    //! directly). The shared `claims_for` helper still works because
    //! it creates a real user row that AuthContext then loads.
    use super::*;
    use crate::test_helpers::{claims_for, setup_test_pool};
    use actix_web::test as actix_test;
    use actix_web::{http::StatusCode, App, HttpMessage};

    #[test]
    fn explain_names_a_filter_by_the_priority_it_means() {
        assert_eq!(explain_priority("normal"), "medium");
        assert_eq!(explain_priority("High"), "high");
        assert_eq!(explain_priority("critical"), "critical");
    }

    fn test_app(
        pool: crate::db::Pool,
    ) -> App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Config = (),
            Response = actix_web::dev::ServiceResponse<impl actix_web::body::MessageBody>,
            Error = actix_web::Error,
            InitError = (),
        >,
    > {
        App::new()
            .app_data(web::Data::new(pool))
            .route("/admin/sla/policies/{id}", web::delete().to(delete_policy))
    }

    #[actix_web::test]
    async fn delete_policy_requires_authentication() {
        // No claims in extensions -> AuthContext extractor errors with 401
        // (its Unauthorized variant), gate never reached.
        let pool = setup_test_pool();
        let app = actix_test::init_service(test_app(pool)).await;
        let req = actix_test::TestRequest::delete()
            .uri("/admin/sla/policies/1")
            .to_request();
        let resp = actix_test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn delete_policy_rejects_user_role() {
        let pool = setup_test_pool();
        let claims = claims_for(&pool, "user");
        let app = actix_test::init_service(test_app(pool.clone())).await;
        let req = actix_test::TestRequest::delete()
            .uri("/admin/sla/policies/1")
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }

    #[actix_web::test]
    async fn delete_policy_rejects_technician_role() {
        let pool = setup_test_pool();
        let claims = claims_for(&pool, "technician");
        let app = actix_test::init_service(test_app(pool.clone())).await;
        let req = actix_test::TestRequest::delete()
            .uri("/admin/sla/policies/1")
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }
}
