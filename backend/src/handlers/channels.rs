//! Admin-only CRUD for `channels`, `channel_credentials`, plus an IMAP
//! probe that tests a mailbox's settings before they are saved.
//!
//! All routes live under `/api/admin/channels` and require
//! `role = admin`. Credentials never ride back out to the client — the
//! response only reports whether a credential is stored.
//!
//! Each handler folds its DB work into a single `tc.run(..)` so the
//! channel row, its credential probe, and any updates all share one
//! RLS-scoped transaction. Validation that needs the loaded row (e.g.
//! provider-specific config check) lives inside the closure and rides
//! back out via a small local outcome enum.

use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};
use tracing::{error, info, warn};

use crate::db::DbConnection;
use crate::errors::{self, ApiError};
use crate::extractors::TenantConn;
use crate::models::{
    Channel, ChannelUpdate, NewChannel, WorkspaceRole, CHANNEL_PROVIDER_EMAIL_FORWARD,
    CRED_TYPE_IMAP_PASSWORD, INBOUND_ADDRESS_STATUS_ACTIVE,
};
use crate::repository::channels as channels_repo;
use crate::repository::inbound_addresses;
use crate::services::channels::email_imap::{test_imap_connection, ImapChannelConfig};
use crate::services::channels::supervisor::ChannelControl;
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/admin/channels",
        web::get().to(crate::handlers::channels::list_channels),
    )
    .route(
        "/admin/channels",
        web::post().to(crate::handlers::channels::create_channel),
    )
    .route(
        "/admin/channels/{id}",
        web::get().to(crate::handlers::channels::get_channel),
    )
    .route(
        "/admin/channels/{id}",
        web::patch().to(crate::handlers::channels::update_channel),
    )
    .route(
        "/admin/channels/{id}",
        web::delete().to(crate::handlers::channels::delete_channel),
    )
    .route(
        "/admin/channels/{id}/credentials",
        web::delete().to(crate::handlers::channels::clear_credential),
    )
    .route(
        "/admin/channels/email/test",
        web::post().to(crate::handlers::channels::test_email),
    )
    .route(
        "/admin/channels/{id}/held",
        web::get().to(crate::handlers::channels::list_held),
    )
    .route(
        "/admin/channels/{id}/held/{message_id}/process",
        web::post().to(crate::handlers::channels::process_held),
    );
}

// ---------- Response / request DTOs ----------

/// Shape returned to the admin UI. Wraps [`Channel`] with a flag telling
/// the UI whether a password is already stored (so the form can hide
/// the password input or show a "replace" affordance).
#[derive(Debug, Serialize)]
pub struct ChannelResponse {
    #[serde(flatten)]
    pub channel: Channel,
    pub has_credential: bool,
    /// For `email_forward` channels: the `<token>@<inbound_domain>` address the
    /// customer forwards to. `None` for other providers (and if the instance
    /// has no inbound domain configured).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forwarding_address: Option<String>,
    /// For `email_managed` channels: the public
    /// `support@<slug>.<tenant_domain>` address the workspace receives at and
    /// replies from. `None` for other providers (and when no tenant domain is
    /// configured).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_address: Option<String>,
}

/// Compose a forwarding address from a token + the instance inbound domain.
/// `None` when `NOSDESK_INBOUND_DOMAIN` is unset (so the UI shows nothing
/// rather than a half-formed address).
fn forwarding_address(token: &str) -> Option<String> {
    std::env::var("NOSDESK_INBOUND_DOMAIN")
        .ok()
        .filter(|d| !d.is_empty())
        .map(|domain| format!("{token}@{domain}"))
}

impl ChannelResponse {
    /// Build the response shape inside an open DB transaction. Returns
    /// the diesel error verbatim so the caller (which is doing the
    /// `tc.run` wrap) can map it to an HttpResponse uniformly.
    fn build(channel: Channel, conn: &mut DbConnection) -> diesel::QueryResult<Self> {
        // For phase-1 `email_imap` the only credential type is the
        // password. When other providers arrive they'll need their own
        // flag shape.
        let has = channels_repo::get_credential(conn, channel.id, CRED_TYPE_IMAP_PASSWORD)
            .map_err(cred_to_diesel)?
            .is_some();
        // Forwarding channels surface their generated address so the admin can
        // copy it into their mail provider's forward rule.
        let forwarding_address = if channel.provider == CHANNEL_PROVIDER_EMAIL_FORWARD {
            inbound_addresses::list_for_channel(conn, channel.id)?
                .into_iter()
                .find(|a| a.status == INBOUND_ADDRESS_STATUS_ACTIVE)
                .and_then(|a| forwarding_address(&a.token))
        } else {
            None
        };
        // Managed channels surface the workspace's public support address.
        let managed_address = if channel.provider == crate::models::CHANNEL_PROVIDER_EMAIL_MANAGED {
            crate::utils::tenant_origin::tenant_domain().and_then(|domain| {
                crate::repository::workspaces::find_by_id(conn, channel.workspace_id)
                    .ok()
                    .flatten()
                    .map(|ws| crate::utils::tenant_origin::managed_email_address(&ws.slug, &domain))
            })
        } else {
            None
        };
        Ok(Self {
            channel,
            has_credential: has,
            forwarding_address,
            managed_address,
        })
    }
}

