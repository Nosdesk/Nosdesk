//! Admin endpoints for Domain Connect: adding the sending domain's DKIM (and,
//! when missing, DMARC) record at the DNS provider with one click.
//!
//! * `GET  /admin/email/outbound/domain-connect`: whether one-click setup is
//!   offered for the saved domain, by which provider, for which templates.
//! * `POST /admin/email/outbound/domain-connect`: a signed apply URL for
//!   `email-dkim` or `email-dmarc`, which the browser opens.
//! * `POST /admin/email/outbound/domain-connect/return`: the admin page posts
//!   the state the provider sent back; this checks it is this admin's, in this
//!   workspace, for this domain, then checks what DNS now holds (the DKIM
//!   verify, or the DMARC record count).
//!
//! Workspace-admin gated. An apply URL is minted only for an admin with a
//! verified address at the sending domain or its organisational domain, at a
//! limited rate per admin and per workspace. Unavailable (no signing key) on
//! self-hosted and dev, where the admin page shows the manual record alone.

use std::sync::Arc;

use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use crate::db::Pool;
use crate::errors::{
    bad_gateway, bad_request_with_code, conflict_with_code, forbidden_with_code, too_many_requests,
    ApiError,
};
use crate::extractors::{TenantConn, WorkspaceContext};
use crate::models::{Claims, WorkspaceRole};
use crate::repository::{user_emails, workspace_email_settings as ws_settings};
use crate::services::domain_connect::{
    domain_proven, DkimTarget, DomainConnect, MintVerdict, Service, StateContext, Status,
    Unavailable, MINT_WINDOW_SECS,
};
use crate::utils::rbac;

fn require_admin(req: &HttpRequest) -> Result<Claims, ApiError> {
    rbac::require_workspace_role(req, WorkspaceRole::Admin)
}

fn admin_uuid(claims: &Claims) -> Result<uuid::Uuid, ApiError> {
    uuid::Uuid::parse_str(&claims.sub).map_err(|_| ApiError::BadRequest("invalid user id".into()))
}

/// The injected service (tests), else the one read from the environment.
fn domain_connect(req: &HttpRequest) -> Arc<DomainConnect> {
    req.app_data::<web::Data<Arc<DomainConnect>>>()
        .map(|d| d.get_ref().clone())
        .unwrap_or_else(|| DomainConnect::global().clone())
}

/// The saved sending domain, its DKIM record, and whether the admin holds a
/// verified address there.
struct SendingDomain {
    domain: String,
    record_name: String,
    selector: String,
    public_b64: String,
    proven: bool,
}

impl SendingDomain {
    fn target(&self) -> DkimTarget<'_> {
        DkimTarget {
            domain: &self.domain,
            record_name: &self.record_name,
            selector: &self.selector,
            public_b64: &self.public_b64,
        }
    }
}

fn load_domain(tc: &mut TenantConn, admin: uuid::Uuid) -> Result<Option<SendingDomain>, ApiError> {
    tc.run(|conn| {
        let Some(row) = ws_settings::get(conn)? else {
            return Ok(None);
        };
        let record = ws_settings::dns_record_for(&row)
            .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))?;
        let (Some(domain), Some(record)) = (row.sending_domain, record) else {
            return Ok(None);
        };
        // Proven at deployment level (the mailbox answered, a deployment OIDC
        // login, or the control plane). `is_verified` and `proven_at` don't
        // count: a workspace's own SSO or directory, which its admin controls,
        // can set those.
        let verified: Vec<String> = user_emails::get_user_emails_by_uuid(conn, &admin)?
            .into_iter()
            .filter(|e| e.standing == "proven")
            .map(|e| e.email)
            .collect();
        Ok(Some(SendingDomain {
            proven: domain_proven(&domain, &verified),
            domain,
            record_name: record.name,
            selector: record.selector,
            public_b64: record.public_b64,
        }))
    })
    .map_err(|e| ApiError::Internal(format!("load sending domain: {e}")))
}

/// GET /admin/email/outbound/domain-connect
pub async fn get_status(mut tc: TenantConn, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    let claims = require_admin(&req)?;
    let admin = admin_uuid(&claims)?;
    let dc = domain_connect(&req);
    if !dc.available() {
        return Ok(HttpResponse::Ok().json(Status::unavailable(Unavailable::Unconfigured)));
    }
    let Some(sending) = load_domain(&mut tc, admin)? else {
        return Ok(HttpResponse::Ok().json(Status::unavailable(Unavailable::NoDomain)));
    };
    Ok(HttpResponse::Ok().json(dc.status(&sending.target(), sending.proven).await))
}

