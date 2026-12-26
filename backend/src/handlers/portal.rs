//! Customer portal session: establishment and authorization.
//!
//! The portal is the authenticated surface for ticket SUBMITTERS (baseline
//! `users` rows, role `Member`), served per-tenant on `<slug>.nosdesk.app`. It
//! is a separate principal realm from the agent app: portal sessions carry the
//! `portal` token scope (refused on the agent surface, see
//! [`crate::middleware::cookie_auth::enforce_workspace_membership`]) and their
//! own cookie names.
//!
//! This module owns the two security-critical primitives:
//!
//! - [`establish_portal_session`] mints a portal session (token + refresh +
//!   CSRF, reusing the agent session machinery) and sets the portal cookies.
//!   The magic-link callback calls it once email ownership is proven.
//! - [`authorize_portal_request`] is the per-request gate: a valid portal token
//!   whose bound workspace matches the request's resolved ORIGIN, for a user
//!   who is a member of that workspace. Split out (like the agent gate) so it
//!   is unit-testable independently of the actix middleware that will wrap it.

use std::future::{ready, Ready};
use std::sync::Arc;

use actix_web::body::MessageBody;
use actix_web::cookie::Cookie;
use actix_web::dev::{Payload, ServiceRequest, ServiceResponse};
use actix_web::middleware::Next;
use actix_web::{web, Error, FromRequest, HttpMessage, HttpRequest, HttpResponse, Responder};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::db::{DbConnection, Pool};
use crate::errors::{self, ApiError};
use crate::extractors::{TenantConn, WorkspaceContext};
use crate::middleware::cookie_auth::{require_portal_membership, PORTAL_SCOPE};
use crate::models::{Claims, ContentFormat, NewComment, NewTicket, Ticket, TicketPriority, User};
use crate::repository::ticket_visibility::{
    can_view_ticket, visible_tickets_query, TicketScope, VisibilityContext,
};
use crate::schema::tickets;
use crate::services::search::SearchService;
use crate::utils::jwt::JwtUtils;
use crate::utils::reset_tokens::{ResetTokenUtils, TokenType};
use diesel::prelude::*;

/// Public portal sign-in routes, mounted inside the rate-limited
/// `/api/portal/auth` scope in main.rs (paths are scope-relative).
pub fn auth_config(cfg: &mut web::ServiceConfig) {
    cfg.route("/magic-link", web::post().to(request_magic_link))
        .route("/callback", web::get().to(magic_link_landing))
        .route("/callback", web::post().to(magic_link_callback))
        .route("/ticket", web::get().to(ticket_link_callback))
        .route("/code", web::post().to(sign_in_with_code))
        .route("/handoff", web::get().to(portal_handoff_callback))
        // The portal refresh cookie is Path-scoped to exactly this route.
        .route("/refresh", web::post().to(refresh_portal_session));
}

/// Authenticated customer-portal routes, mounted inside the `/api/portal` scope
/// in main.rs (the scope keeps its `portal_auth_middleware` wrap).
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/me", web::get().to(get_me))
        .route("/logout", web::post().to(logout))
        .route("/tickets", web::get().to(list_my_tickets))
        .route("/tickets", web::post().to(create_my_ticket))
        .route("/request-types", web::get().to(list_request_types))
        .route("/places", web::get().to(list_places))
        .route("/notice", web::get().to(get_notice))
        .route(
            "/events",
            web::get().to(crate::handlers::portal_events::portal_events),
        )
        .route("/notices/{id}/follow", web::post().to(follow_notice))
        .route(
            "/tickets/by-number/{number}",
            web::get().to(get_my_ticket_by_number),
        )
        .route("/tickets/{id}", web::get().to(get_my_ticket))
        .route("/tickets/{id}/comments", web::post().to(reply_to_my_ticket))
        .route("/tickets/{id}/resolve", web::post().to(resolve_my_ticket))
        .route("/tickets/{id}/seen", web::post().to(mark_seen))
        .route(
            "/tickets/{id}/participants",
            web::post().to(add_participant),
        )
        .route(
            "/tickets/{id}/participants/{user_uuid}",
            web::delete().to(remove_participant),
        )
        .route(
            "/tickets/{id}/attachments/{attachment_id}",
            web::get().to(download_attachment),
        )
        .route("/files", web::post().to(upload_file));
}

/// The authenticated portal principal for a request: a customer (`user_uuid`)
/// acting within one workspace (resolved from the portal origin and confirmed
/// against the token's binding). Published into request extensions for portal
/// handlers, the portal analogue of the agent `WorkspaceContext` + `Claims`.
#[derive(Debug, Clone)]
pub struct PortalContext {
    pub user_uuid: Uuid,
    pub workspace_id: i32,
    pub workspace_uuid: Uuid,
    /// What the session reaches, from its session record.
    pub scope: PortalScope,
}

/// What a portal session reaches. A session opened from a "View request" or
/// approval link reaches that one ticket; signing in reaches everything the
/// person may see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortalScope {
    Full,
    Ticket(i32),
}

impl PortalContext {
    /// The tickets this session may read: the person's own requests and the
    /// ones they were added to, plus (when the workspace shares by domain) the
    /// requests of people at their verified, non-free-mail domain, leaving out
    /// requests raised by staff unless the workspace includes them; for a
    /// link's session, only its ticket. The one place a portal handler gets a
    /// [`VisibilityContext`] (`tests/it/portal_visibility_builder_lint.rs`).
    pub(crate) fn visibility(&self, conn: &mut DbConnection) -> QueryResult<VisibilityContext> {
        let base = shared_visibility(conn, self.user_uuid)?;
        self.scoped(conn, base)
    }

    /// [`Self::visibility`] without other people's shared requests: the
    /// person's own requests and the ones they were added to. Writes use this.
    pub(crate) fn own_visibility(&self, conn: &mut DbConnection) -> QueryResult<VisibilityContext> {
        self.scoped(conn, VisibilityContext::requester_only(self.user_uuid))
    }

    fn scoped(
        &self,
        conn: &mut DbConnection,
        base: VisibilityContext,
    ) -> QueryResult<VisibilityContext> {
        match self.scope {
            PortalScope::Full => Ok(base),
            PortalScope::Ticket(ticket_id) => Ok(base.limited_to(TicketScope {
                ticket_id,
                merged_into: crate::repository::ticket_merge::merge_destination(conn, ticket_id)?,
            })),
        }
    }

    /// Whether this session may act on `ticket_id`, for routes that decide
    /// access by something other than ticket visibility (an approver's own
    /// approvals). Ticket reads go through [`Self::visibility`].
    pub(crate) fn reaches(&self, ticket_id: i32) -> bool {
        match self.scope {
            PortalScope::Full => true,
            PortalScope::Ticket(scoped) => scoped == ticket_id,
        }
    }

    /// The places reader this session is (location 1.2, P16): the person as
    /// a requester, whatever their role elsewhere, since the portal is the
    /// requester's view. `None` for a session opened from a ticket's link:
    /// someone who hasn't signed in, a guest among them, sees no place.
    pub(crate) fn place_reader(&self) -> Option<crate::repository::places::PlaceReader> {
        match self.scope {
            PortalScope::Full => Some(crate::repository::places::PlaceReader::Requester {
                user: self.user_uuid,
            }),
            PortalScope::Ticket(_) => None,
        }
    }

    /// The refusal for what only a signed-in session may do (raise a new
    /// request), when this session was opened from a ticket's link.
    pub(crate) fn refuse_unless_full(&self) -> Option<HttpResponse> {
        match self.scope {
            PortalScope::Full => None,
            PortalScope::Ticket(_) => Some(errors::forbidden(
                "Sign in to do this; this session opened one request from its link",
            )),
        }
    }
}

/// Authorize a portal request from its validated token claims and the
/// origin-resolved workspace context.
///
/// Fail-closed checks, all collapsing to 403 so nothing about workspace or
/// membership existence leaks:
///
/// 1. The token is portal-scoped (an agent token must not act as a customer).
/// 2. The token is workspace-bound and that binding equals the workspace the
///    request's ORIGIN resolved to. This is what stops a portal token minted
///    for tenant A from being replayed onto tenant B's portal origin.
/// 3. The subject is a member of that workspace in any role (the baseline
///    `Member` row a customer holds), RLS-pinned.
pub fn authorize_portal_request(
    req: &ServiceRequest,
    conn: &mut DbConnection,
    claims: &Claims,
) -> Result<PortalContext, Error> {
    if claims.scope != PORTAL_SCOPE {
        return Err(crate::errors::forbidden_error("Not a portal session"));
    }

    let token_workspace = claims.workspace_uuid.ok_or_else(|| {
        crate::errors::forbidden_error("Portal session is not bound to a workspace")
    })?;

    let origin_ctx = req
        .extensions()
        .get::<WorkspaceContext>()
        .cloned()
        .ok_or_else(|| crate::errors::forbidden_error("No workspace for this origin"))?;

    if token_workspace != origin_ctx.workspace_uuid {
        // Token minted for a different tenant than the origin serves.
        return Err(crate::errors::forbidden_error(
            "Portal session does not match this workspace",
        ));
    }

    let user_uuid = Uuid::parse_str(&claims.sub)
        .map_err(|_| crate::errors::forbidden_error("Not a member of this workspace"))?;
    require_portal_membership(conn, origin_ctx.workspace_id, user_uuid)?;

    // The session record holds the scope, so a refreshed token keeps it. A
    // portal token always names its session; without one there is nothing to
    // read the scope from, so it is refused like an ended session.
    let sid = claims
        .session_uuid()
        .ok_or_else(|| crate::errors::unauthorized_error("Session ended"))?;
    // A session bound to another workspace is refused here, whatever its
    // token says (design 3.6).
    match crate::repository::active_sessions::bound_workspace(conn, &sid) {
        Ok(Some(ws)) if ws != origin_ctx.workspace_id => {
            return Err(crate::errors::forbidden_error(
                "Portal session does not match this workspace",
            ));
        }
        Ok(_) => {}
        Err(diesel::result::Error::NotFound) => {
            return Err(crate::errors::unauthorized_error("Session ended"));
        }
        Err(_) => return Err(crate::errors::internal_error("Session lookup failed")),
    }
    let scope = match crate::repository::active_sessions::ticket_scope(conn, &sid) {
        Ok(Some(ticket_id)) => PortalScope::Ticket(ticket_id),
        Ok(None) => PortalScope::Full,
        Err(diesel::result::Error::NotFound) => {
            return Err(crate::errors::unauthorized_error("Session ended"));
        }
        Err(_) => return Err(crate::errors::internal_error("Session lookup failed")),
    };

    Ok(PortalContext {
        user_uuid,
        workspace_id: origin_ctx.workspace_id,
        workspace_uuid: origin_ctx.workspace_uuid,
        scope,
    })
}

/// The cookies + CSRF value that make up a freshly minted portal session,
/// ready to attach to either a JSON response (XHR) or a redirect (the
/// magic-link callback's top-level navigation).
pub struct PortalSessionCookies {
    pub(crate) access: Cookie<'static>,
    pub(crate) refresh: Cookie<'static>,
    pub(crate) csrf: Cookie<'static>,
    csrf_token: String,
}

