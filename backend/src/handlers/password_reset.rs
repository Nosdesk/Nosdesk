use actix_web::{web, HttpRequest, HttpResponse, Responder};
use chrono::{Duration, Utc};
use serde_json::json;
use tracing::{error, info, warn};

use crate::db::DbConnection;
use crate::errors::{self, ApiError};
use crate::handlers::helpers;
use crate::models::{PasswordResetCompleteRequest, PasswordResetRequest, PasswordResetResponse};
use crate::repository;
use crate::utils::auth::hash_password;
use crate::utils::email::EmailService;
use crate::utils::reset_tokens::{ResetTokenUtils, TokenType};

/// Rate limiting: Maximum password reset requests per user within time window
const MAX_RESET_REQUESTS_PER_HOUR: i64 = 3;

/// Request a password reset - sends email with reset link.
///
/// AUD-007: the handler always returns the same generic success
/// message at constant latency. The token-issue + email-send
/// work happens in a detached `tokio::spawn` task so missing
/// users and real users return on the same timeline. The
/// previous in-line `.await` leaked existence via SMTP round-
/// trip latency even though the response body was identical.
pub async fn request_password_reset(
    db_pool: web::Data<crate::db::Pool>,
    request_data: web::Json<PasswordResetRequest>,
    http_request: HttpRequest,
) -> impl Responder {
    let email = request_data.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return errors::bad_request("Invalid email address");
    }

    // Local passwords are disabled in hosted mode (login refuses them), so a
    // reset would mint a useless token and email a confusing "reset your
    // password" link to an SSO account. Return the same generic response with
    // no work, preserving the enumeration-safe constant latency (the real path
    // just spawns a detached task, which is likewise instant).
    if crate::handlers::auth::hosted_local_auth_disabled() {
        return HttpResponse::Ok().json(PasswordResetResponse {
            message: "If an account with that email exists, a password reset link has been sent."
                .to_string(),
        });
    }

    let ip_address =
        crate::utils::client_ip::from_http_request(&http_request).map(|ip| ip.to_string());
    let user_agent = http_request
        .headers()
        .get("user-agent")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string());

    // The workspace whose host the reset was asked on: its contact for the
    // address may reset too (design flow 4).
    let workspace_id = crate::handlers::helpers::request_workspace_id(&http_request);
    let pool = db_pool.clone();
    tokio::spawn(async move {
        if let Err(e) =
            issue_password_reset(pool, workspace_id, email, ip_address, user_agent).await
        {
            // Errors are logged inside; this branch is only hit on
            // unrecoverable failures. Never re-throw to the caller.
            error!(error = %e, "password reset background task failed");
        }
    });

    HttpResponse::Ok().json(PasswordResetResponse {
        message: "If an account with that email exists, a password reset link has been sent."
            .to_string(),
    })
}