/// Map a credential repo error into a diesel error so the closure can
/// surface it through `tc.run`. The handler logs the error before
/// returning 500, so flattening the variant here doesn't lose any
/// information the caller acts on.
fn cred_to_diesel(e: channels_repo::CredentialError) -> diesel::result::Error {
    match e {
        channels_repo::CredentialError::Db(d) => d,
        channels_repo::CredentialError::Crypto(m) => {
            diesel::result::Error::QueryBuilderError(format!("credential crypto: {m}").into())
        }
    }
}

/// Body of `POST /api/admin/channels`. Password is stored in the
/// encrypted credentials table and stripped before we return the
/// channel row.
#[derive(Debug, Deserialize)]
pub struct CreateChannelRequest {
    pub provider: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    pub config: JsonValue,
    /// Optional at create time; the admin can test the settings first via
    /// `POST /email/test` and set the password later.
    #[serde(default)]
    pub password: Option<String>,
    /// The admin confirmed connecting a mailbox address one of the
    /// workspace's people holds: it becomes the workspace's own, and the
    /// person has no mail address here by it (design 3.10).
    #[serde(default)]
    pub take_over_address: bool,
}

/// Body of `PATCH /api/admin/channels/{id}`. All fields optional.
#[derive(Debug, Deserialize, Default)]
pub struct UpdateChannelRequest {
    pub name: Option<String>,
    pub enabled: Option<bool>,
    pub config: Option<JsonValue>,
    /// When set, replaces the stored password. Clearing it is done via
    /// `DELETE /api/admin/channels/{id}/credentials`, never via an
    /// empty string — that would silently nuke a working secret.
    pub password: Option<String>,
    /// See `CreateChannelRequest::take_over_address`.
    #[serde(default)]
    pub take_over_address: bool,
}

/// Body of `POST /api/admin/channels/email/test`: the form as typed. A
/// blank `password` reuses the saved channel's, but only while the host and
/// username are the saved ones; otherwise any admin could aim the saved
/// password at a server they run.
#[derive(Debug, Deserialize)]
pub struct TestEmailRequest {
    /// The saved channel whose password a blank `password` falls back to.
    #[serde(default)]
    pub channel_id: Option<i32>,
    pub config: JsonValue,
    #[serde(default)]
    pub password: Option<String>,
}

// ---------- Small response helpers ----------

fn server_error(msg: &str) -> HttpResponse {
    errors::internal(msg)
}

fn bad_request(msg: impl Into<String>) -> HttpResponse {
    errors::bad_request(msg)
}

/// Validate provider-specific config JSON. Adding a new provider means
/// adding a branch here — keeps bad config from reaching the adapter
/// and blowing up at poll time.
fn validate_config(provider: &str, config: &JsonValue) -> Result<(), String> {
    match provider {
        "email_imap" => {
            let cfg = serde_json::from_value::<ImapChannelConfig>(config.clone())
                .map_err(|e| format!("invalid email_imap config: {e}"))?;
            // Skipping TLS verification is development-only. Refuse to store it
            // on a production deployment so it can't be enabled there at all
            // (the IMAP connector also hard-ignores it in production).
            if cfg.insecure_skip_cert_verify && crate::config_utils::assume_production() {
                return Err(
                    "Skip TLS certificate verification is only available in development"
                        .to_string(),
                );
            }
            Ok(())
        }
        // Forwarding channels carry no user config (the address is generated),
        // but the instance must have an inbound domain configured for the
        // generated address to be deliverable.
        CHANNEL_PROVIDER_EMAIL_FORWARD => {
            if forwarding_address("probe").is_none() {
                return Err("Inbound forwarding is not enabled on this instance".to_string());
            }
            Ok(())
        }
        // The managed channel is minted by the inbound webhook (at most one
        // per workspace, slug-routed); manual creation would race it and has
        // nothing to configure.
        crate::models::CHANNEL_PROVIDER_EMAIL_MANAGED => Err(
            "The managed email channel is created automatically when mail arrives; \
             it cannot be added manually"
                .to_string(),
        ),
        other => Err(format!("unknown provider: {other}")),
    }
}

// ---------- Routes ----------

/// GET /api/admin/channels
pub async fn list_channels(mut tc: TenantConn, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    // Fold list + per-row credential probe into one transaction so
    // every read goes through the same RLS-scoped session.
    let result: diesel::QueryResult<Vec<ChannelResponse>> = tc.run(|conn| {
        let rows = channels_repo::list_channels(conn)?;
        rows.into_iter()
            .map(|ch| ChannelResponse::build(ch, conn))
            .collect()
    });
    match result {
        Ok(out) => Ok(HttpResponse::Ok().json(out)),
        Err(e) => {
            error!(error = %e, "failed to list channels");
            Ok(server_error("Failed to list channels"))
        }
    }
}

/// GET /api/admin/channels/{id}
pub async fn get_channel(
    mut tc: TenantConn,
    path: web::Path<i32>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let id = path.into_inner();
    let result: diesel::QueryResult<Option<ChannelResponse>> =
        tc.run(|conn| match channels_repo::find(conn, id) {
            Ok(channel) => ChannelResponse::build(channel, conn).map(Some),
            Err(diesel::result::Error::NotFound) => Ok(None),
            Err(e) => Err(e),
        });
    match result {
        Ok(Some(body)) => Ok(HttpResponse::Ok().json(body)),
        Ok(None) => Err(ApiError::NotFoundMsg("Not found".into())),
        Err(e) => {
            error!(error = %e, "failed to load channel");
            Ok(server_error("Failed to load channel"))
        }
    }
}

