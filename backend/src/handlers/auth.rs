use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use bcrypt::verify;
use serde_json::json;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::errors::{self, ApiError};
use crate::handlers::helpers;
use crate::middleware::request_context::record_canonical;
use crate::models::{LoginRequest, PasswordChangeRequest};
use crate::repository::{self, user_auth_identities::get_local_password_hash};
pub(crate) use crate::services::step_up::SignInProof;
use crate::utils::auth::hash_password;
use crate::utils::mfa;
use crate::utils::rate_limit::{get_redis_url, RateLimiter};
use crate::utils::{parse_uuid, rbac, ValidationError};

// Import JWT utilities
use crate::utils::jwt::{helpers as jwt_helpers, JwtUtils};

/// Authentication routes, mounted inside the rate-limited `/api/auth` scope in
/// main.rs (paths are scope-relative). The `/setup` sub-scope stays in main.rs
/// because it's built conditionally on the deployment mode; everything else
/// lives here. Per-route `cookie_auth_middleware` wraps and the nested
/// `/sessions`, `/mfa`, `/passkeys` scopes are preserved verbatim.
pub fn config(cfg: &mut web::ServiceConfig) {
    use crate::middleware::cookie_auth_middleware;
    use actix_web::middleware::from_fn;
    cfg.route("/login", web::post().to(crate::handlers::login))
        .route("/logout", web::post().to(crate::handlers::logout))
        .route("/mfa-login", web::post().to(crate::handlers::mfa_login))
        .route(
            "/recovery-login",
            web::post().to(crate::handlers::recovery_login),
        )
        .route(
            "/mfa-setup-login",
            web::post().to(crate::handlers::mfa_setup_login),
        )
        .route(
            "/mfa-enable-login",
            web::post().to(crate::handlers::mfa_enable_login),
        )
        .route(
            "/passkey-setup-login/start",
            web::post().to(crate::handlers::start_passkey_setup_login),
        )
        .route(
            "/passkey-setup-login/finish",
            web::post().to(crate::handlers::finish_passkey_setup_login),
        )
        .route("/refresh", web::post().to(crate::handlers::refresh_token))
        .route(
            "/password-reset/request",
            web::post().to(crate::handlers::password_reset::request_password_reset),
        )
        .route(
            "/password-reset/complete",
            web::post().to(crate::handlers::password_reset::reset_password_with_token),
        )
        .route(
            "/invitation/validate",
            web::post().to(crate::handlers::invitation::validate_invitation),
        )
        .route(
            "/invitation/accept",
            web::post().to(crate::handlers::invitation::accept_invitation),
        )
        .route(
            "/invitation/confirm-guest",
            web::post().to(crate::handlers::invitation::confirm_guest_submission),
        )
        .route(
            "/providers",
            web::get().to(crate::handlers::get_enabled_auth_providers),
        )
        .route(
            "/oauth/authorize",
            web::post().to(crate::handlers::oauth_authorize),
        )
        .route(
            "/oauth/callback",
            web::get().to(crate::handlers::oauth_callback),
        )
        .route(
            "/oauth/logout",
            web::post().to(crate::handlers::oauth_logout),
        )
        .route(
            "/native-oidc-config",
            web::get().to(crate::handlers::native_oidc_config),
        )
        .route(
            "/oidc/native-login",
            web::post().to(crate::handlers::native_oidc_login),
        )
        .route(
            "/me",
            web::get()
                .to(crate::handlers::get_current_user)
                .wrap(from_fn(cookie_auth_middleware)),
        )
        .route(
            "/change-password",
            web::post()
                .to(crate::handlers::change_password)
                .wrap(from_fn(cookie_auth_middleware)),
        )
        .route(
            "/oauth/connect",
            web::post()
                .to(crate::handlers::oauth_connect)
                .wrap(from_fn(cookie_auth_middleware)),
        )
        .service(
            web::scope("/sessions")
                .default_service(web::to(crate::errors::api_route_not_found))
                .wrap(from_fn(cookie_auth_middleware))
                .route("", web::get().to(crate::handlers::get_user_sessions))
                .route(
                    "/others",
                    web::delete().to(crate::handlers::revoke_all_other_sessions),
                )
                // Must stay after "/others": a trailing wildcard registered
                // first would absorb the literal path.
                .route(
                    "/{session_id}",
                    web::delete().to(crate::handlers::revoke_session),
                ),
        )
        // A page load in the step-up popup, not an XHR: no auth middleware,
        // since a popup can't refresh an expired access cookie first (the
        // handler reads the browser's session itself). Registered before the
        // scope, which would otherwise absorb the path.
        .route(
            "/step-up/provider",
            web::get().to(crate::handlers::start_step_up_provider),
        )
        .service(
            web::scope("/step-up")
                .default_service(web::to(crate::errors::api_route_not_found))
                .wrap(from_fn(cookie_auth_middleware))
                .route("", web::get().to(crate::handlers::step_up::status))
                .route("", web::post().to(crate::handlers::step_up::confirm))
                .route(
                    "/passkey/start",
                    web::post().to(crate::handlers::step_up::start_passkey),
                )
                .route(
                    "/passkey/finish",
                    web::post().to(crate::handlers::step_up::finish_passkey),
                ),
        )
        .service(
            web::scope("/mfa")
                .default_service(web::to(crate::errors::api_route_not_found))
                .wrap(from_fn(cookie_auth_middleware))
                .route("/setup", web::post().to(crate::handlers::mfa_setup))
                .route(
                    "/verify-setup",
                    web::post().to(crate::handlers::mfa_verify_setup),
                )
                .route("/enable", web::post().to(crate::handlers::mfa_enable))
                .route("/disable", web::post().to(crate::handlers::mfa_disable))
                .route(
                    "/regenerate-backup-codes",
                    web::post().to(crate::handlers::mfa_regenerate_backup_codes),
                )
                .route("/status", web::get().to(crate::handlers::mfa_status)),
        )
        .route(
            "/passkeys/login/start",
            web::post().to(crate::handlers::start_passkey_login),
        )
        .route(
            "/passkeys/login/finish",
            web::post().to(crate::handlers::finish_passkey_login),
        )
        .service(
            web::scope("/passkeys")
                .default_service(web::to(crate::errors::api_route_not_found))
                .wrap(from_fn(cookie_auth_middleware))
                .route(
                    "/register/start",
                    web::post().to(crate::handlers::start_passkey_registration),
                )
                .route(
                    "/register/finish",
                    web::post().to(crate::handlers::finish_passkey_registration),
                )
                .route("", web::get().to(crate::handlers::list_passkeys))
                .route(
                    "/{credential_id}",
                    web::patch().to(crate::handlers::rename_passkey),
                )
                .route(
                    "/{credential_id}",
                    web::delete().to(crate::handlers::delete_passkey),
                ),
        );
}

/// Convert ValidationError to HTTP response
impl From<ValidationError> for HttpResponse {
    fn from(error: ValidationError) -> Self {
        match error {
            ValidationError::InvalidUuid(_) => errors::bad_request(error.to_string()),
            ValidationError::InvalidRole(_) => errors::bad_request(error.to_string()),
            ValidationError::ValidationFailed(msg) => errors::internal(msg),
        }
    }
}

// JWT token creation functions moved to jwt utils module

/// Helper function to log password change security event
async fn log_password_change_event(
    user_uuid: &Uuid,
    conn: &mut DbConnection,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::utils::security_events::{record_security_event, SecurityEventInput};

    record_security_event(
        conn,
        SecurityEventInput {
            user_uuid: Some(*user_uuid),
            event_type: "password_changed",
            severity: "info",
            details: Some(json!({
                "action": "password_change",
                "success": true
            })),
            // Handler doesn't have the request in scope; this call site
            // pre-dates the shared helper and keeps its previous "no IP"
            // behavior. If we want IP here later, wire the request in.
            request: None,
        },
    )?;

    Ok(())
}

/// Header a native client uses to name the device it's signing in from.
/// Self-reported and never trusted for anything: the value is only ever shown
/// back to the same user in their own session list.
pub const DEVICE_NAME_HEADER: &str = "X-Device-Name";

/// Longest client-supplied device name we store. The column is
/// `varchar(255)`, which Postgres counts in characters, not bytes.
const DEVICE_NAME_MAX_CHARS: usize = 255;

/// Normalize a client-supplied device name: trim, drop it if empty, and
/// bound its length so a long name can't overflow the column.
///
/// Only native clients send one (they know the real device); browsers send
/// nothing and the session list derives a label from the user-agent at render
/// time, where it can be translated. The backend deliberately does no
/// user-agent parsing: it produced hardcoded English that bypassed the i18n
/// catalogue.
fn sanitize_device_name(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| crate::utils::utf8_trunc::char_prefix(s, DEVICE_NAME_MAX_CHARS))
}

/// Sign the user's *other* devices out after one of their authentication
/// factors changed, keeping the caller signed in.
///
/// OWASP ASVS 5.0 requirement 7.4.3 asks for this after any factor is changed
/// or removed, not just a password: someone who enrolled MFA or deleted a
/// passkey is often responding to a suspected compromise, and the sessions an
/// attacker holds survive the credential change otherwise.
///
/// Best-effort by design. The factor change itself has already been committed,
/// so a revocation failure is logged rather than propagated: reporting the
/// whole operation as failed would be a worse lie than the stale sessions.
pub(crate) fn revoke_sessions_after_factor_change(
    conn: &mut DbConnection,
    req: &HttpRequest,
    user_uuid: &Uuid,
    factor: &'static str,
) {
    // Bind the extensions guard first: the Claims reference borrows from it,
    // and a temporary would be dropped before the reference is read.
    let current_sid = {
        let extensions = req.extensions();
        extensions
            .get::<crate::models::Claims>()
            .and_then(|claims| claims.session_uuid())
    };

    let Some(sid) = current_sid else {
        // No identifiable current session, so "all except this one" has no
        // meaning. Revoking everything would sign the user out mid-change;
        // leave it and record nothing.
        tracing::warn!(
            %user_uuid,
            factor,
            "No session id in claims; skipped revoking other sessions after factor change"
        );
        return;
    };

    match crate::repository::active_sessions::revoke_other_sessions_by_uuid(conn, user_uuid, &sid) {
        Ok(0) => {}
        Ok(revoked) => {
            info!(%user_uuid, factor, revoked, "Revoked other sessions after factor change");
            let _ = crate::utils::security_events::record_security_event(
                conn,
                crate::utils::security_events::SecurityEventInput {
                    user_uuid: Some(*user_uuid),
                    event_type: "session_revoked",
                    severity: "info",
                    details: Some(json!({
                        "reason": "auth_factor_changed",
                        "factor": factor,
                        "revoked_count": revoked,
                    })),
                    request: Some(req),
                },
            );
        }
        Err(e) => tracing::warn!(
            %user_uuid,
            factor,
            error = %e,
            "Failed to revoke other sessions after factor change"
        ),
    }
}

/// Create a session record from an HTTP request. Returns the ActiveSession with its DB-generated session_id.
///
/// The device label comes from the `X-Device-Name` request header, which only
/// native clients set (see [`sanitize_device_name`]). Reading it here rather
/// than threading a parameter means every login path gets it, including the
/// OIDC redirect flow, which has no request body to carry it.
///
/// Enforces the per-user session cap, evicting the least-recently-active
/// sessions and recording a security event for them, so a login is never
/// refused for holding too many.
///
/// `proof` is what the sign-in checked: it sets when the session last
/// confirmed who is using it (`services::step_up`) and carries a provider
/// sign-in's id_token. `proven_by` is whose sign-in it was: the account's
/// own, or a workspace's vouch (design 3.6), and `workspace_id` the portal it
/// opened, if any.
pub fn create_session_record(
    user_uuid: &Uuid,
    request: &HttpRequest,
    conn: &mut DbConnection,
    proof: SignInProof<'_>,
    proven_by: crate::models::ProvenBy,
    workspace_id: Option<i32>,
) -> Result<crate::models::ActiveSession, diesel::result::Error> {
    // Resolve the client IP once: stored as INET, and (when a GeoIP
    // database is configured) used for a coarse "City, Country" label.
    let client_ip = crate::utils::client_ip::from_http_request(request);
    let ip_address = client_ip.and_then(|ip| ip.to_string().parse().ok());
    let location = client_ip.and_then(crate::utils::geoip::lookup);

    let user_agent = request
        .headers()
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    let device_name = sanitize_device_name(
        request
            .headers()
            .get(DEVICE_NAME_HEADER)
            .and_then(|h| h.to_str().ok()),
    );

    let new_session = crate::models::NewActiveSession {
        user_uuid: *user_uuid,
        device_name,
        ip_address,
        user_agent,
        location,
        // A brand-new session's ceiling is further out than the idle window,
        // so this is the full idle TTL; the clamp matters on refresh.
        expires_at: crate::utils::session_policy::next_expiry(chrono::Utc::now().naive_utc()),
        oidc_id_token: proof.id_token().map(str::to_owned),
        confirmed_at: proof.confirmed_at(chrono::Utc::now()),
        provider_amr: proof
            .provider_amr()
            .map(|amr| amr.iter().cloned().map(Some).collect()),
    };

    let (session, evicted) = crate::repository::active_sessions::create_session_capped(
        conn,
        new_session,
        proven_by,
        workspace_id,
    )?;

    if evicted > 0 {
        info!(
            user_uuid = %user_uuid,
            evicted,
            "Evicted least-recently-active session(s) at the per-user cap"
        );
        let _ = crate::utils::security_events::record_security_event(
            conn,
            crate::utils::security_events::SecurityEventInput {
                user_uuid: Some(*user_uuid),
                event_type: "session_revoked",
                severity: "info",
                details: Some(json!({
                    "reason": "session_cap_evicted",
                    "evicted_count": evicted,
                    "max_sessions": crate::utils::session_policy::max_sessions_per_user(),
                })),
                request: Some(request),
            },
        );
    }

    Ok(session)
}

/// Create a session + token pair, returning an HttpResponse with auth cookies set.
/// Shared by all login flows that use `create_login_response`.
pub(crate) fn complete_login(
    user: crate::models::User,
    request: &HttpRequest,
    conn: &mut DbConnection,
) -> Result<HttpResponse, ApiError> {
    // The local password (or LDAP) login, which just checked a credential.
    if let Some(ws) = portal_landing(request, conn, &user) {
        return portal_sign_in(&user, &ws, request, conn, SignInProof::Credential);
    }
    let (response, tokens) = establish_login_session(user, request, conn, SignInProof::Credential)?;
    Ok(build_auth_response(request, response, &tokens))
}

/// Finish a login by setting the auth cookies and **redirecting** the
/// browser to `location` (302 Found), instead of returning JSON.
///
/// The OAuth/OIDC browser flow lands the user agent directly on the backend
/// callback, so it must redirect onward into the app; a JSON body would
/// dead-end the user on an API URL. (The XHR login path uses
/// [`complete_login`], which returns JSON for the SPA to consume.)
pub(crate) fn complete_login_redirect(
    user: crate::models::User,
    request: &HttpRequest,
    conn: &mut DbConnection,
    location: &str,
    proof: SignInProof<'_>,
) -> Result<HttpResponse, ApiError> {
    if let Some(ws) = portal_landing(request, conn, &user) {
        let session = portal_session(&user, &ws, request, conn, proof)?;
        return Ok(HttpResponse::Found()
            .cookie(session.access)
            .cookie(session.refresh)
            .cookie(session.csrf)
            .append_header(("Location", crate::handlers::portal::portal_path("/tickets")))
            .finish());
    }
    let (_response, tokens) = establish_login_session(user, request, conn, proof)?;
    Ok(build_auth_cookie_redirect(&tokens, location))
}

/// The workspace whose portal a sign-in at the agent app lands in, when it
/// isn't the app. The app is for staff (`admits_agent_surface`): on
/// self-hosted a plain member of the request's workspace is signed in to its
/// portal instead, from the web app or the native one. Hosted requesters sign
/// in at their own portal.
pub(crate) fn portal_landing(
    request: &HttpRequest,
    conn: &mut DbConnection,
    user: &crate::models::User,
) -> Option<crate::extractors::WorkspaceContext> {
    use crate::models::{PlatformRole, WorkspaceRole};
    if crate::middleware::workspace_context::is_hosted()
        || PlatformRole::from_db(&user.platform_role) != PlatformRole::User
    {
        return None;
    }
    let ws = request
        .extensions()
        .get::<crate::extractors::WorkspaceContext>()
        .cloned()?;
    helpers::pin_request_workspace(request, conn);
    match repository::workspaces::get_membership_role(conn, ws.workspace_id, user.uuid) {
        Ok(Some(role)) if WorkspaceRole::from_db(&role) == WorkspaceRole::Member => Some(ws),
        Ok(_) => None,
        Err(e) => {
            // The app's own gate still decides what the session reaches.
            warn!(user_uuid = %user.uuid, error = %e, "sign-in: reading the workspace role failed");
            None
        }
    }
}

/// A portal session for `user` in `ws`, from a sign-in at the agent app.
fn portal_session(
    user: &crate::models::User,
    ws: &crate::extractors::WorkspaceContext,
    request: &HttpRequest,
    conn: &mut DbConnection,
    proof: SignInProof<'_>,
) -> Result<crate::handlers::portal::PortalSessionCookies, ApiError> {
    // A password, passkey or deployment identity just signed in: the
    // account's own sign-in, opening this workspace's portal.
    let session = crate::handlers::portal::mint_portal_session(
        user,
        ws.workspace_uuid,
        request,
        conn,
        crate::handlers::portal::PortalScope::Full,
        proof,
        crate::models::ProvenBy::Account,
    )?;
    let _ = crate::utils::security_events::record_security_event(
        conn,
        crate::utils::security_events::SecurityEventInput {
            user_uuid: Some(user.uuid),
            event_type: "login_success",
            severity: "info",
            details: Some(json!({ "via": "portal" })),
            request: Some(request),
        },
    );
    Ok(session)
}