#[derive(Deserialize)]
pub struct StartRequest {
    service: String,
}

/// POST /admin/email/outbound/domain-connect: mint a signed apply URL.
///
/// Discovery runs again here rather than trusting the page, so the URL always
/// targets the onboarded provider that hosts the domain now.
pub async fn start(
    mut tc: TenantConn,
    req: HttpRequest,
    ws: WorkspaceContext,
    body: web::Json<StartRequest>,
) -> Result<HttpResponse, ApiError> {
    let claims = require_admin(&req)?;
    let admin = admin_uuid(&claims)?;
    let dc = domain_connect(&req);
    if !dc.available() {
        return Ok(conflict_with_code(
            "One-click DNS setup isn't available on this server.",
            "DOMAIN_CONNECT_UNAVAILABLE",
        ));
    }
    let Some(service) = Service::parse(body.service.trim()) else {
        return Ok(bad_request_with_code(
            "Unknown DNS template.",
            "DOMAIN_CONNECT_UNKNOWN_TEMPLATE",
        ));
    };
    let Some(sending) = load_domain(&mut tc, admin)? else {
        return Ok(bad_request_with_code(
            "Set up a sending domain first.",
            "DOMAIN_CONNECT_NO_DOMAIN",
        ));
    };
    if !sending.proven {
        return Ok(forbidden_with_code(
            "One-click setup needs a verified email address at this domain on your account.",
            "DOMAIN_CONNECT_DOMAIN_NOT_PROVEN",
        ));
    }
    match dc.mint_verdict(ws.workspace_id, admin).await {
        MintVerdict::Allowed => {}
        MintVerdict::Limited => {
            return Ok(too_many_requests(
                "Too many DNS setup attempts. Try again later.",
                MINT_WINDOW_SECS,
            ))
        }
        MintVerdict::Unavailable => {
            return Ok(crate::errors::with_fields(
                actix_web::http::StatusCode::SERVICE_UNAVAILABLE,
                "DOMAIN_CONNECT_LIMIT_UNAVAILABLE",
                "DNS setup can't be started right now. Try again shortly.",
                json!({}),
            ))
        }
    }

    let found = match dc.discover(&sending.domain).await {
        Ok(Some(found)) if found.provider.url_sync_ux.is_some() => found,
        Ok(_) => {
            return Ok(conflict_with_code(
                "The domain's DNS provider doesn't support one-click setup.",
                "DOMAIN_CONNECT_NO_PROVIDER",
            ))
        }
        Err(e) => {
            tracing::info!(error = %e, "Domain Connect discovery failed");
            return Ok(bad_gateway("Couldn't reach the domain's DNS provider."));
        }
    };
    match dc
        .directory()
        .template_supported(&found.provider, service)
        .await
    {
        Ok(true) => {}
        Ok(false) => {
            return Ok(conflict_with_code(
                "The DNS provider hasn't enabled this setup yet.",
                "DOMAIN_CONNECT_NOT_SUPPORTED",
            ))
        }
        Err(e) => {
            tracing::info!(error = %e, "Domain Connect template check failed");
            return Ok(bad_gateway("Couldn't reach the domain's DNS provider."));
        }
    }
    let clear = match service {
        Service::EmailDkim => dc.dkim_blocked(&sending.target()).await.map(|b| !b),
        Service::EmailDmarc => dc.dmarc_needed(&sending.domain).await,
    };
    match (service, clear) {
        (_, Ok(true)) => {}
        (Service::EmailDkim, Ok(false)) => {
            return Ok(conflict_with_code(
                "Another record already sits at this DKIM name. Replace it with the record shown by hand.",
                "DOMAIN_CONNECT_RECORD_EXISTS",
            ));
        }
        (Service::EmailDmarc, Ok(false)) => {
            return Ok(conflict_with_code(
                "The domain already has a DMARC record.",
                "DOMAIN_CONNECT_DMARC_PRESENT",
            ));
        }
        (_, Err(e)) => {
            tracing::info!(error = %e, "Domain Connect record lookup failed");
            return Ok(bad_gateway(
                "Couldn't check the domain's DNS records. Try again.",
            ));
        }
    }

    let ctx = StateContext {
        workspace_id: ws.workspace_id,
        admin,
        domain: &sending.domain,
    };
    let now = chrono::Utc::now().timestamp();
    let state = dc
        .mint_state(&ctx, service, now)
        .ok_or_else(|| ApiError::Internal("Domain Connect state key missing".into()))?;
    // Path mode: the agent app carries the workspace slug in the URL.
    let slug = crate::middleware::workspace_context::selection_resolution_enabled()
        .then_some(ws.slug.as_str());
    let redirect_uri = dc
        .return_uri(slug, &state)
        .ok_or_else(|| ApiError::Internal("Domain Connect return origin missing".into()))?;
    let apply_url = dc
        .apply_url(
            &found,
            service,
            Some(&sending.target()),
            &redirect_uri,
            &state,
        )
        .ok_or_else(|| ApiError::Internal("Domain Connect apply URL".into()))?;

    tc.run(|conn| {
        ws_settings::record_domain_connect_requested(
            conn,
            service.id(),
            &sending.domain,
            &found.provider.provider_id,
        )
    })
    .map_err(|e| ApiError::Internal(format!("record Domain Connect start: {e}")))?;

    Ok(HttpResponse::Ok().json(json!({
        "apply_url": apply_url,
        "provider": {
            "id": found.provider.provider_id,
            "name": found.provider.display_name,
        },
    })))
}