/// POST /api/admin/channels
/// The mailbox address a channel receives at, when its config names one: an
/// IMAP login that is an address. The workspace's own address (design 3.10).
fn mailbox_address(provider: &str, config: &JsonValue) -> Option<String> {
    if provider != "email_imap" {
        return None;
    }
    config
        .get("username")
        .and_then(JsonValue::as_str)
        .map(str::trim)
        .filter(|u| u.contains('@'))
        .map(str::to_string)
}

/// The `ours` source a channel's address is recorded under.
fn channel_source(channel_id: i32) -> String {
    format!("channel:{channel_id}")
}

/// When one of the workspace's people holds `address` here and the admin
/// hasn't confirmed, the answer that asks them to: connecting it makes it the
/// workspace's own, and a staff member holding it stops getting the
/// workspace's mail there.
fn held_by_person(
    conn: &mut DbConnection,
    workspace_id: i32,
    address: &str,
    take_over: bool,
) -> diesel::QueryResult<Option<HttpResponse>> {
    if take_over {
        return Ok(None);
    }
    let Some(crate::repository::addresses::Party::Person { user, .. }) =
        crate::repository::addresses::resolve(conn, workspace_id, address)?
    else {
        return Ok(None);
    };
    let staff = crate::repository::workspaces::get_membership_role(conn, workspace_id, user.uuid)?
        .is_some_and(|r| crate::repository::workspaces::admits_agent_surface(&r));
    let message = if staff {
        "A team member uses this address. Connecting it makes it the workspace's own address, \
         and they will stop getting this workspace's mail there."
    } else {
        "A person in this workspace uses this address. Connecting it makes it the workspace's \
         own address, and mail from it will be held as the workspace's own."
    };
    Ok(Some(crate::errors::with_fields(
        actix_web::http::StatusCode::CONFLICT,
        "address_held_by_person",
        message,
        json!({ "staff": staff }),
    )))
}

pub async fn create_channel(
    mut tc: TenantConn,
    body: web::Json<CreateChannelRequest>,
    control: web::Data<ChannelControl>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;

    if body.name.trim().is_empty() {
        return Ok(bad_request("Name is required"));
    }
    if let Err(msg) = validate_config(&body.provider, &body.config) {
        return Ok(bad_request(msg));
    }
    if matches!(body.password.as_deref(), Some("")) {
        return Ok(bad_request("Password, if provided, must not be empty"));
    }

    let provider = body.provider.clone();
    let name = body.name.trim().to_string();
    let enabled = body.enabled;
    let config = body.config.clone();
    let password = body.password.clone();
    let mailbox = mailbox_address(&provider, &config);
    let take_over = body.take_over_address;

    let result: diesel::QueryResult<Result<(ChannelResponse, i32), HttpResponse>> =
        tc.run(|conn| {
            // The workspace the connection's writes are pinned to.
            let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
                return Ok(Err(bad_request("No workspace for this request")));
            };
            if let Some(address) = mailbox.as_deref() {
                if let Some(ask) = held_by_person(conn, workspace_id, address, take_over)? {
                    return Ok(Err(ask));
                }
            }
            let channel = channels_repo::create(
                conn,
                NewChannel {
                    provider,
                    name,
                    enabled,
                    config,
                },
            )?;
            if let Some(password) = password.as_deref() {
                channels_repo::put_credential(
                    conn,
                    channel.id,
                    CRED_TYPE_IMAP_PASSWORD,
                    password,
                    None,
                )
                .map_err(cred_to_diesel)?;
            }
            // Forwarding channels get a generated address minted in the same
            // transaction, so the response already carries it.
            if channel.provider == CHANNEL_PROVIDER_EMAIL_FORWARD {
                inbound_addresses::create_for_channel(conn, channel.id)?;
            }
            let id = channel.id;
            if let Some(address) = mailbox.as_deref() {
                crate::repository::addresses::connect_ours(
                    conn,
                    workspace_id,
                    address,
                    &channel_source(id),
                    true,
                )?;
            }
            let response = ChannelResponse::build(channel, conn)?;
            Ok(Ok((response, id)))
        });

    match result {
        Ok(Err(ask)) => Ok(ask),
        Ok(Ok((response, channel_id))) => {
            info!(channel_id, provider = %response.channel.provider, "channel created");
            // Ask the supervisor to spin up a worker. Upsert is
            // idempotent — if the channel is `enabled = false` (admin
            // wanted to add creds before going live) the supervisor
            // will just leave it stopped. Forwarding channels are
            // push-based (no poll worker), so they skip this.
            if response.channel.provider != CHANNEL_PROVIDER_EMAIL_FORWARD {
                control.upsert(channel_id).await;
            }
            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            error!(error = %e, "failed to create channel");
            Ok(server_error("Failed to create channel"))
        }
    }
}