/// Sign `user` in to the portal of `ws` from the agent app's sign-in form: the
/// portal's cookies, and where to go (`portal`) in place of the app's session.
pub(crate) fn portal_sign_in(
    user: &crate::models::User,
    ws: &crate::extractors::WorkspaceContext,
    request: &HttpRequest,
    conn: &mut DbConnection,
    proof: SignInProof<'_>,
) -> Result<HttpResponse, ApiError> {
    use crate::utils::auth_mode::{auth_mode_from_request, AuthMode};
    // The native app holds bearer tokens the system browser can't carry, and
    // the app itself is for staff: it gets no session, only a one-time address
    // that signs the system browser in to the portal.
    if auth_mode_from_request(request) != AuthMode::Cookie {
        let handoff = crate::handlers::portal::mint_portal_handoff(
            conn,
            request,
            ws.workspace_id,
            user.uuid,
        )?;
        let portal_url = format!(
            "{}{}",
            crate::handlers::portal::portal_origin_for(conn, request, ws.workspace_id),
            crate::handlers::portal::portal_path("/tickets")
        );
        let _ = crate::utils::security_events::record_security_event(
            conn,
            crate::utils::security_events::SecurityEventInput {
                user_uuid: Some(user.uuid),
                event_type: "login_success",
                severity: "info",
                details: Some(json!({ "via": "portal_handoff" })),
                request: Some(request),
            },
        );
        return Ok(HttpResponse::Ok()
            .insert_header(("Cache-Control", "no-store"))
            .json(json!({
                "success": true,
                "portal_handoff": handoff,
                "portal_url": portal_url,
            })));
    }
    let session = portal_session(user, ws, request, conn, proof)?;
    Ok(HttpResponse::Ok()
        .cookie(session.access)
        .cookie(session.refresh)
        .cookie(session.csrf)
        .json(json!({
            "success": true,
            "portal": crate::handlers::portal::portal_path("/tickets"),
        })))
}

/// Create the session record, log the success event, and mint the login
/// tokens. Shared by the JSON and redirect login finishers.
pub(crate) fn establish_login_session(
    user: crate::models::User,
    request: &HttpRequest,
    conn: &mut DbConnection,
    proof: SignInProof<'_>,
) -> Result<(crate::models::LoginResponse, jwt_helpers::LoginTokens), ApiError> {
    let user_uuid = user.uuid;
    if let SignInProof::Provider(admitted) = &proof {
        if admitted.user_uuid() != user_uuid {
            tracing::error!(user_uuid = %user_uuid, "Provider sign-in admitted for another account");
            return Err(ApiError::Internal(
                "Failed to create authentication session".into(),
            ));
        }
    }
    let details = proof
        .provider_amr()
        .map(|amr| json!({ "via": "provider", "amr": amr }));

    // Pin the request's workspace so the login response's workspace_role
    // resolves under RLS (workspace_members is workspace-isolated).
    helpers::pin_request_workspace(request, conn);

    // The agent app's sign-ins are the account's own.
    let session = match create_session_record(
        &user_uuid,
        request,
        conn,
        proof,
        crate::models::ProvenBy::Account,
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("Failed to create session for user {}: {}", user_uuid, e);
            return Err(ApiError::Internal(
                "Failed to create authentication session".into(),
            ));
        }
    };
    let family_id = Uuid::new_v4();

    // W2: record the successful authentication. Covers the no-MFA
    // local-login path and the OAuth/OIDC path (both finish here);
    // the MFA path records via complete_mfa_login.
    let _ = crate::utils::security_events::record_security_event(
        conn,
        crate::utils::security_events::SecurityEventInput {
            user_uuid: Some(user_uuid),
            event_type: "login_success",
            severity: "info",
            details,
            request: Some(request),
        },
    );

    jwt_helpers::create_login_response(user, &session.session_id, &family_id, conn)
}

/// Create a session + MFA token pair, returning an HttpResponse with auth cookies set.
/// Shared by MFA and recovery login flows.
fn complete_mfa_login(
    user: crate::models::User,
    backup_code_used: bool,
    requires_regeneration: bool,
    request: &HttpRequest,
    conn: &mut DbConnection,
) -> Result<HttpResponse, ApiError> {
    let user_uuid = user.uuid;
    if let Some(ws) = portal_landing(request, conn, &user) {
        return portal_sign_in(&user, &ws, request, conn, SignInProof::Credential);
    }

    // Pin the request's workspace so the login response's workspace_role
    // resolves under RLS (workspace_members is workspace-isolated).
    helpers::pin_request_workspace(request, conn);

    let session = match create_session_record(
        &user_uuid,
        request,
        conn,
        SignInProof::Credential,
        crate::models::ProvenBy::Account,
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("Failed to create session for user {}: {}", user_uuid, e);
            return Err(ApiError::Internal(
                "Failed to create authentication session".into(),
            ));
        }
    };
    let family_id = Uuid::new_v4();

    // W2: the MFA path's successful-authentication record (the no-MFA
    // path records in complete_login).
    let _ = crate::utils::security_events::record_security_event(
        conn,
        crate::utils::security_events::SecurityEventInput {
            user_uuid: Some(user_uuid),
            event_type: "login_success",
            severity: "info",
            details: Some(json!({ "via": "mfa" })),
            request: Some(request),
        },
    );

    let (response, tokens) = jwt_helpers::create_mfa_login_response(
        user,
        backup_code_used,
        requires_regeneration,
        &session.session_id,
        &family_id,
        conn,
    )?;
    Ok(build_auth_response(request, response, &tokens))
}

/// Finish a login response, delivering the session tokens the way the client
/// asked for (see `utils::auth_mode`).
///
/// - Cookie mode (web, the default): set the three httpOnly auth cookies and
///   return `body` unchanged. Byte-identical to the historical behaviour.
/// - Bearer mode (native, `X-Auth-Mode: bearer`): set NO cookies and inject the
///   `access_token` + `refresh_token` into the JSON body, marked `no-store`.
///
/// The body is injected as a `serde_json::Value` rather than via typed fields so
/// the same helper serves both the `LoginResponse` callers and the passkey
/// finishers, which pass an ad-hoc `json!` value.
pub(crate) fn build_auth_response(
    request: &HttpRequest,
    body: impl serde::Serialize,
    tokens: &jwt_helpers::LoginTokens,
) -> HttpResponse {
    use crate::utils::auth_mode::{auth_mode_from_request, AuthMode};

    match auth_mode_from_request(request) {
        AuthMode::Cookie => HttpResponse::Ok()
            .cookie(crate::utils::cookies::create_access_token_cookie(
                &tokens.access_token,
            ))
            .cookie(crate::utils::cookies::create_refresh_token_cookie(
                &tokens.refresh_token,
                tokens.expires_at,
            ))
            .cookie(crate::utils::cookies::create_csrf_token_cookie(
                &tokens.csrf_token,
                tokens.expires_at,
            ))
            .json(body),
        AuthMode::Bearer => {
            // Native clients can't use the cookie jar, so hand them the tokens
            // in the body and set no cookies. Inject into the serialized value
            // so both LoginResponse and the passkey json! bodies pick them up.
            let mut value = match serde_json::to_value(&body) {
                Ok(v) => v,
                Err(e) => {
                    tracing::error!("Failed to serialize bearer login body: {}", e);
                    return errors::internal("Failed to build authentication response");
                }
            };
            if let Some(obj) = value.as_object_mut() {
                obj.insert("access_token".to_string(), json!(tokens.access_token));
                obj.insert("refresh_token".to_string(), json!(tokens.refresh_token));
            }
            HttpResponse::Ok()
                // The body now carries session secrets; keep them out of caches.
                .insert_header(("Cache-Control", "no-store"))
                .json(value)
        }
    }
}

/// Set the auth cookies and redirect (302) to `location`. The browser
/// OAuth/OIDC callback finishes here so the user lands in the app.
pub(crate) fn build_auth_cookie_redirect(
    tokens: &jwt_helpers::LoginTokens,
    location: &str,
) -> HttpResponse {
    HttpResponse::Found()
        .cookie(crate::utils::cookies::create_access_token_cookie(
            &tokens.access_token,
        ))
        .cookie(crate::utils::cookies::create_refresh_token_cookie(
            &tokens.refresh_token,
            tokens.expires_at,
        ))
        .cookie(crate::utils::cookies::create_csrf_token_cookie(
            &tokens.csrf_token,
            tokens.expires_at,
        ))
        .append_header(("Location", location))
        .finish()
}

// Account lockout configuration (IP rate limiting handled by middleware)
const MAX_LOGIN_ATTEMPTS: u32 = 5;
const LOCKOUT_DURATION_SECONDS: u64 = 900; // 15 minutes

/// Lockout state for a sign-in key: `Some(seconds)` while locked. When Redis
/// can't be read the sign-in is refused (503) unless ENVIRONMENT is an
/// explicit development label, so credentials are never checked uncounted.
pub(crate) async fn check_sign_in_lockout(
    redis_url: &str,
    key: &str,
) -> Result<Option<u64>, ApiError> {
    match RateLimiter::check_lockout(redis_url, key, MAX_LOGIN_ATTEMPTS).await {
        Ok(locked) => Ok(locked),
        Err(e) => {
            error!(error = %e, "Redis error checking account lockout");
            if crate::config_utils::assume_production() {
                return Err(ApiError::ServiceUnavailable(
                    "Authentication service temporarily unavailable. Please try again.".into(),
                ));
            }
            // Development only: sign in without the lockout.
            Ok(None)
        }
    }
}

/// Count a failed sign-in against `key`. Returns the 429 to answer with when
/// this attempt locked the account.
async fn record_sign_in_failure(redis_url: &str, key: &str) -> Option<HttpResponse> {
    match RateLimiter::record_failed_attempt(redis_url, key, LOCKOUT_DURATION_SECONDS).await {
        Ok(attempts) if attempts >= MAX_LOGIN_ATTEMPTS => Some(errors::too_many_requests(
            format!(
                "Account locked after too many failed attempts. Try again in {} minutes.",
                LOCKOUT_DURATION_SECONDS / 60
            ),
            LOCKOUT_DURATION_SECONDS,
        )),
        Ok(_) => None,
        Err(e) => {
            warn!(error = %e, "Failed to record sign-in attempt");
            None
        }
    }
}

/// True when local credential auth (password + passkey) must be refused.
///
/// In hosted mode the platform OIDC is the only identity source for tenant
/// users; the static-RP passkey model also only fits self-hosted's single
/// origin. Login, recovery, and passkey-login handlers short-circuit on
/// this so the local paths can't be driven directly.
pub(crate) fn hosted_local_auth_disabled() -> bool {
    !crate::middleware::workspace_context::local_credentials_permitted()
}

/// Whether a directory bind in `workspace_id` may sign in as `user_uuid`: only
/// for an account that workspace holds alone. The directory is the
/// workspace's own, so its admin can bind as anyone it lists; an account with
/// a seat in another workspace, past or present, is someone else's to vouch
/// for, and its session would reach them there too. Fails closed.
pub fn ldap_sign_in_permitted(conn: &mut DbConnection, workspace_id: i32, user_uuid: Uuid) -> bool {
    match repository::workspaces::directory_reach(conn, workspace_id, user_uuid) {
        Ok(reach) if reach.owns_account() => true,
        Ok(_) => {
            warn!(
                workspace_id,
                user_uuid = %user_uuid,
                "ldap sign-in refused: the account isn't this workspace's alone"
            );
            false
        }
        Err(e) => {
            error!(error = %e, workspace_id, "ldap sign-in: reading seats failed");
            false
        }
    }
}

// Authentication handlers
/// Try LDAP authentication for the request's workspace when local password auth
/// missed. Returns the resolved user on a successful directory bind, or `None`
/// to fall through to the standard failed-login handling (the caller's lockout
/// already bounds how many binds reach the directory, since this runs after the
/// lockout gate). Self-hosted only by construction: the hosted login endpoint is
/// disabled above, and cloud directory sync is SCIM, not LDAP login.
async fn try_ldap_login(
    conn: &mut DbConnection,
    request: &HttpRequest,
    login_data: &LoginRequest,
) -> Option<crate::models::User> {
    let workspace_id = helpers::request_workspace_id(request)?;
    let settings = match repository::workspace_ldap_settings::get_for_workspace(conn, workspace_id)
    {
        Ok(Some(s)) if s.enabled => s,
        Ok(_) => return None, // not configured or disabled
        Err(e) => {
            error!(error = %e, "load ldap settings during login failed");
            return None;
        }
    };
    let bind_password = repository::workspace_ldap_settings::decrypt_bind_password(&settings)
        .ok()
        .flatten()
        .unwrap_or_default();

    use crate::services::ldap::auth::{authenticate, LdapAuthError};
    match authenticate(
        &settings,
        &bind_password,
        &login_data.email,
        &login_data.password,
    )
    .await
    {
        Ok(result) => {
            let input = crate::services::oauth_provisioning::ProjectedUserInput {
                iss: "ldap".to_string(),
                sub: result.external_id,
                identity_workspace_id: Some(workspace_id),
                email: result
                    .email
                    .clone()
                    .unwrap_or_else(|| login_data.email.clone()),
                // The directory is authoritative for the address, so the
                // email-fallback link to a pre-existing local/SSO account is
                // authorised (the "operator created the user, LDAP now signs in"
                // migration case).
                //
                // INTERLOCK (review finding): because email_verified is always
                // true here, a directory bind whose `mail` matches an EXISTING
                // workspace member links onto that seat, and ensure_membership's
                // ON CONFLICT DO NOTHING PRESERVES that member's current role. So
                // `member` below applies only to brand-new users; an existing
                // admin/owner keeps their role. The risk is bounded (the bind
                // needs a valid AD credential, and `mail` is directory-admin-
                // controlled), but when the P4 group->role mapping lands it
                // should scope the email link to in-workspace users and/or audit
                // a directory login that resolves onto an above-baseline role.
                email_verified: true,
                name: result.display_name.clone(),
                // The directory's display name is the person's name.
                real_name: result.display_name.clone(),
                // LDAP doesn't carry our global handle.
                username: None,
                // LDAP carries neither our avatar nor a verified-set snapshot.
                avatar_url: None,
                verified_email_set: None,
                // Group->role mapping lands in P4; until then a new LDAP user
                // gets the baseline member role.
                role: "member".to_string(),
                workspace_id,
                password_hash: None,
                metadata: None,
                global_link: crate::services::oauth_provisioning::EmailLink::Deployment,
            };
            match crate::services::oauth_provisioning::find_or_create_projected_user(conn, input) {
                Ok(outcome) => {
                    let user = outcome.into_user();
                    ldap_sign_in_permitted(conn, workspace_id, user.uuid).then_some(user)
                }
                Err(e) => {
                    error!(error = %e, workspace_id, "ldap user provisioning failed");
                    None
                }
            }
        }
        // Authentication misses fall through silently to the standard failure
        // path (which records the attempt + counts toward the lockout).
        Err(LdapAuthError::EmptyPassword)
        | Err(LdapAuthError::InvalidCredentials)
        | Err(LdapAuthError::UserNotFound)
        | Err(LdapAuthError::AmbiguousUser(_)) => None,
        // A config / connectivity / service-bind problem is logged + recorded as
        // a security event so a broken LDAP setup is visible, then treated as a
        // miss rather than a hard login error.
        Err(e) => {
            error!(error = %e, workspace_id, "ldap login error");
            let _ = crate::utils::security_events::record_security_event(
                conn,
                crate::utils::security_events::SecurityEventInput {
                    user_uuid: None,
                    event_type: "ldap_login_error",
                    severity: "warning",
                    details: Some(json!({ "error": e.to_string() })),
                    request: Some(request),
                },
            );
            None
        }
    }
}

