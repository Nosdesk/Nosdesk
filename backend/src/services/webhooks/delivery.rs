//! Webhook Delivery Worker
//!
//! Handles HTTP delivery of webhook payloads with retry logic.

use std::time::Duration;

use chrono::Utc;
use reqwest::Client;
use tokio::sync::mpsc;

use crate::db::Pool;
use crate::models::{NewWebhookDelivery, WebhookDeliveryUpdate, WebhookUpdate};
use crate::repository::webhooks as webhook_repo;
use crate::sync::actor::ActorContext;
use crate::sync::session::with_actor_context;

use super::signature::sign_payload;
use super::types::WebhookPayload;

/// Maximum number of delivery attempts
const MAX_RETRIES: i32 = 5;

/// Initial retry delay in seconds
const INITIAL_RETRY_DELAY_SECS: u64 = 1;

/// Maximum retry delay in seconds (1 hour)
const MAX_RETRY_DELAY_SECS: u64 = 3600;

/// HTTP request timeout in seconds
const REQUEST_TIMEOUT_SECS: u64 = 30;

/// Number of consecutive failures before auto-disabling webhook
const AUTO_DISABLE_THRESHOLD: i32 = 10;

/// Delivery task sent to the worker
pub struct DeliveryTask {
    pub webhook_id: i32,
    /// The webhook's workspace. The worker reads and writes the webhook's rows
    /// pinned to it, since a pooled connection starts with no workspace and
    /// row security would show it nothing.
    pub workspace_id: i32,
    pub webhook_url: String,
    pub webhook_secret: String,
    pub webhook_headers: Option<serde_json::Value>,
    pub payload: WebhookPayload,
    pub attempt: i32,
    /// The existing `webhook_deliveries` row to update, for a retry. `None` on
    /// the first attempt, where the worker inserts a fresh row. Retries reuse
    /// the row (rather than inserting one per attempt) so a persistently
    /// failing endpoint can't multiply delivery rows into a retry storm.
    pub delivery_id: Option<i32>,
}

/// The request body for `payload`: what is sent and what the signature
/// covers.
pub fn request_body(payload: &WebhookPayload) -> serde_json::Result<String> {
    serde_json::to_string(payload)
}

/// Worker that processes webhook delivery tasks
pub struct WebhookDeliveryWorker {
    pool: Pool,
    receiver: mpsc::Receiver<DeliveryTask>,
    client: Client,
}

