//! Feedback from the Help page: a problem report, a feature request or a
//! request for help, and the person's own list of what they sent.
//!
//! * `POST /api/feedback`: send one request of any kind.
//! * `POST /api/bug-reports`: the problem report as released apps send it.
//!   Same row, `kind = problem`; kept so their "Report a problem" works.
//! * `GET /api/feedback/mine`: Your requests, the caller's own, newest first.
//! * `GET /api/admin/bug-reports` and `PUT /api/admin/bug-reports/{id}`: the
//!   platform admin's list of every request, and the state and answer they
//!   set (the server's operators on a self-hosted server).
//!
//! Thin: parse and validate the body, normalise free text and the URL,
//! persist via the repository under the request's workspace actor, emit one
//! tracing line on success. No deduplication, no rate limit (deliberate user
//! action, low volume), no scrubbing beyond URL stripping and string
//! normalisation (the user is authenticated and the text fields are bounded).
//! Staff send feedback; a requester's help is the workspace's own portal.

use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::Pool;
use crate::errors::{self, ApiError};
use crate::extractors::{PlatformConn, TenantConn};
use crate::middleware::request_context::RequestContext;
use crate::models::{feedback_kind, feedback_state, NewBugReport, OwnFeedback, WorkspaceRole};
use crate::repository::bug_reports as repo;
use crate::services::feedback::{self, AnswerRequest};
use crate::utils::rbac;

const MAX_DESCRIPTION_LEN: usize = 4000;
/// The stored text's size limit (`bug_reports_description_size`, under 4096
/// bytes). Accented and non-Latin text reaches it before 4000 characters.
const MAX_DESCRIPTION_BYTES: usize = 4095;
const MAX_QUERY_LEN: usize = 256;
const MAX_URL_LEN: usize = 2048;
const MAX_USER_AGENT_LEN: usize = 512;
const MAX_BREADCRUMBS: usize = 10;
const MAX_BREADCRUMB_SUMMARY_LEN: usize = 256;

/// The problem report body released apps send to `POST /api/bug-reports`.
/// `#[serde(deny_unknown_fields)]` rejects rogue payloads at the parse step
/// instead of silently storing them.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateBugReportRequest {
    pub session_id: Uuid,
    pub build_sha: String,
    pub description: String,
    pub url: String,
    pub occurred_at: DateTime<Utc>,
    #[serde(default)]
    pub breadcrumbs: Vec<IncomingBreadcrumb>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub viewport: Option<IncomingViewport>,
}

/// `POST /api/feedback`. `context` is the page a problem was seen on and the
/// steps before it: a problem needs it, the other kinds may not carry it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateFeedbackRequest {
    pub kind: String,
    pub body: String,
    /// What the person searched for, when the request came from a search
    /// that found nothing.
    #[serde(default)]
    pub query: Option<String>,
    pub session_id: Uuid,
    pub build_sha: String,
    pub occurred_at: DateTime<Utc>,
    #[serde(default)]
    pub context: Option<ProblemContext>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProblemContext {
    pub url: String,
    #[serde(default)]
    pub breadcrumbs: Vec<IncomingBreadcrumb>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub viewport: Option<IncomingViewport>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IncomingBreadcrumb {
    /// "route" or "api". Validated post-parse.
    pub category: String,
    pub ts: i64,
    /// Free-form, capped to MAX_BREADCRUMB_SUMMARY_LEN at the
    /// handler. Captured client-side as a path string with no
    /// query/fragment.
    pub summary: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IncomingViewport {
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Serialize)]
pub struct CreateBugReportResponse {
    pub id: i64,
}

/// Feedback routes, mounted inside the authenticated `/api` scope in
/// main.rs. Sending and Your requests are staff in the workspace; the
/// admin list and its write are operator-only (`require_platform_admin`
/// inside the handler, like `admin_workspaces`).
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/bug-reports", web::post().to(create_bug_report))
        .route("/feedback", web::post().to(create_feedback))
        .route("/feedback/mine", web::get().to(list_own_feedback))
        .route("/admin/bug-reports", web::get().to(list_bug_reports))
        .route("/admin/bug-reports/{id}", web::put().to(answer_bug_report));
}