pub async fn login(
    db_pool: web::Data<crate::db::Pool>,
    login_data: web::Json<LoginRequest>,
    request: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    // Hosted mode authenticates tenant users exclusively through the
    // platform OIDC; there is no local product password. Reject local
    // sign-in even if the endpoint is reached directly.
    if hosted_local_auth_disabled() {
        return Err(ApiError::Forbidden(
            "Password sign-in is disabled. Sign in with your organisation account.".into(),
        ));
    }

    let redis_url = get_redis_url();
    let client_ip = crate::utils::client_ip::from_http_request(&request);
    let lockout_key = RateLimiter::login_attempt_key(&login_data.email, client_ip);

    // Check if account is locked before any validation.
    if let Some(remaining_seconds) = check_sign_in_lockout(&redis_url, &lockout_key).await? {
        warn!(email = %login_data.email, remaining_seconds, "Login attempt on locked account");
        record_canonical(&request, "outcome", "account_locked");
        return Ok(errors::too_many_requests(
            format!(
                "Account temporarily locked. Try again in {} minutes.",
                (remaining_seconds / 60) + 1
            ),
            remaining_seconds,
        ));
    }

    let mut conn = helpers::db_conn(&db_pool)?;
    // Pin the request's workspace up front so every role-dependent check on
    // this connection (the MFA policy gate below, the login response builder)
    // resolves the caller's role under RLS. In production the pool clears
    // app.workspace_id on checkout, so without this the role reads as None
    // and the MFA policy would not see an admin as elevated.
    helpers::pin_request_workspace(&request, &mut conn);

    // AUD-007: lookup + bcrypt verify happen as one equal-work
    // call. Missing users, SSO-only users, and wrong passwords
    // are indistinguishable in wall-clock time.
    //
    // Local password first; if it misses and LDAP is enabled for this workspace,
    // try the directory before declaring failure. LDAP runs only on a local
    // miss, so it's a fallback (a user with a working local password never hits
    // the directory), and it's past the lockout gate so the rate limit bounds
    // how many binds reach the DC.
    let resolved_user = match crate::utils::login_timing::verify_credentials(
        &mut conn,
        &login_data.email,
        &login_data.password,
    ) {
        Some(u) => Some(u),
        None => try_ldap_login(&mut conn, &request, &login_data).await,
    };
    let user = match resolved_user {
        Some(u) => u,
        None => {
            // W2: persist the failed attempt. user_uuid is None — the
            // AUD-007 equal-work verify deliberately can't tell us
            // whether the email matched an account, so we attribute by
            // the attempted identifier in `details` instead. PCI 10.2.4
            // / NIST AU-2(3) want invalid access attempts recorded
            // regardless of whether the account exists.
            let mut locked = false;
            match RateLimiter::record_failed_attempt(
                &redis_url,
                &lockout_key,
                LOCKOUT_DURATION_SECONDS,
            )
            .await
            {
                Ok(attempts) => {
                    let remaining = MAX_LOGIN_ATTEMPTS.saturating_sub(attempts);
                    if remaining == 0 {
                        warn!(email = %login_data.email, "Account locked after {} failed attempts", MAX_LOGIN_ATTEMPTS);
                        locked = true;
                    } else {
                        debug!(email = %login_data.email, attempts, remaining, "Failed login attempt");
                    }
                }
                Err(e) => warn!(error = %e, "Failed to record login attempt"),
            }
            let _ = crate::utils::security_events::record_security_event(
                &mut conn,
                crate::utils::security_events::SecurityEventInput {
                    user_uuid: None,
                    event_type: if locked {
                        "account_locked"
                    } else {
                        "login_failed"
                    },
                    severity: if locked { "warning" } else { "info" },
                    details: Some(json!({
                        "attempted_email": login_data.email,
                        "reason": "invalid_credentials",
                    })),
                    request: Some(&request),
                },
            );
            if locked {
                record_canonical(&request, "outcome", "account_locked");
                return Ok(errors::too_many_requests(
                    format!(
                        "Account locked after too many failed attempts. Try again in {} minutes.",
                        LOCKOUT_DURATION_SECONDS / 60
                    ),
                    LOCKOUT_DURATION_SECONDS,
                ));
            }
            record_canonical(&request, "outcome", "invalid_credentials");
            return Err(ApiError::Unauthorized("Invalid email or password".into()));
        }
    };

    if let Err(e) = RateLimiter::clear_attempts(&redis_url, &lockout_key).await {
        warn!(error = %e, "Failed to clear login attempts after successful auth");
    }

    // Check if user has TOTP MFA enabled - if so, require TOTP verification
    if mfa::user_has_mfa_enabled(&user) {
        record_canonical(&request, "outcome", "mfa_required");
        record_canonical(&request, "mfa_required", true);
        let response = jwt_helpers::create_mfa_required_response(user.uuid);
        return Ok(HttpResponse::Ok().json(response));
    }

    // Check if user has passkeys registered — require passkey verification.
    // Propagate the lookup error rather than silently treating it as
    // "no passkeys" (the F2C.1 C1 fails-OPEN finding). A transient DB
    // error here used to downgrade a passkey-only user to a password-
    // only session; now it surfaces as a 5xx and the user retries.
    match mfa::user_has_passkeys(&mut conn, &user.uuid) {
        Ok(true) => {
            record_canonical(&request, "outcome", "passkey_required");
            let response = jwt_helpers::create_passkey_mfa_required_response(user.uuid);
            return Ok(HttpResponse::Ok().json(response));
        }
        Ok(false) => {}
        Err(e) => {
            error!(error = ?e, user_uuid = %user.uuid, "Failed to check passkey registration during login");
            return Err(ApiError::Internal(
                "Login could not complete; please retry".into(),
            ));
        }
    }

    // Check MFA policy enforcement (for users without MFA enabled)
    if let Err(_policy_error) = mfa::validate_mfa_policy(&user, &mut conn).await {
        // Instead of blocking, offer MFA setup for users who need it
        record_canonical(&request, "outcome", "mfa_setup_required");
        let response = jwt_helpers::create_mfa_setup_required_response(user.uuid);
        return Ok(HttpResponse::Ok().json(response));
    }

    record_canonical(&request, "outcome", "success");
    complete_login(user, &request, &mut conn)
}

/// MFA Login - Verify MFA token and complete login
pub async fn mfa_login(
    db_pool: web::Data<crate::db::Pool>,
    login_data: web::Json<crate::models::MfaLoginRequest>,
    request: actix_web::HttpRequest,
) -> Result<HttpResponse, ApiError> {
    // The login lockout, checked before the password so a locked account
    // answers the same either way. Wrong passwords and wrong codes both count.
    let redis_url = get_redis_url();
    let client_ip = crate::utils::client_ip::from_http_request(&request);
    let lockout_key = RateLimiter::login_attempt_key(&login_data.email, client_ip);
    if let Some(remaining_seconds) = check_sign_in_lockout(&redis_url, &lockout_key).await? {
        record_canonical(&request, "outcome", "account_locked");
        return Ok(errors::too_many_requests(
            format!(
                "Account temporarily locked. Try again in {} minutes.",
                (remaining_seconds / 60) + 1
            ),
            remaining_seconds,
        ));
    }

    let mut conn = helpers::db_conn(&db_pool)?;

    let user = match crate::utils::login_timing::verify_credentials(
        &mut conn,
        &login_data.email,
        &login_data.password,
    ) {
        Some(u) => u,
        None => {
            if let Some(locked) = record_sign_in_failure(&redis_url, &lockout_key).await {
                return Ok(locked);
            }
            return Err(ApiError::Unauthorized("Invalid email or password".into()));
        }
    };

    // Check that user actually has MFA enabled
    if !mfa::user_has_mfa_enabled(&user) {
        return Err(ApiError::BadRequest(
            "MFA is not enabled for this account".into(),
        ));
    }

    // Check rate limiting for MFA attempts
    if !mfa::check_mfa_rate_limit(&user.uuid).await {
        return Ok(errors::too_many_requests(
            "Too many MFA attempts. Please try again later.",
            60,
        ));
    }

    // W2: helper to persist an MFA outcome to security_events. The
    // existing mfa::log_mfa_attempt only emits tracing; this is the
    // durable record (event types match SecurityEventType::MfaFailed /
    // MfaSuccess).
    let record_mfa = |conn: &mut DbConnection, success: bool| {
        let _ = crate::utils::security_events::record_security_event(
            conn,
            crate::utils::security_events::SecurityEventInput {
                user_uuid: Some(user.uuid),
                event_type: if success { "mfa_success" } else { "mfa_failed" },
                severity: if success { "info" } else { "warning" },
                details: Some(json!({ "method": "totp_or_backup", "context": "login" })),
                request: Some(&request),
            },
        );
    };

    // Verify MFA token (TOTP or backup code)
    let mfa_result = match mfa::verify_mfa_token(&user.uuid, &login_data.mfa_token, &mut conn).await
    {
        Ok(result) => result,
        Err(e) => {
            mfa::log_mfa_attempt(&user.uuid, false, "login", &request).await;
            record_mfa(&mut conn, false);
            if let Some(locked) = record_sign_in_failure(&redis_url, &lockout_key).await {
                return Ok(locked);
            }
            return Err(ApiError::BadRequest(format!(
                "MFA verification failed: {}",
                e
            )));
        }
    };

    if !mfa_result.is_valid {
        mfa::log_mfa_attempt(&user.uuid, false, "login", &request).await;
        record_mfa(&mut conn, false);
        if let Some(locked) = record_sign_in_failure(&redis_url, &lockout_key).await {
            return Ok(locked);
        }
        return Err(ApiError::BadRequest("Invalid MFA token".into()));
    }

    // Log successful MFA attempt
    mfa::log_mfa_attempt(&user.uuid, true, "login", &request).await;
    record_mfa(&mut conn, true);
    if let Err(e) = RateLimiter::clear_attempts(&redis_url, &lockout_key).await {
        warn!(error = %e, "Failed to clear login attempts after successful MFA login");
    }

    complete_mfa_login(
        user,
        mfa_result.backup_code_used.is_some(),
        mfa_result.requires_backup_code_regeneration,
        &request,
        &mut conn,
    )
}

/// Recovery code login - for users with passkey MFA who can't use their passkey
/// Accepts email + password + recovery_code, verifies backup code directly
pub async fn recovery_login(
    db_pool: web::Data<crate::db::Pool>,
    login_data: web::Json<crate::models::RecoveryLoginRequest>,
    request: actix_web::HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let redis_url = get_redis_url();
    let client_ip = crate::utils::client_ip::from_http_request(&request);
    let lockout_key = RateLimiter::login_attempt_key(&login_data.email, client_ip);

    // Check if account is locked before any validation
    if let Some(remaining_seconds) = check_sign_in_lockout(&redis_url, &lockout_key).await? {
        warn!(email = %login_data.email, remaining_seconds, "Recovery login attempt on locked account");
        return Ok(errors::too_many_requests(
            format!(
                "Account temporarily locked. Try again in {} minutes.",
                (remaining_seconds / 60) + 1
            ),
            remaining_seconds,
        ));
    }

    let mut conn = helpers::db_conn(&db_pool)?;

    let user = match crate::utils::login_timing::verify_credentials(
        &mut conn,
        &login_data.email,
        &login_data.password,
    ) {
        Some(u) => u,
        None => {
            let _ = RateLimiter::record_failed_attempt(
                &redis_url,
                &lockout_key,
                LOCKOUT_DURATION_SECONDS,
            )
            .await;
            return Err(ApiError::Unauthorized("Invalid email or password".into()));
        }
    };

    if let Err(e) = RateLimiter::clear_attempts(&redis_url, &lockout_key).await {
        warn!(error = %e, "Failed to clear login attempts after successful recovery auth");
    }

    // Verify the user actually has passkeys or MFA (this endpoint
    // is for recovery). Same fail-CLOSED rule as the main login
    // gate: propagate the DB lookup error instead of treating it
    // as "no passkeys", otherwise the recovery endpoint could be
    // tricked into accepting credentials on a transient DB blip.
    let has_passkeys = match mfa::user_has_passkeys(&mut conn, &user.uuid) {
        Ok(b) => b,
        Err(e) => {
            error!(error = ?e, user_uuid = %user.uuid, "Failed to check passkey registration during recovery login");
            return Err(ApiError::Internal(
                "Recovery could not complete; please retry".into(),
            ));
        }
    };
    if !has_passkeys && !mfa::user_has_mfa_enabled(&user) {
        return Err(ApiError::BadRequest(
            "No MFA configured for this account".into(),
        ));
    }

    // Check rate limiting for MFA/recovery attempts
    if !mfa::check_mfa_rate_limit(&user.uuid).await {
        return Ok(errors::too_many_requests(
            "Too many recovery attempts. Please try again later.",
            60,
        ));
    }

    // Verify recovery code directly (bypasses TOTP check)
    let result =
        match mfa::verify_backup_code(&user.uuid, login_data.recovery_code.trim(), &mut conn).await
        {
            Ok(result) => result,
            Err(_) => {
                mfa::log_mfa_attempt(&user.uuid, false, "recovery_login", &request).await;
                return Err(ApiError::BadRequest("Invalid recovery code".into()));
            }
        };

    if !result.is_valid {
        mfa::log_mfa_attempt(&user.uuid, false, "recovery_login", &request).await;
        return Err(ApiError::BadRequest("Invalid recovery code".into()));
    }

    // Log successful recovery
    mfa::log_mfa_attempt(&user.uuid, true, "recovery_login", &request).await;

    info!(user_uuid = %user.uuid, "Recovery code login successful");

    complete_mfa_login(
        user,
        result.backup_code_used.is_some(),
        result.requires_backup_code_regeneration,
        &request,
        &mut conn,
    )
}

/// The session a logout ends, and whose it is. The route carries no auth
/// middleware, since signing out must work with an expired access token, so it
/// reads its own credentials: a session JWT (mobile bearer, then the web access
/// cookie) whose signature checks out, expired or not, else the web refresh
/// cookie.
fn logout_session(req: &HttpRequest, conn: &mut DbConnection) -> Option<(Uuid, Option<Uuid>)> {
    use crate::utils::cookies::{cookie_name, ACCESS_TOKEN_COOKIE, REFRESH_TOKEN_COOKIE};

    let bearer = req
        .headers()
        .get(actix_web::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty() && !t.starts_with("nsk_"))
        .map(str::to_owned);
    let access = bearer.or_else(|| {
        req.cookie(&cookie_name(ACCESS_TOKEN_COOKIE))
            .map(|c| c.value().to_string())
    });
    if let Some(claims) = access
        .as_deref()
        .and_then(JwtUtils::session_claims_ignoring_expiry)
    {
        if let Some(sid) = claims.session_uuid() {
            return Some((sid, Uuid::parse_str(&claims.sub).ok()));
        }
    }

    let refresh = req.cookie(&cookie_name(REFRESH_TOKEN_COOKIE))?;
    let token = crate::repository::refresh_tokens::get_refresh_token_by_hash(
        conn,
        &JwtUtils::hash_refresh_token(refresh.value()),
    )
    .ok()?;
    if token.audience != crate::models::REFRESH_AUDIENCE_AGENT {
        return None;
    }
    Some((token.session_id?, Some(token.user_uuid)))
}

/// This browser's signed-in session, `(user, session)`, from its cookies
/// alone: a live, full access cookie, else a refresh cookie that is still
/// current (not used, revoked or expired). For a page load in a popup, which
/// can't refresh an access cookie first.
pub(crate) fn browser_session(req: &HttpRequest, conn: &mut DbConnection) -> Option<(Uuid, Uuid)> {
    use crate::utils::cookies::{cookie_name, ACCESS_TOKEN_COOKIE, REFRESH_TOKEN_COOKIE};

    let access = req
        .cookie(&cookie_name(ACCESS_TOKEN_COOKIE))
        .and_then(|c| JwtUtils::validate_token(c.value()).ok())
        .filter(|claims| claims.scope == "full");
    if let Some(claims) = access {
        if let (Ok(user), Some(sid)) = (Uuid::parse_str(&claims.sub), claims.session_uuid()) {
            return Some((user, sid));
        }
    }

    let refresh = req.cookie(&cookie_name(REFRESH_TOKEN_COOKIE))?;
    let token = crate::repository::refresh_tokens::get_refresh_token_by_hash(
        conn,
        &JwtUtils::hash_refresh_token(refresh.value()),
    )
    .ok()?;
    let current = token.audience == crate::models::REFRESH_AUDIENCE_AGENT
        && token.revoked_at.is_none()
        && !token.is_used
        && token.expires_at > chrono::Utc::now().naive_utc();
    current.then_some((token.user_uuid, token.session_id?))
}

/// Logout endpoint - revokes the session and clears cookies. On hosted it
/// also ends this browser's remembered sign-in at the control plane, so the
/// next sign-in asks for a password; that call never holds up the local
/// revocation. Ending a self-hosted identity provider's own session
/// (RP-initiated logout) is not done here, so `logout_url` is always null.
pub async fn logout(db_pool: web::Data<crate::db::Pool>, req: HttpRequest) -> impl Responder {
    // Best-effort session revocation — CASCADE handles linked refresh_tokens
    if let Ok(mut conn) = helpers::db_conn(&db_pool) {
        if let Some((sid, user_uuid)) = logout_session(&req, &mut conn) {
            // Before revoking: the session row holds the id_token naming the
            // remembered sign-in.
            let remembered = match user_uuid {
                Some(user) => {
                    crate::services::remembered_sign_ins::end_this(&mut conn, &user, sid).await
                }
                None => None,
            };
            match crate::repository::active_sessions::revoke_session_by_uuid(&mut conn, &sid) {
                Ok(n) => tracing::info!("Logout: revoked {n} session(s) for sid {sid}"),
                Err(e) => tracing::warn!("Logout: failed to revoke session {sid}: {e}"),
            }
            // W2: record the logout / session revocation.
            let mut details = json!({ "reason": "logout" });
            if let Some(outcome) = remembered {
                details["remembered_sign_in"] = json!(outcome.kind());
            }
            let _ = crate::utils::security_events::record_security_event(
                &mut conn,
                crate::utils::security_events::SecurityEventInput {
                    user_uuid,
                    event_type: "session_revoked",
                    severity: "info",
                    details: Some(details),
                    request: Some(&req),
                },
            );
        }
    }

    let mut res = HttpResponse::Ok();
    for cookie in crate::utils::cookies::delete_agent_cookies() {
        res.cookie(cookie);
    }
    res.json(json!({
        "success": true,
        "message": "Logged out successfully",
        // Kept for clients that would follow an IdP logout URL.
        "logout_url": null
    }))
}