/// Possible outcomes when updating a channel: success, missing row,
/// or post-load validation failure (e.g. config invalid for the
/// existing provider).
enum UpdateOutcome {
    Updated(ChannelResponse),
    NotFound,
    Validation(HttpResponse),
}

/// PATCH /api/admin/channels/{id}
pub async fn update_channel(
    mut tc: TenantConn,
    path: web::Path<i32>,
    body: web::Json<UpdateChannelRequest>,
    control: web::Data<ChannelControl>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let channel_id = path.into_inner();

    // Cheap pre-DB validations.
    if let Some(ref name) = body.name {
        if name.trim().is_empty() {
            return Ok(bad_request("Name must not be empty"));
        }
    }
    if matches!(body.password.as_deref(), Some("")) {
        return Ok(bad_request(
            "Password must not be empty — use DELETE credentials to clear",
        ));
    }

    let name = body.name.clone().map(|n| n.trim().to_string());
    let enabled = body.enabled;
    let config = body.config.clone();
    let password = body.password.clone();
    let take_over = body.take_over_address;

    let result: diesel::QueryResult<UpdateOutcome> = tc.run(|conn| {
        // The workspace the connection's writes are pinned to.
        let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
            return Ok(UpdateOutcome::Validation(bad_request(
                "No workspace for this request",
            )));
        };
        let existing = match channels_repo::find(conn, channel_id) {
            Ok(c) => c,
            Err(diesel::result::Error::NotFound) => return Ok(UpdateOutcome::NotFound),
            Err(e) => return Err(e),
        };
        if let Some(ref cfg) = config {
            if let Err(msg) = validate_config(&existing.provider, cfg) {
                return Ok(UpdateOutcome::Validation(bad_request(msg)));
            }
            // A new mailbox address is connected as the workspace's own,
            // asking first when one of its people holds it.
            let before = mailbox_address(&existing.provider, &existing.config);
            let after = mailbox_address(&existing.provider, cfg);
            if after.is_some() && after != before {
                if let Some(address) = after.as_deref() {
                    if let Some(ask) = held_by_person(conn, workspace_id, address, take_over)? {
                        return Ok(UpdateOutcome::Validation(ask));
                    }
                }
            }
            if after != before {
                if let Some(address) = before.as_deref() {
                    crate::repository::addresses::disconnect_ours(
                        conn,
                        workspace_id,
                        address,
                        &channel_source(channel_id),
                    )?;
                }
                if let Some(address) = after.as_deref() {
                    crate::repository::addresses::connect_ours(
                        conn,
                        workspace_id,
                        address,
                        &channel_source(channel_id),
                        true,
                    )?;
                }
            }
        }
        let change = ChannelUpdate {
            name,
            enabled,
            config,
            ..Default::default()
        };
        let updated = channels_repo::update(conn, channel_id, change)?;
        if let Some(ref new_password) = password {
            channels_repo::put_credential(
                conn,
                channel_id,
                CRED_TYPE_IMAP_PASSWORD,
                new_password,
                None,
            )
            .map_err(cred_to_diesel)?;
        }
        let response = ChannelResponse::build(updated, conn)?;
        Ok(UpdateOutcome::Updated(response))
    });

    match result {
        Ok(UpdateOutcome::Updated(response)) => {
            info!(channel_id, "channel updated");
            // Reconcile: stops any running worker and, if the row is
            // still enabled, starts a fresh one with the new
            // config/credentials. Disabling via this PATCH converges
            // cleanly — the supervisor stops the worker and leaves it
            // stopped.
            control.upsert(channel_id).await;
            Ok(HttpResponse::Ok().json(response))
        }
        Ok(UpdateOutcome::NotFound) => Err(ApiError::NotFoundMsg("Not found".into())),
        Ok(UpdateOutcome::Validation(resp)) => Ok(resp),
        Err(e) => {
            error!(error = %e, "failed to update channel");
            Ok(server_error("Failed to update channel"))
        }
    }
}

/// DELETE /api/admin/channels/{id}
///
/// Cascades to `channel_credentials` and `channel_messages` via the
/// migration's `ON DELETE CASCADE`. Tickets with `origin_channel_id`
/// pointing here remain (the FK is `ON DELETE SET NULL`); they stay
/// usable but future outbound relay is skipped.
pub async fn delete_channel(
    mut tc: TenantConn,
    path: web::Path<i32>,
    control: web::Data<ChannelControl>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let channel_id = path.into_inner();
    let rows = match tc.run(|conn| {
        if let Some(ws) = crate::sync::session::current_workspace_id(conn)? {
            let address =
                diesel::OptionalExtension::optional(channels_repo::find(conn, channel_id))?
                    .and_then(|c| mailbox_address(&c.provider, &c.config));
            if let Some(address) = address {
                crate::repository::addresses::disconnect_ours(
                    conn,
                    ws,
                    &address,
                    &channel_source(channel_id),
                )?;
            }
        }
        channels_repo::delete(conn, channel_id)
    }) {
        Ok(n) => n,
        Err(e) => {
            error!(error = %e, "failed to delete channel");
            return Ok(server_error("Failed to delete channel"));
        }
    };
    if rows == 0 {
        return Err(ApiError::NotFoundMsg("Not found".into()));
    }
    // Tell the supervisor to stop the worker. Delete is idempotent,
    // so ordering with the DB commit doesn't matter — in the worst
    // case the worker gets told to stop twice.
    control.delete(channel_id).await;
    info!(channel_id, "channel deleted");
    Ok(HttpResponse::NoContent().finish())
}