/// Sign a person in to an embedded portal (the help widget, the Teams tab):
/// a short session for that host and a portal access token in the body. No
/// cookies, which a framed page can't rely on; the page keeps the token in
/// memory and asks its host to sign the person in again when it lapses.
pub(crate) fn embedded_sign_in(
    req: &HttpRequest,
    pool: &crate::db::Pool,
    host: crate::repository::active_sessions::EmbedHost,
    user_uuid: Uuid,
    workspace_uuid: Uuid,
) -> HttpResponse {
    let Ok(mut conn) = pool.get() else {
        return crate::errors::internal("Couldn't sign you in");
    };
    let Ok(user) = crate::repository::users::find_active_by_uuid(&user_uuid, &mut conn) else {
        tracing::info!("embedded sign-in refused (inactive account)");
        return crate::errors::unauthorized("That sign-in didn't work");
    };
    let ip =
        crate::utils::client_ip::from_http_request(req).and_then(|ip| ip.to_string().parse().ok());
    let user_agent = req
        .headers()
        .get("User-Agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.chars().take(500).collect());
    let workspace_id = crate::repository::workspaces::find_by_uuid(&mut conn, workspace_uuid)
        .ok()
        .flatten()
        .map(|w| w.id);
    let Some(workspace_id) = workspace_id else {
        return crate::errors::internal("Couldn't sign you in");
    };
    let session = match crate::repository::active_sessions::embedded_session(
        &mut conn,
        host,
        user.uuid,
        workspace_id,
        ip,
        user_agent,
    ) {
        Ok(s) => s,
        Err(e) => {
            tracing::error!(error = ?e, "embedded sign-in: session failed");
            return crate::errors::internal("Couldn't sign you in");
        }
    };
    match crate::utils::jwt::JwtUtils::create_portal_token(
        &user,
        workspace_uuid,
        &session.session_id,
    ) {
        Ok(access_token) => HttpResponse::Ok().json(serde_json::json!({
            "access_token": access_token,
            "expires_in": crate::repository::active_sessions::EMBEDDED_SESSION_MINUTES * 60,
        })),
        Err(_) => crate::errors::internal("Couldn't sign you in"),
    }
}

/// Mint a portal session for `user` within `workspace_uuid`: create the session
/// record and the portal token bundle, returning the cookies to set. Reuses the
/// agent session machinery wholesale (`create_session_record`, refresh-token
/// rotation, CSRF); only the access token's scope/binding and the cookie names
/// are portal-specific.
///
/// `proof` is what the sign-in checked: a redeemed code or sign-in link proved
/// the mailbox (`Credential`), so the new session counts as confirmed for the
/// step-up window. A ticket's link and the app's hand-off prove nothing new.
///
/// `proven_by` is whose sign-in it was (design 3.6): the account's own (a
/// password, passkey or deployment identity, or mailbox proof of one of its
/// own trusted addresses), or the workspace's vouch or a proof in it. The
/// session is bound to the workspace either way.
pub(crate) fn mint_portal_session(
    user: &User,
    workspace_uuid: Uuid,
    request: &HttpRequest,
    conn: &mut DbConnection,
    scope: PortalScope,
    proof: crate::handlers::auth::SignInProof<'_>,
    proven_by: crate::models::ProvenBy,
) -> Result<PortalSessionCookies, ApiError> {
    let workspace_id = crate::repository::workspaces::find_by_uuid(conn, workspace_uuid)
        .ok()
        .flatten()
        .map(|w| w.id)
        .ok_or_else(|| ApiError::Internal("Failed to establish session".into()))?;
    let session = crate::handlers::auth::create_session_record(
        &user.uuid,
        request,
        conn,
        proof,
        proven_by,
        Some(workspace_id),
    )
    .map_err(|e| {
        tracing::error!(error = ?e, "portal session: failed to create session record");
        ApiError::Internal("Failed to establish session".into())
    })?;
    if let PortalScope::Ticket(ticket_id) = scope {
        crate::repository::active_sessions::limit_to_ticket(conn, &session.session_id, ticket_id)
            .map_err(|e| {
            tracing::error!(error = ?e, "portal session: failed to limit it to its ticket");
            ApiError::Internal("Failed to establish session".into())
        })?;
    }

    let family_id = Uuid::new_v4();
    let tokens = crate::utils::jwt::helpers::create_portal_tokens(
        user,
        workspace_uuid,
        &session.session_id,
        &family_id,
        conn,
    )?;

    Ok(PortalSessionCookies {
        access: crate::utils::cookies::create_portal_access_cookie(&tokens.access_token),
        refresh: crate::utils::cookies::create_portal_refresh_cookie(
            &tokens.refresh_token,
            tokens.expires_at,
        ),
        csrf: crate::utils::cookies::create_portal_csrf_cookie(
            &tokens.csrf_token,
            tokens.expires_at,
        ),
        csrf_token: tokens.csrf_token,
    })
}

/// Establish a portal session and return a JSON response carrying the portal
/// cookies. Called once a login flow has proven the customer's email
/// ownership, `proven_by` saying whose sign-in that was.
pub fn establish_portal_session(
    user: &User,
    workspace_uuid: Uuid,
    request: &HttpRequest,
    conn: &mut DbConnection,
    proven_by: crate::models::ProvenBy,
) -> Result<HttpResponse, ApiError> {
    let session = mint_portal_session(
        user,
        workspace_uuid,
        request,
        conn,
        PortalScope::Full,
        crate::handlers::auth::SignInProof::Credential,
        proven_by,
    )?;
    Ok(HttpResponse::Ok()
        .cookie(session.access)
        .cookie(session.refresh)
        .cookie(session.csrf)
        .json(json!({
            "success": true,
            "csrf_token": session.csrf_token,
            "workspace_uuid": workspace_uuid,
        })))
}

/// `POST /api/portal/auth/refresh` — rotate a customer-portal session.
///
/// The portal refresh cookie has always been `Path`-scoped to this route, but
/// the route did not exist, so a portal session simply died when the 15-minute
/// access cookie expired. The route existing does not by itself fix that: no
/// portal client calls it yet, so the sessions still die until one does. What
/// it fixes now is the shape, so that when a client is written it rotates
/// through the audited path instead of growing its own.
///
/// Rotation runs through [`rotate_refresh_family`], the same code the agent
/// endpoint uses, so reuse detection, family revocation and the absolute
/// session ceiling behave identically here. The two realm-specific parts are
/// passed in: the portal audience, which refuses an agent token presented here
/// just as the agent endpoint refuses a portal one, and the portal access
/// token, which is scoped and bound to this workspace.
pub async fn refresh_portal_session(
    db_pool: web::Data<crate::db::Pool>,
    request: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    // Read from extensions rather than via the extractor, matching
    // `magic_link_callback` in this same origin-resolved scope: an unknown
    // origin is a 400, not a 500.
    let Some(ctx) = request.extensions().get::<WorkspaceContext>().cloned() else {
        return Err(ApiError::BadRequest("No workspace for this origin".into()));
    };

    let Some(refresh_raw) = request
        .cookie(&crate::utils::cookies::cookie_name(
            crate::utils::cookies::PORTAL_REFRESH_TOKEN_COOKIE,
        ))
        .map(|c| c.value().to_string())
        .filter(|t| !t.is_empty())
    else {
        // Sets no cookies, like the agent refresh: see `auth::refresh_token`.
        crate::middleware::request_context::record_canonical(&request, "outcome", "no_token");
        return Err(ApiError::Unauthorized("Refresh token not found".into()));
    };

    let mut conn = crate::handlers::helpers::db_conn(&db_pool)?;

    let workspace_uuid = ctx.workspace_uuid;
    let workspace_id = ctx.workspace_id;
    let rotated = crate::handlers::auth::rotate_refresh_family(
        &mut conn,
        &request,
        &refresh_raw,
        crate::models::REFRESH_AUDIENCE_PORTAL,
        |conn, user, session_id| {
            // A refresh cookie proves a portal session existed, not that it was
            // for the workspace this origin serves. Re-check membership on
            // every rotation so a removed customer's session dies at the next
            // refresh, and so a cookie replayed at another tenant's origin
            // never mints a token bound to that tenant. Running it here, inside
            // the mint, means the refusal lands before the family is rotated.
            //
            // Refuse without revoking the family, unlike the realm mismatch
            // above it. That one can only be a copied credential; this one
            // cannot be told apart from the ordinary case of a customer whose
            // membership was removed, and burning their family adds nothing
            // once the refresh is already refused.
            require_portal_membership(conn, workspace_id, user.uuid).map_err(|e| {
                // A failed lookup is the database, not a lost membership.
                if e.as_response_error().status_code().is_server_error() {
                    ApiError::ServiceUnavailable("Couldn't refresh the session. Try again.".into())
                } else {
                    ApiError::Unauthorized("Invalid or expired refresh token".into())
                }
            })?;
            crate::utils::jwt::JwtUtils::create_portal_token(user, workspace_uuid, session_id)
                .map_err(|_| ApiError::Internal("Failed to create access token".into()))
        },
    )?;

    // Portal clients are browsers, so the rotated tokens go back as cookies
    // only; there is no bearer mode to serve here.
    let csrf_token = crate::utils::csrf::generate_csrf_token();
    Ok(HttpResponse::Ok()
        .cookie(crate::utils::cookies::create_portal_access_cookie(
            &rotated.access_token,
        ))
        .cookie(crate::utils::cookies::create_portal_refresh_cookie(
            &rotated.refresh_token,
            rotated.expires_at,
        ))
        .cookie(crate::utils::cookies::create_portal_csrf_cookie(
            &csrf_token,
            rotated.expires_at,
        ))
        .json(json!({
            "success": true,
            "csrf_token": csrf_token,
            "workspace_uuid": workspace_uuid,
        })))
}

// --- Magic-link sign-in ---

#[derive(Deserialize)]
pub struct MagicLinkRequest {
    pub email: String,
}

#[derive(Deserialize)]
pub struct MagicLinkCallbackQuery {
    pub token: String,
}

/// Uniform response for the request endpoint: the same body whether or not an
/// account exists, so the portal can't be used to enumerate which addresses are
/// customers of a workspace.
fn magic_link_accepted() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "status": "ok",
        "message": "If an account exists for that email, a sign-in link has been sent."
    }))
}

/// `POST /api/portal/auth/magic-link` (portal origin, unauthenticated). Issues a
/// single-use sign-in link to a baseline member of the origin's workspace.
///
/// Always returns the same uniform body. Work happens only when the email
/// belongs to a member of THIS workspace; everything else (unknown email,
/// non-member, rate-limited, no primary email) silently no-ops behind the same
/// response.
pub async fn request_magic_link(
    req: HttpRequest,
    body: web::Json<MagicLinkRequest>,
    pool: web::Data<Pool>,
) -> impl Responder {
    let Some(ctx) = req.extensions().get::<WorkspaceContext>().cloned() else {
        // No workspace resolved for this origin: nothing to sign in to.
        return magic_link_accepted();
    };
    spawn_sign_in_link(pool.get_ref().clone(), ctx, body.email.clone());
    magic_link_accepted()
}

/// [`send_sign_in_link`] off the response path, so an address with an account
/// here and one without are answered just as fast (the work, and the email,
/// happen only for the first).
pub(crate) fn spawn_sign_in_link(pool: Pool, ctx: WorkspaceContext, email: String) {
    actix_web::rt::task::spawn_blocking(move || send_sign_in_link(&pool, &ctx, &email));
}