pub async fn change_password(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    password_data: web::Json<PasswordChangeRequest>,
) -> Result<HttpResponse, ApiError> {
    // Validate new password first
    if password_data.new_password.len() < 8 {
        return Err(ApiError::BadRequest(
            "New password validation failed: Password must be at least 8 characters long".into(),
        ));
    } else if password_data.new_password.len() > 128 {
        return Err(ApiError::BadRequest(
            "New password validation failed: Password must be less than 128 characters".into(),
        ));
    }

    // Get database connection
    let mut conn = helpers::db_conn(&db_pool)?;

    // Extract claims from cookie auth middleware
    let claims = match req.extensions().get::<crate::models::Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    match repository::get_user_by_uuid(&user_uuid, &mut conn) {
        Ok(user) => {
            // Get current password hash from user_auth_identities
            let current_password_hash = match get_local_password_hash(&user.uuid, &mut conn) {
                Ok(hash) => hash,
                Err(_) => {
                    warn!(user_uuid = %user.uuid, "No local password found for user");
                    return Err(ApiError::BadRequest(
                        "No local password found for this user".into(),
                    ));
                }
            };

            // Verify current password
            let password_matches =
                match verify(&password_data.current_password, &current_password_hash) {
                    Ok(matches) => matches,
                    Err(_) => {
                        error!("Error verifying current password during password change");
                        return Err(ApiError::Internal("Error verifying password".into()));
                    }
                };

            if !password_matches {
                return Err(ApiError::Unauthorized(
                    "Current password is incorrect".into(),
                ));
            }

            // Check if new password is the same as current password
            if verify(&password_data.new_password, &current_password_hash).unwrap_or(false) {
                return Err(ApiError::BadRequest(
                    "New password must be different from current password".into(),
                ));
            }

            // Hash the new password
            let new_password_hash = match hash_password(&password_data.new_password) {
                Ok(hash) => hash,
                Err(_) => return Err(ApiError::Internal("Error hashing new password".into())),
            };

            // Update the user's password hash in user_auth_identities and password_changed_at timestamp in users
            let now = chrono::Utc::now().naive_utc();

            // Update password hash in user_auth_identities
            if let Err(e) = repository::user_auth_identities::update_local_password_hash(
                &mut conn,
                &user.uuid,
                &new_password_hash,
            ) {
                // The person's own password: an address another account holds
                // gets the neutral "couldn't verify".
                if let repository::user_auth_identities::LocalCredentialError::Db(db) = e {
                    if repository::addresses::refusal(&db).is_some() {
                        return Err(ApiError::Database(
                            repository::addresses::as_own_credential(db),
                        ));
                    }
                    error!(error = ?db, "Error updating password hash");
                } else {
                    error!(error = ?e, "Error updating password hash");
                }
                return Err(ApiError::Internal("Error updating password".into()));
            }

            // Update password_changed_at timestamp in the audited
            // users table, inside the request's actor context so the
            // audit trigger has a workspace pin.
            let actor = helpers::actor_for(&req, "handler:change_password");
            let update_result = crate::sync::session::with_actor_context(&mut conn, &actor, |c| {
                repository::users::set_password_changed_at(c, &user.uuid, now)
            });
            match update_result {
                Ok(_) => {
                    info!(user_name = %user.name, "Password changed successfully");

                    // Log security event for password change
                    if let Err(e) = log_password_change_event(&user.uuid, &mut conn).await {
                        tracing::warn!("Failed to log password change event: {}", e);
                        // Don't fail the password change if logging fails
                    }

                    // Revoke all other sessions for security (defense in depth)
                    if let Some(claims) = req.extensions().get::<crate::models::Claims>() {
                        if let Some(sid) = claims.session_uuid() {
                            match crate::repository::active_sessions::revoke_other_sessions_by_uuid(
                                &mut conn, &user.uuid, &sid,
                            ) {
                                Ok(n) if n > 0 => info!(revoked_count = n, user_name = %user.name, "Revoked other sessions after password change"),
                                Ok(_) => {},
                                Err(e) => tracing::warn!("Failed to revoke other sessions after password change for user {}: {e}", user.uuid),
                            }
                        }
                    }

                    Ok(HttpResponse::Ok().json(json!({
                        "status": "success",
                        "message": "Password changed successfully"
                    })))
                }
                Err(e) => {
                    error!(error = ?e, "Error updating password");
                    Err(ApiError::Internal("Error updating password".into()))
                }
            }
        }
        Err(_) => Err(ApiError::NotFoundMsg("User not found".into())),
    }
}

// Handler to get current authenticated user
pub async fn get_current_user(
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;
    let claims = rbac::require_auth(&req)?;
    Ok(HttpResponse::Ok().json(current_user_response(&req, &claims, &mut conn)?))
}

/// The caller's own profile, with their primary email, preferences and
/// effective locale and timezone. `/auth/me` and `/account` answer with it.
pub(crate) fn current_user_response(
    req: &HttpRequest,
    claims: &crate::models::Claims,
    conn: &mut DbConnection,
) -> Result<crate::models::UserResponse, ApiError> {
    // Parse UUID from claims
    let user_uuid = match uuid::Uuid::parse_str(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID".into())),
    };

    // Pin the request's workspace so the user's workspace_role resolves
    // under RLS (workspace_members is workspace-isolated). Without this the
    // /me response carries a null workspace_role in hosted multi-tenant mode.
    helpers::pin_request_workspace(req, conn);

    // Get user from database using claims
    let user = match repository::get_user_by_uuid(&user_uuid, conn) {
        Ok(user) => user,
        Err(_) => return Err(ApiError::NotFoundMsg("User not found".into())),
    };

    // Flatten user_preferences + primary_email into the response so
    // /me carries the same shape it did before the preferences
    // refactor.
    let mut response = crate::repository::user_helpers::get_self_with_primary_email(user, conn);

    // Populate effective_locale / effective_timezone by walking the
    // chain: user pref -> site default -> hardcoded fallback. A
    // failed site_settings read shouldn't sink the response; the
    // resolver treats an empty string as "no site default" and
    // falls through cleanly. site_settings is RLS-enabled
    // (Phase 3c.2); the /me handler is authenticated (auth conn
    // is in scope) but uses helpers::auth_conn which returns a
    // raw pool conn without setting the workspace GUC. Until
    // /me is migrated to TenantConn (a bigger refactor — many
    // other repo calls in this handler share the same conn),
    // read site_settings through with_actor_context with a
    // workspace pin from the request's RequestContext.
    let (default_locale, default_timezone, workspace_currency) = {
        let actor = crate::handlers::helpers::actor_for(req, "handler:auth_me");
        match crate::sync::session::with_actor_context(conn, &actor, |c| {
            crate::repository::site_settings::get_site_settings(c)
        }) {
            Ok(s) => {
                let currency = crate::services::regional::workspace_currency(&s);
                (s.default_locale, s.default_timezone, currency)
            }
            Err(_) => (String::new(), String::new(), None),
        }
    };
    let eff_locale =
        crate::utils::locale::effective_locale(response.locale.as_deref(), &default_locale);
    let eff_timezone =
        crate::utils::locale::effective_timezone(response.timezone.as_deref(), &default_timezone);
    response.effective_locale = Some(eff_locale.to_string());
    response.effective_timezone = Some(eff_timezone.name().to_string());
    response.effective_currency = crate::services::regional::display_currency(
        response.currency_code.as_deref(),
        workspace_currency.as_deref(),
    );
    response.workspace_currency = workspace_currency;

    Ok(response)
}

/// Check if system requires initial setup
pub async fn check_setup_status(
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    // Log access for audit purposes
    let client_ip = crate::utils::client_ip::from_http_request(&req)
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    debug!("Setup status check from IP: {}", client_ip);

    let mut conn = helpers::db_conn(&db_pool)?;

    match repository::count_users(&mut conn) {
        Ok(user_count) => {
            // Check if Microsoft auth is configured via environment variables
            let microsoft_auth_enabled = crate::config_utils::is_microsoft_auth_enabled();

            // Check if OIDC is configured
            let oidc_enabled = crate::config_utils::is_oidc_enabled();
            let oidc_display_name = if oidc_enabled {
                Some(crate::oidc::get_display_name_cached())
            } else {
                None
            };

            // Hosted has no self-serve bootstrap: the control plane
            // provisions admins, so this surface never reports setup as
            // required (and the /setup/admin route isn't mounted). The
            // auth-provider flags are still reported for the login UI.
            let requires_setup = match crate::middleware::DeploymentMode::current() {
                crate::middleware::DeploymentMode::Hosted => false,
                crate::middleware::DeploymentMode::SelfHosted => user_count == 0,
            };

            let response = crate::models::OnboardingStatus {
                requires_setup,
                user_count,
                microsoft_auth_enabled,
                oidc_enabled,
                oidc_display_name,
                local_auth_disabled: hosted_local_auth_disabled(),
                admin_mfa_required: crate::utils::mfa::admin_mfa_required(),
                regional_options: requires_setup.then(crate::handlers::regional::options),
            };

            // Security headers now applied globally by SecurityHeaders middleware
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            error!("Error counting users: {:?}", e);
            Err(ApiError::Internal("Failed to check setup status".into()))
        }
    }
}

pub async fn setup_initial_admin(
    req: HttpRequest,
    db_pool: web::Data<crate::db::Pool>,
    search_service: web::Data<std::sync::Arc<crate::services::search::SearchService>>,
    admin_data: web::Json<crate::models::AdminSetupRequest>,
) -> Result<HttpResponse, ApiError> {
    // Bootstrap writes a local admin credential via a raw insert that bypasses
    // the repository gate, so refuse here in hosted mode. This is defensive:
    // hosted mints no bootstrap token (bootstrap_token::reconcile), so the
    // token gate below already blocks it.
    if hosted_local_auth_disabled() {
        return Err(ApiError::Forbidden(
            "Initial admin setup is not available in hosted mode".into(),
        ));
    }

    // AUD-005: bootstrap-token gate. Network attackers reaching
    // the listener on first boot cannot proceed without the token
    // written to disk at startup. Accept the token via either
    // `Authorization: Bearer <token>` (CLI / scripts) or
    // `X-Bootstrap-Token: <token>` (frontend setup form, which
    // sends the token alongside the eventual user-session bearer
    // and needs a separate header to avoid collision).
    let bearer = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let x_bootstrap = req
        .headers()
        .get("X-Bootstrap-Token")
        .and_then(|h| h.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Some(provided) = bearer.or(x_bootstrap) else {
        return Ok(errors::unauthorized_with_code(
            "Bootstrap token required. Check the server startup logs for the setup URL, or print it with `docker compose exec nosdesk nosdesk-cli setup-token`.",
            "BOOTSTRAP_TOKEN_REQUIRED",
        ));
    };
    if let Err(e) = crate::utils::bootstrap_token::verify(provided) {
        warn!(error = %e, "setup_initial_admin: bootstrap token verify failed");
        // Map the verify failure to a machine-readable code the
        // frontend localises (the human strings stay non-enumerable).
        let reason = e.to_string();
        let code = if reason.contains("expired") {
            "BOOTSTRAP_TOKEN_EXPIRED"
        } else if reason.contains("not present") {
            "BOOTSTRAP_TOKEN_NOT_PRESENT"
        } else {
            "BOOTSTRAP_TOKEN_MISMATCH"
        };
        return Ok(errors::unauthorized_with_code(
            "Invalid bootstrap token",
            code,
        ));
    }

    let mut conn = helpers::db_conn(&db_pool)?;

    let mut validation_errors = Vec::new();
    let trimmed_name = admin_data.name.trim();
    if trimmed_name.is_empty() {
        validation_errors.push("name: Name is required".to_string());
    } else if trimmed_name.len() > 255 {
        validation_errors.push("name: Name must be less than 255 characters".to_string());
    }
    let trimmed_email = admin_data.email.trim();
    if trimmed_email.is_empty() {
        validation_errors.push("email: Email is required".to_string());
    } else if trimmed_email.len() > 255 {
        validation_errors.push("email: Email must be less than 255 characters".to_string());
    } else if !trimmed_email.contains('@') || !trimmed_email.contains('.') {
        validation_errors.push("email: Invalid email format".to_string());
    }
    if admin_data.password.len() < 8 {
        validation_errors.push("password: Password must be at least 8 characters long".to_string());
    } else if admin_data.password.len() > 128 {
        validation_errors.push("password: Password must be less than 128 characters".to_string());
    }
    if !validation_errors.is_empty() {
        return Ok(errors::validation_failed(validation_errors));
    }
    // The region the form showed, checked as Regional settings checks it.
    let mut admin_data = admin_data.into_inner();
    let regional = admin_data
        .regional
        .take()
        .map(crate::handlers::regional::validate)
        .transpose()?;

    let password_hash = match hash_password(&admin_data.password) {
        Ok(hash) => hash,
        Err(e) => {
            error!(error = ?e, "Error hashing password");
            return Err(ApiError::Internal("Error processing password".into()));
        }
    };

    let (created_user, user_email) = match crate::services::admin_setup::create_initial_admin(
        &mut conn,
        crate::services::admin_setup::InitialAdminInput {
            name: &admin_data.name,
            email: &admin_data.email,
            password_hash: &password_hash,
            regional,
        },
    ) {
        Ok(v) => v,
        Err(crate::services::admin_setup::AdminSetupError::AlreadyComplete) => {
            // 410 Gone, not 400: setup is a one-shot endpoint that has
            // been consumed. Gone tells the client this is permanent and
            // not worth retrying (the frontend must not auto-redirect on
            // it).
            return Ok(errors::gone_with_code(
                "Setup has already been completed; this endpoint is no longer accepting requests.",
                "SETUP_COMPLETE",
            ));
        }
        Err(crate::services::admin_setup::AdminSetupError::DuplicateEmail) => {
            // 409 Conflict, not 500: a taken email is a client-correctable
            // state, not a server fault.
            return Ok(errors::conflict_with_code(
                "Email already in use",
                "EMAIL_TAKEN",
            ));
        }
        Err(crate::services::admin_setup::AdminSetupError::Db(e)) => {
            error!(error = ?e, "Error creating admin user");
            return Ok(errors::internal_with_code(
                "Internal error during setup",
                "INTERNAL_ERROR",
            ));
        }
    };

    info!(user_name = %created_user.name, "Initial admin user created successfully");

    // Bootstrap token has done its job; consuming the file is the
    // belt to the count check's braces.
    crate::utils::bootstrap_token::consume();

    // First-admin provenance (workspace-local usage log, not phone-home
    // telemetry): record who created the bootstrap admin and from where
    // so a reviewer can later answer "who set this instance up?".
    let client_ip = crate::utils::client_ip::from_http_request(&req)
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let user_agent = req
        .headers()
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown");
    info!(
        event = "bootstrap_admin_created",
        user_uuid = %created_user.uuid,
        email = %user_email.email,
        client_ip = %client_ip,
        user_agent = %user_agent,
        "bootstrap admin created"
    );

    // Search indexing happens post-commit so a rolled-back insert
    // never leaves an orphan document in tantivy.
    search_service
        .index_user(&created_user, Some(user_email.email.as_str()))
        .ok();

    // Default ticket categories are seeded inside create_initial_admin's
    // transaction (so they inherit the bootstrap actor context); nothing
    // to do here.

    // Pin the bootstrap workspace so the response's workspace_role resolves
    // under RLS. create_initial_admin set the membership inside its own
    // transaction, which reset the connection GUC on commit; this is always
    // the bootstrap workspace (the only one that exists at setup time).
    {
        use diesel::prelude::*;
        let _ = diesel::sql_query("SELECT set_config('app.workspace_id', $1, false) AS set_config")
            .bind::<diesel::sql_types::Text, _>(
                crate::sync::actor::BOOTSTRAP_WORKSPACE_ID.to_string(),
            )
            .execute(&mut conn);
    }

    let response = crate::models::AdminSetupResponse {
        success: true,
        message: "Initial admin user created successfully".to_string(),
        user: Some(repository::user_helpers::get_user_with_primary_email(
            created_user,
            &mut conn,
        )),
    };
    Ok(HttpResponse::Created().json(response))
}

// === MFA (Multi-Factor Authentication) Handlers ===

/// MFA Setup - Generate secret and QR code
pub async fn mfa_setup(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = match req.extensions().get::<crate::models::Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID".into())),
    };

    let user = match repository::get_user_by_uuid(&user_uuid, &mut conn) {
        Ok(user) => user,
        Err(_) => return Err(ApiError::NotFoundMsg("User not found".into())),
    };

    // (Encryption-key configuration is now a boot-time invariant —
    // `init_keyring()` in main.rs refuses to start without MFA_KEK_V1
    // so there's no per-request check to do here.)

    // Generate new TOTP secret (backup codes will be generated after successful verification)
    let secret = mfa::generate_totp_secret();

    // Pin server-side so the matching mfa_enable call refuses to
    // honour a substituted secret. See utils::mfa::stash_setup_secret
    // for the threat model (attacker-with-password substitutes their
    // own TOTP secret + matching code).
    if let Err(e) = mfa::stash_setup_secret(&user.uuid, secret.as_str()).await {
        tracing::error!(user_uuid = %user.uuid, error = %e, "Failed to stash MFA setup secret");
        return Err(ApiError::Internal("Failed to initialise MFA setup".into()));
    }

    // Get user's primary email for QR code
    let user_email = crate::repository::addresses::own_address(&mut conn, user.uuid)
        .ok()
        .flatten()
        .unwrap_or_else(|| format!("user-{}", user.uuid));

    // Generate QR code
    let qr_result = match mfa::generate_qr_code(secret.as_str(), &user_email, "Nosdesk") {
        Ok(result) => result,
        Err(e) => {
            tracing::error!("Failed to generate QR code: {}", e);
            return Err(ApiError::Internal("Failed to generate QR code".into()));
        }
    };

    tracing::info!("MFA setup initiated for user: {}", user.uuid);

    let response = crate::models::MfaSetupResponse {
        secret: secret.as_str().to_string(),
        qr_code: qr_result.svg_data_url,
        // Do not generate or return backup codes until after verification completes
        backup_codes: vec![],
        qr_matrix: Some(qr_result.matrix),
    };

    // The body carries the TOTP secret; keep it out of any shared or
    // disk cache (proxies, the browser bfcache, devtools history).
    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(response))
}

/// MFA Verify Setup - Verify the TOTP token during setup
pub async fn mfa_verify_setup(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    request: web::Json<crate::models::MfaVerifySetupRequest>,
) -> Result<HttpResponse, ApiError> {
    let _conn = helpers::db_conn(&db_pool)?;

    let claims = match req.extensions().get::<crate::models::Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    // Verify the TOTP token (timing-safe verification)
    if !mfa::verify_totp_token(&request.secret, &request.token) {
        tracing::warn!("MFA setup verification failed for user: {}", claims.sub);
        return Err(ApiError::BadRequest("Invalid verification code".into()));
    }

    tracing::info!("MFA setup verification successful for user: {}", claims.sub);

    // Return success - backup codes will be generated after enabling
    let response = crate::models::MfaVerifySetupResponse {
        success: true,
        backup_codes: vec![],
    };

    Ok(HttpResponse::Ok().json(response))
}

