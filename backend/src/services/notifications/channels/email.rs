//! Email notification channel
//!
//! Delivers notifications via email using the existing SMTP infrastructure.
//! Includes rate limiting to prevent spam for rapid updates.

use async_trait::async_trait;
use chrono::Utc;
use diesel::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock as TokioRwLock;
use uuid::Uuid;

use super::{ChannelError, ChannelResult, NotificationDeliveryChannel};
use crate::db::Pool;
use crate::services::notifications::types::{
    DeliverableNotification, NotificationChannel, NotificationTypeCode,
};
use crate::utils::email::EmailService;
use crate::utils::email_branding::{get_email_branding, SentFrom};

/// Rate limit duration in seconds (5 minutes)
const RATE_LIMIT_SECONDS: i64 = 300;

/// Whether a kind is held to one email per entity per [`RATE_LIMIT_SECONDS`].
/// A requester's acknowledgement and status updates are not: each one says
/// something new (status mail already fires only when the state's category
/// changes), and throttling dropped "Done" when it followed "In Progress".
fn throttled(notification_type: &str) -> bool {
    !matches!(
        NotificationTypeCode::from_str(notification_type),
        Some(
            NotificationTypeCode::TicketStatusChanged
                | NotificationTypeCode::TicketCreatedRequester
                | NotificationTypeCode::ApprovalRequested
                | NotificationTypeCode::ApprovalDecided
        )
    )
}

/// Whether an email may wait for a live portal viewer (and be dropped if they
/// look): requester mail only, never an approval request or decision.
fn held_for_live_viewer(to_requester: bool, kind: NotificationTypeCode) -> bool {
    to_requester
        && !matches!(
            kind,
            NotificationTypeCode::ApprovalRequested | NotificationTypeCode::ApprovalDecided
        )
}

/// Email notification channel with rate limiting
pub struct EmailChannel {
    email_service: Arc<EmailService>,
    pool: Pool,
    base_url: String,
    /// Shared cache: notification_type_code -> notification_type_id
    type_id_cache: Arc<TokioRwLock<HashMap<String, i32>>>,
}

impl EmailChannel {
    pub fn new(
        email_service: Arc<EmailService>,
        pool: Pool,
        base_url: String,
        type_id_cache: Arc<TokioRwLock<HashMap<String, i32>>>,
    ) -> Self {
        Self {
            email_service,
            pool,
            base_url,
            type_id_cache,
        }
    }

    /// Generate email subject based on notification type. The
    /// recipient's effective locale picks the catalogue; bracketed
    /// `$app` plus an entity field interpolate the rest.
    fn generate_subject(
        &self,
        notification: &DeliverableNotification,
        app_name: &str,
        locale: &unic_langid::LanguageIdentifier,
    ) -> String {
        let entity_title = match &notification.payload.entity {
            crate::services::notifications::types::NotificationEntity::Ticket { title, .. } => {
                title.clone()
            }
            crate::services::notifications::types::NotificationEntity::Comment {
                ticket_title,
                ..
            } => ticket_title.clone(),
            crate::services::notifications::types::NotificationEntity::DocumentationPage {
                title,
                ..
            } => title.clone(),
            crate::services::notifications::types::NotificationEntity::Asset { name, .. } => {
                name.clone()
            }
        };

        let key = match notification.payload.notification_type {
            NotificationTypeCode::TicketAssigned => "notif-ticket-assigned",
            NotificationTypeCode::TicketStatusChanged => "notif-ticket-status-changed",
            NotificationTypeCode::CommentAdded => "notif-comment-added",
            NotificationTypeCode::Mentioned => "notif-mentioned",
            NotificationTypeCode::TicketReferenced => "notif-ticket-referenced",
            NotificationTypeCode::TicketCreatedRequester => "notif-ticket-created-requester",
            NotificationTypeCode::DocPageUpdated => "notif-doc-page-updated",
            NotificationTypeCode::AssetLowStock => "notif-asset-low-stock",
            NotificationTypeCode::SlaBreached => "notif-sla-breached",
            NotificationTypeCode::LoanDueSoon => "notif-loan-due-soon",
            NotificationTypeCode::LoanOverdue => "notif-loan-overdue",
            NotificationTypeCode::ApprovalRequested => "notif-approval-requested",
            NotificationTypeCode::ApprovalDecided => "notif-approval-decided",
            NotificationTypeCode::TicketAwaitingTriage => "notif-ticket-awaiting-triage",
        };

        // Pass every possible arg; Fluent silently ignores unused
        // ones, which keeps the per-variant match above small.
        crate::utils::i18n::tr_with(
            locale,
            key,
            &[
                ("app", app_name.to_string().into()),
                ("title", entity_title.into()),
                ("actor", notification.payload.actor.name.clone().into()),
                ("number", i64::from(ticket_number(notification)).into()),
            ],
        )
    }