impl WebhookDeliveryWorker {
    /// Create a new delivery worker
    pub fn new(pool: Pool, receiver: mpsc::Receiver<DeliveryTask>) -> Self {
        // Constructed via `safe_http::client` so the underlying
        // DNS resolver refuses internal-IP destinations. That
        // moves the SSRF gate from "every send-site remembers to
        // check" to "the client physically can't dial unsafe
        // ranges" — see backend/src/utils/safe_http.rs.
        let client = crate::utils::safe_http::client(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .expect("Failed to build SSRF-safe HTTP client");

        Self {
            pool,
            receiver,
            client,
        }
    }

    /// Run the delivery worker (processes tasks from the channel)
    pub async fn run(mut self) {
        while let Some(task) = self.receiver.recv().await {
            if let Err(e) = self.deliver(task).await {
                tracing::error!(error = %e, "Webhook delivery failed");
            }
        }
        tracing::info!("Webhook delivery worker shutting down");
    }

    /// Deliver a single webhook
    async fn deliver(&self, task: DeliveryTask) -> Result<(), String> {
        let mut conn = self.pool.get().map_err(|e| format!("DB error: {e}"))?;

        // Every read and audited write (webhook_deliveries + webhooks) runs
        // pinned to the webhook's workspace, which row security and the audit
        // trigger both need. The worker runs outside any request, so the
        // actor is a workspace-scoped system actor.
        let actor = ActorContext::system("webhook_delivery").with_workspace(task.workspace_id);

        // The stored envelope names a person by key; this attempt sends
        // them as they are now. A failed read sends the key alone rather than
        // leaving the delivery unattempted.
        let sent = with_actor_context(&mut conn, &actor, |c| {
            super::service::as_sent(c, task.workspace_id, &task.payload)
        })
        .unwrap_or_else(|e| {
            tracing::warn!(
                webhook_id = task.webhook_id,
                error = %e,
                "webhook person row unavailable; sending the key alone"
            );
            task.payload.clone()
        });
        let payload_json =
            request_body(&sent).map_err(|e| format!("Failed to serialize payload: {e}"))?;

        // Generate signature
        let signature = sign_payload(&payload_json, &task.webhook_secret);

        // Build request
        let mut request = self
            .client
            .post(&task.webhook_url)
            .header("Content-Type", "application/json")
            .header("X-Nosdesk-Signature", &signature)
            .header("X-Nosdesk-Event", &task.payload.event_type)
            .header("X-Nosdesk-Delivery", task.payload.id.to_string());

        // Add custom headers from webhook config
        if let Some(headers) = &task.webhook_headers {
            if let Some(obj) = headers.as_object() {
                for (key, value) in obj {
                    if let Some(v) = value.as_str() {
                        request = request.header(key, v);
                    }
                }
            }
        }

        // Record start time
        let start = std::time::Instant::now();

        // First attempt inserts a delivery row; a retry reuses the existing
        // one (bumping its attempt counter) so a failing endpoint doesn't
        // accumulate one row per attempt — the source of the retry storm.
        let delivery_id = match task.delivery_id {
            Some(id) => {
                with_actor_context(&mut conn, &actor, |c| {
                    webhook_repo::update_delivery(
                        c,
                        id,
                        WebhookDeliveryUpdate {
                            attempt_number: Some(task.attempt),
                            ..Default::default()
                        },
                    )
                })
                .map_err(|e| format!("DB error: {e}"))?;
                id
            }
            None => {
                let delivery = with_actor_context(&mut conn, &actor, |c| {
                    webhook_repo::create_delivery(
                        c,
                        NewWebhookDelivery {
                            webhook_id: task.webhook_id,
                            event_type: task.payload.event_type.clone(),
                            payload: serde_json::to_value(&task.payload).unwrap_or_default(),
                            request_headers: Some(serde_json::json!({
                                "X-Nosdesk-Signature": "sha256=***",
                                "X-Nosdesk-Event": &task.payload.event_type,
                                "X-Nosdesk-Delivery": task.payload.id.to_string(),
                            })),
                            attempt_number: task.attempt,
                            // Immediate send off the queue; no retry scheduled
                            // until this attempt records an outcome.
                            next_retry_at: None,
                        },
                    )
                })
                .map_err(|e| format!("DB error: {e}"))?;
                delivery.id
            }
        };

        // IP-literal guard. The resolver in the safe_http client
        // refuses to hand back internal IPs for hostnames, but
        // when the URL's host is already an Ipv4Addr / Ipv6Addr
        // literal (e.g. http://169.254.169.254/) hyper-util
        // bypasses the resolver entirely. This one synchronous
        // call closes that hole.
        if let Err(e) = crate::utils::safe_http::reject_unsafe_ip_literal(&task.webhook_url) {
            let duration_ms = start.elapsed().as_millis() as i32;
            self.handle_failure(
                &mut conn,
                &task,
                delivery_id,
                0,
                None,
                duration_ms,
                Some(format!("SSRF guard blocked delivery: {e}")),
                &actor,
            )?;
            tracing::warn!(
                webhook_id = task.webhook_id,
                url = %task.webhook_url,
                error = %e,
                "webhook delivery blocked by SSRF guard"
            );
            return Ok(());
        }

        // Send request
        let result = request.body(payload_json).send().await;
        let duration_ms = start.elapsed().as_millis() as i32;

        match result {
            Ok(response) => {
                let status = response.status().as_u16() as i32;
                let response_body = response.text().await.ok();

                if (200..300).contains(&status) {
                    // Success
                    self.handle_success(
                        &mut conn,
                        &task,
                        delivery_id,
                        status,
                        response_body,
                        duration_ms,
                        &actor,
                    )?;
                } else {
                    // HTTP error - schedule retry
                    self.handle_failure(
                        &mut conn,
                        &task,
                        delivery_id,
                        status,
                        response_body,
                        duration_ms,
                        None,
                        &actor,
                    )?;
                }
            }
            Err(e) => {
                // Network error - schedule retry
                self.handle_failure(
                    &mut conn,
                    &task,
                    delivery_id,
                    0,
                    None,
                    duration_ms,
                    Some(e.to_string()),
                    &actor,
                )?;
            }
        }

        Ok(())
    }

    /// Handle successful delivery
    #[allow(clippy::too_many_arguments)]
    fn handle_success(
        &self,
        conn: &mut crate::db::DbConnection,
        task: &DeliveryTask,
        delivery_id: i32,
        status: i32,
        response_body: Option<String>,
        duration_ms: i32,
        actor: &ActorContext,
    ) -> Result<(), String> {
        // Both audited writes in one actor-scoped transaction so the
        // webhook_deliveries + webhooks audit rows carry the workspace.
        with_actor_context(conn, actor, |c| {
            // Update delivery record
            webhook_repo::update_delivery(
                c,
                delivery_id,
                WebhookDeliveryUpdate {
                    response_status: Some(status),
                    response_body,
                    duration_ms: Some(duration_ms),
                    delivered_at: Some(Utc::now().naive_utc()),
                    next_retry_at: Some(None),
                    ..Default::default()
                },
            )?;

            // Reset failure count on success
            webhook_repo::update_webhook(
                c,
                task.webhook_id,
                WebhookUpdate {
                    last_triggered_at: Some(Utc::now().naive_utc()),
                    failure_count: Some(0),
                    disabled_reason: Some(None),
                    ..Default::default()
                },
            )?;
            Ok(())
        })
        .map_err(|e: diesel::result::Error| format!("DB error: {e}"))?;

        tracing::debug!(
            webhook_id = task.webhook_id,
            status = status,
            duration_ms = duration_ms,
            "Webhook delivered successfully"
        );

        Ok(())
    }

    /// Handle failed delivery (schedule retry if applicable)
    #[allow(clippy::too_many_arguments)]
    fn handle_failure(
        &self,
        conn: &mut crate::db::DbConnection,
        task: &DeliveryTask,
        delivery_id: i32,
        status: i32,
        response_body: Option<String>,
        duration_ms: i32,
        error_message: Option<String>,
        actor: &ActorContext,
    ) -> Result<(), String> {
        // Calculate next retry time (exponential backoff with jitter)
        let next_retry = if task.attempt < MAX_RETRIES {
            let base_delay = INITIAL_RETRY_DELAY_SECS * 2u64.pow(task.attempt as u32 - 1);
            let jitter = rand::random::<u64>() % (base_delay / 2 + 1);
            let delay = std::cmp::min(base_delay + jitter, MAX_RETRY_DELAY_SECS);
            Some(Utc::now().naive_utc() + chrono::Duration::seconds(delay as i64))
        } else {
            None
        };

        // The delivery-record update and the failure-count bump are
        // both audited; run them in one actor-scoped transaction.
        with_actor_context(conn, actor, |c| {
            // Update delivery record
            webhook_repo::update_delivery(
                c,
                delivery_id,
                WebhookDeliveryUpdate {
                    response_status: Some(status),
                    response_body,
                    duration_ms: Some(duration_ms),
                    error_message: error_message.clone(),
                    next_retry_at: Some(next_retry),
                    ..Default::default()
                },
            )?;

            // Increment failure count
            let webhook = webhook_repo::get_webhook_by_id(c, task.webhook_id)?;
            let new_failure_count = webhook.failure_count + 1;

            let mut update = WebhookUpdate {
                failure_count: Some(new_failure_count),
                ..Default::default()
            };

            // Auto-disable if too many consecutive failures
            if new_failure_count >= AUTO_DISABLE_THRESHOLD {
                update.enabled = Some(false);
                update.disabled_reason = Some(Some(format!(
                    "Auto-disabled after {new_failure_count} consecutive failures"
                )));
                tracing::warn!(
                    webhook_id = task.webhook_id,
                    failures = new_failure_count,
                    "Webhook auto-disabled due to consecutive failures"
                );
            }

            webhook_repo::update_webhook(c, task.webhook_id, update)?;
            Ok(())
        })
        .map_err(|e: diesel::result::Error| format!("DB error: {e}"))?;

        tracing::warn!(
            webhook_id = task.webhook_id,
            attempt = task.attempt,
            status = status,
            error = ?error_message,
            next_retry = ?next_retry,
            "Webhook delivery failed"
        );

        Ok(())
    }
}