#[derive(Deserialize)]
pub struct ReturnRequest {
    state: String,
    /// The provider's error code, e.g. `access_denied` when the admin
    /// cancelled. Absent on success.
    #[serde(default)]
    error: Option<String>,
}

/// Keep a provider error code to its documented shape (`access_denied`,
/// `server_error`, ...), so arbitrary text from the return URL is never stored.
fn error_code(raw: Option<&str>) -> Option<String> {
    let raw = raw?.trim();
    if raw.is_empty() {
        return None;
    }
    let code: String = raw
        .chars()
        .filter(|c| c.is_ascii_lowercase() || *c == '_')
        .take(40)
        .collect();
    Some(if code.is_empty() {
        "unknown".to_string()
    } else {
        code
    })
}

/// POST /admin/email/outbound/domain-connect/return: the provider sent the
/// admin back. Checks the state, records the return, and reports what DNS now
/// holds: for DKIM the verify the admin would otherwise click, for DMARC how
/// many policies sit at the domain (more than one is a conflict to fix).
pub async fn finish(
    mut tc: TenantConn,
    req: HttpRequest,
    pool: web::Data<Pool>,
    ws: WorkspaceContext,
    body: web::Json<ReturnRequest>,
) -> Result<HttpResponse, ApiError> {
    let claims = require_admin(&req)?;
    let admin = admin_uuid(&claims)?;
    let dc = domain_connect(&req);
    let Some(sending) = load_domain(&mut tc, admin)? else {
        return Ok(bad_request_with_code(
            "Set up a sending domain first.",
            "DOMAIN_CONNECT_NO_DOMAIN",
        ));
    };
    let ctx = StateContext {
        workspace_id: ws.workspace_id,
        admin,
        domain: &sending.domain,
    };
    let now = chrono::Utc::now().timestamp();
    let Some(service) = dc.check_state(&ctx, body.state.trim(), now) else {
        return Ok(bad_request_with_code(
            "This setup link has expired or was started by someone else. Start again.",
            "DOMAIN_CONNECT_STATE_INVALID",
        ));
    };
    let error = error_code(body.error.as_deref());

    tc.run(|conn| {
        ws_settings::record_domain_connect_returned(
            conn,
            service.id(),
            &sending.domain,
            error.as_deref(),
        )
    })
    .map_err(|e| ApiError::Internal(format!("record Domain Connect return: {e}")))?;

    if let Some(error) = error {
        return Ok(HttpResponse::Ok().json(json!({
            "service": service,
            "error": error,
            "verification_status": null,
            "record_state": null,
        })));
    }
    let (verification_status, record_state) = match service {
        Service::EmailDkim => {
            let check =
                crate::handlers::workspace_email::run_dkim_verify(pool.get_ref(), ws.workspace_id)
                    .await?;
            (Some(check.status), Some(check.record))
        }
        Service::EmailDmarc => (None, dc.dmarc_state(&sending.domain).await),
    };
    Ok(HttpResponse::Ok().json(json!({
        "service": service,
        "error": null,
        "verification_status": verification_status,
        "record_state": record_state,
    })))
}