/// DELETE /api/admin/channels/{id}/credentials
pub async fn clear_credential(
    mut tc: TenantConn,
    path: web::Path<i32>,
    control: web::Data<ChannelControl>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let channel_id = path.into_inner();
    if let Err(e) =
        tc.run(|conn| channels_repo::delete_credential(conn, channel_id, CRED_TYPE_IMAP_PASSWORD))
    {
        error!(error = %e, "failed to clear channel credential");
        return Ok(server_error("Failed to clear credential"));
    }
    // Reconcile so the running worker (if any) observes the missing
    // credential on its next start attempt; it'll fail with a
    // Configuration error and settle into a stopped state rather than
    // continuing to hit auth failures with the cached password.
    control.upsert(channel_id).await;
    Ok(HttpResponse::NoContent().finish())
}

/// Where the password for a test comes from.
enum TestPassword {
    Ready(String),
    Required,
}

/// POST /api/admin/channels/email/test
///
/// Opens an IMAP session with the unsaved settings, examines the mailbox and
/// logs out. Saves nothing. Answers `{ ok, code, detail }`, 200 either way;
/// `code` names the stage that failed.
pub async fn test_email(
    mut tc: TenantConn,
    body: web::Json<TestEmailRequest>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let claims = require_workspace_role(&req, WorkspaceRole::Admin)?;
    let body = body.into_inner();
    if let Err(msg) = validate_config("email_imap", &body.config) {
        return Ok(errors::bad_request_with_code(msg, "IMAP_CONFIG_INVALID"));
    }
    let config: ImapChannelConfig = match serde_json::from_value(body.config) {
        Ok(c) => c,
        Err(e) => {
            return Ok(errors::bad_request_with_code(
                format!("invalid email_imap config: {e}"),
                "IMAP_CONFIG_INVALID",
            ))
        }
    };
    let user = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::BadRequest("invalid user id".into()))?;
    if !crate::utils::rate_limit::admin_test_allowed(&user).await {
        return Ok(errors::with_fields(
            actix_web::http::StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Too many tests. Wait a few minutes and try again.",
            json!({}),
        ));
    }

    let candidate = body.password.filter(|p| !p.is_empty());
    let password = match (candidate, body.channel_id) {
        (Some(p), _) => TestPassword::Ready(p),
        (None, None) => TestPassword::Required,
        (None, Some(channel_id)) => {
            let loaded: diesel::QueryResult<TestPassword> = tc.run(|conn| {
                let channel = match channels_repo::find(conn, channel_id) {
                    Ok(c) => c,
                    Err(diesel::result::Error::NotFound) => return Ok(TestPassword::Required),
                    Err(e) => return Err(e),
                };
                let saved = serde_json::from_value::<ImapChannelConfig>(channel.config).ok();
                let same_server = channel.provider == "email_imap"
                    && saved.is_some_and(|s| {
                        s.host.trim().eq_ignore_ascii_case(config.host.trim())
                            && s.username.trim() == config.username.trim()
                    });
                if !same_server {
                    return Ok(TestPassword::Required);
                }
                Ok(
                    match channels_repo::get_credential(conn, channel_id, CRED_TYPE_IMAP_PASSWORD)
                        .map_err(cred_to_diesel)?
                    {
                        Some(p) => TestPassword::Ready(p),
                        None => TestPassword::Required,
                    },
                )
            });
            match loaded {
                Ok(p) => p,
                Err(e) => {
                    error!(error = %e, "failed to load channel for IMAP test");
                    return Ok(server_error("Failed to load channel"));
                }
            }
        }
    };
    let TestPassword::Ready(password) = password else {
        return Ok(errors::bad_request_with_code(
            "Enter the password. The saved one is only used for the saved server and username.",
            "IMAP_PASSWORD_REQUIRED",
        ));
    };

    match test_imap_connection(&config, &password).await {
        Ok(()) => Ok(HttpResponse::Ok().json(json!({ "ok": true, "code": null, "detail": null }))),
        Err(failure) => {
            warn!(code = failure.code, "IMAP test failed");
            Ok(HttpResponse::Ok().json(json!({
                "ok": false,
                "code": failure.code,
                "detail": failure.detail,
            })))
        }
    }
}

// ---------- Tests ----------

#[cfg(test)]
mod tests {
    //! HTTP-level tests use the `setup_test_pool` harness. They cover:
    //!
    //! - admin guard (non-admin → 403)
    //! - create with invalid provider / bad config → 400
    //! - create round-trip → GET returns channel + has_credential
    //! - update rotates the password without leaking it
    //! - delete cascades the credential row
    //! - the IMAP test reuses a saved password only for the saved host and
    //!   username
    //!
    //! The IMAP probe itself (`test_imap_connection` happy-path) is not
    //! unit-tested here — it needs Greenmail, which lives in
    //! `tests/channels_email_imap_integration.rs`.

    use super::*;
    use crate::db::Pool;
    use crate::models::Claims;
    use crate::test_helpers::{create_test_claims, setup_test_pool, TestFixtures};
    use actix_web::{test as actix_test, web, App, HttpMessage};

