//! `POST /api/mcp`: the Model Context Protocol endpoint agents reach with an
//! API token.
//!
//! Mounted inside the authenticated `/api` scope, so the request has already
//! passed the auth funnel: the token is valid, its holder is seated in its
//! workspace, the workspace is pinned, and the route's scope check
//! (`mcp:read` or wider) has run. This handler adds what is particular to
//! MCP: the credential must be an API token, the token's writes are marked as
//! made through MCP, and each tool call is audited. The protocol is
//! `services::mcp`; the tools are `services::tools`.

use std::time::Instant;

use actix_web::dev::ServiceRequest;
use actix_web::{web, FromRequest, HttpMessage, HttpRequest, HttpResponse};
use tracing::{info, warn};

use crate::extractors::TenantConn;
use crate::middleware::api_token::ApiTokenRequest;
use crate::middleware::{RateLimit, RequestContext};
use crate::models::Claims;
use crate::services::mcp::{self, Message};
use crate::services::tools::ToolCtx;

/// The MCP route, unthrottled beyond the `/api` scope's own limit. Tests
/// mount this; the server mounts [`config_limited`].
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(resource());
}

/// The MCP route with its per-token quota.
pub fn config_limited(
    limiter: web::Data<crate::middleware::rate_limit::RequestLimiter>,
) -> impl FnOnce(&mut web::ServiceConfig) {
    move |cfg| {
        // Registered on the resource, so it runs after the scope's auth wrap
        // and can key on the token; the resource's limiter shadows the
        // app-level one for this route only.
        cfg.service(resource().app_data(limiter).wrap(RateLimit));
    }
}

fn resource() -> actix_web::Resource {
    web::resource("/mcp")
        .route(web::post().to(mcp_post))
        // Streamable HTTP's GET opens a server-to-client stream and DELETE
        // ends a session; a stateless tools server offers neither.
        .route(web::get().to(method_not_allowed))
        .route(web::delete().to(method_not_allowed))
}

/// The per-token quota's key: the token, so one busy agent spends its own
/// allowance and not its office's address. Unkeyed (not counted) without a
/// token, which the handler refuses anyway.
pub fn rate_limit_key(req: &ServiceRequest) -> Option<String> {
    req.extensions()
        .get::<ApiTokenRequest>()
        .map(|t| format!("mcp:{}", t.token_uuid))
}

async fn method_not_allowed() -> HttpResponse {
    let mut resp = crate::errors::with_fields(
        actix_web::http::StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
        "The MCP endpoint takes POST",
        serde_json::Value::Null,
    );
    resp.headers_mut().insert(
        actix_web::http::header::ALLOW,
        actix_web::http::header::HeaderValue::from_static("POST"),
    );
    resp
}

async fn mcp_post(req: HttpRequest, body: web::Bytes) -> HttpResponse {
    // An agent authenticates with an API token, which an admin can narrow and
    // revoke on its own. A browser session or the app's session token isn't
    // one.
    let Some(token) = req.extensions().get::<ApiTokenRequest>().copied() else {
        return crate::errors::unauthorized("The MCP endpoint takes an API token");
    };
    let scope = match req.extensions().get::<Claims>() {
        Some(claims) => claims.scope.clone(),
        None => return crate::errors::unauthorized("Authentication required"),
    };
    // Writes a tool makes record that they came through MCP and with which
    // token. Set here, from the authenticated token, never from a header.
    if let Some(ctx) = req.extensions_mut().get_mut::<RequestContext>() {
        ctx.actor.reference = Some(format!("mcp:{}", token.token_uuid));
    }

    let message = match mcp::parse(&body) {
        Ok(message) => message,
        Err(error) => return HttpResponse::Ok().json(error),
    };
    let (id, method, params) = match message {
        Message::Request { id, method, params } => (id, method, params),
        Message::Notification { .. } | Message::Response => {
            return HttpResponse::Accepted().finish()
        }
    };

    let ctx = ToolCtx::new(req.clone(), &scope);
    let started = Instant::now();
    let (response, outcome) = mcp::handle_request(&ctx, id, &method, params).await;
    if let Some(outcome) = outcome {
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        info!(
            tool = outcome.tool,
            outcome = outcome.outcome,
            elapsed_ms = duration_ms,
            "MCP tool call"
        );
        audit(&req, token, &outcome, duration_ms).await;
    }
    HttpResponse::Ok().json(response)
}

/// Record the call in the workspace's audit trail. A failure is logged, not
/// returned: by now a write has happened and the agent must hear its result.
async fn audit(req: &HttpRequest, token: ApiTokenRequest, outcome: &mcp::CallOutcome, ms: u64) {
    let record = crate::repository::mcp::ToolCallRecord {
        tool: outcome.tool,
        token_uuid: token.token_uuid,
        outcome: outcome.outcome,
        duration_ms: ms,
        ticket_number: outcome.ticket_number,
        page_id: outcome.page_id,
    };
    let written = match TenantConn::extract(req).await {
        Ok(mut tc) => tc
            .run(|conn| crate::repository::mcp::record_tool_call(conn, &record))
            .map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    if let Err(error) = written {
        warn!(error = %error, tool = outcome.tool, "MCP tool call audit write failed");
    }
}