#[cfg(test)]
mod handler_tests {
    use std::sync::Arc;

    use actix_web::http::StatusCode;
    use actix_web::{test, web, App, HttpMessage};
    use base64::Engine;
    use diesel::prelude::*;
    use rsa::pkcs1v15::{Signature, VerifyingKey};
    use rsa::signature::Verifier;
    use rsa::RsaPublicKey;
    use serde_json::{json, Value};
    use sha2::Sha256;
    use uuid::Uuid;

    use crate::extractors::WorkspaceContext;
    use crate::middleware::RequestContext;
    use crate::models::{Claims, UpsertWorkspaceEmailSettings};
    use crate::repository::workspace_email_settings as ws_settings;
    use crate::services::domain_connect::test_support::{
        configured, configured_with, test_key, FixedDirectory, MemoryLimiter,
    };
    use crate::services::domain_connect::{
        state, DomainConnect, LiveDirectory, RedisMintLimiter, MINTS_PER_ADMIN,
    };
    use crate::sync::actor::ActorContext;
    use crate::test_helpers::{create_test_claims, setup_test_pool, TestFixtures};

    const DOMAIN: &str = "acme.example";

    /// How the seeded user relates to the sending domain.
    #[derive(Clone, Copy, PartialEq)]
    enum Address {
        /// An address at the domain its mailbox proved.
        Verified,
        /// An address there marked verified by a vouch (a workspace's SSO or
        /// directory) but never proven.
        Vouched,
        /// An address there that isn't verified.
        Unverified,
        /// No address there.
        None,
    }

    /// A user with `role` (`admin` = workspace admin, `user` = member,
    /// `technician` = agent) and, for `with_domain`, a provisioned sending
    /// domain on workspace 1.
    fn seed(pool: &crate::db::Pool, role: &str, with_domain: bool, address: Address) -> Claims {
        let mut conn = pool.get().expect("conn");
        let user = TestFixtures::create_user(&mut conn, &format!("dc-{}", Uuid::now_v7()), role);
        let local = &user.uuid.simple().to_string()[..8];
        match address {
            Address::Verified | Address::Vouched => {
                let email = format!("{local}@{DOMAIN}");
                TestFixtures::create_user_email(&mut conn, user.uuid, &email, true);
                if address == Address::Verified {
                    let claim = crate::repository::addresses::claim(
                        &mut conn,
                        user.uuid,
                        &email,
                        crate::repository::addresses::How::Mailbox,
                    )
                    .expect("claim");
                    assert!(claim.refusal().is_none());
                }
            }
            Address::Unverified => {
                use crate::schema::user_emails;
                diesel::insert_into(user_emails::table)
                    .values((
                        user_emails::user_uuid.eq(user.uuid),
                        user_emails::email.eq(format!("{local}@{DOMAIN}")),
                        user_emails::email_type.eq("personal"),
                        user_emails::is_primary.eq(true),
                        user_emails::is_verified.eq(false),
                    ))
                    .execute(&mut conn)
                    .expect("insert unverified email");
            }
            Address::None => {}
        }
        if with_domain {
            ws_settings::upsert(
                &mut conn,
                UpsertWorkspaceEmailSettings {
                    enabled: true,
                    from_name: "Acme Support".into(),
                    from_email: format!("support@{DOMAIN}"),
                    smtp_host: String::new(),
                    smtp_port: 587,
                    smtp_security: "starttls".into(),
                    smtp_username: String::new(),
                    sending_mode: "verified_domain".into(),
                },
            )
            .expect("upsert");
            ws_settings::provision_dkim(&mut conn, 1, DOMAIN).expect("provision");
        }
        create_test_claims(&user)
    }

    fn record(pool: &crate::db::Pool) -> ws_settings::DkimDnsRecord {
        let mut conn = pool.get().expect("conn");
        let row = ws_settings::get(&mut conn).expect("get").expect("row");
        ws_settings::dns_record_for(&row)
            .expect("record")
            .expect("some")
    }