/// Email a sign-in link (and code) to the member of `ctx`'s workspace with
/// `email`, at most five an hour, at that address. The address may be the
/// account's primary or a verified secondary, in any case (the rule the guest
/// form's lookup uses), and is recorded on the token as `sent_to` so signing
/// in proves that address and no other. Does nothing, silently, for an
/// address with no member here: callers answer the same way either way.
pub(crate) fn send_sign_in_link(pool: &Pool, ctx: &WorkspaceContext, email: &str) {
    let email = email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return;
    }

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => return,
    };

    // Whom THIS workspace maps the address to; bail (uniformly) if nobody.
    // A link to an account's own address signs that account in; one to a
    // contact's address, that contact. An address the workspace recorded for
    // an account that isn't the account's own still gets the link: whoever
    // proves it owns it, and the proof moves it to a contact of their own
    // (`addresses::prove_here`). The token names the person the address
    // stands for now; the proof decides who signs in.
    let user = match crate::sync::session::run_in_workspace(
        pool,
        "portal:sign_in_link",
        ctx.workspace_id,
        |conn| crate::repository::addresses::resolve(conn, ctx.workspace_id, &email),
    ) {
        Ok(Some(crate::repository::addresses::Party::Person { user, row })) => {
            let moves = crate::repository::addresses::proof_moves_row(&user, &row);
            if !moves
                && !crate::middleware::cookie_auth::is_workspace_member(
                    &mut conn,
                    ctx.workspace_id,
                    user.uuid,
                )
            {
                return;
            }
            user
        }
        _ => return,
    };

    // Rate-limit: cap sign-in links per user per hour.
    let since = chrono::Utc::now() - chrono::Duration::hours(1);
    let recent = crate::repository::reset_tokens::count_recent_tokens(
        &mut conn,
        user.uuid,
        TokenType::PortalMagicLink.as_str(),
        since,
    )
    .unwrap_or(0);
    if recent >= 5 {
        return;
    }

    let token = ResetTokenUtils::create_reset_token(user.uuid, TokenType::PortalMagicLink);
    // The same sign-in as a 6-digit code (for the email opened on another
    // device): only its hash is stored, with an attempt counter.
    let code = new_sign_in_code();
    if crate::repository::reset_tokens::create_reset_token(
        &mut conn,
        &token.token_hash,
        user.uuid,
        TokenType::PortalMagicLink.as_str(),
        None,
        None,
        token.expires_at,
        Some(json!({
            "code_hash": sign_in_code_hash(user.uuid, &code),
            "attempts": 0,
            "sent_to": email,
        })),
    )
    .is_err()
    {
        return;
    }

    // The address asked for: it is one of theirs, and the one they can read.
    let recipient = email.clone();

    // Link base is the workspace's own canonical origin (the portal host), so
    // the emailed link lands back on the same origin the request came from.
    let base_url = crate::utils::tenant_origin::canonical_host_for(
        &ctx.slug,
        ctx.custom_domain.as_deref(),
        crate::utils::tenant_origin::tenant_domain().as_deref(),
    )
    .map(|host| format!("https://{host}"))
    .or_else(|| crate::utils::tenant_origin::email_link_base(None))
    .unwrap_or_default();

    let email_service = match crate::utils::email::EmailService::from_env() {
        Ok(s) => s,
        Err(_) => return,
    };

    // Branding read + enqueue touch workspace-isolated tables. Run pinned as the
    // RLS-enforced runtime role so the branding read (no explicit workspace
    // filter) returns THIS workspace's settings, not an arbitrary tenant's.
    let raw_token = token.raw_token.clone();
    let user_name = user.name.clone();
    let _ = crate::sync::session::run_in_workspace(
        pool,
        "background:portal_magic_link",
        ctx.workspace_id,
        move |conn| {
            let branding = crate::utils::email_branding::get_email_branding(
                conn,
                &base_url,
                crate::utils::email_branding::SentFrom::Workspace,
            );
            let locale = crate::repository::user_locale::resolve_effective_locale(conn, user.uuid);
            crate::services::transactional_email::enqueue_portal_magic_link(
                conn,
                &email_service,
                &branding,
                &recipient,
                &user_name,
                &raw_token,
                Some(&code),
                &locale,
            )
        },
    );
}

/// The address a sign-in token was sent to; `None` on one minted before
/// tokens recorded it.
fn sent_to(metadata: Option<&serde_json::Value>) -> Option<String> {
    metadata?.get("sent_to")?.as_str().map(str::to_string)
}

/// W-local proof of the address a sign-in proved (the one its token was sent
/// to, or the person's mail address here for a token from before tokens
/// recorded it), and who signs in for it (`addresses::prove_here`): the
/// workspace's trust in the address rises, and nothing global changes. Only
/// for the steps a mail scanner can't take: the sign-in page's POST and the
/// sign-in code. `None` when the address no longer stands for anyone here
/// who may sign in.
///
/// It is W-local proof (design 3.4), so the session it opens is the
/// workspace's (`ProvenBy::WorkspaceVouch`), whoever signs in: the link
/// travels as the workspace's mail.
fn prove_signed_in_address(
    pool: &Pool,
    workspace_id: i32,
    token_user: uuid::Uuid,
    sent_to: Option<&str>,
) -> Option<(crate::models::User, crate::models::ProvenBy)> {
    let sent_to = sent_to.map(str::to_string);
    crate::sync::session::run_in_workspace(pool, "portal:sign_in_proof", workspace_id, |conn| {
        let address = match sent_to {
            Some(a) => Some(a),
            None => crate::repository::addresses::mail_address(conn, workspace_id, token_user)?,
        };
        let Some(address) = address else {
            return Ok(None);
        };
        let person = crate::repository::addresses::prove_here(conn, workspace_id, &address)?;
        let Some(person) = person.filter(|p| p.deleted_at.is_none()) else {
            return Ok(None);
        };
        Ok::<_, diesel::result::Error>(Some((person, crate::models::ProvenBy::WorkspaceVouch)))
    })
    .ok()
    .flatten()
}

/// `GET /api/portal/auth/callback?token=…` (portal origin, unauthenticated):
/// the link in a sign-in email. Opening it changes nothing: mail scanners fetch
/// every link on delivery, and a fetch that signed in would spend the link and
/// mark the address proven for whoever asked for it. It lands on the portal's
/// sign-in page, whose Continue button POSTs the token back here.
pub async fn magic_link_landing(query: web::Query<MagicLinkCallbackQuery>) -> HttpResponse {
    HttpResponse::Found()
        .insert_header(("Cache-Control", "no-store"))
        .insert_header(("Referrer-Policy", "no-referrer"))
        .append_header((
            "Location",
            portal_path(&format!(
                "/sign-in?token={}",
                urlencoding::encode(&query.token)
            )),
        ))
        .finish()
}

/// `POST /api/portal/auth/callback` with `{ "token": … }` (portal origin,
/// unauthenticated): the sign-in page's Continue. Consumes the single-use
/// sign-in token, confirms the subject is a member of the origin's workspace,
/// marks the address proven and establishes the portal session. Every failure
/// is the same 400, as for a used, expired or unknown link.
pub async fn magic_link_callback(
    req: HttpRequest,
    body: web::Json<MagicLinkCallbackQuery>,
    pool: web::Data<Pool>,
) -> Result<HttpResponse, ApiError> {
    let failed = || {
        Ok(errors::bad_request_with_code(
            "This sign-in link doesn't work any more. Send a new one.",
            "invalid_link",
        ))
    };
    let Some(ctx) = req.extensions().get::<WorkspaceContext>().cloned() else {
        return Err(ApiError::BadRequest("No workspace for this origin".into()));
    };
    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => return Err(ApiError::Internal("Database connection failed".into())),
    };

    // The address the link was sent to, read before the token is spent.
    let sent_to = crate::repository::reset_tokens::find_token_by_hash(
        &mut conn,
        &ResetTokenUtils::hash_token(&body.token),
    )
    .ok()
    .and_then(|t| sent_to(t.metadata.as_ref()));

    // Single-use: the token is claimed (marked used) atomically here.
    let user_uuid = match crate::repository::reset_tokens::validate_and_consume_token(
        &mut conn,
        &body.token,
        TokenType::PortalMagicLink.as_str(),
    ) {
        Ok(uuid) => uuid,
        Err(_) => return failed(),
    };

    // Pressing Continue on the emailed link proves the mailbox it was sent to,
    // in this workspace only; the proof says who signs in.
    let Some((user, proven_by)) =
        prove_signed_in_address(&pool, ctx.workspace_id, user_uuid, sent_to.as_deref())
    else {
        return failed();
    };
    // Confirm the person belongs to the workspace this origin serves before
    // minting a session for them.
    if !crate::middleware::cookie_auth::is_workspace_member(&mut conn, ctx.workspace_id, user.uuid)
    {
        return failed();
    }

    let session = mint_portal_session(
        &user,
        ctx.workspace_uuid,
        &req,
        &mut conn,
        PortalScope::Full,
        crate::handlers::auth::SignInProof::Credential,
        proven_by,
    )?;
    Ok(HttpResponse::Ok()
        .cookie(session.access)
        .cookie(session.refresh)
        .cookie(session.csrf)
        .json(json!({ "status": "ok" })))
}

/// Bounce a failed sign-in back to the portal with a generic error flag (a bad,
/// expired, or already-used link). Uniform regardless of the specific failure.
#[derive(Deserialize)]
pub struct TicketLinkQuery {
    t: String,
    /// The requester's answer from a resolved email ("fixed" or
    /// "not_fixed"). Carried to the page, which records it: a mail scanner
    /// fetching the link must not change the ticket.
    #[serde(default)]
    answer: Option<String>,
}

/// `GET /api/portal/auth/ticket?t=…` (portal origin, unauthenticated): the
/// "View request" link in a requester email. A valid, unexpired link for a
/// member of this workspace signs them in and opens the ticket; anything else
/// lands on sign-in with an explanation, never an error page.
pub async fn ticket_link_callback(
    req: HttpRequest,
    query: web::Query<TicketLinkQuery>,
    pool: web::Data<Pool>,
) -> Result<HttpResponse, ApiError> {
    let Some(ctx) = req.extensions().get::<WorkspaceContext>().cloned() else {
        return Err(ApiError::BadRequest("No workspace for this origin".into()));
    };
    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => return Err(ApiError::Internal("Database connection failed".into())),
    };
    let Some((user_uuid, ticket_id)) =
        crate::utils::portal_ticket_link::redeem(&mut conn, ctx.workspace_id, &query.t)
            .map_err(|_| ApiError::Internal("Failed to check the link".into()))?
    else {
        return Ok(sign_in_error_redirect());
    };
    // The link outlives a membership: re-check it, pinned (see is_workspace_member).
    if !crate::middleware::cookie_auth::is_workspace_member(&mut conn, ctx.workspace_id, user_uuid)
    {
        return Ok(sign_in_error_redirect());
    }
    let user = match crate::repository::users::find_active_by_uuid(&user_uuid, &mut conn) {
        Ok(u) => u,
        Err(_) => return Ok(sign_in_error_redirect()),
    };
    // Opening the link proves nothing about the address: it is good for days
    // and any number of uses, and mail scanners open every link on delivery.
    // Only a sign-in link or code, or a confirmation POST, verifies it.
    let session = mint_portal_session(
        &user,
        ctx.workspace_uuid,
        &req,
        &mut conn,
        PortalScope::Ticket(ticket_id),
        crate::handlers::auth::SignInProof::Nothing,
        // The workspace's own link to its request, proving no mailbox.
        crate::models::ProvenBy::WorkspaceVouch,
    )?;
    // The link signs the ticket's id; the portal route takes its number.
    let number = crate::sync::session::run_in_workspace(
        &pool,
        "portal:ticket_link",
        ctx.workspace_id,
        |c| crate::repository::tickets::number_of(c, ticket_id),
    )
    .ok()
    .flatten();
    Ok(HttpResponse::Found()
        .cookie(session.access)
        .cookie(session.refresh)
        .cookie(session.csrf)
        .append_header(("Location", ticket_location(number, query.answer.as_deref())))
        .finish())
}

/// Where a View request link lands: the ticket by its number, with a
/// recognised answer carried along, or the request list once the ticket is
/// gone.
fn ticket_location(number: Option<i32>, answer: Option<&str>) -> String {
    match (number, answer) {
        (None, _) => portal_path("/tickets"),
        (Some(n), Some(a @ ("fixed" | "not_fixed"))) => portal_path(&format!(
            "{}?answer={a}",
            crate::utils::ticket_link::ticket_route(n)
        )),
        (Some(n), _) => portal_path(&crate::utils::ticket_link::ticket_route(n)),
    }
}

/// Wrong codes allowed against one sign-in email before its code stops working.
const SIGN_IN_CODE_ATTEMPTS: i64 = 5;

fn new_sign_in_code() -> String {
    format!("{:06}", rand::random::<u32>() % 1_000_000)
}

/// Salted with the user so equal codes for different people hash differently.
pub fn sign_in_code_hash(user: Uuid, code: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, format!("{user}:{code}").as_bytes());
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Deserialize)]
pub struct SignInCodeRequest {
    email: String,
    code: String,
}