    /// Build a shared test pool, seed a user with the given role, and
    /// return the pool + claims. `setup_test_pool` uses `max_size(1)`
    /// so seed and handler share one transaction; the transaction
    /// rolls back on pool drop.
    ///
    /// Tests must drop the seed connection before the HTTP call to
    /// avoid a deadlock on the single-connection pool.
    fn seeded_env(role: &str, name: &str) -> (Pool, Claims) {
        let pool = setup_test_pool();
        let claims = {
            let mut conn = pool.get().unwrap();
            let user = TestFixtures::create_user(&mut conn, name, role);
            create_test_claims(&user)
        };
        (pool, claims)
    }

    fn build_app_with_pool(
        pool: Pool,
    ) -> App<
        impl actix_web::dev::ServiceFactory<
            actix_web::dev::ServiceRequest,
            Response = actix_web::dev::ServiceResponse,
            Config = (),
            InitError = (),
            Error = actix_web::Error,
        >,
    > {
        // Spin up a real supervisor against the test pool so the
        // handler's `control.upsert(..)` / `control.delete(..)` calls
        // are exercised too. The supervisor's hydration from an empty
        // DB is a no-op; subsequent commands run through the full
        // reconcile path against the test transaction.
        use crate::services::channels::registry::RegistryDeps;
        use crate::services::channels::supervisor;
        let deps = RegistryDeps {
            pool: pool.clone(),
            resolver: None,
            sse: None,
            search: None,
            storage: None,
            http: None,
        };
        let (control, _join) = supervisor::spawn(deps, tokio_util::sync::CancellationToken::new());

        App::new()
            .app_data(web::Data::new(pool))
            .app_data(web::Data::new(control))
            .route("/api/admin/channels", web::get().to(list_channels))
            .route("/api/admin/channels", web::post().to(create_channel))
            .route("/api/admin/channels/{id}", web::get().to(get_channel))
            .route("/api/admin/channels/{id}", web::patch().to(update_channel))
            .route("/api/admin/channels/{id}", web::delete().to(delete_channel))
            .route(
                "/api/admin/channels/{id}/credentials",
                web::delete().to(clear_credential),
            )
            .route("/api/admin/channels/email/test", web::post().to(test_email))
    }

    fn sample_imap_config() -> JsonValue {
        json!({
            "host": "imap.example.com",
            "port": 993,
            "username": "support@example.com",
            "mailbox": "INBOX",
            "use_tls": true,
            "reply_domain": "example.com",
        })
    }