    async fn call(
        pool: &crate::db::Pool,
        dc: Arc<DomainConnect>,
        claims: &Claims,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let app = test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(dc))
                .configure(crate::handlers::email::config),
        )
        .await;
        let req = match method {
            "GET" => test::TestRequest::get(),
            _ => test::TestRequest::post(),
        }
        .uri(path);
        let req = match body {
            Some(b) => req.set_json(b),
            None => req,
        }
        .to_request();
        let user = Uuid::parse_str(&claims.sub).expect("uuid");
        req.extensions_mut().insert(claims.clone());
        req.extensions_mut().insert(RequestContext::new(
            Uuid::now_v7(),
            ActorContext::user(user, None).with_workspace(1),
        ));
        req.extensions_mut().insert(WorkspaceContext {
            workspace_id: 1,
            workspace_uuid: Uuid::nil(),
            slug: "default".into(),
            name: "Default".into(),
            custom_domain: None,
            organisation_id: None,
        });
        let resp = test::call_service(&app, req).await;
        let status = resp.status();
        let bytes = test::read_body(resp).await;
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    fn cf() -> Arc<DomainConnect> {
        Arc::new(configured(FixedDirectory::cloudflare_zone(DOMAIN)))
    }

    fn unconfigured() -> Arc<DomainConnect> {
        Arc::new(DomainConnect::new(
            None,
            Some(state::derive_key(b"test-secret")),
            Some("https://app.nosdesk.example".into()),
            Arc::new(LiveDirectory),
            Arc::new(RedisMintLimiter),
        ))
    }

    fn events(pool: &crate::db::Pool, event_type: &str) -> i64 {
        use crate::schema::sync_actions::dsl as s;
        let mut conn = pool.get().expect("conn");
        s::sync_actions
            .filter(s::event_type.eq(event_type))
            .count()
            .get_result(&mut conn)
            .expect("count")
    }

    const STATUS: &str = "/admin/email/outbound/domain-connect";
    const START: &str = "/admin/email/outbound/domain-connect";
    const RETURN: &str = "/admin/email/outbound/domain-connect/return";

    fn dkim() -> Option<Value> {
        Some(json!({ "service": "email-dkim" }))
    }

    #[actix_web::test]
    async fn unconfigured_server_reports_unavailable() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", false, Address::Verified);
        let (status, body) = call(&pool, unconfigured(), &admin, "GET", STATUS, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["available"], json!(false));
        assert_eq!(body["reason"], json!("unconfigured"));

        let (status, body) = call(&pool, unconfigured(), &admin, "POST", START, dkim()).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["code"], json!("DOMAIN_CONNECT_UNAVAILABLE"));
    }

    #[actix_web::test]
    async fn configured_without_a_domain_reports_no_domain() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", false, Address::Verified);
        let (status, body) = call(&pool, cf(), &admin, "GET", STATUS, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["reason"], json!("no_domain"));
    }

    #[actix_web::test]
    async fn non_admins_are_refused() {
        let pool = setup_test_pool();
        let member = seed(&pool, "user", false, Address::Verified);
        let agent = seed(&pool, "technician", false, Address::Verified);
        for claims in [&member, &agent] {
            for (method, path, body) in [
                ("GET", STATUS, None),
                ("POST", START, dkim()),
                ("POST", RETURN, Some(json!({ "state": "x" }))),
            ] {
                let (status, _) = call(&pool, cf(), claims, method, path, body).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}");
            }
        }
    }

    #[actix_web::test]
    async fn an_admin_without_a_verified_address_at_the_domain_gets_no_url() {
        let pool = setup_test_pool();
        let elsewhere = seed(&pool, "admin", true, Address::None);
        let unverified = seed(&pool, "admin", false, Address::Unverified);
        let vouched = seed(&pool, "admin", false, Address::Vouched);
        for admin in [&elsewhere, &unverified, &vouched] {
            let (status, body) = call(&pool, cf(), admin, "GET", STATUS, None).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["available"], json!(false));
            assert_eq!(body["reason"], json!("domain_not_proven"));

            let (status, body) = call(&pool, cf(), admin, "POST", START, dkim()).await;
            assert_eq!(status, StatusCode::FORBIDDEN);
            assert_eq!(body["code"], json!("DOMAIN_CONNECT_DOMAIN_NOT_PROVEN"));
        }
        assert_eq!(events(&pool, "data.email.domain_connect_requested"), 0);
    }

    #[actix_web::test]
    async fn minting_is_rate_limited_per_admin() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let dc = Arc::new(configured_with(
            FixedDirectory::cloudflare_zone(DOMAIN),
            Arc::new(MemoryLimiter::default()),
        ));
        for _ in 0..MINTS_PER_ADMIN {
            let (status, body) = call(&pool, dc.clone(), &admin, "POST", START, dkim()).await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }
        let (status, body) = call(&pool, dc, &admin, "POST", START, dkim()).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(body["code"], json!("RATE_LIMITED"));
    }

    #[actix_web::test]
    async fn an_unreachable_limiter_answers_503_not_429() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let dc = Arc::new(configured_with(
            FixedDirectory::cloudflare_zone(DOMAIN),
            Arc::new(MemoryLimiter::down()),
        ));
        let (status, body) = call(&pool, dc, &admin, "POST", START, dkim()).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(body["code"], json!("DOMAIN_CONNECT_LIMIT_UNAVAILABLE"));
    }

    #[actix_web::test]
    async fn start_mints_a_signed_url_and_the_return_is_bound_to_the_admin() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let other_admin = seed(&pool, "admin", false, Address::Verified);
        let rec = record(&pool);
        assert!(rec.selector.starts_with("nd-"), "{}", rec.selector);

        let (status, body) = call(&pool, cf(), &admin, "GET", STATUS, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["available"], json!(true));
        assert_eq!(body["provider"]["name"], json!("Cloudflare"));
        assert_eq!(body["dkim"]["supported"], json!(true));
        assert_eq!(body["dkim"]["blocked"], json!(false));

        let (status, body) = call(&pool, cf(), &admin, "POST", START, dkim()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let url = body["apply_url"].as_str().expect("apply_url").to_string();
        assert!(url.starts_with(
            "https://dash.cloudflare.com/domainconnect/v2/domainTemplates/providers/nosdesk.com/services/email-dkim/apply?dkim="
        ), "{url}");

        let query = url.split_once('?').expect("query").1;
        let pairs: Vec<(String, String)> = url::form_urlencoded::parse(query.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let get = |k: &str| {
            pairs
                .iter()
                .find(|(pk, _)| pk == k)
                .map(|(_, v)| v.clone())
                .expect(k)
        };
        assert_eq!(get("dkim"), rec.public_b64);
        assert_eq!(get("selector"), rec.selector);
        let state = get("state");
        assert_eq!(
            get("redirect_uri"),
            format!("https://app.nosdesk.example/admin/email?dc_state={state}")
        );
        let signed = query.split_once("&key=").expect("key").0;
        let sig = base64::engine::general_purpose::STANDARD
            .decode(get("sig"))
            .expect("base64");
        VerifyingKey::<Sha256>::new(RsaPublicKey::from(test_key()))
            .verify(
                signed.as_bytes(),
                &Signature::try_from(sig.as_slice()).expect("sig"),
            )
            .expect("signature verifies");
        assert_eq!(events(&pool, "data.email.domain_connect_requested"), 1);

        // Another admin can't complete this admin's return.
        let (status, body) = call(
            &pool,
            cf(),
            &other_admin,
            "POST",
            RETURN,
            Some(json!({ "state": state })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], json!("DOMAIN_CONNECT_STATE_INVALID"));

        // A forged state is refused.
        let (status, _) = call(
            &pool,
            cf(),
            &admin,
            "POST",
            RETURN,
            Some(json!({ "state": "email-dkim.9999999999.00.00" })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // The admin cancelled at the provider: recorded, no verify.
        let (status, body) = call(
            &pool,
            cf(),
            &admin,
            "POST",
            RETURN,
            Some(json!({ "state": state, "error": "access_denied" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["service"], json!("email-dkim"));
        assert_eq!(body["error"], json!("access_denied"));
        assert_eq!(body["verification_status"], Value::Null);
        assert_eq!(events(&pool, "data.email.domain_connect_returned"), 1);
    }

    #[actix_web::test]
    async fn a_foreign_record_at_the_selector_refuses_the_dkim_start() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let rec = record(&pool);
        let dc = Arc::new(configured(
            FixedDirectory::cloudflare_zone(DOMAIN).with_txt(&rec.name, "v=DKIM1; k=rsa; p=OLD"),
        ));
        let (status, body) = call(&pool, dc.clone(), &admin, "GET", STATUS, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["dkim"]["blocked"], json!(true));

        let (status, body) = call(&pool, dc, &admin, "POST", START, dkim()).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["code"], json!("DOMAIN_CONNECT_RECORD_EXISTS"));
    }

    #[actix_web::test]
    async fn dmarc_round_trip_reports_what_dns_holds() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let (status, body) = call(
            &pool,
            cf(),
            &admin,
            "POST",
            START,
            Some(json!({ "service": "email-dmarc" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let url = body["apply_url"].as_str().expect("apply_url");
        assert!(url.contains("/services/email-dmarc/apply?domain=acme.example&redirect_uri="));
        assert!(!url.contains("dkim="));
        let state = url::form_urlencoded::parse(url.split_once('?').expect("query").1.as_bytes())
            .find(|(k, _)| k == "state")
            .map(|(_, v)| v.into_owned())
            .expect("state");

        // The provider added beside an existing policy: reported as a conflict.
        let after = Arc::new(configured(
            FixedDirectory::cloudflare_zone(DOMAIN)
                .with_txt("_dmarc.acme.example", "v=DMARC1; p=none;")
                .with_txt("_dmarc.acme.example", "v=DMARC1; p=quarantine;"),
        ));
        let (status, body) = call(
            &pool,
            after,
            &admin,
            "POST",
            RETURN,
            Some(json!({ "state": state })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["service"], json!("email-dmarc"));
        assert_eq!(body["error"], Value::Null);
        assert_eq!(body["verification_status"], Value::Null);
        assert_eq!(body["record_state"], json!("conflict"));
    }

    #[actix_web::test]
    async fn dmarc_is_refused_when_the_organisational_domain_has_one() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let dc = Arc::new(configured(
            FixedDirectory::cloudflare_zone(DOMAIN)
                .with_txt("_dmarc.acme.example", "v=DMARC1; p=reject"),
        ));
        let (status, body) = call(
            &pool,
            dc,
            &admin,
            "POST",
            START,
            Some(json!({ "service": "email-dmarc" })),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["code"], json!("DOMAIN_CONNECT_DMARC_PRESENT"));
    }

    #[actix_web::test]
    async fn a_failed_record_lookup_is_a_gateway_error_not_a_conflict() {
        use crate::services::domain_connect::test_support::FailingTxt;
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let dc = Arc::new(DomainConnect::new(
            crate::services::domain_connect::Signer::from_pem(
                &crate::services::domain_connect::test_support::test_pem(),
                "_dcpubkeyv1",
            )
            .ok(),
            Some(state::derive_key(b"test-secret")),
            Some("https://app.nosdesk.example".into()),
            Arc::new(FailingTxt(FixedDirectory::cloudflare_zone(DOMAIN))),
            Arc::new(MemoryLimiter::default()),
        ));
        for service in ["email-dkim", "email-dmarc"] {
            let (status, body) = call(
                &pool,
                dc.clone(),
                &admin,
                "POST",
                START,
                Some(json!({ "service": service })),
            )
            .await;
            assert_eq!(status, StatusCode::BAD_GATEWAY, "{service}: {body}");
        }
    }

    #[actix_web::test]
    async fn template_not_enabled_by_the_provider() {
        let pool = setup_test_pool();
        let admin = seed(&pool, "admin", true, Address::Verified);
        let dc = Arc::new(configured(FixedDirectory {
            dkim: false,
            ..FixedDirectory::cloudflare_zone(DOMAIN)
        }));
        let (status, body) = call(&pool, dc, &admin, "POST", START, dkim()).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["code"], json!("DOMAIN_CONNECT_NOT_SUPPORTED"));
    }
}

#[cfg(test)]
mod tests {
    use super::error_code;

    #[test]
    fn error_code_keeps_only_the_code_shape() {
        assert_eq!(error_code(None), None);
        assert_eq!(error_code(Some("  ")), None);
        assert_eq!(
            error_code(Some("access_denied")).as_deref(),
            Some("access_denied")
        );
        assert_eq!(
            error_code(Some("<script>alert(1)</script>")).as_deref(),
            Some("scriptalertscript")
        );
        assert_eq!(error_code(Some("123")).as_deref(), Some("unknown"));
        assert_eq!(
            error_code(Some(&"a".repeat(500))).map(|c| c.len()),
            Some(40)
        );
    }
}