/// `POST /api/portal/auth/code` (portal origin, unauthenticated): sign in with
/// the 6-digit code from the sign-in email. Every failure is the same 400 so
/// the response can't tell a known address from an unknown one; five wrong
/// codes disable the code (the link still works). A match spends the sign-in
/// (link and code are one sign-in).
pub async fn sign_in_with_code(
    req: HttpRequest,
    body: web::Json<SignInCodeRequest>,
    pool: web::Data<Pool>,
) -> Result<HttpResponse, ApiError> {
    let invalid = || {
        Ok(errors::bad_request_with_code(
            "That code didn't work. Check it, or send a new one.",
            "invalid_code",
        ))
    };
    let Some(ctx) = req.extensions().get::<WorkspaceContext>().cloned() else {
        return invalid();
    };
    let email = body.email.trim().to_lowercase();
    let code: String = body.code.chars().filter(char::is_ascii_digit).collect();
    if code.len() != 6 {
        return invalid();
    }
    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => return Err(ApiError::Internal("Database connection failed".into())),
    };
    // The person the address stands for here is whom the sign-in email's
    // token names (`send_sign_in_link`).
    let Ok(Some(user)) = crate::sync::session::run_in_workspace(
        &pool,
        "portal:sign_in_code",
        ctx.workspace_id,
        |conn| {
            Ok::<_, diesel::result::Error>(
                crate::repository::addresses::resolve(conn, ctx.workspace_id, &email)?
                    .and_then(|p| p.into_person()),
            )
        },
    ) else {
        return invalid();
    };
    let live = crate::repository::reset_tokens::live_tokens(
        &mut conn,
        user.uuid,
        TokenType::PortalMagicLink.as_str(),
    )
    .unwrap_or_default();
    // Each try of the code is counted before it's compared, against every
    // live code. At the limit the CODE stops working, but the emailed link
    // stays usable: disabling the link too would let anyone who knows the
    // address burn the requester's sign-in without ever seeing their inbox.
    let wanted = sign_in_code_hash(user.uuid, &code);
    let mut matched = None;
    for t in &live {
        let taken = crate::repository::reset_tokens::take_code_attempt(
            &mut conn,
            &t.token_hash,
            SIGN_IN_CODE_ATTEMPTS,
        )
        .unwrap_or_else(|e| {
            tracing::warn!(error = ?e, "sign-in code: could not record an attempt");
            None
        });
        let hit = taken
            .is_some_and(|h| constant_time_eq::constant_time_eq(h.as_bytes(), wanted.as_bytes()));
        if hit && matched.is_none() {
            matched = Some(t);
        }
    }
    let Some(token) = matched else {
        return invalid();
    };
    // Spend it; a concurrent use that got there first wins.
    match crate::repository::reset_tokens::claim_unused(&mut conn, &token.token_hash) {
        Ok(Some(_)) => {}
        _ => return invalid(),
    }
    let Some((user, proven_by)) = prove_signed_in_address(
        &pool,
        ctx.workspace_id,
        user.uuid,
        sent_to(token.metadata.as_ref()).as_deref(),
    ) else {
        return invalid();
    };
    if !crate::middleware::cookie_auth::is_workspace_member(&mut conn, ctx.workspace_id, user.uuid)
    {
        return invalid();
    }
    let session = mint_portal_session(
        &user,
        ctx.workspace_uuid,
        &req,
        &mut conn,
        PortalScope::Full,
        crate::handlers::auth::SignInProof::Credential,
        proven_by,
    )?;
    Ok(HttpResponse::Ok()
        .cookie(session.access)
        .cookie(session.refresh)
        .cookie(session.csrf)
        .json(json!({ "status": "ok" })))
}

fn sign_in_error_redirect() -> HttpResponse {
    HttpResponse::Found()
        .append_header(("Location", portal_path("/login?signin_error=1")))
        .finish()
}

/// Where a portal page lives. Hosted serves the portal at the root of each
/// workspace's own origin; self-hosted shares one origin with the agent app, so
/// the portal lives under `/portal`.
pub fn portal_path(path: &str) -> String {
    if crate::middleware::workspace_context::is_hosted() {
        path.to_string()
    } else {
        format!("/portal{path}")
    }
}

/// A portal path to land on: `next` when it is one of the request pages,
/// else the request list.
fn portal_next(next: Option<&str>) -> &str {
    next.filter(|p| p.starts_with("/tickets") && !p.contains("//") && !p.contains('\\'))
        .unwrap_or("/tickets")
}

/// The origin this workspace's portal is served from. Self-hosted serves it on
/// the app's own origin, so the address the request reached is the last resort
/// when `FRONTEND_URL` isn't set.
pub(crate) fn portal_origin_for(
    conn: &mut DbConnection,
    req: &HttpRequest,
    workspace_id: i32,
) -> String {
    crate::utils::portal_ticket_link::portal_origin(conn, workspace_id).unwrap_or_else(|| {
        let info = req.connection_info();
        format!("{}://{}", info.scheme(), info.host())
    })
}

/// A one-time address that opens the portal signed in as `user_uuid`: how a
/// requester's sign-in in the native app reaches the portal, whose session the
/// system browser holds rather than the app (see `auth::portal_sign_in`).
/// Single use, two minutes long, and spent by signing out everywhere;
/// [`portal_handoff_callback`] redeems it.
/// Only the app's own sign-in (a password, passkey or deployment identity,
/// `auth::portal_sign_in`) mints one, so redeeming it is the account's own
/// sign-in.
pub(crate) fn mint_portal_handoff(
    conn: &mut DbConnection,
    req: &HttpRequest,
    workspace_id: i32,
    user_uuid: uuid::Uuid,
) -> Result<String, ApiError> {
    let origin = portal_origin_for(conn, req, workspace_id);
    let token = crate::utils::reset_tokens::ResetTokenUtils::create_reset_token(
        user_uuid,
        TokenType::PortalHandoff,
    );
    crate::repository::reset_tokens::create_reset_token(
        conn,
        &token.token_hash,
        user_uuid,
        TokenType::PortalHandoff.as_str(),
        None,
        None,
        token.expires_at,
        None,
    )?;
    Ok(format!(
        "{origin}/api/portal/auth/handoff?t={}&next={}",
        token.raw_token,
        urlencoding::encode(portal_next(None))
    ))
}

#[derive(Deserialize)]
pub struct PortalHandoffQuery {
    t: String,
    #[serde(default)]
    next: Option<String>,
}

/// `GET /api/portal/auth/handoff?t=`: redeem a hand-off from the app (see
/// [`start_portal_handoff`]) for a portal session, and open the portal.
pub async fn portal_handoff_callback(
    req: HttpRequest,
    query: web::Query<PortalHandoffQuery>,
    pool: web::Data<Pool>,
) -> Result<HttpResponse, ApiError> {
    let Some(ctx) = req.extensions().get::<WorkspaceContext>().cloned() else {
        return Err(ApiError::BadRequest("No workspace for this origin".into()));
    };
    let mut conn = pool
        .get()
        .map_err(|_| ApiError::Internal("Database connection failed".into()))?;
    // Single-use: claimed atomically here.
    let Ok(user_uuid) = crate::repository::reset_tokens::validate_and_consume_token(
        &mut conn,
        &query.t,
        TokenType::PortalHandoff.as_str(),
    ) else {
        return Ok(sign_in_error_redirect());
    };
    if !crate::middleware::cookie_auth::is_workspace_member(&mut conn, ctx.workspace_id, user_uuid)
    {
        return Ok(sign_in_error_redirect());
    }
    let Ok(user) = crate::repository::users::find_active_by_uuid(&user_uuid, &mut conn) else {
        return Ok(sign_in_error_redirect());
    };
    let session = mint_portal_session(
        &user,
        ctx.workspace_uuid,
        &req,
        &mut conn,
        PortalScope::Full,
        crate::handlers::auth::SignInProof::Nothing,
        // A hand-off is minted only by the app's own sign-in
        // (`auth::portal_sign_in`), so it carries the account's proof.
        crate::models::ProvenBy::Account,
    )?;
    Ok(HttpResponse::Found()
        .cookie(session.access)
        .cookie(session.refresh)
        .cookie(session.csrf)
        .append_header(("Location", portal_path(portal_next(query.next.as_deref()))))
        .finish())
}

// --- Authenticated portal API ---

/// Extractor for the authenticated portal principal, published by
/// [`portal_auth_middleware`]. A handler that takes `PortalContext` is only
/// reachable behind that middleware.
impl FromRequest for PortalContext {
    type Error = Error;
    type Future = Ready<Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        match req.extensions().get::<PortalContext>().cloned() {
            Some(ctx) => ready(Ok(ctx)),
            None => ready(Err(crate::errors::unauthorized_error(
                "Portal authentication required",
            ))),
        }
    }
}

// tenant-read-exempt: authorize_portal_request's only tenant read is require_portal_membership, which pins via with_actor_context (invisible to the scanner).
/// Authenticate a portal request from its `portal_access` cookie and gate it.
/// Mirrors the agent `cookie_auth_middleware`: validate the token (and its
/// session), run the portal authorization gate, then pin the request actor to
/// the workspace so `TenantConn` queries are RLS-scoped. A non-portal token, a
/// token bound to a different tenant, or a non-member all fail here.
pub async fn portal_auth_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let pool = req
        .app_data::<web::Data<Pool>>()
        .ok_or_else(|| crate::errors::internal_error("Database pool not found"))?;
    let mut conn = pool
        .get()
        .map_err(|_| crate::errors::internal_error("Database connection failed"))?;

    // The portal session cookie, or (the embedded help widget, which can't
    // use cookies in a third-party frame) the same portal token as a bearer.
    let token = req
        .cookie(&crate::utils::cookies::cookie_name(
            crate::utils::cookies::PORTAL_ACCESS_TOKEN_COOKIE,
        ))
        .map(|c| c.value().to_string())
        .or_else(|| {
            req.headers()
                .get(actix_web::http::header::AUTHORIZATION)
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.strip_prefix("Bearer "))
                .map(|t| t.trim().to_string())
        })
        .ok_or_else(|| crate::errors::unauthorized_error("Authentication required"))?;

    let (claims, _user) = JwtUtils::authenticate_with_token(&token, &mut conn)
        .await
        .map_err(|_| crate::errors::invalid_token_error("Invalid or expired token"))?;

    let portal_ctx = authorize_portal_request(&req, &mut conn, &claims)?;
    drop(conn);

    req.extensions_mut().insert(portal_ctx);
    // Pin the actor to the resolved workspace (same path the agent auth uses) so
    // TenantConn runs portal queries RLS-scoped to this tenant.
    crate::middleware::request_context::populate(&req, &claims);
    req.extensions_mut().insert(claims);

    next.call(req).await
}

/// Customer-facing projection of a [`Ticket`] for the portal. This is an
/// explicit allowlist: only the fields a ticket's own requester may see. Every
/// internal field of `Ticket` (assignee, `created_by`/`closed_by`,
/// `triage_state`, `spam_suspected`, `resolution_notes`, the SLA timers,
/// `verification_state`, `category_id`, `origin_channel_id`, recurrence,
/// planning dates) is deliberately absent, so
/// serializing the raw struct can never leak them to a customer.
/// `GET /api/portal/me`: who is signed in, and the locale the portal should
/// render in (the requester's preference, else the site default).
pub async fn get_me(mut tc: TenantConn, portal: PortalContext, req: HttpRequest) -> impl Responder {
    let user_uuid = portal.user_uuid;
    let scope = portal.scope;
    let sid = req
        .extensions()
        .get::<crate::models::Claims>()
        .and_then(|c| c.session_uuid());
    let result = tc.run(move |conn| {
        // Whether this sign-in may manage the account (design 3.6), so the
        // portal offers its account page only where it works.
        let manages_account = matches!(scope, PortalScope::Full)
            && match sid {
                Some(sid) => {
                    crate::handlers::account::acts_account_wide(conn, &sid, user_uuid, true)?
                }
                None => false,
            };
        let user = crate::repository::users::find_active_by_uuid(&user_uuid, conn)?;
        let email = crate::repository::addresses::mail_address_here(conn, user_uuid)
            .ok()
            .flatten();
        let locale = crate::repository::user_locale::resolve_effective_locale(conn, user_uuid);
        // A link's session names its request by number, as the portal routes.
        let scope_number = match scope {
            PortalScope::Full => None,
            PortalScope::Ticket(ticket_id) => {
                crate::repository::tickets::number_of(conn, ticket_id)?
            }
        };
        Ok::<_, diesel::result::Error>((user, email, locale, scope_number, manages_account))
    });
    match result {
        Ok((user, email, locale, scope_number, manages_account)) => HttpResponse::Ok().json(json!({
            "uuid": user.uuid,
            "name": user.name,
            "email": email,
            "effective_locale": locale.to_string(),
            "manages_account": manages_account,
            "scope": match scope {
                PortalScope::Full => json!({ "kind": "full" }),
                PortalScope::Ticket(_) => json!({ "kind": "ticket", "ticket_number": scope_number }),
            },
        })),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to load /me");
            errors::internal("Failed to load profile")
        }
    }
}