    /// The subject, title, body and actor for an email about a ticket that
    /// may not carry the ticket's own text: its number and the workspace's
    /// wording only (see `services::ticket_mail_redaction`).
    fn redacted_text(
        &self,
        notification: &DeliverableNotification,
        app_name: &str,
        locale: &unic_langid::LanguageIdentifier,
    ) -> crate::services::transactional_email::NotificationText {
        use crate::utils::i18n::tr_with;
        let number = i64::from(ticket_number(notification));
        let args = [
            ("app", app_name.to_string().into()),
            ("number", number.into()),
        ];
        let key = match notification.payload.notification_type {
            // Its subject names the request by number already.
            NotificationTypeCode::TicketCreatedRequester => "notif-ticket-created-requester",
            _ => "notif-ticket-redacted",
        };
        let body = match notification.payload.redacted_body() {
            Some(body) if !body.is_empty() => body.to_string(),
            _ => tr_with(locale, "notif-redacted-body", &args),
        };
        crate::services::transactional_email::NotificationText {
            subject: tr_with(locale, key, &args),
            // Titles are the product's own wording ("Request received").
            title: notification.payload.title.clone(),
            body,
            actor_name: String::new(),
        }
    }

    /// Build the deep link for a notification. `base_url` is the recipient's
    /// surface base (resolved per notification by `notification_link_base`):
    /// the agent app for an agent, the per-tenant portal for a customer, so the
    /// link lands where that recipient can actually open the entity.
    fn generate_entity_url(
        &self,
        notification: &DeliverableNotification,
        base_url: &str,
    ) -> String {
        match &notification.payload.entity {
            crate::services::notifications::types::NotificationEntity::DocumentationPage {
                slug,
                ..
            } => {
                format!("{base_url}/documentation/{slug}")
            }
            crate::services::notifications::types::NotificationEntity::Asset { id, .. } => {
                format!("{base_url}/assets/{id}")
            }
            _ => {
                let route = notification
                    .payload
                    .entity
                    .ticket_route()
                    .unwrap_or_default();
                format!("{base_url}{route}")
            }
        }
    }

    /// Whether the reply relay emails this comment to the recipient as the
    /// reply itself (the requester or a participant on the request).
    fn recipient_gets_replies_by_email(&self, notification: &DeliverableNotification) -> bool {
        let crate::services::notifications::types::NotificationEntity::Comment {
            id: comment_id,
            ticket_id,
            ..
        } = notification.payload.entity.clone()
        else {
            return false;
        };
        let recipient = notification.payload.recipient_uuid;
        crate::sync::session::run_in_workspace(
            &self.pool,
            "background:notification_email_dedupe",
            notification.payload.workspace_id,
            move |conn| {
                let ticket = crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?;
                let comment = crate::repository::comments::get_comment_by_id(conn, comment_id)?;
                let recipients = crate::services::channels::relay::reply_email_recipients(
                    conn, &ticket, &comment,
                )?;
                Ok::<_, diesel::result::Error>(recipients.contains(&recipient))
            },
        )
        .unwrap_or(false)
    }

    /// The recipient's mail address in the notification's workspace.
    async fn get_recipient_email(
        &self,
        workspace_id: i32,
        recipient_uuid: &Uuid,
    ) -> ChannelResult<String> {
        let mut conn = self
            .pool
            .get()
            .map_err(|e| ChannelError::DatabaseError(e.to_string()))?;

        let email_result =
            crate::repository::addresses::mail_address(&mut conn, workspace_id, *recipient_uuid)
                .map_err(|e| ChannelError::DatabaseError(e.to_string()))?;

        email_result.ok_or_else(|| {
            ChannelError::InvalidRecipient(format!(
                "No mail address in workspace {workspace_id} for user {recipient_uuid}"
            ))
        })
    }