/// MFA Enable - Enable MFA for the user
pub async fn mfa_enable(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    request: web::Json<crate::models::MfaEnableRequest>,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = match req.extensions().get::<crate::models::Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    tracing::info!("Enabling MFA for user: {}", user_uuid);

    // Pull the secret from the server-side setup cache. See
    // utils::mfa::stash_setup_secret for the threat model — request
    // bodies on this endpoint are not trusted to carry the TOTP
    // secret. An absent cache entry means setup expired (TTL ~10min)
    // or was never initiated; user is sent back to mfa_setup.
    let stashed_secret = match mfa::fetch_setup_secret(&user_uuid).await {
        Some(s) => s,
        None => {
            return Err(ApiError::BadRequest(
                "MFA setup expired or was not initiated. Please start setup again.".into(),
            ))
        }
    };
    let mfa_secret = stashed_secret.as_str();

    // Per-account rate limit on enrollment TOTP attempts (shares the
    // bucket with login MFA attempts). Five tries in the window, then
    // the user must wait, so brute-forcing the 6-digit code during
    // enrollment isn't viable.
    if !mfa::check_mfa_rate_limit(&user_uuid).await {
        return Ok(errors::too_many_requests(
            "Too many MFA attempts. Please try again later.",
            60,
        ));
    }

    // Generate backup codes on the server after successful verification

    // Final TOTP verification before enabling
    if !mfa::verify_totp_token(mfa_secret, &request.token) {
        tracing::warn!("MFA enable verification failed for user: {}", user_uuid);
        return Err(ApiError::BadRequest("Invalid verification code".into()));
    }

    // Encrypt the MFA secret before storage. Returns the framed blob
    // plus the sidecar kek_id we mirror onto `mfa_secret_kek_id`.
    let (encrypted_secret, kek_id) = match mfa::encrypt_mfa_secret(mfa_secret, &user_uuid) {
        Ok(pair) => pair,
        Err(e) => {
            tracing::error!("Failed to encrypt MFA secret: {}", e);
            return Err(ApiError::Internal("Failed to secure MFA data".into()));
        }
    };

    // Generate backup codes now that verification succeeded.
    // bcrypt hashing happens off the request thread via
    // spawn_blocking; the plaintext set is returned to the client
    // once for them to record.
    let (backup_codes_plaintext, backup_codes_hashed) = mfa::generate_backup_codes_async().await;

    let mfa_update = crate::models::UserMfaUpdate {
        mfa_enabled: Some(true),
        mfa_secret: Some(Some(encrypted_secret)),
        mfa_secret_kek_id: Some(Some(kek_id)),
        updated_at: Some(chrono::Utc::now().naive_utc()),
    };

    // Two writes in one actor-scoped transaction: replace the
    // recovery-codes set in `user_recovery_codes`, then enable MFA on
    // the audited `users` table. The actor pins `app.workspace_id`
    // (from the request's resolved WorkspaceContext) so the users
    // audit trigger has a workspace; the shared transaction makes the
    // pair atomic, so a failed users update rolls the codes back too
    // (no MFA-active-with-zero-codes lockout window, no manual
    // rollback needed).
    let actor = helpers::actor_for(&req, "handler:mfa_enable");
    let result = crate::sync::session::with_actor_context(&mut conn, &actor, |c| {
        repository::user_recovery_codes::replace_all(c, &user_uuid, backup_codes_hashed)?;
        repository::update_user_mfa(&user_uuid, mfa_update, c)?;
        Ok::<(), diesel::result::Error>(())
    });

    match result {
        Ok(()) => {
            tracing::info!("MFA enabled successfully for user: {}", user_uuid);
            // Clear the rate-limit bucket so any fumbled enrollment
            // attempts don't follow the user into their next login.
            mfa::clear_mfa_rate_limit(&user_uuid).await;
            // Drop the setup secret cache entry — its job is done
            // and the persisted users.mfa_secret is authoritative.
            mfa::consume_setup_secret(&user_uuid).await;
            // A new factor is in force; sessions that predate it should not
            // continue on the strength of the old one.
            revoke_sessions_after_factor_change(&mut conn, &req, &user_uuid, "mfa_enabled");
            // Return plaintext backup codes so the client can display them once
            Ok(HttpResponse::Ok().json(json!({
                "status": "success",
                "message": "MFA enabled successfully",
                // &* derefs through `Zeroizing<Vec<String>>` to
                // `&Vec<String>` for serde. The Zeroizing wrapper
                // wipes the source allocation when this handler
                // returns/unwinds.
                "backup_codes": &*backup_codes_plaintext,
            })))
        }
        Err(e) => {
            tracing::error!("Failed to enable MFA in database: {:?}", e);
            Err(ApiError::Internal("Failed to enable MFA".into()))
        }
    }
}

/// MFA Disable - Disable MFA for the user (requires full scope)
pub async fn mfa_disable(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    request: web::Json<crate::models::MfaDisableRequest>,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = match req.extensions().get::<crate::models::Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    // A signed-in session, not an MFA-pending one.
    if !claims.is_account_session() {
        return Err(ApiError::Forbidden(
            "This action requires a full session".into(),
        ));
    }

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    // Get user
    let user = match repository::get_user_by_uuid(&user_uuid, &mut conn) {
        Ok(user) => user,
        Err(_) => return Err(ApiError::NotFoundMsg("User not found".into())),
    };

    // Always verify password for MFA disable (even with recovery token)
    // This prevents account takeover if recovery email is compromised
    let password_hash_str = match get_local_password_hash(&user.uuid, &mut conn) {
        Ok(hash) => hash,
        Err(_) => return Err(ApiError::Internal("Error reading password hash".into())),
    };

    if !verify(&request.password, &password_hash_str).unwrap_or(false) {
        return Err(ApiError::BadRequest("Invalid password".into()));
    }

    // Both columns are cleared together; the CHECK constraint
    // `(mfa_secret IS NULL) = (mfa_secret_kek_id IS NULL)` requires
    // they move in lockstep. `Some(None)` is the AsChangeset idiom for
    // "set this nullable column to NULL"; `None` would mean "leave it".
    let mfa_update = crate::models::UserMfaUpdate {
        mfa_enabled: Some(false),
        mfa_secret: Some(None),
        mfa_secret_kek_id: Some(None),
        updated_at: Some(chrono::Utc::now().naive_utc()),
    };

    // Disable MFA: wipe recovery codes, then clear the secret + flip
    // the flag on the audited `users` table, both in one actor-scoped
    // transaction. The actor pins `app.workspace_id` for the users
    // audit trigger; the shared transaction makes the pair atomic.
    let actor = helpers::actor_for(&req, "handler:mfa_disable");
    let result = crate::sync::session::with_actor_context(&mut conn, &actor, |c| {
        repository::user_recovery_codes::delete_all_for_user(c, &user_uuid)?;
        repository::update_user_mfa(&user_uuid, mfa_update, c)?;
        Ok::<(), diesel::result::Error>(())
    });

    match result {
        Ok(()) => {
            tracing::info!(
                "MFA disabled for user: {} (scope: {})",
                user_uuid,
                claims.scope
            );
            // Removing a factor is the case this matters most for: if the
            // disable was an attacker's doing, the sessions to cut are theirs.
            revoke_sessions_after_factor_change(&mut conn, &req, &user_uuid, "mfa_disabled");
            Ok(HttpResponse::Ok().json(json!({
                "status": "success",
                "message": "MFA disabled successfully"
            })))
        }
        Err(e) => {
            error!(error = ?e, "Error disabling MFA");
            Err(ApiError::Internal("Failed to disable MFA".into()))
        }
    }
}

/// MFA Regenerate Backup Codes - Generate new backup codes
pub async fn mfa_regenerate_backup_codes(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    request: web::Json<crate::models::MfaRegenerateBackupCodesRequest>,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = match req.extensions().get::<crate::models::Claims>() {
        Some(claims) => claims.clone(),
        None => return Err(ApiError::Unauthorized("Authentication required".into())),
    };

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    // Get user to verify password
    let user = match repository::get_user_by_uuid(&user_uuid, &mut conn) {
        Ok(user) => user,
        Err(_) => return Err(ApiError::NotFoundMsg("User not found".into())),
    };

    // Verify password
    let password_hash_str = match get_local_password_hash(&user.uuid, &mut conn) {
        Ok(hash) => hash,
        Err(_) => return Err(ApiError::Internal("Error reading password hash".into())),
    };

    if !verify(&request.password, &password_hash_str).unwrap_or(false) {
        return Err(ApiError::BadRequest("Invalid password".into()));
    }

    // Generate new backup codes. The replace_all repo call is
    // a single transaction (delete-all + bulk-insert), so the
    // user is never left mid-rotation with a partial set.
    let (backup_codes_plaintext, backup_codes_hashed) = mfa::generate_backup_codes_async().await;

    // `user_recovery_codes` isn't audited today, but wrap the write in
    // the actor context anyway so it stays correct if a trigger is
    // ever attached (and so the sync_actions attribution is right).
    let actor = helpers::actor_for(&req, "handler:mfa_regenerate_backup_codes");
    let result = crate::sync::session::with_actor_context(&mut conn, &actor, |c| {
        repository::user_recovery_codes::replace_all(c, &user_uuid, backup_codes_hashed)
    });

    match result {
        Ok(_) => {
            // Inline the response rather than building the typed
            // struct so we can pass `&*backup_codes_plaintext`
            // through serde without first cloning into a
            // non-Zeroizing Vec — the source allocation gets
            // wiped on handler exit. Wire shape identical to
            // `MfaRegenerateBackupCodesResponse { backup_codes }`.
            Ok(HttpResponse::Ok().json(json!({
                "backup_codes": &*backup_codes_plaintext,
            })))
        }
        Err(e) => {
            error!(error = ?e, "Error regenerating backup codes");
            Err(ApiError::Internal(
                "Failed to regenerate backup codes".into(),
            ))
        }
    }
}

/// MFA Status - Get current MFA status for the user
pub async fn mfa_status(
    _account: crate::handlers::account::AccountSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = rbac::require_auth(&req)?;

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    // Get user MFA status
    let user = match repository::get_user_by_uuid(&user_uuid, &mut conn) {
        Ok(user) => user,
        Err(_) => return Err(ApiError::NotFoundMsg("User not found".into())),
    };

    // Check if user has any unused recovery codes left. Indexed
    // count via the partial index on (user_uuid) WHERE used_at
    // IS NULL.
    let has_backup_codes = repository::user_recovery_codes::count_unused(&mut conn, &user_uuid)
        .map(|n| n > 0)
        .unwrap_or(false);

    let response = crate::models::MfaStatusResponse {
        enabled: user.mfa_enabled,
        has_backup_codes,
    };

    Ok(HttpResponse::Ok().json(response))
}

/// MFA Setup for Login (Unauthenticated) - For users who need MFA to login but haven't set it up yet
pub async fn mfa_setup_login(
    db_pool: web::Data<crate::db::Pool>,
    body: web::Json<crate::models::MfaSetupLoginRequest>,
    http_request: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let redis_url = get_redis_url();
    let email_lower = body.email.to_lowercase();
    let client_ip = crate::utils::client_ip::from_http_request(&http_request);
    let lockout_key = RateLimiter::login_attempt_key(&email_lower, client_ip);

    // Check if account is locked before any validation
    if let Some(remaining_seconds) = check_sign_in_lockout(&redis_url, &lockout_key).await? {
        warn!(email = %email_lower, remaining_seconds, "MFA setup attempt on locked account");
        return Ok(errors::too_many_requests(
            format!(
                "Account temporarily locked. Try again in {} seconds.",
                remaining_seconds
            ),
            remaining_seconds,
        ));
    }

    let mut conn = helpers::db_conn(&db_pool)?;

    // Pin the request's workspace so the MFA policy gate resolves the
    // caller's role under RLS (the pool clears app.workspace_id on checkout).
    helpers::pin_request_workspace(&http_request, &mut conn);

    let user = match crate::utils::login_timing::verify_credentials(
        &mut conn,
        &email_lower,
        &body.password,
    ) {
        Some(u) => u,
        None => {
            match RateLimiter::record_failed_attempt(
                &redis_url,
                &lockout_key,
                LOCKOUT_DURATION_SECONDS,
            )
            .await
            {
                Ok(attempts) => {
                    let remaining = MAX_LOGIN_ATTEMPTS.saturating_sub(attempts);
                    if remaining == 0 {
                        warn!(email = %email_lower, "Account locked after failed MFA setup attempts");
                    }
                }
                Err(e) => warn!("Failed to record failed attempt: {:?}", e),
            }
            return Err(ApiError::Unauthorized("Invalid email or password".into()));
        }
    };

    if let Err(e) = RateLimiter::clear_attempts(&redis_url, &lockout_key).await {
        warn!(error = %e, "Failed to clear login attempts after successful MFA setup auth");
    }

    // Verify that user actually needs MFA setup (security check)
    if mfa::user_has_mfa_enabled(&user) {
        return Err(ApiError::BadRequest(
            "MFA is already enabled for this account".into(),
        ));
    }

    // Verify that MFA is required for this user
    if mfa::validate_mfa_policy(&user, &mut conn).await.is_ok() {
        return Err(ApiError::BadRequest(
            "MFA is not required for this account".into(),
        ));
    }

    // Encryption-key configuration is a boot-time invariant; nothing to
    // check here.

    // Generate new TOTP secret (backup codes will be generated after verification)
    let secret = mfa::generate_totp_secret();

    // Pin the secret server-side for the matching mfa_enable_login
    // call. The client still receives the secret in the response so
    // it can render the QR; the server-side stash is what makes the
    // enroll path refuse to honour a secret the user didn't actually
    // see, closing the attacker-with-password substitution vector.
    if let Err(e) = mfa::stash_setup_secret(&user.uuid, secret.as_str()).await {
        tracing::error!(user_uuid = %user.uuid, error = %e, "Failed to stash MFA setup secret");
        return Err(ApiError::Internal("Failed to initialise MFA setup".into()));
    }

    // Get user's primary email for QR code
    let user_email = crate::repository::addresses::own_address(&mut conn, user.uuid)
        .ok()
        .flatten()
        .unwrap_or_else(|| format!("user-{}", user.uuid));

    // Generate QR code
    let qr_result = match mfa::generate_qr_code(secret.as_str(), &user_email, "Nosdesk") {
        Ok(result) => result,
        Err(e) => {
            tracing::error!("Failed to generate QR code: {}", e);
            return Err(ApiError::Internal("Failed to generate QR code".into()));
        }
    };

    tracing::info!("MFA setup initiated for user during login: {}", user.uuid);

    let response = crate::models::MfaSetupResponse {
        secret: secret.as_str().to_string(),
        qr_code: qr_result.svg_data_url,
        backup_codes: vec![],
        qr_matrix: Some(qr_result.matrix),
    };

    // The body carries the TOTP secret; keep it out of any cache.
    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(response))
}