/// `POST /api/portal/logout`: revoke this portal session and expire its cookies.
pub async fn logout(
    db_pool: web::Data<Pool>,
    req: HttpRequest,
    _portal: PortalContext,
) -> impl Responder {
    let sid = req
        .extensions()
        .get::<crate::models::Claims>()
        .and_then(|c| c.session_uuid());
    if let (Some(sid), Ok(mut conn)) = (sid, db_pool.get()) {
        if let Err(e) = crate::repository::active_sessions::revoke_session_by_uuid(&mut conn, &sid)
        {
            tracing::warn!(error = %e, "portal logout: failed to revoke session");
        }
    }
    let mut res = HttpResponse::NoContent();
    for cookie in crate::utils::cookies::delete_portal_cookies() {
        res.cookie(cookie);
    }
    res.finish()
}

#[derive(Debug, Serialize)]
pub struct CustomerTicket {
    pub id: i32,
    /// The number the requester knows the ticket by.
    pub number: i32,
    pub uuid: Uuid,
    pub title: String,
    pub priority: TicketPriority,
    pub workflow_state_id: i32,
    #[serde(rename = "created")]
    pub created_at: NaiveDateTime,
    #[serde(rename = "modified")]
    pub updated_at: NaiveDateTime,
    #[serde(rename = "closed")]
    pub closed_at: Option<NaiveDateTime>,
    /// The ticket's workflow state, as the requester sees it.
    pub state: Option<CustomerState>,
    /// Who opened it, when that isn't the viewer (a colleague's request they
    /// were added to, or one shared across their organisation).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_by: Option<String>,
    /// Where an approval stands (`pending`, `approved`, `declined`,
    /// `skipped`); absent when none is involved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_state: Option<String>,
    /// In the list: when someone else last replied publicly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_reply_at: Option<chrono::DateTime<chrono::Utc>>,
    /// In the list: that reply is newer than the viewer's last look.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unread_reply: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomerState {
    pub name: String,
    pub category: crate::models::WorkflowStateCategory,
}

impl CustomerTicket {
    fn new(t: Ticket, states: &std::collections::HashMap<i32, CustomerState>) -> Self {
        let state = states.get(&t.workflow_state_id).map(|s| CustomerState {
            name: s.name.clone(),
            category: s.category,
        });
        Self {
            id: t.id,
            number: t.number,
            uuid: t.uuid,
            title: t.title,
            priority: t.priority,
            workflow_state_id: t.workflow_state_id,
            created_at: t.created_at,
            updated_at: t.updated_at,
            closed_at: t.closed_at,
            state,
            requested_by: None,
            approval_state: t.approval_state,
            last_reply_at: None,
            unread_reply: false,
        }
    }

    /// Name the requester when it isn't `viewer`.
    fn for_viewer(
        t: Ticket,
        states: &std::collections::HashMap<i32, CustomerState>,
        viewer: Uuid,
        conn: &mut DbConnection,
    ) -> Self {
        let requested_by = t
            .requester_uuid
            .filter(|r| *r != viewer)
            .and_then(|r| crate::repository::users::find_active_by_uuid(&r, conn).ok())
            .map(|u| u.name);
        Self {
            requested_by,
            ..Self::new(t, states)
        }
    }
}

/// The unscoped half of [`PortalContext::visibility`].
fn shared_visibility(conn: &mut DbConnection, viewer: Uuid) -> QueryResult<VisibilityContext> {
    let settings = crate::repository::site_settings::get_site_settings(conn)?;
    if !settings.portal_share_by_domain {
        return Ok(VisibilityContext::requester_only(viewer));
    }
    // The viewer's mail address here, when the workspace vouched for it or
    // saw it proven (design 3.9): never what another workspace knows.
    let workspace_id = crate::sync::session::current_workspace_id(conn)?.unwrap_or_default();
    let verified = crate::repository::addresses::trusted_mail_address(
        conn,
        workspace_id,
        viewer,
        crate::repository::addresses::Trust::Vouched,
    )?;
    Ok(match verified {
        Some(email) if !crate::utils::free_mail::is_free_mail(&email) => {
            VisibilityContext::portal_sharing(viewer, settings.portal_share_staff_requests)
        }
        _ => VisibilityContext::requester_only(viewer),
    })
}

/// The workspace's workflow states by id (a handful of rows).
fn state_map(
    conn: &mut DbConnection,
) -> QueryResult<std::collections::HashMap<i32, CustomerState>> {
    Ok(crate::repository::workflow_states::list_all(conn)?
        .into_iter()
        .map(|s| {
            (
                s.id,
                CustomerState {
                    name: s.name,
                    category: s.category,
                },
            )
        })
        .collect())
}

/// A public comment as the requester sees it: the body fields the shared
/// `CommentContent` renderer reads, the author, and its attachments.
#[derive(Debug, Serialize)]
pub struct CustomerComment {
    pub id: i32,
    pub content: String,
    pub content_format: crate::models::ContentFormat,
    pub render_kind: Option<String>,
    pub new_content: Option<String>,
    pub quoted_content: Option<String>,
    pub created_at: NaiveDateTime,
    pub author: CustomerAuthor,
    pub attachments: Vec<CustomerAttachment>,
}

#[derive(Debug, Serialize)]
pub struct CustomerAuthor {
    pub name: String,
    pub avatar_url: Option<String>,
    /// Staff reply (agent/admin/owner) rather than the requester's own.
    pub is_staff: bool,
    pub is_you: bool,
    /// The author was erased: the app shows "Erased person".
    pub erased: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomerAttachment {
    pub id: i32,
    pub name: String,
    pub file_size: Option<i64>,
    pub mime_type: Option<String>,
}

/// The name an imported reply's author had at the source, from what the
/// import kept on it. A name that is an address (an older import named
/// nameless people after theirs) is never shown: the author is named by
/// their source id instead.
fn imported_author_name(metadata: Option<&serde_json::Value>) -> Option<String> {
    let import = metadata?.get("import")?;
    let text = |k: &str| import.get(k).and_then(|v| v.as_str()).map(str::trim);
    let email = text("author_email").filter(|e| !e.is_empty());
    match text("author_name").filter(|n| !n.is_empty()) {
        Some(name)
            if !name.contains('@') && email.is_none_or(|e| !e.eq_ignore_ascii_case(name)) =>
        {
            Some(name.chars().take(255).collect())
        }
        _ => {
            let id = text("author").filter(|id| !id.is_empty())?;
            let source = crate::services::imports::helpdesk::people::source_title(
                text("source").unwrap_or_default(),
            );
            Some(format!("{source} user {id}"))
        }
    }
}

/// The ticket's public thread, oldest first, with authors (workspace persona
/// names, so an agent alias shows) and attachments.
fn customer_thread(
    conn: &mut DbConnection,
    ticket_id: i32,
    viewer: Uuid,
    vis: &VisibilityContext,
) -> QueryResult<Vec<CustomerComment>> {
    let mut comments =
        crate::repository::comments::get_public_comments_by_ticket_id(conn, ticket_id)?;
    comments.reverse();
    let ids: Vec<i32> = comments.iter().map(|c| c.id).collect();
    let mut attachments = crate::repository::comments::get_attachments_for_comments(conn, &ids)?;
    let mut authors: Vec<Uuid> = comments.iter().map(|c| c.user_uuid).collect();
    authors.sort();
    authors.dedup();
    let users = crate::repository::users::get_user_map_by_uuids_with_persona(&authors, conn)?;
    let roles = crate::repository::user_helpers::workspace_roles_batch(&authors, conn);
    // A reply an import credited to its placeholder author shows who wrote
    // it at the source, by name only, never their address.
    let placeholders = crate::repository::import_source_ids::placeholders_among(conn, &authors)?;
    // A mention keeps the person's key, and the requester's app holds only
    // the people they may know of (`directory::roster`): each one reads
    // `@Name` here, with the person's name as it is now (an agent's alias in
    // this workspace), and anyone else reads `@Someone`.
    let mut mentioned: Vec<Uuid> = comments
        .iter()
        .filter(|c| c.content_format == crate::models::ContentFormat::Html)
        .flat_map(|c| {
            [
                Some(&c.content),
                c.new_content.as_ref(),
                c.quoted_content.as_ref(),
            ]
            .into_iter()
            .flatten()
            .flat_map(|text| {
                use crate::services::notifications::mentions;
                mentions::parse_mentions(&mentions::key_only(text))
            })
        })
        .collect();
    mentioned.sort();
    mentioned.dedup();
    let names = crate::repository::users::display_names_for(conn, vis, &mentioned)?;
    let named = |c: &crate::models::Comment, text: String| -> String {
        use crate::services::notifications::mentions;
        if c.content_format == crate::models::ContentFormat::Html {
            mentions::with_names(&mentions::key_only(&text), &names)
        } else {
            text
        }
    };
    Ok(comments
        .into_iter()
        .map(|c| {
            let user = users.get(&c.user_uuid);
            let on_placeholder = placeholders.contains(&c.user_uuid);
            let source_name = on_placeholder
                .then(|| imported_author_name(c.channel_metadata.as_ref()))
                .flatten();
            // The placeholder, and a contact or account an import made for
            // someone with no seat here, hold no staff role: an imported
            // reply by one is a staff reply when its author was staff at
            // the source.
            let unseated = on_placeholder || !roles.contains_key(&c.user_uuid);
            let source_staff = unseated.then(|| {
                c.channel_metadata
                    .as_ref()
                    .and_then(|m| m.get("import")?.get("author_role")?.as_str())
                    == Some("staff")
            });
            CustomerComment {
                author: CustomerAuthor {
                    name: source_name
                        .or_else(|| user.map(|u| u.name.clone()))
                        .unwrap_or_default(),
                    avatar_url: user.and_then(|u| u.avatar_thumb.clone().or(u.avatar_url.clone())),
                    is_staff: source_staff
                        .unwrap_or_else(|| roles.get(&c.user_uuid).is_some_and(|r| r.is_staff())),
                    is_you: c.user_uuid == viewer,
                    erased: user.is_some_and(|u| u.erased_at.is_some()),
                },
                attachments: attachments
                    .remove(&c.id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|a| CustomerAttachment {
                        id: a.id,
                        name: a.name,
                        file_size: a.file_size,
                        mime_type: a.mime_type,
                    })
                    .collect(),
                id: c.id,
                content: named(&c, c.content.clone()),
                new_content: c.new_content.clone().map(|t| named(&c, t)),
                quoted_content: c.quoted_content.clone().map(|t| named(&c, t)),
                content_format: c.content_format,
                render_kind: c.render_kind,
                created_at: c.created_at,
            }
        })
        .collect())
}

/// `GET /api/portal/tickets` — the customer's own tickets in this workspace.
///
/// RLS pins to the workspace (the portal origin's tenant); the visibility
/// context is forced requester-only, so the rows are exactly the tickets this
/// customer requested or watches, never another customer's.
pub async fn list_my_tickets(mut tc: TenantConn, portal: PortalContext) -> impl Responder {
    let viewer = portal.user_uuid;
    let result = tc.run(move |conn| {
        let vis = portal.visibility(conn)?;
        let rows = visible_tickets_query(&vis)
            .order(tickets::updated_at.desc())
            .load::<Ticket>(conn)?;
        let states = state_map(conn)?;
        let ids: Vec<i32> = rows.iter().map(|t| t.id).collect();
        let replies = crate::repository::user_ticket_views::replies_for_viewer(conn, viewer, &ids)?;
        Ok::<_, diesel::result::Error>(
            rows.into_iter()
                .map(|t| {
                    let reply = replies.get(&t.id).copied();
                    CustomerTicket {
                        last_reply_at: reply.map(|(at, _)| at),
                        unread_reply: reply.is_some_and(|(_, unread)| unread),
                        ..CustomerTicket::for_viewer(t, &states, viewer, conn)
                    }
                })
                .collect::<Vec<_>>(),
        )
    });
    match result {
        Ok(dto) => HttpResponse::Ok().json(dto),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to list tickets");
            errors::internal("Failed to list tickets")
        }
    }
}