/// Query string for the operator list. Bounded/clamped in the handler.
#[derive(Debug, Deserialize)]
pub struct ListBugReportsQuery {
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
    /// One state only; `received` lists what nobody has read.
    #[serde(default)]
    pub state: Option<String>,
}

/// Platform-admin operator view: requests across every workspace, newest
/// first. Gated by `require_platform_admin`; reads cross-tenant through the
/// BYPASSRLS `PlatformConn`.
pub async fn list_bug_reports(
    req: HttpRequest,
    mut pc: PlatformConn,
    query: web::Query<ListBugReportsQuery>,
) -> Result<HttpResponse, ApiError> {
    rbac::require_platform_admin(&req)?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let offset = query.offset.unwrap_or(0).max(0);
    let state = match query.state.as_deref() {
        Some(s) if !feedback_state::ALL.contains(&s) => {
            return Err(ApiError::BadRequest("Unknown state".into()))
        }
        other => other.map(str::to_string),
    };
    match pc.run(|conn| repo::list_recent(conn, state.as_deref(), limit, offset)) {
        Ok(reports) => Ok(HttpResponse::Ok().json(reports)),
        Err(e) => Err(ApiError::Database(e)),
    }
}

/// `PUT /api/admin/bug-reports/{id}`: the platform admin sets a request's
/// state and answer, as the control plane's console does on Cloud
/// (`handlers::internal_feedback`). Found across workspaces, then written
/// pinned to the request's own workspace, so the answer mail reads that
/// workspace's settings and the sender's address there.
pub async fn answer_bug_report(
    req: HttpRequest,
    mut pc: PlatformConn,
    pool: web::Data<Pool>,
    path: web::Path<i64>,
    body: web::Json<AnswerRequest>,
) -> Result<HttpResponse, ApiError> {
    rbac::require_platform_admin(&req)?;
    let request_id = path.into_inner();
    let workspace_id = pc
        .run(|conn| repo::workspace_of(conn, request_id))?
        .ok_or_else(|| ApiError::NotFound("Request".into()))?;
    let actor = req
        .extensions()
        .get::<RequestContext>()
        .map(|c| c.actor.clone())
        .unwrap_or_else(|| crate::sync::actor::ActorContext::system("feedback:platform_admin"))
        .with_workspace(workspace_id);
    let fallback_base = std::env::var("FRONTEND_URL").unwrap_or_default();
    let body = body.into_inner();
    let answered = TenantConn::new(pool, actor).run_result(|conn| {
        feedback::set_state_and_answer(conn, workspace_id, request_id, body, &fallback_base)
    })?;
    tracing::info!(
        target: "nosdesk::bug_reports",
        bug_report_id = answered.report.id,
        feedback_state = %answered.report.state,
        mailed = answered.mailed,
        "feedback answered by a platform admin"
    );
    Ok(HttpResponse::Ok().json(answered.report))
}

/// Best-effort ops delivery after a report is committed. No-op when
/// `NOSDESK_OPS_EMAIL` is unset (self-host / dev with no ops mailbox). A failed
/// enqueue is logged, never surfaced: the report is already durable and the
/// operator view is the authoritative channel.
fn deliver_ops_alert(tc: &mut TenantConn, req: &HttpRequest, report: &crate::models::BugReport) {
    let ops_email = match std::env::var("NOSDESK_OPS_EMAIL") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => return,
    };
    let correlation_id = req
        .extensions()
        .get::<RequestContext>()
        .map(|c| c.correlation_id);
    if let Err(e) = tc.run(|conn| {
        crate::services::transactional_email::enqueue_bug_report_alert(
            conn,
            &ops_email,
            report,
            correlation_id,
        )
        .map(|_| ())
    }) {
        tracing::warn!(
            target: "nosdesk::bug_reports",
            error = %e,
            bug_report_id = report.id,
            "bug report ops alert enqueue failed; report still saved"
        );
    }
}

/// The calling person, from the request's actor.
fn caller(req: &HttpRequest) -> Option<Uuid> {
    req.extensions()
        .get::<RequestContext>()
        .and_then(|c| c.actor.uuid)
}