    /// Update rate limit tracking
    async fn update_rate_limit(
        &self,
        user_uuid_val: &Uuid,
        type_id: i32,
        entity_type_val: &str,
        entity_id_val: i32,
    ) -> ChannelResult<()> {
        use crate::schema::notification_rate_limits::dsl::{
            entity_id, entity_type, last_notified_at, notification_rate_limits,
            notification_type_id, user_uuid,
        };

        let mut conn = self
            .pool
            .get()
            .map_err(|e| ChannelError::DatabaseError(e.to_string()))?;

        let now = Utc::now().naive_utc();

        // Use InsertableValue to avoid type complexity
        let new_record = crate::models::NewNotificationRateLimit {
            user_uuid: *user_uuid_val,
            notification_type_id: type_id,
            entity_type: entity_type_val.to_string(),
            entity_id: entity_id_val,
        };

        diesel::insert_into(notification_rate_limits)
            .values(&new_record)
            .on_conflict((user_uuid, notification_type_id, entity_type, entity_id))
            .do_update()
            .set(last_notified_at.eq(now))
            .execute(&mut conn)
            .map_err(|e| ChannelError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// Get notification type ID from code (with shared cache)
    async fn get_notification_type_id(&self, type_code: &str) -> ChannelResult<i32> {
        // Check cache first
        {
            let cache = self.type_id_cache.read().await;
            if let Some(&cached_id) = cache.get(type_code) {
                return Ok(cached_id);
            }
        }

        // Query database
        use crate::schema::notification_types::dsl::{code, id as id_col, notification_types};

        let mut conn = self
            .pool
            .get()
            .map_err(|e| ChannelError::DatabaseError(e.to_string()))?;

        let type_id: i32 = notification_types
            .filter(code.eq(type_code))
            .select(id_col)
            .first(&mut conn)
            .map_err(|e| {
                ChannelError::DatabaseError(format!("Notification type not found: {e}"))
            })?;

        // Update cache
        {
            let mut cache = self.type_id_cache.write().await;
            cache.insert(type_code.to_string(), type_id);
        }

        Ok(type_id)
    }
}

#[async_trait]
impl NotificationDeliveryChannel for EmailChannel {
    fn channel_type(&self) -> NotificationChannel {
        NotificationChannel::Email
    }

    async fn deliver(&self, notification: &DeliverableNotification) -> ChannelResult<()> {
        // A public reply already reaches the requester and the people on the
        // request by email, as the reply itself (services::channels::outbound).
        // Don't send them a second "new comment" email about the same reply.
        if notification.payload.notification_type == NotificationTypeCode::CommentAdded
            && self.recipient_gets_replies_by_email(notification)
        {
            return Ok(());
        }

        // Get recipient email
        let recipient_email = self
            .get_recipient_email(
                notification.payload.workspace_id,
                &notification.payload.recipient_uuid,
            )
            .await?;

        // Load the link base, workspace branding, and recipient locale in one
        // connection. Branding feeds every transactional surface (logo, primary
        // color); the locale picks which message catalogue formats the subject.
        // Pinned to the notification's workspace: the branding read is
        // RLS-isolated site_settings, and delivery runs from a background
        // dispatcher with no request context. Without the pin the read
        // falls back to default branding (or, under the hosted role, sees
        // nothing).
        let workspace_id = notification.payload.workspace_id;
        let recipient_uuid = notification.payload.recipient_uuid;
        let fallback_base = self.base_url.clone();
        // A ticket notification to a requester links in signed in (see below).
        let ticket_id = match &notification.payload.entity {
            crate::services::notifications::types::NotificationEntity::DocumentationPage {
                ..
            }
            | crate::services::notifications::types::NotificationEntity::Asset { .. } => None,
            entity => Some(entity.ticket_id()),
        };
        let is_ack =
            notification.payload.notification_type == NotificationTypeCode::TicketCreatedRequester;
        let is_approval_request =
            notification.payload.notification_type == NotificationTypeCode::ApprovalRequested;
        let (base_url, branding, recipient_locale, requester_link, known_issue) =
            crate::sync::session::run_in_workspace(
                &self.pool,
                "background:notification_email_prep",
                workspace_id,
                move |conn| {
                    // Deep links point to the RECIPIENT's surface. In hosted Model
                    // C an agent views the entity in the agent app (central origin
                    // + slug-in-path); a customer/baseline recipient views it in
                    // the per-tenant portal (`<slug>.<NOSDESK_TENANT_DOMAIN>` or a
                    // custom domain). Self-host has one origin for everyone.
                    let mut requester_link = None;
                    let base_url = match recipient_link_base(
                        conn,
                        workspace_id,
                        recipient_uuid,
                        &fallback_base,
                    ) {
                        Some((base_url, recipient_is_agent)) => {
                            // A requester's link opens the ticket already signed in,
                            // so an email-only requester never meets a sign-in wall.
                            // An approver outside the team gets the approval page
                            // (they may not be able to view the request itself).
                            if !recipient_is_agent {
                                requester_link = ticket_id.and_then(|id| {
                                    if is_approval_request {
                                        crate::utils::portal_ticket_link::approval_url(
                                            conn,
                                            workspace_id,
                                            recipient_uuid,
                                            id,
                                        )
                                    } else {
                                        crate::utils::portal_ticket_link::view_request_url(
                                            conn,
                                            workspace_id,
                                            recipient_uuid,
                                            id,
                                        )
                                    }
                                });
                            }
                            base_url
                        }
                        None => fallback_base.clone(),
                    };
                    let branding = get_email_branding(conn, &base_url, SentFrom::Workspace);
                    let locale = crate::repository::user_locale::resolve_effective_locale(
                        conn,
                        recipient_uuid,
                    );
                    // An acknowledgement mentions a live known-issue notice.
                    let known_issue = is_ack
                        .then(|| crate::handlers::notices::ack_notice_paragraph(conn, &locale))
                        .flatten();
                    Ok((base_url, branding, locale, requester_link, known_issue))
                },
            )
            .map_err(|e| ChannelError::DatabaseError(e.to_string()))?;

        let subject = self.generate_subject(notification, &branding.app_name, &recipient_locale);
        // The same email naming the ticket by number alone, for a recipient
        // outside the team when a stranger may have filed it. Which one goes
        // is decided where it's queued.
        let redacted = ticket_id.filter(|id| *id > 0).map(|id| {
            let mut text = self.redacted_text(notification, &branding.app_name, &recipient_locale);
            if let Some(note) = &known_issue {
                text.body = format!("{}\n\n{note}", text.body);
            }
            (id, text)
        });
        let requester_link_used = requester_link.is_some();
        let entity_url =
            requester_link.unwrap_or_else(|| self.generate_entity_url(notification, &base_url));
        let body_text = match notification.payload.body.as_deref() {
            Some(text) if !text.is_empty() => text.to_string(),
            _ => crate::utils::i18n::tr_with(&recipient_locale, "notif-body-fallback", &[]),
        };
        let body_text = match known_issue {
            Some(note) => format!("{body_text}\n\n{note}"),
            None => body_text,
        };
        let title = notification.payload.title.clone();
        // An acknowledgement of the recipient's own request has no other actor.
        let actor_name = if notification.payload.actor.uuid == notification.payload.recipient_uuid {
            String::new()
        } else {
            notification.payload.actor.name.clone()
        };
        // A resolved request asks "is it fixed?". The answers ride the signed
        // portal link (never the agent app), and the page records them.
        let feedback = (notification.payload.is_resolving()
            && requester_link_used
            && entity_url.contains("/api/portal/auth/ticket?"))
        .then(|| crate::utils::email::FeedbackLinks {
            fixed: format!("{entity_url}&answer=fixed"),
            not_fixed: format!("{entity_url}&answer=not_fixed"),
        });
        // A requester's link opens their request signed in; say so on the button.
        let cta_label = if is_approval_request {
            Some(crate::utils::i18n::tr(
                &recipient_locale,
                "notif-approval-review",
            ))
        } else {
            requester_link_used
                .then(|| crate::utils::i18n::tr(&recipient_locale, "reply-email-view-request"))
        };

        // Get notification type ID for rate limit tracking
        let type_id = self
            .get_notification_type_id(notification.payload.notification_type.as_str())
            .await?;

        // Enqueue rather than fire-and-forget. The outbound worker
        // retries with backoff if SMTP burps, honours the suppression
        // list, and respects the circuit breaker. The idempotency
        // key combines the notification uuid with the recipient so
        // retries of the same logical event don't deliver twice but
        // multi-recipient fanout still produces one row per
        // watcher.
        let event_id = notification.uuid.to_string();
        let recipient_uuid_str = notification.payload.recipient_uuid.to_string();
        // Enqueue pinned to the notification's workspace: outbound_emails is
        // workspace-isolated with a workspace_id default from app.workspace_id,
        // so an unpinned insert writes NULL and is rejected.
        let enqueue = crate::sync::session::run_in_workspace(
            &self.pool,
            "background:notification_email_enqueue",
            notification.payload.workspace_id,
            |conn| {
                crate::services::transactional_email::enqueue_notification(
                    conn,
                    self.email_service.as_ref(),
                    &branding,
                    &recipient_email,
                    crate::services::transactional_email::NotificationText {
                        subject: subject.clone(),
                        title: title.clone(),
                        body: body_text.clone(),
                        actor_name: actor_name.clone(),
                    },
                    redacted.clone(),
                    &entity_url,
                    cta_label.as_deref(),
                    feedback.as_ref(),
                    &event_id,
                    &recipient_uuid_str,
                    &recipient_locale,
                )
            },
        );
        // A requester watching the portal live sees the update there: hold the
        // email a few minutes and drop it if they look. Only requester mail
        // (staff get the in-app notification anyway), and never an approval:
        // the request itself doesn't show a decision, and an approver shouldn't
        // wait on one.
        let holdable =
            held_for_live_viewer(requester_link_used, notification.payload.notification_type);
        if let (true, Ok(row)) = (holdable, &enqueue) {
            let watcher = notification.payload.recipient_uuid;
            let ticket_id = notification.payload.entity.ticket_id();
            if ticket_id > 0
                && crate::services::connection_registry::global()
                    .is_connected((watcher, notification.payload.workspace_id))
            {
                let id = row.id;
                let _ = crate::sync::session::run_in_workspace(
                    &self.pool,
                    "background:notification_email_hold",
                    notification.payload.workspace_id,
                    move |conn| {
                        crate::repository::outbound_emails::hold_for_live_viewer(
                            conn, id, watcher, ticket_id,
                        )
                    },
                );
            }
        }
        match enqueue {
            Ok(row) => tracing::debug!(
                queue_id = row.id,
                notification_uuid = %notification.uuid,
                recipient = %recipient_email,
                "Notification email enqueued"
            ),
            Err(e) => tracing::error!(
                notification_uuid = %notification.uuid,
                recipient = %recipient_email,
                error = ?e,
                "Failed to enqueue notification email"
            ),
        }

        // Update rate limit tracking
        self.update_rate_limit(
            &notification.payload.recipient_uuid,
            type_id,
            notification.payload.entity.entity_type(),
            notification.payload.entity.entity_id(),
        )
        .await?;

        Ok(())
    }

    fn is_available(&self) -> bool {
        // Email channel is always available if we have an email service
        true
    }

    async fn check_rate_limit(
        &self,
        user_uuid_val: &Uuid,
        notification_type: &str,
        entity_type_val: &str,
        entity_id_val: i32,
    ) -> bool {
        use crate::schema::notification_rate_limits::dsl::{
            entity_id, entity_type, id as rate_limit_id, last_notified_at,
            notification_rate_limits, notification_type_id, user_uuid,
        };
        if !throttled(notification_type) {
            return true;
        }

        // Get notification type ID from shared cache
        let type_id: i32 = match self.get_notification_type_id(notification_type).await {
            Ok(id) => id,
            Err(_) => return true, // Don't rate limit on errors
        };

        let mut conn = match self.pool.get() {
            Ok(c) => c,
            Err(_) => return true, // Don't rate limit on DB errors
        };

        // Check if we've sent an email for this entity recently
        let cutoff = Utc::now().naive_utc() - chrono::Duration::seconds(RATE_LIMIT_SECONDS);

        let recent: Option<i32> = notification_rate_limits
            .filter(user_uuid.eq(user_uuid_val))
            .filter(notification_type_id.eq(type_id))
            .filter(entity_type.eq(entity_type_val))
            .filter(entity_id.eq(entity_id_val))
            .filter(last_notified_at.gt(cutoff))
            .select(rate_limit_id)
            .first(&mut conn)
            .optional()
            .unwrap_or(None);

        // Return true if NOT rate limited (no recent notification found)
        recent.is_none()
    }
}

/// The number of the ticket a notification is about, its id on a payload
/// queued before tickets had numbers, 0 with no ticket.
fn ticket_number(notification: &DeliverableNotification) -> i32 {
    let entity = &notification.payload.entity;
    entity.ticket_number().unwrap_or_else(|| entity.ticket_id())
}

/// Base URL for links in `workspace_id`'s email to `recipient`, chosen by the
/// recipient's surface (see [`notification_link_base`]), and whether they work
/// tickets. `None` when the workspace can't be read.
pub(crate) fn recipient_link_base(
    conn: &mut crate::db::DbConnection,
    workspace_id: i32,
    recipient: Uuid,
    fallback_base: &str,
) -> Option<(String, bool)> {
    let ws = crate::repository::workspaces::find_by_id(conn, workspace_id).ok()??;
    let recipient_is_agent = crate::repository::users::find_active_by_uuid(&recipient, conn)
        .map(|u| {
            crate::repository::user_helpers::user_can_handle_tickets_in(conn, workspace_id, &u)
        })
        .unwrap_or(false);
    let base = notification_link_base(
        crate::middleware::workspace_context::selection_resolution_enabled(),
        recipient_is_agent,
        &ws.slug,
        crate::utils::tenant_origin::workspace_origin(&ws).as_deref(),
        fallback_base,
    );
    Some((base, recipient_is_agent))
}

/// Base URL for a notification deep link, chosen by the recipient's surface.
///
/// In hosted Model C the agent app and the customer portal are different
/// origins: an AGENT recipient views the entity in the agent app (the central
/// `agent_origin` with the workspace slug in the path), a customer/baseline
/// recipient in the per-tenant `portal_origin`. Outside selection mode
/// (self-host) there is a single origin for everyone, so role doesn't matter.
fn notification_link_base(
    selection_enabled: bool,
    recipient_is_agent: bool,
    slug: &str,
    portal_origin: Option<&str>,
    agent_origin: &str,
) -> String {
    if selection_enabled && recipient_is_agent {
        format!("{}/{}", agent_origin.trim_end_matches('/'), slug)
    } else {
        portal_origin
            .map(str::to_owned)
            .unwrap_or_else(|| agent_origin.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{held_for_live_viewer, notification_link_base, throttled, NotificationTypeCode};

    #[test]
    fn requester_updates_are_never_throttled() {
        assert!(!throttled("ticket_status_changed"));
        assert!(!throttled("ticket_created_requester"));
    }

    #[test]
    fn only_requester_mail_waits_for_a_live_viewer_and_never_an_approval() {
        use NotificationTypeCode as T;
        assert!(held_for_live_viewer(true, T::CommentAdded));
        assert!(
            !held_for_live_viewer(false, T::CommentAdded),
            "staff mail isn't held"
        );
        assert!(!held_for_live_viewer(true, T::ApprovalDecided));
        assert!(!held_for_live_viewer(true, T::ApprovalRequested));
        assert!(throttled("comment_added"));
        assert!(throttled("ticket_assigned"));
    }

    #[test]
    fn routes_notification_links_by_recipient_surface() {
        let portal = Some("https://acme.nosdesk.au");
        let agent = "https://app.nosdesk.com";

        // Hosted, agent recipient -> agent app, slug in the path.
        assert_eq!(
            notification_link_base(true, true, "acme", portal, agent),
            "https://app.nosdesk.com/acme"
        );
        // Hosted, customer recipient -> the per-tenant portal origin.
        assert_eq!(
            notification_link_base(true, false, "acme", portal, agent),
            "https://acme.nosdesk.au"
        );
        // Self-host (no selection): single origin, regardless of role.
        assert_eq!(
            notification_link_base(false, true, "default", None, "https://help.example.com"),
            "https://help.example.com"
        );
        assert_eq!(
            notification_link_base(false, false, "default", None, "https://help.example.com"),
            "https://help.example.com"
        );
    }
}