    #[actix_web::test]
    async fn non_admin_cannot_list_channels() {
        let (pool, claims) = seeded_env("user", "plain-user");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        let req = actix_test::TestRequest::get()
            .uri("/api/admin/channels")
            .to_request();
        req.extensions_mut().insert(claims);

        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 403);
    }

    #[actix_web::test]
    async fn create_rejects_unknown_provider() {
        let (pool, claims) = seeded_env("admin", "admin-test");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        let req = actix_test::TestRequest::post()
            .uri("/api/admin/channels")
            .set_json(json!({
                "provider": "quantum-entanglement-mail",
                "name": "nonsense",
                "enabled": true,
                "config": {},
            }))
            .to_request();
        req.extensions_mut().insert(claims);

        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 400);
    }

    #[actix_web::test]
    async fn create_rejects_missing_config_fields() {
        let (pool, claims) = seeded_env("admin", "admin-test");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        let req = actix_test::TestRequest::post()
            .uri("/api/admin/channels")
            .set_json(json!({
                "provider": "email_imap",
                "name": "Support mailbox",
                "enabled": true,
                "config": { "host": "imap.example.com" }, // missing username + reply_domain
            }))
            .to_request();
        req.extensions_mut().insert(claims);

        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 400);
    }

    #[actix_web::test]
    async fn create_then_fetch_roundtrips_and_marks_credential_stored() {
        let (pool, claims) = seeded_env("admin", "admin-test");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        let req = actix_test::TestRequest::post()
            .uri("/api/admin/channels")
            .set_json(json!({
                "provider": "email_imap",
                "name": "Support mailbox",
                "enabled": true,
                "config": sample_imap_config(),
                "password": "hunter2"
            }))
            .to_request();
        req.extensions_mut().insert(claims.clone());

        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 201);
        let created: serde_json::Value = actix_test::read_body_json(resp).await;
        let id = created["id"].as_i64().unwrap() as i32;
        assert_eq!(created["has_credential"], json!(true));
        // Password must not echo back.
        assert!(created.get("password").is_none());

        let req = actix_test::TestRequest::get()
            .uri(&format!("/api/admin/channels/{id}"))
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 200);
        let fetched: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(fetched["has_credential"], json!(true));
        assert_eq!(fetched["name"], json!("Support mailbox"));
    }

    #[actix_web::test]
    async fn update_rotates_password_without_echoing_it() {
        let (pool, claims) = seeded_env("admin", "admin-test");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        // Create without password first.
        let req = actix_test::TestRequest::post()
            .uri("/api/admin/channels")
            .set_json(json!({
                "provider": "email_imap",
                "name": "Support mailbox",
                "enabled": false,
                "config": sample_imap_config(),
            }))
            .to_request();
        req.extensions_mut().insert(claims.clone());
        let resp = actix_test::call_service(&srv, req).await;
        let created: serde_json::Value = actix_test::read_body_json(resp).await;
        let id = created["id"].as_i64().unwrap() as i32;
        assert_eq!(created["has_credential"], json!(false));

        // Patch in a password.
        let req = actix_test::TestRequest::patch()
            .uri(&format!("/api/admin/channels/{id}"))
            .set_json(json!({
                "enabled": true,
                "password": "new-secret"
            }))
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body["has_credential"], json!(true));
        assert_eq!(body["enabled"], json!(true));
    }

    #[actix_web::test]
    async fn delete_channel_cascades_credential() {
        let (pool, claims) = seeded_env("admin", "admin-test");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        // Create with password.
        let req = actix_test::TestRequest::post()
            .uri("/api/admin/channels")
            .set_json(json!({
                "provider": "email_imap",
                "name": "doomed",
                "enabled": true,
                "config": sample_imap_config(),
                "password": "will-be-wiped"
            }))
            .to_request();
        req.extensions_mut().insert(claims.clone());
        let resp = actix_test::call_service(&srv, req).await;
        let created: serde_json::Value = actix_test::read_body_json(resp).await;
        let id = created["id"].as_i64().unwrap() as i32;

        // Delete.
        let req = actix_test::TestRequest::delete()
            .uri(&format!("/api/admin/channels/{id}"))
            .to_request();
        req.extensions_mut().insert(claims.clone());
        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 204);

        // Follow-up GET is 404.
        let req = actix_test::TestRequest::get()
            .uri(&format!("/api/admin/channels/{id}"))
            .to_request();
        req.extensions_mut().insert(claims);
        let resp = actix_test::call_service(&srv, req).await;
        assert_eq!(resp.status(), 404);
    }

    #[actix_web::test]
    async fn imap_test_reuses_the_saved_password_only_for_the_saved_server() {
        let (pool, claims) = seeded_env("admin", "admin-test");
        let srv = actix_test::init_service(build_app_with_pool(pool)).await;

        // Loopback: the egress guard refuses it before any connection.
        let mut config = sample_imap_config();
        config["host"] = json!("127.0.0.1");
        let req = actix_test::TestRequest::post()
            .uri("/api/admin/channels")
            .set_json(json!({
                "provider": "email_imap",
                "name": "with-creds",
                "enabled": false,
                "config": config,
                "password": "stored-pw",
            }))
            .to_request();
        req.extensions_mut().insert(claims.clone());
        let resp = actix_test::call_service(&srv, req).await;
        let created: serde_json::Value = actix_test::read_body_json(resp).await;
        let id = created["id"].as_i64().unwrap() as i32;

        let test = |body: JsonValue| {
            let req = actix_test::TestRequest::post()
                .uri("/api/admin/channels/email/test")
                .set_json(body)
                .to_request();
            req.extensions_mut().insert(claims.clone());
            req
        };

        // Same server, blank password: the saved one is used, and the probe
        // gets as far as the egress guard.
        let resp =
            actix_test::call_service(&srv, test(json!({ "channel_id": id, "config": config })))
                .await;
        assert_eq!(resp.status(), 200);
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body["ok"], false);
        assert_eq!(body["code"], "egress_blocked");

        // Another host, or another username, must not borrow it.
        for (field, value) in [
            ("host", "imap.attacker.example"),
            ("username", "someone@else.example"),
        ] {
            let mut other = config.clone();
            other[field] = json!(value);
            let resp =
                actix_test::call_service(&srv, test(json!({ "channel_id": id, "config": other })))
                    .await;
            assert_eq!(resp.status(), 400, "{field}");
            let body: serde_json::Value = actix_test::read_body_json(resp).await;
            assert_eq!(body["code"], "IMAP_PASSWORD_REQUIRED");
        }

        // No saved channel and no password: nothing to sign in with.
        let resp = actix_test::call_service(&srv, test(json!({ "config": config }))).await;
        assert_eq!(resp.status(), 400);
        let body: serde_json::Value = actix_test::read_body_json(resp).await;
        assert_eq!(body["code"], "IMAP_PASSWORD_REQUIRED");
    }
}

// ---------- Held messages ----------

/// GET /api/admin/channels/{id}/held
///
/// The messages this channel held as our own mail come back, newest first,
/// not yet processed anyway (see `services::channels::own_mail`).
pub async fn list_held(
    mut tc: TenantConn,
    path: web::Path<i32>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let channel_id = path.into_inner();
    let rows = tc.run(|conn| {
        channels_repo::find(conn, channel_id)?;
        channels_repo::list_held(conn, channel_id)
    });
    match rows {
        Ok(rows) => {
            let held: Vec<_> = rows
                .iter()
                .filter_map(crate::services::channels::own_mail::HeldMessage::from_row)
                .collect();
            Ok(HttpResponse::Ok().json(held))
        }
        Err(diesel::result::Error::NotFound) => Err(ApiError::NotFoundMsg("Not found".into())),
        Err(e) => {
            error!(error = %e, "failed to list held messages");
            Ok(server_error("Failed to list held messages"))
        }
    }
}

/// What processing a held message anyway produced.
#[derive(Debug, Serialize)]
struct ProcessHeldResponse {
    outcome: &'static str,
    ticket_id: Option<i32>,
    ticket_number: Option<i32>,
}