/// MFA Enable for Login (Unauthenticated) - Complete MFA setup and login
pub async fn mfa_enable_login(
    db_pool: web::Data<crate::db::Pool>,
    request: web::Json<crate::models::MfaEnableLoginRequest>,
    http_request: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let redis_url = get_redis_url();
    let email_lower = request.email.to_lowercase();
    let client_ip = crate::utils::client_ip::from_http_request(&http_request);
    let lockout_key = RateLimiter::login_attempt_key(&email_lower, client_ip);

    // Check if account is locked before any validation
    if let Some(remaining_seconds) = check_sign_in_lockout(&redis_url, &lockout_key).await? {
        warn!(email = %email_lower, remaining_seconds, "MFA enable attempt on locked account");
        return Ok(errors::too_many_requests(
            format!(
                "Account temporarily locked. Try again in {} seconds.",
                remaining_seconds
            ),
            remaining_seconds,
        ));
    }

    let mut conn = helpers::db_conn(&db_pool)?;
    // Pin the request's workspace so the MFA policy gate resolves the
    // caller's role under RLS (the pool clears app.workspace_id on checkout).
    helpers::pin_request_workspace(&http_request, &mut conn);

    let user = match crate::utils::login_timing::verify_credentials(
        &mut conn,
        &email_lower,
        &request.password,
    ) {
        Some(u) => u,
        None => {
            match RateLimiter::record_failed_attempt(
                &redis_url,
                &lockout_key,
                LOCKOUT_DURATION_SECONDS,
            )
            .await
            {
                Ok(attempts) => {
                    let remaining = MAX_LOGIN_ATTEMPTS.saturating_sub(attempts);
                    if remaining == 0 {
                        warn!(email = %email_lower, "Account locked after failed MFA enable attempts");
                    }
                }
                Err(e) => warn!("Failed to record failed attempt: {:?}", e),
            }
            return Err(ApiError::Unauthorized("Invalid email or password".into()));
        }
    };

    if let Err(e) = RateLimiter::clear_attempts(&redis_url, &lockout_key).await {
        warn!(error = %e, "Failed to clear login attempts after successful MFA enable auth");
    }

    // Security checks - same as setup
    if mfa::user_has_mfa_enabled(&user) {
        return Err(ApiError::BadRequest(
            "MFA is already enabled for this account".into(),
        ));
    }

    if mfa::validate_mfa_policy(&user, &mut conn).await.is_ok() {
        return Err(ApiError::BadRequest(
            "MFA is not required for this account".into(),
        ));
    }

    // Pull the secret from the server-side setup cache, NOT from
    // the request body. The previous design honoured request.secret
    // and let an attacker who knew the victim's password substitute
    // their own attacker-controlled TOTP secret, enrolling the
    // attacker's authenticator on the victim's account. The cache
    // entry was minted by `mfa_setup_login` and is bound to this
    // user uuid; if it's absent the user is asked to restart setup.
    let stashed_secret = match mfa::fetch_setup_secret(&user.uuid).await {
        Some(s) => s,
        None => {
            return Err(ApiError::BadRequest(
                "MFA setup expired or was not initiated. Please start setup again.".into(),
            ))
        }
    };
    let mfa_secret = stashed_secret.as_str();

    // Per-account rate limit on enrollment TOTP attempts (same bucket
    // as login MFA), so the 6-digit code can't be brute-forced here
    // either.
    if !mfa::check_mfa_rate_limit(&user.uuid).await {
        return Ok(errors::too_many_requests(
            "Too many MFA attempts. Please try again later.",
            60,
        ));
    }

    // Backup codes are generated after verification, not required in request

    // Final TOTP verification before enabling
    if !mfa::verify_totp_token(mfa_secret, &request.token) {
        tracing::warn!(
            "MFA enable verification failed for user during login: {}",
            user.uuid
        );
        return Err(ApiError::BadRequest("Invalid verification code".into()));
    }

    // Encrypt the MFA secret before storage
    let (encrypted_secret, kek_id) = match mfa::encrypt_mfa_secret(mfa_secret, &user.uuid) {
        Ok(pair) => pair,
        Err(e) => {
            tracing::error!("Failed to encrypt MFA secret: {}", e);
            return Err(ApiError::Internal("Failed to secure MFA data".into()));
        }
    };

    // Generate backup codes now that verification succeeded
    let (backup_codes_plaintext, backup_codes_hashed) = mfa::generate_backup_codes_async().await;

    // Enable MFA in database. This is a pre-session flow (the user
    // has verified credentials but has no JWT / RequestContext yet),
    // so resolve the audit workspace from the user's primary
    // membership and build the actor explicitly.
    let user_uuid = user.uuid;

    let mfa_update = crate::models::UserMfaUpdate {
        mfa_enabled: Some(true),
        mfa_secret: Some(Some(encrypted_secret)),
        mfa_secret_kek_id: Some(Some(kek_id)),
        updated_at: Some(chrono::Utc::now().naive_utc()),
    };

    // workspace_members is RLS-isolated and this connection carries no pin, so
    // the lookup runs elevated (unpinned it sees no rows and enrolment fails).
    let workspace_id =
        // cross-tenant: pre-session workspace resolution: only the signing-in user is known here.
        match crate::sync::session::background_run(&db_pool, "background:mfa_enable_login", |c| {
            crate::repository::workspaces::primary_workspace_for_user(c, user_uuid)
        }) {
            Ok(ws) => ws,
            Err(e) => {
                tracing::error!(
                    "Failed to resolve primary workspace for MFA enable: {:?}",
                    e
                );
                return Err(ApiError::Internal("Failed to enable MFA".into()));
            }
        };
    let actor = crate::sync::actor::ActorContext::user_at_workspace(user_uuid, workspace_id);
    // Recovery codes write goes first, then the audited `users`
    // update, both in one actor-scoped transaction so the pair is
    // atomic and the users audit trigger sees the workspace GUC.
    let result = crate::sync::session::with_actor_context(&mut conn, &actor, |c| {
        repository::user_recovery_codes::replace_all(c, &user_uuid, backup_codes_hashed)?;
        repository::update_user_mfa(&user_uuid, mfa_update, c)?;
        Ok::<(), diesel::result::Error>(())
    });

    match result {
        Ok(()) => {
            tracing::info!(
                "MFA enabled successfully for user during login: {}",
                user_uuid
            );
            // Drop the enrollment rate-limit bucket — a successful
            // enrol shouldn't penalise the user's next login
            // attempt with attempts they've already cleared.
            mfa::clear_mfa_rate_limit(&user_uuid).await;
            // The setup secret has done its job; remove the cache
            // entry so a subsequent stale enable_login attempt
            // can't reuse it (defence in depth — the user.mfa_secret
            // column is now the authoritative copy).
            mfa::consume_setup_secret(&user_uuid).await;

            // Create session + tokens (same as login, but attach backup codes).
            // Pin the workspace so the response's workspace_role resolves
            // under RLS (workspace_members is workspace-isolated).
            helpers::pin_request_workspace(&http_request, &mut conn);
            let session = match create_session_record(
                &user_uuid,
                &http_request,
                &mut conn,
                SignInProof::Credential,
                crate::models::ProvenBy::Account,
                None,
            ) {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!(
                        "Failed to create session for MFA enable login {}: {}",
                        user_uuid,
                        e
                    );
                    return Err(ApiError::Internal(
                        "Failed to create authentication session".into(),
                    ));
                }
            };
            let family_id = Uuid::new_v4();

            let (mut response, tokens) = jwt_helpers::create_login_response(
                user,
                &session.session_id,
                &family_id,
                &mut conn,
            )?;
            // Clone the inner Vec out of the Zeroizing
            // wrapper to satisfy the response struct's
            // field type. The clone is no worse than
            // serde's implicit clone during serialisation;
            // the source allocation still gets wiped via
            // the wrapper's Drop on handler exit.
            response.backup_codes = Some((*backup_codes_plaintext).clone());
            Ok(build_auth_response(&http_request, response, &tokens))
        }
        Err(e) => {
            tracing::error!("Failed to enable MFA in database: {:?}", e);
            Err(ApiError::Internal("Failed to enable MFA".into()))
        }
    }
}

// === SESSION MANAGEMENT HANDLERS ===