/// Persist a validated request and send the ops alert. Shared by both POSTs.
fn persist(req: &HttpRequest, tc: &mut TenantConn, new_report: NewBugReport) -> HttpResponse {
    match tc.run(|conn| repo::insert(conn, new_report)) {
        Ok(persisted) => {
            tracing::info!(
                target: "nosdesk::bug_reports",
                bug_report_id = persisted.id,
                kind = %persisted.kind,
                client_session_id = %persisted.session_id,
                build_sha = %persisted.build_sha,
                byte_count = persisted.description.len() as i64,
                "[FE] bug report received"
            );
            deliver_ops_alert(tc, req, &persisted);
            HttpResponse::Created().json(OwnFeedback::from(&persisted))
        }
        Err(e) => errors::db_error(&e),
    }
}

/// A problem's context, validated: (url, breadcrumbs, user agent, viewport).
type CheckedContext = (
    String,
    serde_json::Value,
    Option<String>,
    Option<serde_json::Value>,
);

fn check_context(
    url: &str,
    breadcrumbs: Vec<IncomingBreadcrumb>,
    user_agent: Option<&str>,
    viewport: Option<IncomingViewport>,
) -> Result<CheckedContext, &'static str> {
    let url = normalise_url(url)?;
    let breadcrumbs = build_breadcrumbs_value(breadcrumbs)?;
    let user_agent = user_agent.map(normalise_user_agent);
    let viewport = viewport.map(|v| serde_json::json!({ "w": v.w.max(0), "h": v.h.max(0) }));
    Ok((url, breadcrumbs, user_agent, viewport))
}

/// Authenticated POST from released apps' "Report a problem". The
/// `TenantConn` extractor pulls the workspace-pinned actor off
/// `RequestContext`; if there is no `RequestContext` the extractor returns
/// 401 before the body is even parsed.
pub async fn create_bug_report(
    req: HttpRequest,
    body: web::Json<CreateBugReportRequest>,
    mut tc: TenantConn,
) -> impl Responder {
    if let Err(e) = rbac::require_workspace_role(&req, WorkspaceRole::Agent) {
        return actix_web::ResponseError::error_response(&e);
    }
    let body = body.into_inner();

    let description = match normalise_description(body.description) {
        Ok(d) => d,
        Err(msg) => return errors::bad_request(msg),
    };
    if !is_valid_build_sha(&body.build_sha) {
        return errors::bad_request("Invalid build_sha");
    }
    let (url, breadcrumbs, user_agent, viewport) = match check_context(
        &body.url,
        body.breadcrumbs,
        body.user_agent.as_deref(),
        body.viewport,
    ) {
        Ok(c) => c,
        Err(msg) => return errors::bad_request(msg),
    };

    let new_report = NewBugReport {
        session_id: body.session_id,
        user_uuid: caller(&req),
        kind: feedback_kind::PROBLEM.to_string(),
        description,
        query: None,
        url: Some(url),
        breadcrumbs,
        build_sha: body.build_sha,
        user_agent,
        viewport,
        occurred_at: body.occurred_at,
    };
    persist(&req, &mut tc, new_report)
}

/// `POST /api/feedback`: one request of any kind. Answers 201 with the row
/// as Your requests shows it, `received`.
pub async fn create_feedback(
    req: HttpRequest,
    body: web::Json<CreateFeedbackRequest>,
    mut tc: TenantConn,
) -> impl Responder {
    if let Err(e) = rbac::require_workspace_role(&req, WorkspaceRole::Agent) {
        return actix_web::ResponseError::error_response(&e);
    }
    let body = body.into_inner();

    if !feedback::is_kind(&body.kind) {
        return errors::bad_request("Unknown kind");
    }
    let description = match normalise_description(body.body) {
        Ok(d) => d,
        Err(msg) => return errors::bad_request(msg),
    };
    if !is_valid_build_sha(&body.build_sha) {
        return errors::bad_request("Invalid build_sha");
    }
    let query = match body.query.map(normalise_query) {
        Some(Ok(q)) => q,
        Some(Err(msg)) => return errors::bad_request(msg),
        None => None,
    };
    let is_problem = body.kind == feedback_kind::PROBLEM;
    let (url, breadcrumbs, user_agent, viewport) = match (is_problem, body.context) {
        (true, Some(ctx)) => match check_context(
            &ctx.url,
            ctx.breadcrumbs,
            ctx.user_agent.as_deref(),
            ctx.viewport,
        ) {
            Ok((url, b, ua, vp)) => (Some(url), b, ua, vp),
            Err(msg) => return errors::bad_request(msg),
        },
        (true, None) => return errors::bad_request("A problem report needs its page"),
        (false, Some(_)) => {
            return errors::bad_request("Only a problem report carries a page and steps")
        }
        (false, None) => (None, serde_json::json!([]), None, None),
    };

    let new_report = NewBugReport {
        session_id: body.session_id,
        user_uuid: caller(&req),
        kind: body.kind,
        description,
        query,
        url,
        breadcrumbs,
        build_sha: body.build_sha,
        user_agent,
        viewport,
        occurred_at: body.occurred_at,
    };
    persist(&req, &mut tc, new_report)
}