/// POST /api/admin/channels/{id}/held/{message_id}/process
///
/// Process a held message anyway: the archived raw message runs through the
/// inbound pipeline without the own-mail hold. The ticket or reply it creates
/// is written as the admin who asked, so the audit trail names them, and the
/// held record is linked to it.
#[allow(clippy::too_many_arguments)]
pub async fn process_held(
    mut tc: TenantConn,
    path: web::Path<(i32, i64)>,
    req: HttpRequest,
    pool: web::Data<crate::db::Pool>,
    storage: web::Data<std::sync::Arc<dyn crate::utils::storage::Storage>>,
    resolver: web::Data<std::sync::Arc<crate::services::outbound_email::OutboundEmailResolver>>,
    search: Option<web::Data<std::sync::Arc<crate::services::search::SearchService>>>,
) -> Result<HttpResponse, ApiError> {
    use crate::services::channels::pipeline::{PipelineContext, PipelineError, PipelineOutcome};
    let claims = require_workspace_role(&req, WorkspaceRole::Admin)?;
    let user = uuid::Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiError::BadRequest("invalid user id".into()))?;
    let Some(workspace_id) = tc.workspace_id() else {
        return Err(ApiError::BadRequest("no workspace context".into()));
    };
    let (channel_id, message_id) = path.into_inner();
    let channel = match tc.run(|conn| channels_repo::find(conn, channel_id)) {
        Ok(c) => c,
        Err(diesel::result::Error::NotFound) => {
            return Err(ApiError::NotFoundMsg("Not found".into()))
        }
        Err(e) => {
            error!(error = %e, "failed to load channel");
            return Ok(server_error("Failed to load channel"));
        }
    };

    let ctx = PipelineContext {
        storage: Some(storage.get_ref().clone()),
        resolver: Some(resolver.get_ref().clone()),
        search: search.map(|s| s.get_ref().clone()),
        ..PipelineContext::bare()
    };
    let actor = crate::sync::actor::ActorContext::user(user, None).with_workspace(workspace_id);
    let result = run_release(&pool, &channel, message_id, actor, &ctx).await?;

    let (outcome, ticket_id) = match result {
        Ok(PipelineOutcome::TicketOpened { ticket_id, .. }) => ("ticket_opened", ticket_id),
        Ok(PipelineOutcome::ReplyAppended { ticket_id, .. }) => ("reply_appended", ticket_id),
        Ok(other) => {
            warn!(channel_id, outcome = ?other, "held message processed to no ticket");
            return Ok(HttpResponse::Ok().json(ProcessHeldResponse {
                outcome: "nothing_created",
                ticket_id: None,
                ticket_number: None,
            }));
        }
        Err(PipelineError::Release(m)) => {
            return Ok(errors::bad_request_with_code(m, "HELD_MESSAGE_UNAVAILABLE"))
        }
        Err(PipelineError::RefusedAttribution) => {
            return Ok(errors::bad_request_with_code(
                "This message names a staff member or a verified account",
                "HELD_MESSAGE_REFUSED",
            ))
        }
        Err(PipelineError::ReleaseRefused(reason)) => {
            return Ok(errors::bad_request_with_code(
                crate::services::channels::pipeline::release_refusal(reason),
                "HELD_MESSAGE_REFUSED",
            ))
        }
        Err(e) => {
            error!(error = %e, channel_id, "processing a held message failed");
            return Ok(server_error("Processing the held message failed"));
        }
    };
    info!(channel_id, ticket_id, user_uuid = %user, "held message processed anyway");
    let ticket_number = tc
        .run(|conn| crate::repository::tickets::get_ticket_by_id(conn, ticket_id))
        .ok()
        .map(|t| t.number);
    Ok(HttpResponse::Ok().json(ProcessHeldResponse {
        outcome,
        ticket_id: Some(ticket_id),
        ticket_number,
    }))
}

/// Run [`pipeline::release_held`] on a connection of its own, elevated and
/// pinned to the channel's workspace for the pipeline's writes, as the
/// inbound paths run it.
///
/// [`pipeline::release_held`]: crate::services::channels::pipeline::release_held
async fn run_release(
    pool: &crate::db::Pool,
    channel: &crate::models::Channel,
    message_id: i64,
    actor: crate::sync::actor::ActorContext,
    ctx: &crate::services::channels::pipeline::PipelineContext,
) -> Result<
    Result<
        crate::services::channels::pipeline::PipelineOutcome,
        crate::services::channels::pipeline::PipelineError,
    >,
    ApiError,
> {
    let mut conn = pool
        .get()
        .map_err(|e| ApiError::Internal(format!("pool acquire: {e}")))?;
    // elevated-in-workspace: processing a held message runs the inbound pipeline, which holds
    // this connection across awaits; it is pinned to this workspace and reset before release.
    crate::sync::session::elevate_session_role(&mut conn, &actor)
        .map_err(|e| ApiError::Internal(format!("elevate session: {e}")))?;
    let result = crate::services::channels::pipeline::release_held(
        channel, message_id, actor, &mut conn, ctx,
    )
    .await;
    crate::sync::session::reset_session_role(&mut conn);
    Ok(result)
}