/// Get all active sessions for the current user
pub async fn get_user_sessions(
    _account: crate::handlers::account::ProfileSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = rbac::require_auth(&req)?;

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    let current_sid = claims.session_uuid();

    // Get all sessions for the user
    let sessions =
        match crate::repository::active_sessions::get_user_sessions(&mut conn, &user_uuid) {
            Ok(sessions) => sessions,
            Err(e) => {
                tracing::error!("Failed to get user sessions: {}", e);
                return Err(ApiError::Internal("Failed to retrieve sessions".into()));
            }
        };

    // Convert sessions to response format
    let session_responses: Vec<serde_json::Value> = sessions
        .into_iter()
        .map(|session| {
            // "Current" is relative to the caller's own token, so it's
            // computed per request rather than stored on the row.
            let is_current = current_sid == Some(session.session_id);
            json!({
                "session_id": session.session_id.to_string(),
                "device_name": session.device_name,
                // `.ip()`, not the whole IpNetwork: the column is INET, whose
                // Display appends the prefix length, so the raw value renders
                // as "203.0.113.4/32" in the session list.
                "ip_address": session.ip_address.map(|ip| ip.ip().to_string()),
                "user_agent": session.user_agent,
                "location": session.location,
                "created_at": session.created_at,
                "last_active": session.last_active,
                "expires_at": session.expires_at,
                // How the identity provider checked who signed in (`amr`);
                // null for a sign-in that didn't go through one.
                "provider_amr": session.provider_amr.map(|amr| amr.into_iter().flatten().collect::<Vec<_>>()),
                "is_current": is_current
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(json!({
        "status": "success",
        "sessions": session_responses
    })))
}

/// Revoke a specific session, addressed by its stable `session_id` UUID.
///
/// The UUID is the identifier the rest of the session surface uses (the JWT
/// `sid` claim, the refresh-token FK), and unlike the integer primary key it
/// isn't enumerable.
pub async fn revoke_session(
    _account: crate::handlers::account::ProfileSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    let target_sid = path.into_inner();

    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = rbac::require_auth(&req)?;

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    // Verify the session belongs to this user before revoking. Return
    // 404 (not 403) when the row exists but isn't theirs, so the response
    // can't be used to probe for another user's session ids.
    match crate::repository::active_sessions::get_session_by_session_id(&mut conn, &target_sid) {
        Ok(session) if session.user_uuid == user_uuid => {
            // Session belongs to user, proceed with revocation
        }
        _ => return Err(ApiError::NotFoundMsg("Session not found".into())),
    }

    // Revoke the session. A count of 0 means it was already gone (e.g. a
    // double-click race); that's the desired end state, so the delete is
    // idempotent and still reports success.
    match crate::repository::active_sessions::revoke_session_by_uuid(&mut conn, &target_sid) {
        Ok(_) => {
            info!(session_id = %target_sid, user_uuid = %user_uuid, "Session revoked");
            let _ = crate::utils::security_events::record_security_event(
                &mut conn,
                crate::utils::security_events::SecurityEventInput {
                    user_uuid: Some(user_uuid),
                    event_type: "session_revoked",
                    severity: "info",
                    details: Some(json!({
                        "reason": "manual_revoke",
                        "revoked_session_id": target_sid.to_string()
                    })),
                    request: Some(&req),
                },
            );
            Ok(HttpResponse::Ok().json(json!({
                "status": "success",
                "message": "Session revoked successfully"
            })))
        }
        Err(e) => {
            tracing::error!("Failed to revoke session: {}", e);
            Err(ApiError::Internal("Failed to revoke session".into()))
        }
    }
}

/// Step-up for high-blast-radius actions (see `services::step_up`): require a
/// full (non-MFA-pending) session, then either a credential from `user`, the
/// caller, in this request (password, LDAP password, or TOTP / backup code),
/// which also confirms the session for the window, or a session that
/// confirmed within the window. An empty credential on an unconfirmed session
/// is refused, whatever the account. `refused` is the 400 message.
pub(crate) async fn verify_step_up(
    conn: &mut DbConnection,
    req: &HttpRequest,
    claims: &crate::models::Claims,
    user: &crate::models::User,
    credential: &crate::models::StepUpCredential,
    refused: &str,
) -> Result<(), ApiError> {
    use crate::services::step_up;
    if !claims.is_account_session() {
        return Err(ApiError::Forbidden(
            "This action requires a full session".into(),
        ));
    }
    let sid = claims.session_uuid();
    let offered = credential
        .password
        .as_deref()
        .is_some_and(|p| !p.is_empty())
        || credential
            .mfa_code
            .as_deref()
            .is_some_and(|c| !c.trim().is_empty());
    if offered {
        // The dialog's attempt limit: a stolen session must not get unlimited
        // password, directory or code guesses here either.
        if step_up::attempts_exhausted(&user.uuid).await {
            return Err(ApiError::Actix(crate::errors::from_response(
                "step_up_attempts",
                step_up::too_many_attempts(),
            )));
        }
        let Some(method) = step_up::check_credential(conn, user, credential).await else {
            return Err(ApiError::BadRequest(refused.into()));
        };
        if let Some(sid) = sid {
            step_up::record_confirmed(conn, req, &user.uuid, &sid, method);
        }
        return Ok(());
    }
    let confirmed = sid
        .and_then(|sid| step_up::session_confirmed_until(conn, &sid, &user.uuid))
        .is_some();
    if confirmed {
        Ok(())
    } else {
        Err(ApiError::BadRequest(refused.into()))
    }
}

/// Revoke all other sessions (keep current session active)
pub async fn revoke_all_other_sessions(
    _account: crate::handlers::account::ProfileSession,
    db_pool: web::Data<crate::db::Pool>,
    req: HttpRequest,
    body: web::Json<crate::models::StepUpCredential>,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    let claims = rbac::require_auth(&req)?;

    // Parse UUID from claims
    let user_uuid = match parse_uuid(&claims.sub) {
        Ok(uuid) => uuid,
        Err(_) => return Err(ApiError::BadRequest("Invalid user UUID in token".into())),
    };

    // Step-up re-auth. Signing out every other device is a high-blast-
    // radius, classic post-compromise action.
    let user = match repository::get_user_by_uuid(&user_uuid, &mut conn) {
        Ok(u) => u,
        Err(_) => return Err(ApiError::NotFoundMsg("User not found".into())),
    };
    verify_step_up(
        &mut conn,
        &req,
        &claims,
        &user,
        &body,
        "Re-authentication required to sign out all other sessions",
    )
    .await?;

    // Revoke all other sessions (if we can't identify current session, revoke everything)
    let revoke_result = match claims.session_uuid() {
        Some(sid) => crate::repository::active_sessions::revoke_other_sessions_by_uuid(
            &mut conn, &user_uuid, &sid,
        ),
        None => crate::repository::active_sessions::revoke_all_sessions(&mut conn, &user_uuid),
    };

    match revoke_result {
        Ok(revoked_count) => {
            tracing::info!(
                "Revoked {} other session(s) for user {}",
                revoked_count,
                user_uuid
            );
            // Hosted: other browsers' remembered sign-ins at the control plane
            // would sign them straight back in, so end those too. After the
            // helpdesk's own revocation, which stands whatever this returns.
            let remembered = crate::services::remembered_sign_ins::end_others(
                &mut conn,
                &user_uuid,
                claims.session_uuid(),
            )
            .await;
            let mut details = json!({
                "reason": "revoke_all_others",
                "revoked_count": revoked_count
            });
            if let Some(outcome) = remembered {
                details["remembered_sign_ins"] = json!(outcome.kind());
            }
            let _ = crate::utils::security_events::record_security_event(
                &mut conn,
                crate::utils::security_events::SecurityEventInput {
                    user_uuid: Some(user_uuid),
                    event_type: "session_revoked",
                    severity: "info",
                    details: Some(details),
                    request: Some(&req),
                },
            );
            let mut body = json!({
                "status": "success",
                "message": format!("Successfully revoked {} session(s)", revoked_count),
                "revoked_count": revoked_count
            });
            // Hosted only. `false` tells the client other browsers may stay
            // signed in until their remembered sign-in runs out.
            if let Some(outcome) = remembered {
                body["remembered_sign_ins_ended"] = json!(outcome.ended());
            }
            Ok(HttpResponse::Ok().json(body))
        }
        Err(e) => {
            tracing::error!("Failed to revoke other sessions: {}", e);
            Err(ApiError::Internal("Failed to revoke sessions".into()))
        }
    }
}

// === TOKEN REFRESH HANDLER ===

/// The pair a successful rotation hands back to the caller.
pub(crate) struct RotatedSession {
    pub access_token: String,
    pub refresh_token: String,
    /// When the rotated refresh token (and the session) expires.
    pub expires_at: chrono::NaiveDateTime,
}

/// The realm-agnostic half of a token refresh: from "a refresh token was
/// presented" through revocation, reuse detection, the session lookup, the
/// absolute-lifetime ceiling, and rotation of the family.
///
/// Both the agent and the customer-portal endpoints go through this, so there
/// is exactly ONE copy of the reuse-detection and family-revocation logic.
/// Those are the security properties of the whole mechanism; a second copy
/// would be a second thing to keep correct, and the two would drift.
///
/// What differs per realm is passed in: `expected_audience`, since a token from
/// another realm is refused and its family revoked; and `mint_access`, which
/// produces that realm's own access token. `mint_access` takes the connection
/// so a realm can also run its own checks there: the portal needs the subject
/// to still be a member of the origin's workspace, and running that inside the
/// mint means a failure refuses before the family is rotated.
/// A refresh lookup that found nothing means the session is gone: 401, which
/// ends it. Any other database error is the database failing, not the
/// session, so it is a 503: the client keeps its cookies and can try again.
pub(crate) fn refresh_lookup_failed(err: diesel::result::Error, refused: &str) -> ApiError {
    match err {
        diesel::result::Error::NotFound => ApiError::Unauthorized(refused.into()),
        err => {
            tracing::error!(error = %err, "Refresh: database lookup failed");
            ApiError::ServiceUnavailable("Couldn't refresh the session. Try again.".into())
        }
    }
}

/// Stamp how a refresh ended on the request's `http_request` line.
fn refresh_outcome(request: &HttpRequest, outcome: &'static str) {
    crate::middleware::request_context::record_canonical(request, "outcome", outcome);
}

pub(crate) fn rotate_refresh_family<F>(
    conn: &mut crate::db::DbConnection,
    request: &HttpRequest,
    refresh_raw: &str,
    expected_audience: &str,
    mint_access: F,
) -> Result<RotatedSession, ApiError>
where
    F: FnOnce(
        &mut crate::db::DbConnection,
        &crate::models::User,
        &uuid::Uuid,
    ) -> Result<String, ApiError>,
{
    let token_hash = JwtUtils::hash_refresh_token(refresh_raw);

    let old_token =
        match crate::repository::refresh_tokens::get_refresh_token_by_hash(conn, &token_hash) {
            Ok(token) => token,
            Err(e) => {
                refresh_outcome(request, "unknown_token");
                return Err(refresh_lookup_failed(e, "Invalid or expired refresh token"));
            }
        };
    // Who and which session, so a refresh can be followed across tabs and
    // against the sign-outs it causes.
    crate::middleware::request_context::record_canonical(
        request,
        "user_uuid",
        old_token.user_uuid.to_string(),
    );
    if let Some(sid) = old_token.session_id {
        crate::middleware::request_context::record_canonical(
            request,
            "refresh_session_id",
            sid.to_string(),
        );
    }

    // 1b. Realm check. Each endpoint mints a session for exactly one realm, so
    // it must accept only a refresh token minted for that realm. Portal and
    // agent tokens share this table, so without the check a customer could
    // present a portal credential and receive a staff session. Equality against
    // the caller's expected realm, so an unrecognised audience fails closed.
    if old_token.audience != expected_audience {
        tracing::warn!(
            audience = %old_token.audience,
            "Refresh token presented at an endpoint for another realm"
        );
        // Revoke the family: presenting a portal credential here is either an
        // escalation attempt or a client bug, and neither should keep a
        // live token afterwards.
        let _ = crate::repository::refresh_tokens::revoke_token_family(conn, &old_token.family_id);
        refresh_outcome(request, "wrong_realm");
        return Err(ApiError::Unauthorized(
            "Invalid or expired refresh token".into(),
        ));
    }

    // 2. Check if revoked
    if old_token.revoked_at.is_some() {
        tracing::warn!(
            "Revoked refresh token presented, family={}",
            old_token.family_id
        );
        refresh_outcome(request, "revoked");
        return Err(ApiError::Unauthorized(
            "Refresh token has been revoked".into(),
        ));
    }

    // 3. Reuse detection
    if old_token.is_used {
        let now = chrono::Utc::now().naive_utc();
        let within_grace = old_token.grace_expires_at.is_some_and(|grace| grace > now);

        if !within_grace {
            // Token reuse outside grace period — potential theft!
            // How long ago the token was spent tells a lost response (seconds
            // to hours) from a replayed copy (days); a session already gone
            // means nothing live was cut off.
            let reuse_secs = old_token
                .used_at
                .map(|used| (now - used).num_seconds())
                .unwrap_or(-1);
            let session_live = old_token.session_id.is_some_and(|sid| {
                crate::repository::active_sessions::get_session_by_session_id(conn, &sid).is_ok()
            });
            crate::middleware::request_context::record_canonical(
                request,
                "refresh_reuse_secs",
                reuse_secs,
            );
            crate::middleware::request_context::record_canonical(
                request,
                "refresh_session_live",
                session_live,
            );
            refresh_outcome(request, "reuse_revoked");
            tracing::warn!(
                refresh_reuse_secs = reuse_secs,
                refresh_session_live = session_live,
                "Refresh token reuse detected outside grace period! Revoking family={}",
                old_token.family_id
            );
            let _ =
                crate::repository::refresh_tokens::revoke_token_family(conn, &old_token.family_id);
            if let Some(sid) = old_token.session_id {
                let _ = crate::repository::active_sessions::revoke_session_by_uuid(conn, &sid);
            }
            return Err(ApiError::Unauthorized(
                "Token reuse detected — session revoked for security".into(),
            ));
        }
        // Within grace period — allow (concurrent tab scenario)
        tracing::debug!(
            "Refresh token reuse within grace period, family={}",
            old_token.family_id
        );
    }

    // 4. Get user
    let user = match repository::get_user_by_uuid(&old_token.user_uuid, conn) {
        Ok(user) => user,
        Err(e) => {
            refresh_outcome(request, "user_gone");
            return Err(refresh_lookup_failed(e, "User not found"));
        }
    };

    // 5. Determine session_id (from token, or create new session for tokens without one)
    let (session_id, session_created_at) = match old_token.session_id {
        Some(sid) => {
            match crate::repository::active_sessions::get_session_by_session_id(conn, &sid) {
                Ok(session) => (sid, session.created_at),
                // The session is gone (revoked, evicted at the cap, or pruned
                // as expired). The refresh token outlives it only in the window
                // before the cascade lands, so treat it as revoked.
                Err(e) => {
                    refresh_outcome(request, "session_gone");
                    return Err(refresh_lookup_failed(e, "Session no longer active"));
                }
            }
        }
        // A portal token always names its session, which says how it was
        // proven and where it is bound; one that names none is refused.
        None if expected_audience == crate::models::REFRESH_AUDIENCE_PORTAL => {
            refresh_outcome(request, "session_gone");
            return Err(ApiError::Unauthorized("Session no longer active".into()));
        }
        None => {
            // An agent-app token created before sessions were recorded: a new
            // session of the account's own.
            match create_session_record(
                &user.uuid,
                request,
                conn,
                SignInProof::Nothing,
                crate::models::ProvenBy::Account,
                None,
            ) {
                Ok(session) => (session.session_id, session.created_at),
                Err(e) => {
                    tracing::error!("Failed to create session during refresh: {}", e);
                    return Err(ApiError::Internal("Failed to create session".into()));
                }
            }
        }
    };

    // 5b. Absolute lifetime. `created_at` never moves, so no amount of
    // refreshing extends a session past the ceiling (ASVS 7.3.2). Revoke
    // rather than just refusing, so the dead row doesn't linger until the
    // hourly cleanup and the user is forced to re-authenticate.
    let absolute_deadline = crate::utils::session_policy::absolute_deadline(session_created_at);
    if absolute_deadline <= chrono::Utc::now().naive_utc() {
        tracing::info!(
            user_uuid = %user.uuid,
            %session_id,
            "Session reached its absolute lifetime; revoking"
        );
        let _ = crate::repository::refresh_tokens::revoke_token_family(conn, &old_token.family_id);
        let _ = crate::repository::active_sessions::revoke_session_by_uuid(conn, &session_id);
        refresh_outcome(request, "lifetime_reached");
        let _ = crate::utils::security_events::record_security_event(
            conn,
            crate::utils::security_events::SecurityEventInput {
                user_uuid: Some(user.uuid),
                event_type: "session_revoked",
                severity: "info",
                details: Some(json!({ "reason": "absolute_lifetime_reached" })),
                request: Some(request),
            },
        );
        return Err(ApiError::Unauthorized(
            "Session expired, please sign in again".into(),
        ));
    }

    // 6. Mint the realm's access token. Deliberately before the family is
    // rotated: a mint failure then leaves the presented token still usable and
    // the caller simply retries. Rotating first would consume their token and
    // strand them on a credential they never received.
    let new_access_token = mint_access(conn, &user, &session_id)?;

    // 7. Generate new refresh token
    let new_refresh_raw = JwtUtils::generate_refresh_token();
    let new_refresh_hash = JwtUtils::hash_refresh_token(&new_refresh_raw);

    // 8. Mark old token used (if not already)
    if !old_token.is_used {
        let grace_until =
            chrono::Utc::now().naive_utc() + crate::utils::session_policy::refresh_reuse_grace();
        if let Err(e) = crate::repository::refresh_tokens::mark_token_used(
            conn,
            &token_hash,
            &new_refresh_hash,
            grace_until,
        ) {
            tracing::error!("Failed to mark old refresh token as used: {}", e);
        }
    }

    // 9. Create new refresh token with same family_id and session_id. Bounded
    // by the session's ceiling too, so a live refresh token can't outlast the
    // session it belongs to.
    let new_refresh_expires =
        crate::utils::session_policy::next_expiry(session_created_at).min(absolute_deadline);
    let new_refresh_record = crate::models::NewRefreshToken {
        token_hash: new_refresh_hash,
        user_uuid: user.uuid,
        expires_at: new_refresh_expires,
        session_id: Some(session_id),
        family_id: old_token.family_id,
        // Carry the realm forward rather than re-stamping it: a rotation must
        // never launder a token into a more privileged audience.
        audience: old_token.audience.clone(),
    };

    if let Err(e) =
        crate::repository::refresh_tokens::create_refresh_token(conn, new_refresh_record)
    {
        tracing::error!("Failed to store new refresh token: {}", e);
        return Err(ApiError::Internal("Failed to create refresh token".into()));
    }

    // 10. Update session activity. The sliding window is clamped to the
    // ceiling, so expires_at converges on it as the session ages out.
    let new_session_expires = crate::utils::session_policy::next_expiry(session_created_at);
    if let Err(e) = crate::repository::active_sessions::update_session_activity(
        conn,
        &session_id,
        new_session_expires,
    ) {
        tracing::warn!("Failed to update session activity: {}", e);
    }
    refresh_outcome(
        request,
        if old_token.is_used {
            "rotated_in_grace"
        } else {
            "rotated"
        },
    );
    Ok(RotatedSession {
        access_token: new_access_token,
        refresh_token: new_refresh_raw,
        expires_at: new_refresh_expires,
    })
}

/// Refresh an agent access token (reuse detection and grace period live in
/// [`rotate_refresh_family`]).
pub async fn refresh_token(
    db_pool: web::Data<crate::db::Pool>,
    // Optional so web clients, which POST an empty body and carry the refresh
    // token in the httpOnly cookie, still bind.
    body: Option<web::Json<crate::models::RefreshRequest>>,
    request: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    use crate::utils::auth_mode::{auth_mode_from_request, AuthMode};

    let mut conn = helpers::db_conn(&db_pool)?;

    // 1. Source the refresh token: native clients send it in the body, web
    //    clients in the httpOnly cookie. Reply in body-token (bearer) mode when
    //    the token came from the body or the client asked via X-Auth-Mode, so a
    //    native caller never gets Set-Cookie back.
    let from_body = body
        .as_ref()
        .and_then(|b| b.refresh_token.clone())
        .filter(|t| !t.is_empty());
    let bearer_mode = from_body.is_some() || auth_mode_from_request(&request) == AuthMode::Bearer;
    // A refused refresh sets no cookies. The browser can't scope a deletion to
    // the refused token's value, so expiring them here could wipe a session
    // another tab signed in with while this request was out. The client drops
    // its CSRF cookie itself, only if it still holds the one it refreshed with.
    let refresh_raw = match from_body.or_else(|| {
        request
            .cookie(&crate::utils::cookies::cookie_name(
                crate::utils::cookies::REFRESH_TOKEN_COOKIE,
            ))
            .map(|c| c.value().to_string())
    }) {
        Some(token) => token,
        None => {
            refresh_outcome(&request, "no_token");
            return Err(ApiError::Unauthorized("Refresh token not found".into()));
        }
    };

    let rotated = rotate_refresh_family(
        &mut conn,
        &request,
        &refresh_raw,
        crate::models::REFRESH_AUDIENCE_AGENT,
        |_conn, user, session_id| {
            JwtUtils::create_token(user, session_id)
                .map_err(|_| ApiError::Internal("Failed to create access token".into()))
        },
    )?;
    let new_access_token = rotated.access_token;
    let new_refresh_raw = rotated.refresh_token;
    let expires_at = rotated.expires_at;

    // 11. Return new tokens, the way the client asked for them.
    let new_csrf_token = crate::utils::csrf::generate_csrf_token();

    if bearer_mode {
        // Native: rotated tokens in the body, no cookies, kept out of caches.
        let response = crate::models::RefreshTokenResponse {
            success: true,
            csrf_token: new_csrf_token,
            access_token: Some(new_access_token),
            refresh_token: Some(new_refresh_raw),
        };
        return Ok(HttpResponse::Ok()
            .insert_header(("Cache-Control", "no-store"))
            .insert_header((
                crate::utils::jwt::ACCESS_EXPIRES_IN_HEADER,
                crate::utils::jwt::ACCESS_TOKEN_TTL_SECS,
            ))
            .json(response));
    }

    // Web: rotated tokens in httpOnly cookies, only CSRF in the body (unchanged).
    let response = crate::models::RefreshTokenResponse {
        success: true,
        csrf_token: new_csrf_token.clone(),
        access_token: None,
        refresh_token: None,
    };

    Ok(HttpResponse::Ok()
        .insert_header((
            crate::utils::jwt::ACCESS_EXPIRES_IN_HEADER,
            crate::utils::jwt::ACCESS_TOKEN_TTL_SECS,
        ))
        .cookie(crate::utils::cookies::create_access_token_cookie(
            &new_access_token,
        ))
        .cookie(crate::utils::cookies::create_refresh_token_cookie(
            &new_refresh_raw,
            expires_at,
        ))
        .cookie(crate::utils::cookies::create_csrf_token_cookie(
            &new_csrf_token,
            expires_at,
        ))
        .json(response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{create_test_claims, setup_test_pool, TestFixtures};
    use actix_web::{http::StatusCode, test, App};

    /// A sign-in at the app, finished for `user` in workspace 1, with
    /// `bearer` as the native app sends it. The cookie names it set and its body.
    async fn finish_sign_in(
        conn: &mut DbConnection,
        user: crate::models::User,
        bearer: bool,
    ) -> (Vec<String>, serde_json::Value) {
        // The value every unit test that mints a token uses.
        if std::env::var("JWT_SECRET").is_err() {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only-32chars");
        }
        let ws = crate::repository::workspaces::find_by_id(conn, 1)
            .expect("workspace lookup")
            .expect("workspace 1");
        let mut req = test::TestRequest::default();
        if bearer {
            req = req.insert_header((crate::utils::auth_mode::AUTH_MODE_HEADER, "bearer"));
        }
        let req = req.to_http_request();
        req.extensions_mut()
            .insert(crate::extractors::WorkspaceContext {
                workspace_id: ws.id,
                workspace_uuid: ws.uuid,
                slug: ws.slug,
                name: ws.name,
                custom_domain: ws.custom_domain,
                organisation_id: ws.organisation_id,
            });
        let resp = complete_login(user, &req, conn).expect("sign in");
        let cookies = resp.cookies().map(|c| c.name().to_string()).collect();
        let body = actix_web::body::to_bytes(resp.into_body())
            .await
            .expect("body");
        (cookies, serde_json::from_slice(&body).expect("json"))
    }

    #[actix_web::test]
    async fn a_requester_signing_in_at_the_app_lands_in_the_portal() {
        let mut conn = crate::test_helpers::setup_test_connection();
        let requester = TestFixtures::create_user(&mut conn, "Landing Requester", "user");
        let (cookies, body) = finish_sign_in(&mut conn, requester, false).await;
        assert!(cookies.iter().any(|c| c == "portal_access"), "{cookies:?}");
        assert!(!cookies.iter().any(|c| c == "access_token"), "{cookies:?}");
        assert_eq!(body["portal"], "/portal/tickets", "{body}");
    }

    #[actix_web::test]
    async fn staff_sign_in_to_the_app_and_a_native_requester_to_the_portal() {
        let mut conn = crate::test_helpers::setup_test_connection();
        let agent = TestFixtures::create_user(&mut conn, "Landing Agent", "technician");
        let (cookies, body) = finish_sign_in(&mut conn, agent.clone(), false).await;
        assert!(cookies.iter().any(|c| c == "access_token"), "{cookies:?}");
        assert!(body.get("portal").is_none(), "{body}");
        let (cookies, body) = finish_sign_in(&mut conn, agent, true).await;
        assert!(cookies.is_empty(), "{cookies:?}");
        assert!(body["access_token"].is_string(), "{body}");

        // A requester in the native app gets no session there, only a
        // one-time address that signs the system browser in to the portal.
        let requester = TestFixtures::create_user(&mut conn, "Native Requester", "user");
        let (cookies, body) = finish_sign_in(&mut conn, requester, true).await;
        assert!(cookies.is_empty(), "{cookies:?}");
        assert!(body.get("access_token").is_none(), "{body}");
        assert!(body.get("refresh_token").is_none(), "{body}");
        assert!(
            body["portal_handoff"]
                .as_str()
                .is_some_and(|u| u.contains("/api/portal/auth/handoff?t=")),
            "{body}"
        );
        assert!(
            body["portal_url"]
                .as_str()
                .is_some_and(|u| u.ends_with("/portal/tickets")),
            "{body}"
        );
    }

    #[actix_web::test]
    async fn a_provider_session_keeps_how_the_provider_checked() {
        use crate::services::sso_policy::AdmittedProvider;
        let mut conn = crate::test_helpers::setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "SSO Session", "technician");
        let request = test::TestRequest::default().to_http_request();
        let (h, p) = (r#"{"alg":"RS256"}"#, r#"{"sub":"s","amr":["pwd","mfa"]}"#);
        let enc = |v: &str| {
            use base64::Engine as _;
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(v)
        };
        let token = format!("{}.{}.sig", enc(h), enc(p));

        let proof = SignInProof::Provider(AdmittedProvider::for_test(user.uuid, Some(&token)));
        let session = create_session_record(
            &user.uuid,
            &request,
            &mut conn,
            proof,
            crate::models::ProvenBy::Account,
            None,
        )
        .expect("provider session");
        assert_eq!(
            session.provider_amr,
            Some(vec![Some("pwd".to_owned()), Some("mfa".to_owned())])
        );
        assert_eq!(session.oidc_id_token.as_deref(), Some(token.as_str()));

        let local = create_session_record(
            &user.uuid,
            &request,
            &mut conn,
            SignInProof::Credential,
            crate::models::ProvenBy::Account,
            None,
        )
        .expect("password session");
        assert_eq!(local.provider_amr, None);
    }

    /// Helper to create a test app with the public auth routes used by
    /// the tests below.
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
            .route("/setup/status", web::get().to(check_setup_status))
            .route("/login", web::post().to(login))
            .route("/me", web::get().to(get_current_user))
    }

    /// A refresh that fails because the database did is not a refused session:
    /// a 401 here would sign the person out.
    #[actix_web::test]
    async fn a_database_failure_during_refresh_is_not_a_401() {
        use diesel::RunQueryDsl as _;
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        // Abort the connection's transaction, so every query after this fails.
        let _ = diesel::sql_query("SELECT * FROM no_such_table").execute(&mut conn);
        let request = test::TestRequest::default().to_http_request();
        let refused = rotate_refresh_family(
            &mut conn,
            &request,
            "any-refresh-token",
            crate::models::REFRESH_AUDIENCE_AGENT,
            |_, _, _| Ok(String::new()),
        );
        let Err(err) = refused else {
            panic!("a refresh on a failing database can't succeed")
        };
        assert_eq!(
            actix_web::ResponseError::status_code(&err),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    /// A lookup that found nothing ends the session; any other database error
    /// does not.
    #[actix_web::test]
    async fn only_a_missing_row_refuses_a_refresh() {
        use actix_web::ResponseError as _;
        assert_eq!(
            refresh_lookup_failed(diesel::result::Error::NotFound, "gone").status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            refresh_lookup_failed(diesel::result::Error::BrokenTransactionManager, "gone")
                .status_code(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    /// The portal refresh, on a database that fails, keeps the session cookies
    /// and answers 503.
    #[actix_web::test]
    async fn a_database_failure_during_a_portal_refresh_keeps_the_session() {
        use actix_web::HttpMessage as _;
        use diesel::RunQueryDsl as _;
        let pool = setup_test_pool();
        {
            // The pool's one connection, its transaction aborted.
            let mut conn = pool.get().expect("conn");
            let _ = diesel::sql_query("SELECT * FROM no_such_table").execute(&mut conn);
        }
        let request = test::TestRequest::post()
            .cookie(actix_web::cookie::Cookie::new(
                crate::utils::cookies::cookie_name(
                    crate::utils::cookies::PORTAL_REFRESH_TOKEN_COOKIE,
                ),
                "any-refresh-token",
            ))
            .to_http_request();
        request
            .extensions_mut()
            .insert(crate::extractors::WorkspaceContext {
                workspace_id: 1,
                workspace_uuid: uuid::Uuid::new_v4(),
                slug: "acme".into(),
                name: "Acme".into(),
                custom_domain: None,
                organisation_id: None,
            });
        let res = match crate::handlers::portal::refresh_portal_session(
            web::Data::new(pool.clone()),
            request,
        )
        .await
        {
            Ok(res) => res,
            Err(e) => actix_web::ResponseError::error_response(&e),
        };
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(res.cookies().count(), 0, "the session cookies stay");
    }

    /// An unknown refresh token is still refused as a dead session.
    #[actix_web::test]
    async fn an_unknown_refresh_token_is_a_401() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = test::TestRequest::default().to_http_request();
        let refused = rotate_refresh_family(
            &mut conn,
            &request,
            "no-such-refresh-token",
            crate::models::REFRESH_AUDIENCE_AGENT,
            |_, _, _| Ok(String::new()),
        );
        let Err(err) = refused else {
            panic!("an unknown refresh token can't rotate")
        };
        assert_eq!(
            actix_web::ResponseError::status_code(&err),
            StatusCode::UNAUTHORIZED
        );
    }

    // =========================================================================
    // PUBLIC ENDPOINT TESTS (no auth required)
    // =========================================================================

    #[actix_web::test]
    async fn check_setup_status_returns_ok() {
        let pool = setup_test_pool();
        let app = test::init_service(test_app(pool)).await;

        let req = test::TestRequest::get().uri("/setup/status").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);

        // Verify response structure
        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json.get("requires_setup").is_some());
        assert!(json.get("user_count").is_some());
        assert!(json.get("microsoft_auth_enabled").is_some());
        assert!(json.get("oidc_enabled").is_some());
        assert!(json.get("admin_mfa_required").is_some());
    }

    #[actix_web::test]
    async fn login_with_invalid_credentials_fails() {
        let pool = setup_test_pool();
        let app = test::init_service(test_app(pool)).await;

        // Use a unique email per run to avoid triggering the Redis rate limiter
        // across repeated test invocations.
        let unique_email = format!("nonexistent_{}@example.com", uuid::Uuid::new_v4());

        let login_request = serde_json::json!({
            "email": unique_email,
            "password": "wrongpassword"
        });

        let req = test::TestRequest::post()
            .uri("/login")
            .set_json(&login_request)
            .to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json.get("error").and_then(|v| v.as_str()).is_some());
        assert_eq!(
            json.get("code").and_then(|v| v.as_str()),
            Some("AUTH_REQUIRED")
        );
    }

    // =========================================================================
    // PROTECTED ENDPOINT TESTS (auth required)
    // =========================================================================

    #[actix_web::test]
    async fn get_current_user_requires_auth() {
        let pool = setup_test_pool();
        let app = test::init_service(test_app(pool)).await;

        // Request without authentication
        let req = test::TestRequest::get().uri("/me").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            json.get("error").and_then(|v| v.as_str()),
            Some("Authentication required")
        );
        assert_eq!(
            json.get("code").and_then(|v| v.as_str()),
            Some("AUTH_REQUIRED")
        );
    }

    #[actix_web::test]
    async fn get_current_user_with_auth_succeeds() {
        let pool = setup_test_pool();
        let (user_uuid, claims) = {
            let mut conn = pool.get().unwrap();
            let user = TestFixtures::create_user(&mut conn, "authuser", "user");
            let claims = create_test_claims(&user);
            (user.uuid, claims)
        }; // conn dropped here

        let app = test::init_service(test_app(pool.clone())).await;

        let req = test::TestRequest::get().uri("/me").to_request();
        req.extensions_mut().insert(claims);

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let body = test::read_body(resp).await;
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            json.get("uuid").and_then(|v| v.as_str()),
            Some(user_uuid.to_string().as_str())
        );
        assert_eq!(json.get("name").and_then(|v| v.as_str()), Some("authuser"));
    }

    // =========================================================================
    // REFRESH ROTATION CORE
    //
    // `rotate_refresh_family` holds the only copy of realm checking, reuse
    // detection and family revocation; the agent and portal endpoints are thin
    // wrappers over it. The endpoint tests above cover the wiring, so these
    // drive the core directly and cover the properties the sharing exists to
    // guarantee.
    // =========================================================================

    /// A user, a session, and one live refresh token minted in `audience`.
    /// Returns the raw token (only its hash is stored) and the family id.
    fn seed_refresh(
        conn: &mut crate::db::DbConnection,
        request: &HttpRequest,
        audience: &str,
    ) -> (String, uuid::Uuid) {
        let user = TestFixtures::create_user(conn, "rotation subject", "user");
        let session = create_session_record(
            &user.uuid,
            request,
            conn,
            SignInProof::Credential,
            crate::models::ProvenBy::Account,
            None,
        )
        .expect("session");
        let raw = JwtUtils::generate_refresh_token();
        let family_id = uuid::Uuid::new_v4();
        crate::repository::refresh_tokens::create_refresh_token(
            conn,
            crate::models::NewRefreshToken {
                token_hash: JwtUtils::hash_refresh_token(&raw),
                user_uuid: user.uuid,
                expires_at: chrono::Utc::now().naive_utc() + chrono::Duration::days(7),
                session_id: Some(session.session_id),
                family_id,
                audience: audience.to_string(),
            },
        )
        .expect("seed refresh token");
        (raw, family_id)
    }

    /// Every row in the family, as (is_used, revoked, audience).
    fn family_rows(
        conn: &mut crate::db::DbConnection,
        family_id: &uuid::Uuid,
    ) -> Vec<(bool, bool, String)> {
        use crate::schema::refresh_tokens;
        use diesel::prelude::*;
        refresh_tokens::table
            .filter(refresh_tokens::family_id.eq(family_id))
            .select((
                refresh_tokens::is_used,
                refresh_tokens::revoked_at.is_not_null(),
                refresh_tokens::audience,
            ))
            .load(conn)
            .expect("load family")
    }

    fn mints_access(
        _conn: &mut crate::db::DbConnection,
        _user: &crate::models::User,
        _sid: &uuid::Uuid,
    ) -> Result<String, ApiError> {
        Ok("access".to_string())
    }

    /// A portal refresh token that names no session can't say how its
    /// session was proven or where it is bound, so it mints none (design
    /// 3.6); an agent one gets a session of the account's own.
    #[actix_web::test]
    async fn a_sessionless_refresh_mints_a_session_only_for_the_agent_app() {
        use crate::models::{ProvenBy, REFRESH_AUDIENCE_AGENT, REFRESH_AUDIENCE_PORTAL};
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = test::TestRequest::default().to_http_request();
        for audience in [REFRESH_AUDIENCE_PORTAL, REFRESH_AUDIENCE_AGENT] {
            let user = TestFixtures::create_user(&mut conn, "sessionless refresh", "user");
            let raw = JwtUtils::generate_refresh_token();
            crate::repository::refresh_tokens::create_refresh_token(
                &mut conn,
                crate::models::NewRefreshToken {
                    token_hash: JwtUtils::hash_refresh_token(&raw),
                    user_uuid: user.uuid,
                    expires_at: chrono::Utc::now().naive_utc() + chrono::Duration::days(7),
                    session_id: None,
                    family_id: uuid::Uuid::new_v4(),
                    audience: audience.to_string(),
                },
            )
            .expect("seed refresh token");
            let rotated = rotate_refresh_family(&mut conn, &request, &raw, audience, mints_access);
            let sessions =
                crate::repository::active_sessions::get_user_sessions(&mut conn, &user.uuid)
                    .expect("sessions");
            if audience == REFRESH_AUDIENCE_PORTAL {
                let Err(err) = rotated else {
                    panic!("a sessionless portal refresh can't succeed")
                };
                assert_eq!(
                    actix_web::ResponseError::status_code(&err),
                    StatusCode::UNAUTHORIZED
                );
                assert!(sessions.is_empty(), "no session minted");
            } else {
                assert!(rotated.is_ok());
                assert_eq!(sessions.len(), 1);
                assert_eq!(sessions[0].proven_by, ProvenBy::Account.as_str());
            }
        }
    }

    #[actix_web::test]
    async fn rotation_refuses_a_token_from_the_other_realm_and_revokes_its_family() {
        use crate::models::{REFRESH_AUDIENCE_AGENT, REFRESH_AUDIENCE_PORTAL};

        // Both directions: neither realm may accept the other's credential.
        for (minted, presented_at) in [
            (REFRESH_AUDIENCE_PORTAL, REFRESH_AUDIENCE_AGENT),
            (REFRESH_AUDIENCE_AGENT, REFRESH_AUDIENCE_PORTAL),
        ] {
            let pool = setup_test_pool();
            let mut conn = pool.get().expect("conn");
            let request = test::TestRequest::default().to_http_request();
            let (raw, family_id) = seed_refresh(&mut conn, &request, minted);

            let result =
                rotate_refresh_family(&mut conn, &request, &raw, presented_at, mints_access);

            assert!(
                result.is_err(),
                "a {minted} token must not be exchanged at the {presented_at} endpoint"
            );
            let rows = family_rows(&mut conn, &family_id);
            assert_eq!(rows.len(), 1, "a refused exchange must not mint anything");
            assert!(
                rows[0].1,
                "presenting a {minted} token at the {presented_at} endpoint must revoke the family"
            );
        }
    }

    #[actix_web::test]
    async fn rotation_carries_the_realm_forward_and_spends_the_presented_token() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = test::TestRequest::default().to_http_request();
        let (raw, family_id) =
            seed_refresh(&mut conn, &request, crate::models::REFRESH_AUDIENCE_PORTAL);

        let rotated = rotate_refresh_family(
            &mut conn,
            &request,
            &raw,
            crate::models::REFRESH_AUDIENCE_PORTAL,
            mints_access,
        )
        .expect("matching realm rotates");
        assert_ne!(
            rotated.refresh_token, raw,
            "rotation must issue a new token"
        );

        let rows = family_rows(&mut conn, &family_id);
        assert_eq!(rows.len(), 2, "the family gains the replacement");
        assert!(
            rows.iter()
                .all(|(_, _, audience)| audience == crate::models::REFRESH_AUDIENCE_PORTAL),
            "rotation must not launder a token into another realm: {rows:?}"
        );
        assert_eq!(
            rows.iter().filter(|(is_used, _, _)| *is_used).count(),
            1,
            "exactly the presented token is spent: {rows:?}"
        );
    }

    /// A request carrying the log bag, and a reader for what was stamped on it.
    fn logged_request() -> HttpRequest {
        let request = test::TestRequest::default().to_http_request();
        request
            .extensions_mut()
            .insert(crate::middleware::request_context::CanonicalContext::default());
        request
    }

    fn logged(request: &HttpRequest) -> serde_json::Value {
        let bag = request
            .extensions()
            .get::<crate::middleware::request_context::CanonicalContext>()
            .and_then(|c| c.snapshot_json())
            .unwrap_or_else(|| "{}".into());
        serde_json::from_str(&bag).expect("bag is JSON")
    }

    #[actix_web::test]
    async fn a_refresh_logs_its_outcome_user_and_session() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = logged_request();
        let (raw, _) = seed_refresh(&mut conn, &request, crate::models::REFRESH_AUDIENCE_AGENT);

        rotate_refresh_family(
            &mut conn,
            &request,
            &raw,
            crate::models::REFRESH_AUDIENCE_AGENT,
            mints_access,
        )
        .expect("rotates");
        let line = logged(&request);
        assert_eq!(line["outcome"], "rotated");
        assert!(line["user_uuid"].is_string(), "{line}");
        assert!(line["refresh_session_id"].is_string(), "{line}");

        // A second tab presenting the same token straight away.
        let again = logged_request();
        rotate_refresh_family(
            &mut conn,
            &again,
            &raw,
            crate::models::REFRESH_AUDIENCE_AGENT,
            mints_access,
        )
        .expect("inside the grace window");
        assert_eq!(logged(&again)["outcome"], "rotated_in_grace");
    }

    #[actix_web::test]
    async fn a_reuse_logs_how_long_ago_the_token_was_spent() {
        use crate::schema::refresh_tokens;
        use diesel::prelude::*;
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = logged_request();
        let (raw, family_id) =
            seed_refresh(&mut conn, &request, crate::models::REFRESH_AUDIENCE_AGENT);
        rotate_refresh_family(
            &mut conn,
            &request,
            &raw,
            crate::models::REFRESH_AUDIENCE_AGENT,
            mints_access,
        )
        .expect("rotates");
        // Spent 90 seconds ago, grace long over.
        let spent = chrono::Utc::now().naive_utc() - chrono::Duration::seconds(90);
        diesel::update(
            refresh_tokens::table
                .filter(refresh_tokens::token_hash.eq(JwtUtils::hash_refresh_token(&raw))),
        )
        .set((
            refresh_tokens::used_at.eq(spent),
            refresh_tokens::grace_expires_at.eq(spent + chrono::Duration::seconds(5)),
        ))
        .execute(&mut conn)
        .expect("age the spent token");

        let reused = logged_request();
        assert!(rotate_refresh_family(
            &mut conn,
            &reused,
            &raw,
            crate::models::REFRESH_AUDIENCE_AGENT,
            mints_access,
        )
        .is_err());
        let line = logged(&reused);
        assert_eq!(line["outcome"], "reuse_revoked");
        let secs = line["refresh_reuse_secs"].as_i64().expect("seconds");
        assert!((90..120).contains(&secs), "{line}");
        assert_eq!(line["refresh_session_live"], true, "{line}");
        assert!(
            family_rows(&mut conn, &family_id).iter().all(|r| r.1),
            "the family is revoked as before"
        );
    }

    /// A spent token presented again rotates for 30 seconds after it was
    /// spent (a lost answer, a held-up tab), and revokes the session after.
    #[actix_web::test]
    async fn a_spent_token_rotates_again_for_30_seconds_then_revokes() {
        use crate::schema::refresh_tokens;
        use diesel::prelude::*;
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = test::TestRequest::default().to_http_request();
        let agent = crate::models::REFRESH_AUDIENCE_AGENT;
        let (raw, family_id) = seed_refresh(&mut conn, &request, agent);
        rotate_refresh_family(&mut conn, &request, &raw, agent, mints_access).expect("rotates");

        let hash = JwtUtils::hash_refresh_token(&raw);
        let (used, grace): (Option<chrono::NaiveDateTime>, Option<chrono::NaiveDateTime>) =
            refresh_tokens::table
                .filter(refresh_tokens::token_hash.eq(&hash))
                .select((refresh_tokens::used_at, refresh_tokens::grace_expires_at))
                .first(&mut conn)
                .expect("spent token");
        let window = (grace.expect("grace") - used.expect("used")).num_seconds();
        assert!((29..=30).contains(&window), "{window}s window");

        // Date the spending back by `secs`.
        let age = |conn: &mut crate::db::DbConnection, secs: i64| {
            let back = chrono::Duration::seconds(secs);
            diesel::update(refresh_tokens::table.filter(refresh_tokens::token_hash.eq(&hash)))
                .set((
                    refresh_tokens::used_at.eq(refresh_tokens::used_at - back),
                    refresh_tokens::grace_expires_at.eq(refresh_tokens::grace_expires_at - back),
                ))
                .execute(conn)
                .expect("age the spent token");
        };

        age(&mut conn, 20);
        rotate_refresh_family(&mut conn, &request, &raw, agent, mints_access)
            .expect("20 seconds after it was spent, it still rotates");

        age(&mut conn, 11);
        assert!(
            rotate_refresh_family(&mut conn, &request, &raw, agent, mints_access).is_err(),
            "31 seconds after, it is a replay"
        );
        assert!(
            family_rows(&mut conn, &family_id).iter().all(|r| r.1),
            "and the family is revoked"
        );
    }

    #[actix_web::test]
    async fn a_failed_access_mint_leaves_the_presented_token_usable() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let request = test::TestRequest::default().to_http_request();
        let (raw, family_id) =
            seed_refresh(&mut conn, &request, crate::models::REFRESH_AUDIENCE_AGENT);

        let result = rotate_refresh_family(
            &mut conn,
            &request,
            &raw,
            crate::models::REFRESH_AUDIENCE_AGENT,
            |_, _, _| Err(ApiError::Internal("mint failed".into())),
        );
        assert!(result.is_err());

        // The access token is minted before the family is rotated, so a mint
        // failure is not allowed to consume the caller's only credential.
        let rows = family_rows(&mut conn, &family_id);
        assert_eq!(rows.len(), 1, "nothing was minted");
        assert!(!rows[0].0, "the presented token must still be usable");
        assert!(!rows[0].1, "and its family must not be revoked");
    }
}