/// `GET /api/portal/tickets/{id}` — one of the customer's tickets with its
/// customer-visible thread (internal notes dropped). 404 (not 403) when the
/// ticket isn't theirs, so ticket existence doesn't leak.
pub async fn get_my_ticket(
    tc: TenantConn,
    portal: PortalContext,
    path: web::Path<i32>,
) -> impl Responder {
    my_ticket(tc, portal, path.into_inner())
}

/// `GET /api/portal/tickets/by-number/{number}`: the same, by the ticket's
/// number in the portal's workspace.
pub async fn get_my_ticket_by_number(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<i32>,
) -> HttpResponse {
    let number = path.into_inner();
    let workspace_id = portal.workspace_id;
    match tc.run(|conn| crate::repository::tickets::id_for_number(conn, workspace_id, number)) {
        Ok(Some(ticket_id)) => my_ticket(tc, portal, ticket_id),
        Ok(None) => errors::not_found("Ticket not found"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to load ticket");
            errors::internal("Failed to load ticket")
        }
    }
}

fn my_ticket(mut tc: TenantConn, portal: PortalContext, ticket_id: i32) -> HttpResponse {
    let viewer = portal.user_uuid;
    let places = portal.place_reader();
    let result = tc.run(move |conn| {
        let vis = portal.visibility(conn)?;
        if !can_view_ticket(conn, &vis, ticket_id)? {
            return Ok(None);
        }
        // Read-only when it's only shared with them (not theirs, not added).
        let own = portal.own_visibility(conn)?;
        let can_reply = can_view_ticket(conn, &own, ticket_id)?;
        let ticket = crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?;
        let states = state_map(conn)?;
        let comments = customer_thread(conn, ticket_id, viewer, &vis)?;
        // The requester's own answer to "is it fixed?", if they gave one.
        let rating = crate::repository::ticket_ratings::for_ticket(conn, ticket_id)?
            .filter(|r| r.rater_uuid == viewer)
            .map(|r| json!({ "rating": r.rating, "comment": r.comment }));
        let is_requester = ticket.requester_uuid == Some(viewer);
        let participants = participants_of(conn, &ticket, viewer)?;
        // A merged request names the one its conversation moved to, but only
        // when the viewer can see that one.
        let merged_into = match crate::repository::ticket_merge::merge_destination(conn, ticket_id)?
        {
            Some(destination) if can_view_ticket(conn, &vis, destination)? => {
                Some(crate::repository::tickets::get_ticket_by_id(conn, destination)?.number)
            }
            _ => None,
        };
        // Where the job is, as text, when it is a place of theirs
        // (`repository::places::portal`); no map, so no pin.
        let place = match &places {
            Some(reader) => {
                crate::repository::places::portal::ticket_place(conn, reader, ticket_id)?
            }
            None => None,
        };
        Ok(Some((
            CustomerTicket::for_viewer(ticket, &states, viewer, conn),
            comments,
            rating,
            is_requester,
            participants,
            can_reply,
            merged_into,
            place,
        )))
    });
    match result {
        Ok(Some((
            ticket,
            comments,
            rating,
            is_requester,
            participants,
            can_reply,
            merged_into,
            place,
        ))) => HttpResponse::Ok().json(json!({
            "ticket": ticket,
            "comments": comments,
            "rating": rating,
            "is_requester": is_requester,
            "participants": participants,
            "can_reply": can_reply,
            "merged_into": merged_into,
            "place": place,
        })),
        Ok(None) => errors::not_found("Ticket not found"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to load ticket");
            errors::internal("Failed to load ticket")
        }
    }
}

/// `GET /api/portal/tickets/{id}/attachments/{attachment_id}`: a file on a
/// public reply of a ticket the requester can see. The agent file routes
/// authenticate agent sessions only, so the portal serves its own; whether the
/// file may load is the same decision (`repository::file_access`).
// ticket-access: attachment_for_viewer applies portal ticket visibility
pub async fn download_attachment(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<(i32, i32)>,
    req: HttpRequest,
    base_storage: web::Data<Arc<dyn crate::utils::storage::Storage>>,
) -> Result<HttpResponse, actix_web::Error> {
    let (ticket_id, attachment_id) = path.into_inner();
    let downloader = portal.clone();
    let found = tc
        .run(move |conn| {
            let vis = downloader.visibility(conn)?;
            let Some((attachment, reply)) =
                crate::repository::file_access::attachment_for_viewer(conn, &vis, attachment_id)?
            else {
                return Ok(None);
            };
            // The link names the ticket the reply is on now. A merge moves the
            // reply, not the file, so the ticket is the reply's, not the folder's.
            Ok::<_, diesel::result::Error>(
                (reply.ticket_id == ticket_id).then_some((attachment.url, attachment.name)),
            )
        })
        .map_err(|e| {
            tracing::error!(error = ?e, ticket_id, "portal: attachment lookup failed");
            crate::errors::internal_error("Attachment lookup failed")
        })?;
    // A reply's files are stored under `tickets/` and linked as
    // `/uploads/tickets/...`; anything else (a draft still in `temp/`) isn't a
    // ticket file. The folder may be another ticket's after a merge.
    let Some((url, name)) = found else {
        return Err(crate::errors::not_found_error("File not found"));
    };
    let Some(file_path) = url
        .strip_prefix("/uploads/")
        .filter(|p| p.starts_with("tickets/"))
    else {
        return Err(crate::errors::not_found_error("File not found"));
    };
    let storage = crate::utils::storage::WorkspaceScopedStorage::arc(
        base_storage.get_ref().clone(),
        portal.workspace_id,
    );
    crate::handlers::files::serve_named_or_not_found(
        storage,
        file_path,
        &req,
        crate::utils::storage::Caching::Private,
        Some(&name),
    )
    .await
}

/// `POST /api/portal/files`: stage one file for the requester's next reply or
/// request. Same validation as the guest form (size cap, safe types); the row
/// is marked as theirs and claimed by [`claim_uploads`].
/// Longest request description or reply, in characters.
const MAX_TEXT_CHARS: usize = 20_000;
/// Per person, per hour: generous for anyone typing, a wall for a script.
const REQUESTS_PER_HOUR: u32 = 20;
const REPLIES_PER_HOUR: u32 = 120;
const UPLOADS_PER_HOUR: u32 = 60;

/// `Some(429)` when `user` has used up this hour's allowance of `kind`.
/// Fails open if the limiter's store is unreachable.
async fn over_write_limit(kind: &str, user: Uuid, per_hour: u32) -> Option<HttpResponse> {
    use crate::utils::rate_limit::{get_redis_url, RateLimiter};
    let key = format!("portal_{kind}:{user}");
    match RateLimiter::check_rate_limit(&get_redis_url(), &key, per_hour, 3600).await {
        Ok(true) => None,
        Ok(false) => Some(errors::too_many_requests(
            "You've sent a lot in the last hour. Please try again a little later.",
            3600,
        )),
        Err(e) => {
            tracing::warn!(error = %e, "portal write limiter unavailable; allowing");
            None
        }
    }
}

pub async fn upload_file(
    mut tc: TenantConn,
    portal: PortalContext,
    storage: crate::extractors::ScopedStorage,
    req: actix_web::HttpRequest,
    mut payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiError> {
    use crate::handlers::guest::read_validated_upload;
    if let Some(limited) = over_write_limit("upload", portal.user_uuid, UPLOADS_PER_HOUR).await {
        return Ok(limited);
    }
    let upload = match read_validated_upload(&req, &mut payload).await {
        Ok(file) => file,
        Err(rejected) => return rejected.response(),
    };
    let stored = upload
        .store(storage.0.as_ref(), "temp")
        .await
        .map_err(|e| {
            tracing::error!(error = ?e, "portal: failed to store upload");
            ApiError::Internal("Failed to store file".into())
        })?;
    let new_attachment = crate::models::NewAttachment {
        url: stored.url.clone(),
        name: upload.display_name.clone(),
        file_size: Some(upload.size as i64),
        mime_type: Some(upload.mime.clone()),
        checksum: Some(upload.sha256.clone()),
        comment_id: None,
        uploaded_by: Some(portal.user_uuid),
        transcription: None,
    };
    match tc.run(|conn| crate::repository::create_attachment(conn, new_attachment)) {
        Ok(att) => Ok(HttpResponse::Created().json(json!({
            "id": att.id,
            "name": att.name,
            "file_size": att.file_size,
            "mime_type": att.mime_type,
        }))),
        Err(e) => {
            let _ = storage.0.delete_file(&stored.path).await;
            tracing::error!(error = ?e, "portal: failed to record upload");
            Err(ApiError::Internal("Failed to save attachment".into()))
        }
    }
}

/// Attach the requester's own staged uploads to their comment: move each file
/// into the ticket's folder and point the row at the comment. Ids that aren't
/// theirs, are already attached, or have expired are skipped; a failed move
/// never fails the reply.
async fn claim_uploads(
    tc: &mut TenantConn,
    storage: &crate::extractors::ScopedStorage,
    ids: &[i32],
    owner: Uuid,
    ticket_id: i32,
    comment_id: i32,
) {
    use crate::utils::file_validation::{GUEST_ATTACHMENT_TTL_MINUTES, GUEST_MAX_FILES_PER_TICKET};
    if ids.is_empty() {
        return;
    }
    let ids: Vec<i32> = ids
        .iter()
        .copied()
        .take(GUEST_MAX_FILES_PER_TICKET)
        .collect();
    let since =
        chrono::Utc::now().naive_utc() - chrono::Duration::minutes(GUEST_ATTACHMENT_TTL_MINUTES);
    let candidates = match tc
        .run(|conn| crate::repository::comments::claimable_uploads(conn, &ids, owner, since))
    {
        Ok(rows) => rows,
        Err(e) => {
            tracing::warn!(error = ?e, ticket_id, "portal: failed to load uploads to attach");
            return;
        }
    };
    for att in candidates {
        let temp_path = att.url.trim_start_matches("/uploads/").to_string();
        let file_only = temp_path.trim_start_matches("temp/").to_string();
        let new_path = format!("tickets/{ticket_id}/{file_only}");
        if let Err(e) = storage.0.move_file(&temp_path, &new_path).await {
            tracing::warn!(error = ?e, attachment_id = att.id, "portal: failed to move upload");
            continue;
        }
        let url = format!("/uploads/{new_path}");
        if let Err(e) = tc.run(|conn| {
            crate::repository::comments::reparent_attachment(conn, att.id, &url, comment_id, owner)
        }) {
            tracing::warn!(error = ?e, attachment_id = att.id, "portal: failed to attach upload");
        }
    }
}

#[derive(Deserialize)]
pub struct NewPortalTicket {
    pub title: String,
    /// One of the request types from `GET /api/portal/request-types`.
    #[serde(default)]
    pub category_id: Option<i32>,
    #[serde(default)]
    pub description: String,
    /// Ids from `POST /api/portal/files`.
    #[serde(default)]
    pub attachment_ids: Vec<i32>,
    /// The Where answer: one of `GET /api/portal/places`.
    #[serde(default)]
    pub place: Option<NewPortalPlace>,
}

/// A place chosen in the Where field: a site, or a location inside one.
#[derive(Debug, Deserialize)]
pub struct NewPortalPlace {
    #[serde(default)]
    pub site_id: Option<i32>,
    #[serde(default)]
    pub location_id: Option<i32>,
}

#[derive(Deserialize)]
pub struct NewPortalReply {
    #[serde(default)]
    pub content: String,
    /// Ids from `POST /api/portal/files`.
    #[serde(default)]
    pub attachment_ids: Vec<i32>,
    /// The requester is answering "is it fixed?" with no: recorded as a
    /// rating alongside the reply (which reopens a closed request).
    #[serde(default)]
    pub still_needs_help: bool,
}

/// `POST /api/portal/tickets` — the customer opens a ticket. Requester is the
/// portal user; the optional description lands as the first customer-visible
/// comment. Created under the pinned actor, so the activity attributes it to
/// the customer.
/// `GET /api/portal/notice`: the live known-issue notice, and whether the
/// requester already follows its incident.
pub async fn get_notice(mut tc: TenantConn, portal: PortalContext) -> impl Responder {
    let viewer = portal.user_uuid;
    let result = tc.run(move |conn| {
        let Some(live) = crate::repository::workspace_notices::active(conn, chrono::Utc::now())?
        else {
            return Ok(json!({ "notice": null, "following": false }));
        };
        let following = match live.incident_ticket_id {
            Some(ticket) => {
                crate::repository::ticket_watchers::watcher_uuids(conn, ticket)?.contains(&viewer)
            }
            None => false,
        };
        Ok::<_, diesel::result::Error>(json!({
            "notice": crate::handlers::notices::PublicNotice::from(live),
            "following": following,
        }))
    });
    match result {
        Ok(body) => HttpResponse::Ok().json(body),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to load the notice");
            errors::internal("Failed to load the notice")
        }
    }
}