/// The actual work, off the response path.
///
/// The identity tables this touches (`users`, `reset_tokens`,
/// `user_emails`, `user_preferences`) are global, not RLS-protected, so
/// the cross-tenant email lookup and token issue run on a plain pooled
/// connection. The two RLS-isolated reads/writes (the `site_settings`
/// branding read and the `outbound_emails` enqueue) run pinned to the
/// recipient's workspace via `run_in_workspace` (RLS enforced), so the
/// branding read returns this workspace's settings and the enqueue gets the
/// `app.workspace_id` its NOT NULL default needs.
async fn issue_password_reset(
    pool: web::Data<crate::db::Pool>,
    workspace_id: Option<i32>,
    email: String,
    ip_address: Option<String>,
    user_agent: Option<String>,
) -> Result<(), String> {
    let mut conn = pool.get().map_err(|e| format!("db pool: {e}"))?;

    // The workspace's person for the address when asked on its host (a
    // requester's first password), else the address's global holder. A
    // reset is an account event, settled when it completes.
    let user = match repository::addresses::resolve_for_recovery(&mut conn, workspace_id, &email) {
        Ok(Some(u)) => u,
        Ok(None) | Err(_) => {
            // Enumeration-safe: never log the raw email (it survives the
            // field allowlist because it's in the message string). The
            // request_id on the canonical event correlates this to the caller.
            info!("Password reset requested for a non-existent email");
            return Ok(());
        }
    };

    let since = Utc::now() - Duration::hours(1);
    let recent_count = repository::reset_tokens::count_recent_tokens(
        &mut conn,
        user.uuid,
        TokenType::PasswordReset.as_str(),
        since,
    )
    .map_err(|e| format!("count_recent_tokens: {e}"))?;
    if recent_count >= MAX_RESET_REQUESTS_PER_HOUR {
        warn!(
            "Rate limit exceeded for password reset: user_uuid={}, ip={:?}",
            user.uuid, ip_address
        );
        return Ok(());
    }

    let Some(user_email) = crate::repository::addresses::own_address(&mut conn, user.uuid)
        .ok()
        .flatten()
    else {
        warn!(
            "User {} has no primary email; password reset link not sent",
            user.uuid
        );
        return Ok(());
    };

    // The token records the address it is mailed to: completing it proves
    // that address, whatever the account's primary is by then.
    let reset_token = ResetTokenUtils::create_reset_token(user.uuid, TokenType::PasswordReset);
    repository::reset_tokens::create_reset_token(
        &mut conn,
        &reset_token.token_hash,
        user.uuid,
        TokenType::PasswordReset.as_str(),
        ip_address.as_deref(),
        user_agent.as_deref(),
        reset_token.expires_at,
        Some(json!({ "address": user_email })),
    )
    .map_err(|e| format!("create_reset_token: {e}"))?;

    let email_service = match EmailService::from_env() {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to initialize email service: {}", e);
            return Ok(());
        }
    };

    // Resolve the recipient's primary workspace so the RLS-isolated branding
    // read and outbound enqueue are scoped correctly, and so the reset link is
    // built on the tenant's own origin. The lookup reads workspace_members
    // (RLS-isolated) and is inherently cross-tenant here (we only have the
    // email, no request workspace), so it runs elevated. A user with no
    // membership gets no email rather than a NULL-workspace insert failure.
    // cross-tenant: pre-auth resolution: only the email is known; the branding read and enqueue below run pinned.
    let workspace = match crate::sync::session::background_run(
        &pool,
        "background:password_reset",
        |c| {
            let id = repository::workspaces::primary_workspace_for_user(c, user.uuid)?;
            repository::workspaces::find_by_id(c, id)
        },
    ) {
        Ok(Some(ws)) => ws,
        Ok(None) => {
            warn!(user_uuid = %user.uuid, "password-reset recipient workspace not found");
            return Ok(());
        }
        Err(e) => {
            warn!(user_uuid = %user.uuid, error = %e, "no workspace for password-reset recipient");
            return Ok(());
        }
    };
    let workspace_id = workspace.id;

    // Tenant-canonical link host: the recipient workspace's canonical origin
    // (custom domain or `<slug>.<NOSDESK_TENANT_DOMAIN>`), else FRONTEND_URL.
    // We deliberately do NOT fall back to the request `Host` header: an
    // attacker who forges it could point the reset link at a domain they
    // control and harvest the token (account takeover). If neither a canonical
    // origin nor FRONTEND_URL is configured, refuse to send and tell the
    // operator to set FRONTEND_URL.
    let Some(base_url) = crate::utils::tenant_origin::email_link_base(
        crate::utils::tenant_origin::workspace_origin(&workspace),
    ) else {
        error!(
            user_uuid = %user.uuid,
            "refusing to send password reset: no canonical origin and FRONTEND_URL is unset; \
             set FRONTEND_URL so reset links can't be forged via the Host header"
        );
        return Ok(());
    };

    // Enqueue rather than fire-and-forget. The outbound worker retries with
    // backoff if SMTP burps, applies the suppression list, and respects the
    // circuit breaker. The idempotency key is derived from a hash of the raw
    // reset token so a network blip between this handler and the DB doesn't
    // deliver two copies of the same reset link.
    //
    // The branding read (site_settings) and the enqueue (outbound_emails) are
    // workspace-isolated. Run pinned as the RLS-enforced runtime role
    // (`run_in_workspace`, not the BYPASSRLS background variant): the branding
    // read has no explicit workspace filter, so under bypass it would return an
    // arbitrary tenant's settings — RLS scoping it to this workspace is what
    // keeps the reset email branded for the recipient's own workspace.
    let enqueue = crate::sync::session::run_in_workspace(
        &pool,
        "background:password_reset",
        workspace_id,
        |conn| {
            // Hosted, under the platform's sender: an address nobody has proven
            // gets the workspace's name in a short plain slot and no greeting by
            // name (a guest account's name is whatever a form was given).
            let mail =
                crate::utils::email_branding::instance_mail_for(conn, &base_url, &user_email);
            let name = if mail.names { user.name.as_str() } else { "" };
            let locale = crate::repository::user_locale::resolve_effective_locale(conn, user.uuid);
            crate::services::transactional_email::enqueue_password_reset(
                conn,
                &email_service,
                &mail.branding,
                &user_email,
                name,
                &reset_token.raw_token,
                &locale,
            )
        },
    );
    match enqueue {
        Ok(row) => info!(
            queue_id = row.id,
            user_uuid = %user.uuid,
            recipient = %user_email,
            "Password reset email enqueued"
        ),
        Err(e) => error!(
            user_uuid = %user.uuid,
            recipient = %user_email,
            error = %e,
            "Failed to enqueue password reset email"
        ),
    }
    Ok(())
}