#[derive(Debug, Serialize)]
pub struct OwnFeedbackResponse {
    pub requests: Vec<OwnFeedback>,
}

/// `GET /api/feedback/mine`: what the caller sent in this workspace, each
/// with its state and any answer. Only ever the caller's own.
pub async fn list_own_feedback(
    req: HttpRequest,
    mut tc: TenantConn,
) -> Result<HttpResponse, ApiError> {
    rbac::require_workspace_role(&req, WorkspaceRole::Agent)?;
    let person = caller(&req).ok_or_else(|| ApiError::Unauthorized("Unauthorized".into()))?;
    let requests = tc.run(|conn| repo::list_own(conn, person, repo::MAX_OWN))?;
    Ok(HttpResponse::Ok().json(OwnFeedbackResponse { requests }))
}

fn normalise_query(raw: String) -> Result<Option<String>, &'static str> {
    let cleaned = strip_invisible(&raw).trim().to_string();
    if cleaned.is_empty() {
        return Ok(None);
    }
    if cleaned.chars().count() > MAX_QUERY_LEN {
        return Err("Search text is too long");
    }
    Ok(Some(cleaned))
}

fn normalise_description(raw: String) -> Result<String, &'static str> {
    let cleaned = strip_invisible(&raw).trim().to_string();
    if cleaned.is_empty() {
        return Err("Description is required");
    }
    if cleaned.chars().count() > MAX_DESCRIPTION_LEN || cleaned.len() > MAX_DESCRIPTION_BYTES {
        return Err("Description is too long. Shorten it and send again.");
    }
    Ok(cleaned)
}

fn normalise_url(raw: &str) -> Result<String, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("url is required");
    }
    let is_safe_scheme = trimmed.starts_with('/')
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://");
    if !is_safe_scheme {
        return Err("Unsupported url scheme");
    }
    // Strip query + fragment.
    let mut stripped: &str = trimmed;
    if let Some(idx) = stripped.find('?') {
        stripped = &stripped[..idx];
    }
    if let Some(idx) = stripped.find('#') {
        stripped = &stripped[..idx];
    }
    let mut out = strip_invisible(stripped);
    if out.len() > MAX_URL_LEN {
        out.truncate(MAX_URL_LEN);
    }
    Ok(out)
}

fn is_valid_build_sha(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    s.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
}

fn normalise_user_agent(raw: &str) -> String {
    let mut out: String = strip_invisible(raw)
        .chars()
        .filter(|c| !matches!(*c, '<' | '>' | '&' | '"'))
        .collect();
    if out.chars().count() > MAX_USER_AGENT_LEN {
        out = out.chars().take(MAX_USER_AGENT_LEN).collect();
    }
    out
}

fn build_breadcrumbs_value(
    raw: Vec<IncomingBreadcrumb>,
) -> Result<serde_json::Value, &'static str> {
    if raw.len() > MAX_BREADCRUMBS {
        return Err("breadcrumbs exceeds maximum entries");
    }
    let mut out = Vec::with_capacity(raw.len());
    for crumb in raw {
        let category = match crumb.category.as_str() {
            "route" | "api" => crumb.category,
            _ => return Err("breadcrumb category must be route or api"),
        };
        let summary: String = strip_invisible(&crumb.summary)
            .chars()
            .take(MAX_BREADCRUMB_SUMMARY_LEN)
            .collect();
        out.push(serde_json::json!({
            "category": category,
            "ts": crumb.ts,
            "summary": summary,
        }));
    }
    Ok(serde_json::Value::Array(out))
}