/// `POST /api/portal/notices/{id}/follow`: follow the incident behind a live
/// notice instead of filing a duplicate. The requester joins the incident
/// ticket as a participant, so it shows in their portal and its public updates
/// reach them by email.
pub async fn follow_notice(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<i32>,
) -> impl Responder {
    let notice_id = path.into_inner();
    let viewer = portal.user_uuid;
    let result = tc.run(move |conn| {
        let live = crate::repository::workspace_notices::active(conn, chrono::Utc::now())?;
        let Some(ticket) = live
            .filter(|n| n.id == notice_id)
            .and_then(|n| n.incident_ticket_id)
        else {
            return Ok(None);
        };
        if crate::repository::ticket_merge::is_merge_source(conn, ticket)? {
            return Ok(Some(Err(())));
        }
        crate::repository::ticket_watchers::add_watcher(conn, ticket, viewer, false)?;
        Ok::<_, diesel::result::Error>(Some(Ok(ticket)))
    });
    match result {
        Ok(Some(Ok(ticket))) => {
            HttpResponse::Ok().json(json!({ "following": true, "ticket_id": ticket }))
        }
        Ok(Some(Err(()))) => errors::conflict_with_code(
            "This issue was merged into another one, so it can't be followed here",
            "ticket_merged",
        ),
        Ok(None) => errors::not_found("That notice isn't live"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to follow a notice");
            errors::internal("Failed to follow the issue")
        }
    }
}

/// A request type as a requester sees it.
#[derive(Serialize)]
pub struct RequestType {
    pub id: i32,
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
}

impl From<crate::models::TicketCategory> for RequestType {
    fn from(c: crate::models::TicketCategory) -> Self {
        Self {
            id: c.id,
            name: c.name,
            description: c.description,
            icon: c.icon,
            color: c.color,
        }
    }
}

/// `GET /api/portal/request-types`: what a requester can pick when opening a
/// request. Empty when the workspace offers none.
pub async fn list_request_types(mut tc: TenantConn, _portal: PortalContext) -> impl Responder {
    match tc.run(crate::repository::categories::requester_request_types) {
        Ok(types) => {
            HttpResponse::Ok().json(types.into_iter().map(RequestType::from).collect::<Vec<_>>())
        }
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to list request types");
            errors::internal("Failed to load request types")
        }
    }
}

/// `GET /api/portal/places`: the places the Where field on a new request
/// offers (location 1.2, P16), the one the requester chose last first:
/// their client's sites that aren't homes and the locations inside them, by
/// name path. Empty when they see none, and for a session opened from a
/// ticket's link; the form then shows no Where field. Text only: no
/// address, pin or map.
pub async fn list_places(mut tc: TenantConn, portal: PortalContext) -> HttpResponse {
    let Some(reader) = portal.place_reader() else {
        return HttpResponse::Ok().json(json!({ "places": [] }));
    };
    match tc.run(|conn| crate::repository::places::portal::choices(conn, &reader)) {
        Ok(places) => HttpResponse::Ok().json(json!({ "places": places })),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to list places");
            errors::internal("Failed to load places")
        }
    }
}

/// Why a new request wasn't opened.
enum NewRequestRefusal {
    /// The Where answer isn't a place the requester may choose.
    UnknownPlace,
    Db(diesel::result::Error),
}

impl From<diesel::result::Error> for NewRequestRefusal {
    fn from(e: diesel::result::Error) -> Self {
        Self::Db(e)
    }
}

impl From<crate::repository::places::PlaceError> for NewRequestRefusal {
    fn from(e: crate::repository::places::PlaceError) -> Self {
        match e {
            crate::repository::places::PlaceError::Db(e) => Self::Db(e),
            _ => Self::UnknownPlace,
        }
    }
}

pub async fn create_my_ticket(
    mut tc: TenantConn,
    portal: PortalContext,
    search_service: web::Data<Arc<SearchService>>,
    storage: crate::extractors::ScopedStorage,
    body: web::Json<NewPortalTicket>,
) -> impl Responder {
    if let Some(refused) = portal.refuse_unless_full() {
        return refused;
    }
    let body = body.into_inner();
    let attachment_ids = body.attachment_ids.clone();
    let title = body.title.trim().to_string();
    if title.is_empty() {
        return errors::bad_request("Title is required");
    }
    if title.chars().count() > 255 {
        return errors::bad_request("Keep the title to 255 characters");
    }
    let description = body.description.trim().to_string();
    if description.chars().count() > MAX_TEXT_CHARS {
        return errors::bad_request("That's too long. Attach a file for anything longer");
    }
    if let Some(limited) = over_write_limit("request", portal.user_uuid, REQUESTS_PER_HOUR).await {
        return limited;
    }
    let has_files = !attachment_ids.is_empty();
    let user_uuid = portal.user_uuid;
    let search = Arc::clone(search_service.get_ref());
    // The Where answer (P16), when it names a place. A full session's
    // reader: `refuse_unless_full` turned a link's session away above.
    let place = body
        .place
        .filter(|p| p.site_id.is_some() || p.location_id.is_some())
        .map(|p| (p.site_id, p.location_id));
    let places = portal.place_reader();

    let requested_type = body.category_id;
    // One transaction (`run_result`): the ticket, its client and its place
    // are written together or not at all.
    let result = tc.run_result(move |conn| {
        use crate::repository::places::{clients, ticket_places, PlaceReader};
        // The place first, read as the requester: one they can't choose is
        // refused before anything is written or any client is read for it,
        // so the ticket never takes a client from a site they can't see.
        let chosen = match (place, &places) {
            (None, _) => None,
            (Some(_), None) => return Err(NewRequestRefusal::UnknownPlace),
            (Some((site, location)), Some(reader)) => {
                let copy = ticket_places::requester_copy(conn, reader, site, location)?;
                Some((reader, copy.site_id, copy.location_id))
            }
        };
        let default_state = crate::repository::workflow_states::default_state(conn)?;
        let category_id =
            crate::repository::categories::offered_request_type(conn, requested_type)?;
        // Whose job it is: the chosen site's client, else the requester's
        // (`clients::for_new_ticket`).
        let client_id = match chosen {
            Some((_, site, _)) => {
                clients::for_new_ticket(conn, &PlaceReader::System, Some(user_uuid), site)?
            }
            None => None,
        };
        let new_ticket = NewTicket {
            title: title.clone(),
            workflow_state_id: default_state.id,
            requester_uuid: Some(user_uuid),
            category_id,
            client_id,
            submitted_via: Some("portal".to_string()),
            ..Default::default()
        };
        let annotation = crate::repository::tickets::TicketCreationAnnotation {
            source: Some("portal".to_string()),
            subject: Some(title.clone()),
        };
        let ticket = crate::repository::tickets::create_ticket_with_annotation(
            conn, new_ticket, annotation, None,
        )?;
        if let Some((reader, site, location)) = chosen {
            ticket_places::place_new_request(
                conn,
                reader,
                ticket.id,
                site,
                location,
                Some(user_uuid),
            )?;
        }

        // First customer-visible comment carries the description (and any
        // files). Non-fatal (mirrors the guest portal): the ticket is the
        // primary artefact.
        let mut first_comment = None;
        if !description.is_empty() || has_files {
            let new_comment = NewComment {
                content: description.clone(),
                ticket_id: ticket.id,
                user_uuid,
                is_internal: false,
                content_format: ContentFormat::Plaintext,
                ..Default::default()
            };
            let annotation = crate::repository::comments::CommentCreationAnnotation {
                source: Some("portal".to_string()),
                ..Default::default()
            };
            match crate::repository::comments::create_comment_with_annotation(
                conn,
                new_comment,
                annotation,
                Some(&search),
            ) {
                Ok(c) => first_comment = Some(c.id),
                Err(e) => {
                    tracing::warn!(error = ?e, ticket_id = ticket.id, "portal: failed to persist initial comment");
                }
            }
        }
        Ok::<_, NewRequestRefusal>((ticket, first_comment))
    });

    if let Ok((ticket, Some(comment_id))) = &result {
        claim_uploads(
            &mut tc,
            &storage,
            &attachment_ids,
            user_uuid,
            ticket.id,
            *comment_id,
        )
        .await;
    }

    match result {
        Ok((ticket, _)) => HttpResponse::Created().json(CustomerTicket::new(
            ticket,
            &std::collections::HashMap::new(),
        )),
        // Every refusal reads alike: a site of another client, an archived
        // one and one that doesn't exist are all "not a place you can
        // choose".
        Err(NewRequestRefusal::UnknownPlace) => errors::with_fields(
            actix_web::http::StatusCode::UNPROCESSABLE_ENTITY,
            "UNKNOWN_PLACE",
            "That isn't a place you can choose",
            json!({}),
        ),
        Err(NewRequestRefusal::Db(e)) => {
            tracing::error!(error = ?e, "portal: failed to create ticket");
            errors::internal("Failed to create ticket")
        }
    }
}

/// What a portal reply came to.
enum PortalReply {
    Posted(crate::models::Comment),
    NotFound,
    /// Merged into a request the requester can't reply on.
    MergedOutOfSight,
}

/// `POST /api/portal/tickets/{id}/comments` — the customer replies on one of
/// their own tickets. Ownership is checked first (404 otherwise), and the reply
/// is always a customer-visible (non-internal) comment authored by the customer.
pub async fn reply_to_my_ticket(
    mut tc: TenantConn,
    portal: PortalContext,
    search_service: web::Data<Arc<SearchService>>,
    storage: crate::extractors::ScopedStorage,
    path: web::Path<i32>,
    body: web::Json<NewPortalReply>,
) -> impl Responder {
    let ticket_id = path.into_inner();
    let body = body.into_inner();
    let content = body.content.trim().to_string();
    let attachment_ids = body.attachment_ids;
    let still_needs_help = body.still_needs_help;
    if content.is_empty() && attachment_ids.is_empty() {
        return errors::bad_request("Reply cannot be empty");
    }
    if content.chars().count() > MAX_TEXT_CHARS {
        return errors::bad_request("That's too long. Attach a file for anything longer");
    }
    if let Some(limited) = over_write_limit("reply", portal.user_uuid, REPLIES_PER_HOUR).await {
        return limited;
    }
    let user_uuid = portal.user_uuid;
    let replier = portal.clone();
    let search = Arc::clone(search_service.get_ref());

    let result = tc.run(move |conn| {
        let vis = replier.own_visibility(conn)?;
        if !can_view_ticket(conn, &vis, ticket_id)? {
            return Ok(PortalReply::NotFound);
        }
        // A merged request's conversation continues on the one it was merged
        // into, so the reply goes there. When the requester can't reply on
        // that one (another person's request), refuse rather than leave the
        // reply on the merged request, where nobody reads it.
        let ticket_id = match crate::repository::ticket_merge::merge_destination(conn, ticket_id)? {
            None => ticket_id,
            Some(destination) if can_view_ticket(conn, &vis, destination)? => destination,
            Some(_) => return Ok(PortalReply::MergedOutOfSight),
        };
        let new_comment = NewComment {
            content,
            ticket_id,
            user_uuid,
            is_internal: false,
            content_format: ContentFormat::Plaintext,
            ..Default::default()
        };
        let annotation = crate::repository::comments::CommentCreationAnnotation {
            source: Some("portal".to_string()),
            ..Default::default()
        };
        let comment = crate::repository::comments::create_comment_with_annotation(
            conn,
            new_comment,
            annotation,
            Some(&search),
        )?;
        if still_needs_help && is_requester(conn, ticket_id, user_uuid)? {
            crate::repository::ticket_ratings::record(
                conn,
                ticket_id,
                user_uuid,
                crate::repository::ticket_ratings::Rating::Bad,
                None,
            )?;
        }
        Ok(PortalReply::Posted(comment))
    });

    if let Ok(PortalReply::Posted(comment)) = &result {
        claim_uploads(
            &mut tc,
            &storage,
            &attachment_ids,
            user_uuid,
            comment.ticket_id,
            comment.id,
        )
        .await;
    }

    match result {
        Ok(PortalReply::Posted(comment)) => HttpResponse::Created().json(comment),
        Ok(PortalReply::NotFound) => errors::not_found("Ticket not found"),
        Ok(PortalReply::MergedOutOfSight) => errors::conflict_with_code(
            "This request was merged into another one, so it can't take replies here. \
             If you still need help, start a new request.",
            "ticket_merged",
        ),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to post reply");
            errors::internal("Failed to post reply")
        }
    }
}