/// Serde invariants for bearer-mode tokens. Kept in a separate module so the
/// standard `#[test]` attribute isn't shadowed by the `actix_web::test` import
/// in the main `tests` module above. No DB needed.
#[cfg(test)]
mod bearer_serde_tests {
    /// Web (cookie) flow leaves the token fields `None`; they must then be
    /// omitted from the JSON entirely so the response is byte-identical to
    /// before bearer support. A regression here leaks session tokens into the
    /// web body, defeating the httpOnly cookies.
    #[test]
    fn login_response_omits_token_fields_when_none() {
        let response = crate::models::LoginResponse {
            success: true,
            mfa_required: Some(false),
            mfa_setup_required: Some(false),
            passkey_mfa_required: None,
            user_uuid: Some("u".into()),
            csrf_token: Some("csrf".into()),
            user: None,
            message: None,
            mfa_backup_code_used: None,
            requires_backup_code_regeneration: None,
            backup_codes: None,
            access_token: None,
            refresh_token: None,
        };
        let json = serde_json::to_value(&response).unwrap();
        assert!(
            json.get("access_token").is_none(),
            "web login leaked access_token"
        );
        assert!(
            json.get("refresh_token").is_none(),
            "web login leaked refresh_token"
        );
        assert_eq!(
            json.get("csrf_token").and_then(|v| v.as_str()),
            Some("csrf")
        );
    }

    /// Bearer mode surfaces both rotated tokens in the refresh body.
    #[test]
    fn refresh_response_includes_tokens_in_bearer_mode() {
        let web = crate::models::RefreshTokenResponse {
            success: true,
            csrf_token: "csrf".into(),
            access_token: None,
            refresh_token: None,
        };
        let web_json = serde_json::to_value(&web).unwrap();
        assert!(web_json.get("access_token").is_none());
        assert!(web_json.get("refresh_token").is_none());

        let native = crate::models::RefreshTokenResponse {
            success: true,
            csrf_token: "csrf".into(),
            access_token: Some("at".into()),
            refresh_token: Some("rt".into()),
        };
        let native_json = serde_json::to_value(&native).unwrap();
        assert_eq!(
            native_json.get("access_token").and_then(|v| v.as_str()),
            Some("at")
        );
        assert_eq!(
            native_json.get("refresh_token").and_then(|v| v.as_str()),
            Some("rt")
        );
    }
}
