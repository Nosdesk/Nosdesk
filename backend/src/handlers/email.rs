use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;

use crate::errors::ApiError;
use crate::extractors::TenantConn;
use crate::utils::email::EmailService;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/admin/email/config",
        web::get().to(crate::handlers::email::get_email_config),
    )
    // Per-workspace verified sending domain (DKIM)
    .route(
        "/admin/email/outbound",
        web::get().to(crate::handlers::workspace_email::get_outbound),
    )
    .route(
        "/admin/email/outbound",
        web::delete().to(crate::handlers::workspace_email::reset),
    )
    .route(
        "/admin/email/outbound/mode",
        web::put().to(crate::handlers::workspace_email::set_mode),
    )
    .route(
        "/admin/email/outbound/domain",
        web::put().to(crate::handlers::workspace_email::set_domain),
    )
    .route(
        "/admin/email/outbound/verify",
        web::post().to(crate::handlers::workspace_email::verify_domain),
    )
    .route(
        "/admin/email/outbound/dns-check",
        web::get().to(crate::handlers::workspace_email::dns_check),
    )
    .route(
        "/admin/email/outbound/test",
        web::post().to(crate::handlers::workspace_email::test_send),
    )
    // One-click DNS setup at the domain's provider (Domain Connect)
    .route(
        "/admin/email/outbound/domain-connect",
        web::get().to(crate::handlers::workspace_email_domain_connect::get_status),
    )
    .route(
        "/admin/email/outbound/domain-connect",
        web::post().to(crate::handlers::workspace_email_domain_connect::start),
    )
    .route(
        "/admin/email/outbound/domain-connect/return",
        web::post().to(crate::handlers::workspace_email_domain_connect::finish),
    )
    // The workspace's own SMTP server
    .route(
        "/admin/email/outbound/relay",
        web::put().to(crate::handlers::workspace_email::put_relay),
    )
    .route(
        "/admin/email/outbound/relay/password",
        web::delete().to(crate::handlers::workspace_email::delete_relay_password),
    )
    .route(
        "/admin/email/outbound/relay/test",
        web::post().to(crate::handlers::workspace_email::test_relay),
    );
}

/// Get email configuration status (admin only, read-only)
pub async fn get_email_config(
    mut tc: TenantConn,
    req: HttpRequest,
    resolver: web::Data<std::sync::Arc<crate::services::outbound_email::OutboundEmailResolver>>,
) -> Result<HttpResponse, ApiError> {
    // Per-workspace email config: a workspace admin owns it. Was platform-admin,
    // which broke the Setup tab's own bootstrap read for tenant admins. TenantConn
    // scopes the read; the hosted branch below redacts the platform relay and
    // reports the workspace's effective sending identity.
    crate::utils::rbac::require_workspace_role(&req, crate::models::WorkspaceRole::Admin)?;

    // SMTP transport. EmailService::from_env reports is_configured for the
    // active transport.
    match EmailService::from_env() {
        Ok(service) => {
            let config = service.config();
            // Hosted: outbound is delivered by Nosdesk-managed infra. The
            // platform SMTP relay (host + username) is operator/infra config, and
            // the username is an SES IAM credential, so it must not surface in the
            // product admin UI. Report the workspace's EFFECTIVE identity — the
            // resolver's answer, the same one the queue worker sends with —
            // not the platform relay's From (which tenant mail never uses).
            let managed = crate::middleware::DeploymentMode::current()
                == crate::middleware::DeploymentMode::Hosted;
            if managed {
                let workspace_id = tc.workspace_id();
                // Mode label: what kind of identity the workspace resolves to.
                let mode = workspace_id
                    .and_then(|id| {
                        tc.run(|conn| {
                            crate::repository::workspace_email_settings::get_for_workspace(conn, id)
                        })
                        .ok()
                        .flatten()
                    })
                    .filter(|r| r.enabled)
                    .and_then(|r| match r.sending_mode.as_str() {
                        crate::models::workspace_email_sending_mode::SMTP_RELAY
                            if !r.smtp_host.trim().is_empty() =>
                        {
                            Some("smtp_relay")
                        }
                        crate::models::workspace_email_sending_mode::VERIFIED_DOMAIN
                            if r.verification_status
                                == crate::models::workspace_email_verification_status::VERIFIED =>
                        {
                            Some("verified_domain")
                        }
                        _ => None,
                    })
                    .unwrap_or(if crate::utils::tenant_origin::tenant_domain().is_some() {
                        "managed"
                    } else {
                        "platform"
                    });
                // Effective From: the resolver's answer for this workspace.
                let effective = workspace_id.and_then(|id| resolver.resolve_owned(id).ok());
                let (from_name, from_email, configured) = match &effective {
                    Some(svc) => (
                        svc.config().from_name.clone(),
                        svc.config().from_email.clone(),
                        true,
                    ),
                    // Unresolvable (deferring) workspace: no sending identity.
                    None => (String::new(), String::new(), false),
                };
                return Ok(HttpResponse::Ok().json(json!({
                    "managed": true,
                    "mode": mode,
                    "provider": service.provider_name(),
                    "from_name": from_name,
                    "from_email": from_email,
                    "enabled": config.enabled,
                    "is_configured": service.is_configured() && configured,
                })));
            }
            // Self-host: the operator configured this relay; show what it points
            // at (host/port/from) so they can verify it. Never echo `smtp_username`
            // back, it's a credential identifier and adds no value over the
            // configured/host fields.
            Ok(HttpResponse::Ok().json(json!({
                "managed": false,
                "provider": service.provider_name(),
                "from_name": config.from_name,
                "from_email": config.from_email,
                "enabled": config.enabled,
                "is_configured": service.is_configured(),
                "smtp_host": config.smtp_host,
                "smtp_port": config.smtp_port,
                "smtp_password_configured": !config.smtp_password.is_empty(),
                // Credentials set over a plaintext connection go unused.
                "smtp_signs_in": config.signs_in(),
            })))
        }
        // Hosted: the platform relay's settings are the operator's, so tenants
        // see the managed wording rather than what's wrong with them.
        Err(_)
            if crate::middleware::DeploymentMode::current()
                == crate::middleware::DeploymentMode::Hosted =>
        {
            Ok(HttpResponse::Ok().json(json!({
                "managed": true,
                "from_name": "",
                "from_email": "",
                "enabled": false,
                "is_configured": false,
            })))
        }
        Err(e) => Ok(HttpResponse::Ok().json(json!({
            "enabled": false,
            "is_configured": false,
            "error": e
        }))),
    }
}