/// Most people a requester can add to one request.
const MAX_PARTICIPANTS: usize = 10;

/// Someone on a request, as the portal shows them. `email` only for the
/// requester, who added them, and only for someone this workspace doesn't
/// know by a name of its own (see [`participants_of`]).
#[derive(Serialize)]
pub struct Participant {
    pub uuid: Uuid,
    pub name: String,
    pub email: Option<String>,
    pub is_requester: bool,
}

/// The requester and the other non-staff people on a request, for `viewer`.
fn participants_of(
    conn: &mut DbConnection,
    ticket: &crate::models::Ticket,
    viewer: Uuid,
) -> QueryResult<Vec<Participant>> {
    use crate::repository::user_helpers;
    let show_emails = ticket.requester_uuid == Some(viewer);
    let mut uuids: Vec<Uuid> = ticket.requester_uuid.into_iter().collect();
    for w in crate::repository::ticket_watchers::watcher_uuids(conn, ticket.id)? {
        let staff = user_helpers::workspace_role(conn, w).is_some_and(|r| r.is_staff());
        if !staff && !uuids.contains(&w) {
            uuids.push(w);
        }
    }
    // The name this workspace knows them by, which for someone added from
    // outside it is the one they were added with, not their account's own.
    let mut personas = crate::repository::user_contact::persona_overrides(conn, &uuids)?;
    let mut out = Vec::new();
    for uuid in uuids {
        let Ok(user) = crate::repository::users::find_active_by_uuid(&uuid, conn) else {
            continue;
        };
        let local_name = personas.remove(&uuid).and_then(|p| p.display_name);
        // Someone added from outside the workspace was given a name here, and
        // their account's primary address is one the requester may never
        // have typed (they may have added a secondary one), so it isn't shown.
        let email = (show_emails && (uuid == viewer || local_name.is_none()))
            .then(|| {
                crate::repository::addresses::mail_address_here(conn, uuid)
                    .ok()
                    .flatten()
            })
            .flatten();
        out.push(Participant {
            uuid,
            name: local_name.unwrap_or(user.name),
            email,
            is_requester: ticket.requester_uuid == Some(uuid),
        });
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
pub struct AddParticipantRequest {
    pub email: String,
}

/// `POST /api/portal/tickets/{id}/participants`: the requester adds someone
/// by email. They join the workspace as a requester if they're new, can see
/// the request in their portal, get the team's replies by email, and are told
/// they were added. 404 for anyone but the requester, and for a ticket the
/// caller can't see or that doesn't exist. The answer is the address the
/// requester typed and whether it was added: nothing about the account it
/// reached, which may be one this workspace didn't know.
pub async fn add_participant(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<i32>,
    body: web::Json<AddParticipantRequest>,
) -> impl Responder {
    let ticket_id = path.into_inner();
    let requester = portal.user_uuid;
    let email = body.into_inner().email.trim().to_lowercase();
    if email.len() > 254 || !email.contains('@') || email.contains(char::is_whitespace) {
        return errors::bad_request("Enter a valid email address");
    }
    let email_service = crate::utils::email::EmailService::from_env().ok();
    let typed = email.clone();
    let result = tc.run(move |conn| {
        let vis = portal.visibility(conn)?;
        if !can_view_ticket(conn, &vis, ticket_id)? {
            return Ok(Err(errors::not_found("Ticket not found")));
        }
        let ticket = crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?;
        if ticket.requester_uuid != Some(requester) {
            return Ok(Err(errors::not_found("Ticket not found")));
        }
        if crate::repository::ticket_merge::is_merge_source(conn, ticket_id)? {
            return Ok(Err(errors::conflict_with_code(
                "This request was merged into another one, so people can't be added to it",
                "ticket_merged",
            )));
        }
        let current = participants_of(conn, &ticket, requester)?;
        if current.len() > MAX_PARTICIPANTS {
            return Ok(Err(errors::bad_request(
                "This request already has the most people it can",
            )));
        }
        let name = crate::utils::name_from_email(&email).unwrap_or_else(|| email.clone());
        let person = crate::repository::user_helpers::find_or_provision_requester(
            conn,
            ticket.workspace_id,
            &email,
            &name,
            None,
        )?;
        if person.uuid == requester {
            return Ok(Err(errors::bad_request("You're already on this request")));
        }
        // The address can belong to an account from another workspace. It joins
        // this one under a name taken from the address, so the requester (and
        // the team here) never learn the name it carries elsewhere.
        if crate::repository::workspaces::membership(conn, ticket.workspace_id, person.uuid)?
            .is_none()
        {
            crate::repository::user_contact::set_display_name_if_unset(
                conn,
                person.uuid,
                &name,
                Some(requester),
            )?;
        }
        // A requester can seat someone known elsewhere, but never give back a
        // seat the team here removed.
        crate::repository::workspaces::join_as_requester(conn, ticket.workspace_id, person.uuid)?;
        let added =
            crate::repository::ticket_watchers::add_watcher(conn, ticket_id, person.uuid, false)?;
        if added {
            if let Some(svc) = email_service.as_ref() {
                let adder = crate::repository::users::find_active_by_uuid(&requester, conn)
                    .map(|u| u.name)
                    .unwrap_or_default();
                tell_participant_added(conn, svc, &ticket, person.uuid, &email, &adder);
            }
        }
        Ok(Ok(added))
    });
    match result {
        Ok(Ok(added)) => HttpResponse::Ok().json(json!({ "email": typed, "added": added })),
        Ok(Err(resp)) => resp,
        Err(diesel::result::Error::NotFound) => errors::not_found("Ticket not found"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to add participant");
            errors::internal("Failed to add that person")
        }
    }
}

/// Email `person` that `adder` added them to the request, with a link to it in
/// their portal. Best effort: a failure to queue is logged, not returned.
pub(crate) fn tell_participant_added(
    conn: &mut DbConnection,
    svc: &crate::utils::email::EmailService,
    ticket: &crate::models::Ticket,
    person: Uuid,
    email: &str,
    adder: &str,
) {
    let Some(url) = crate::utils::portal_ticket_link::view_request_url(
        conn,
        ticket.workspace_id,
        person,
        ticket.id,
    ) else {
        return;
    };
    let base = url
        .find("/api/")
        .map(|i| url[..i].to_string())
        .unwrap_or_default();
    let branding = crate::utils::email_branding::get_email_branding(
        conn,
        &base,
        crate::utils::email_branding::SentFrom::Workspace,
    );
    let locale = crate::repository::user_locale::resolve_effective_locale(conn, person);
    if let Err(e) = crate::services::transactional_email::enqueue_participant_added(
        conn, svc, &branding, email, person, adder, ticket, &url, &locale,
    ) {
        tracing::warn!(error = ?e, ticket_id = ticket.id, "could not queue the participant email");
    }
}

/// `DELETE /api/portal/tickets/{id}/participants/{user_uuid}`: the requester
/// removes someone, or a participant leaves. The requester stays. 404 for a
/// ticket the caller can't see or that doesn't exist.
pub async fn remove_participant(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<(i32, Uuid)>,
) -> impl Responder {
    let (ticket_id, target) = path.into_inner();
    let viewer = portal.user_uuid;
    let result = tc.run(move |conn| {
        let vis = portal.visibility(conn)?;
        if !can_view_ticket(conn, &vis, ticket_id)? {
            return Ok(None);
        }
        let ticket = crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?;
        let is_requester = ticket.requester_uuid == Some(viewer);
        if Some(target) == ticket.requester_uuid || !(is_requester || target == viewer) {
            return Ok(None);
        }
        crate::repository::ticket_watchers::remove_watcher(conn, ticket_id, &target)?;
        Ok(Some(participants_of(conn, &ticket, viewer)?))
    });
    match result {
        Ok(Some(people)) => HttpResponse::Ok().json(json!({ "participants": people })),
        Ok(None) | Err(diesel::result::Error::NotFound) => errors::not_found("Ticket not found"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to remove participant");
            errors::internal("Failed to remove that person")
        }
    }
}

/// `POST /api/portal/tickets/{id}/seen`: the requester is looking at the
/// request right now (the page is visible). Emails held for them because they
/// were watching live are dropped once they've seen the ticket.
pub async fn mark_seen(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<i32>,
) -> impl Responder {
    let ticket_id = path.into_inner();
    let viewer = portal.user_uuid;
    let result = tc.run(move |conn| {
        let vis = portal.visibility(conn)?;
        if !can_view_ticket(conn, &vis, ticket_id)? {
            return Ok(false);
        }
        crate::repository::user_ticket_views::record_view(conn, viewer, ticket_id)?;
        Ok::<_, diesel::result::Error>(true)
    });
    match result {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => errors::not_found("Ticket not found"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to record a view");
            errors::internal("Failed to record the view")
        }
    }
}

/// Whether `user` is the ticket's requester (the one who can answer
/// "is it fixed?"; watchers see the request but don't rate it).
fn is_requester(conn: &mut DbConnection, ticket_id: i32, user: Uuid) -> QueryResult<bool> {
    use crate::schema::tickets;
    diesel::select(diesel::dsl::exists(
        tickets::table
            .find(ticket_id)
            .filter(tickets::requester_uuid.eq(user)),
    ))
    .get_result(conn)
}

#[derive(Debug, Deserialize)]
pub struct ResolveRequest {
    /// An optional note with the "fixed" answer.
    #[serde(default)]
    pub comment: Option<String>,
}

/// `POST /api/portal/tickets/{id}/resolve`: the requester says it's fixed.
/// An open request is resolved (moved to the first done state), and the
/// answer is recorded as a good rating. 404 for anyone but the requester.
// ticket-access: resolve_as_requester matches only the caller's own request
pub async fn resolve_my_ticket(
    mut tc: TenantConn,
    portal: PortalContext,
    path: web::Path<i32>,
    body: web::Json<ResolveRequest>,
    search: Option<web::Data<Arc<SearchService>>>,
) -> impl Responder {
    let ticket_id = path.into_inner();
    let user_uuid = portal.user_uuid;
    let comment = body
        .into_inner()
        .comment
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty());
    let result = tc.run(move |conn| {
        if !crate::repository::ticket_ratings::resolve_as_requester(
            conn,
            ticket_id,
            user_uuid,
            comment.as_deref(),
            search
                .as_ref()
                .map(|s| s.get_ref() as &dyn crate::repository::tickets::TicketUpdatedObserver),
        )? {
            return Ok(None);
        }
        let ticket = crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?;
        let states = state_map(conn)?;
        Ok(Some(CustomerTicket::new(ticket, &states)))
    });
    match result {
        Ok(Some(ticket)) => HttpResponse::Ok().json(json!({ "ticket": ticket })),
        Ok(None) => errors::not_found("Ticket not found"),
        Err(e) => {
            tracing::error!(error = ?e, "portal: failed to resolve ticket");
            errors::internal("Failed to resolve ticket")
        }
    }
}