/// Strip NUL bytes and replace lone UTF-16 surrogates so the value
/// survives Postgres jsonb / text storage. Also drops most C0
/// controls (keep `\n` and `\t`).
fn strip_invisible(s: &str) -> String {
    s.chars()
        .filter_map(|c| {
            let code = c as u32;
            if c == '\u{0000}' {
                None
            } else if (0xD800..=0xDFFF).contains(&code) {
                Some('\u{FFFD}')
            } else if (0x01..=0x08).contains(&code)
                || (0x0B..=0x0C).contains(&code)
                || (0x0E..=0x1F).contains(&code)
                || code == 0x7F
            {
                None
            } else {
                Some(c)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_strips_query_and_fragment() {
        let out = normalise_url("/tickets/1?token=secret#access_token=xyz").unwrap();
        assert_eq!(out, "/tickets/1");
    }

    #[test]
    fn url_rejects_javascript_scheme() {
        assert!(normalise_url("javascript:alert(1)").is_err());
    }

    #[test]
    fn url_accepts_absolute_https() {
        assert_eq!(
            normalise_url("https://example.com/x").unwrap(),
            "https://example.com/x"
        );
    }

    #[test]
    fn description_requires_non_empty() {
        assert!(normalise_description("   ".into()).is_err());
        assert_eq!(normalise_description("  hi  ".into()).unwrap(), "hi");
    }

    #[test]
    fn description_is_capped_by_its_stored_size_as_well_as_characters() {
        // 2100 accented characters are under 4000 characters but over the
        // 4096 bytes the table holds; 1400 CJK characters are 4200 bytes.
        assert!(normalise_description("é".repeat(2100)).is_err());
        assert!(normalise_description("漢".repeat(1400)).is_err());
        assert!(normalise_description("é".repeat(2000)).is_ok());
        assert!(normalise_description("a".repeat(4000)).is_ok());
        assert!(normalise_description("a".repeat(4001)).is_err());
    }

    #[test]
    fn build_sha_validator_rejects_funny_chars() {
        assert!(is_valid_build_sha("abc123"));
        assert!(is_valid_build_sha("dev-1234"));
        assert!(!is_valid_build_sha(""));
        assert!(!is_valid_build_sha("bad sha"));
        assert!(!is_valid_build_sha("../etc/passwd"));
    }

    #[test]
    fn user_agent_strips_tag_chars_and_caps_length() {
        let raw = "Mozilla/<script>alert(1)</script>".to_string();
        let cleaned = normalise_user_agent(&raw);
        assert!(!cleaned.contains('<'));
        assert!(!cleaned.contains('>'));
    }

    #[test]
    fn breadcrumb_category_must_be_known() {
        let raw = vec![IncomingBreadcrumb {
            category: "click".to_string(),
            ts: 0,
            summary: "x".to_string(),
        }];
        assert!(build_breadcrumbs_value(raw).is_err());
    }

    #[test]
    fn breadcrumbs_cap_enforced() {
        let raw: Vec<IncomingBreadcrumb> = (0..15)
            .map(|i| IncomingBreadcrumb {
                category: "route".to_string(),
                ts: i,
                summary: format!("/r/{i}"),
            })
            .collect();
        assert!(build_breadcrumbs_value(raw).is_err());
    }

    #[test]
    fn strip_invisible_drops_nul_and_control_chars() {
        // Rust `str` cannot legally contain a lone UTF-16 surrogate
        // (it would be invalid UTF-8) so the surrogate branch of
        // strip_invisible is defence-in-depth against `unsafe`
        // callers; only safely-constructable inputs are testable
        // here. NUL and a C0 control are the realistic cases.
        let s = format!("ok{}bell{}", '\u{0000}', '\u{0007}');
        let out = strip_invisible(&s);
        assert!(!out.contains('\u{0000}'));
        assert!(!out.contains('\u{0007}'));
        assert!(out.contains("ok"));
        assert!(out.contains("bell"));
    }
}