/// Complete password reset using token
pub async fn reset_password_with_token(
    db_pool: web::Data<crate::db::Pool>,
    request_data: web::Json<PasswordResetCompleteRequest>,
    http_request: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let mut conn = helpers::db_conn(&db_pool)?;

    // Hosted deployments disable local password auth, so refuse to write a local
    // credential even if a (pre-switch or forged) token is presented. Requesting
    // a reset is already a no-op in hosted mode, so a valid token should not
    // exist here.
    if crate::handlers::auth::hosted_local_auth_disabled() {
        return Err(ApiError::BadRequest(
            "Password authentication is not available for this account".into(),
        ));
    }

    // Validate new password
    if request_data.new_password.len() < 8 {
        return Err(ApiError::BadRequest(
            "Password must be at least 8 characters long".into(),
        ));
    } else if request_data.new_password.len() > 128 {
        return Err(ApiError::BadRequest(
            "Password must be less than 128 characters".into(),
        ));
    }

    // The token's account and address, read without spending it, so the
    // address lock can come first: the address lock, then the token, then
    // the rows.
    let token_hash = ResetTokenUtils::hash_token(&request_data.token);
    let pending = repository::reset_tokens::find_token_by_hash(&mut conn, &token_hash)
        .ok()
        .filter(|t| t.token_type == TokenType::PasswordReset.as_str());
    let pending_user = pending.as_ref().map(|t| t.user_uuid);
    let lock_address = pending.as_ref().and_then(|t| {
        repository::addresses::token_lock_address(&mut conn, t.user_uuid, t.metadata.as_ref())
    });

    // Hash the new password
    let new_password_hash = match hash_password(&request_data.new_password) {
        Ok(hash) => hash,
        Err(e) => {
            error!("Failed to hash new password: {}", e);
            return Err(ApiError::Internal("Error processing new password".into()));
        }
    };

    // Resolve the audit workspace before writing anything, so a failure here
    // can't leave the password changed behind an error. Pre-session flow
    // (token-verified, no JWT), and workspace_members is RLS-isolated, so the
    // lookup runs elevated; unpinned it saw no rows and every reset failed.
    let workspace_id = match pending_user {
        // cross-tenant: pre-session workspace resolution: only the token's user is known here.
        Some(uuid) => match crate::sync::session::background_run(
            &db_pool,
            "background:password_reset_complete",
            |c| crate::repository::workspaces::primary_workspace_for_user(c, uuid),
        ) {
            Ok(ws) => Some(ws),
            Err(e) => {
                error!(user_uuid = %uuid, error = ?e, "Failed to resolve primary workspace for password reset");
                return Err(ApiError::Internal("Error updating password".into()));
            }
        },
        None => None,
    };

    let neutral = || {
        ApiError::BadRequest(
            repository::addresses::refusal_message(repository::addresses::Refusal::NotVerified)
                .into(),
        )
    };
    let mut failure: Option<ApiError> = None;
    let done = diesel::Connection::transaction::<_, diesel::result::Error, _>(&mut conn, |c| {
        if let Some(address) = lock_address.as_deref() {
            repository::addresses::lock(c, &[address])?;
        }
        // Validate and consume the token
        let (user_uuid, metadata) =
            match repository::reset_tokens::validate_and_consume_token_with_metadata(
                c,
                &request_data.token,
                TokenType::PasswordReset.as_str(),
            ) {
                Ok((uuid, metadata)) if Some(uuid) == pending_user => (uuid, metadata),
                Ok(_) => {
                    failure = Some(ApiError::BadRequest("Invalid or expired token".into()));
                    return Err(diesel::result::Error::RollbackTransaction);
                }
                Err(e) => {
                    warn!("Invalid password reset token: {}", e);
                    failure = Some(ApiError::BadRequest(e));
                    return Err(diesel::result::Error::RollbackTransaction);
                }
            };

        // Get the user — active-only. A soft-deleted user with a
        // valid reset token must not be allowed to set a new password
        // and re-enter the system. F2C.2 H4. Surfaced upstream as
        // the same generic "Invalid or expired token" so deletion
        // state doesn't leak through the response.
        let user = match repository::users::find_active_by_uuid(&user_uuid, c) {
            Ok(user) => user,
            Err(e) => {
                error!(
                    "User not found for password reset: user_uuid={}, error={}",
                    user_uuid, e
                );
                failure = Some(ApiError::BadRequest("Invalid or expired token".into()));
                return Err(diesel::result::Error::RollbackTransaction);
            }
        };

        // The address the link was mailed to. One the account no longer
        // has proves nothing: answered neutrally, the token spent.
        let address = match repository::addresses::token_address(c, user.uuid, metadata.as_ref())? {
            Some(repository::addresses::TokenAddress::Bound(address)) => Some(address),
            Some(repository::addresses::TokenAddress::Gone) => {
                failure = Some(neutral());
                return Ok(None);
            }
            None => None,
        };

        // The password and the proof together, in a savepoint: the password
        // is the account event that makes a passwordless requester an
        // account, and the link proved the address, so it becomes proven.
        // An address another account holds refuses both with a neutral
        // answer (D4); the spent token and the refusal's log entry commit.
        let mut refused = None;
        let kept = diesel::Connection::transaction::<_, diesel::result::Error, _>(c, |c| {
            // A password is an account event: a contact becomes an account in
            // place, its mail address its own (design flow 4).
            repository::addresses::promote(c, user.uuid, "credential")?;
            let updated = repository::user_auth_identities::update_local_password_hash(
                c,
                &user.uuid,
                &new_password_hash,
            )
            .map_err(|e| e.into_diesel())?;
            if updated == 0 {
                let email = crate::repository::addresses::own_address(c, user.uuid)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| format!("user-{}", user.uuid));
                let identity = crate::models::NewUserAuthIdentity {
                    user_uuid: user.uuid,
                    provider_type: "local".to_string(),
                    external_id: email.clone(),
                    email: Some(email),
                    metadata: None,
                    password_hash: Some(new_password_hash.clone()),
                    workspace_id: None,
                };
                repository::user_auth_identities::create_local_identity(identity, c)
                    .map_err(|e| e.into_diesel())?;
            }
            if let Some(address) = address.as_deref() {
                let claim = repository::addresses::claim(
                    c,
                    user.uuid,
                    address,
                    repository::addresses::How::Mailbox,
                )?;
                if let Some(refusal) = claim.refusal() {
                    return Err(repository::addresses::refused_error(refusal));
                }
            }
            Ok(())
        });
        match kept {
            Ok(()) => {}
            Err(e) if repository::addresses::refusal(&e).is_some() => refused = Some(e),
            Err(e) => {
                error!("Failed to set the password on reset: {:?}", e);
                failure = Some(ApiError::Internal("Error updating password".into()));
                return Err(diesel::result::Error::RollbackTransaction);
            }
        }
        if refused.is_some() {
            if let Some(address) = address.as_deref() {
                repository::addresses::log_refused(
                    c,
                    user.uuid,
                    address,
                    repository::addresses::How::Mailbox,
                    repository::addresses::Refusal::NotVerified,
                )?;
            }
            failure = Some(neutral());
            return Ok(None);
        }

        let Some(workspace_id) = workspace_id else {
            failure = Some(ApiError::Internal("Error updating password".into()));
            return Err(diesel::result::Error::RollbackTransaction);
        };
        let actor = crate::sync::actor::ActorContext::user_at_workspace(user.uuid, workspace_id);
        if let Err(e) = crate::sync::session::with_actor_context(c, &actor, |c| {
            crate::repository::users::set_password_changed_at(c, &user.uuid, Utc::now().naive_utc())
        }) {
            error!("Failed to update password: {:?}", e);
            failure = Some(ApiError::Internal("Error updating password".into()));
            return Err(diesel::result::Error::RollbackTransaction);
        }
        Ok(Some(user))
    });
    let user = match done {
        Ok(Some(user)) => user,
        Ok(None) => {
            return Err(
                failure.unwrap_or_else(|| ApiError::BadRequest("Invalid or expired token".into()))
            )
        }
        Err(e) => {
            return Err(failure.unwrap_or_else(|| {
                error!(error = %e, "Password reset failed");
                ApiError::Internal("Error updating password".into())
            }))
        }
    };

    info!(
        "Password reset successfully for user: {} (uuid={})",
        user.name, user.uuid
    );

    // Log security event for password reset
    if let Err(e) = log_password_reset_event(&user.uuid, &http_request, &mut conn).await {
        warn!("Failed to log password reset event: {}", e);
        // Don't fail the password reset if logging fails
    }

    // Revoke all sessions for security (user must log in again)
    match crate::repository::active_sessions::revoke_all_sessions(&mut conn, &user.uuid) {
        Ok(revoked_count) => {
            if revoked_count > 0 {
                info!(
                    "Revoked {} session(s) after password reset for user: {}",
                    revoked_count, user.name
                );
            }
        }
        Err(e) => {
            warn!(
                "Failed to revoke sessions after password reset for user {}: {}",
                user.uuid, e
            );
            // Don't fail the password reset if session revocation fails
        }
    }

    Ok(HttpResponse::Ok().json(json!({
        "status": "success",
        "message": "Password reset successfully. Please log in with your new password."
    })))
}

/// Helper function to log password reset security event
async fn log_password_reset_event(
    user_uuid: &uuid::Uuid,
    request: &HttpRequest,
    conn: &mut DbConnection,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::utils::security_events::{record_security_event, SecurityEventInput};

    record_security_event(
        conn,
        SecurityEventInput {
            user_uuid: Some(*user_uuid),
            event_type: "password_reset",
            severity: "info",
            details: Some(json!({
                "action": "password_reset_completed",
                "method": "email_token",
                "success": true
            })),
            request: Some(request),
        },
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiting_constant() {
        assert_eq!(MAX_RESET_REQUESTS_PER_HOUR, 3);
    }
}
