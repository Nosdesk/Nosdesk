//! Notification type definitions
//!
//! Core types for the notification system including notification types,
//! delivery channels, and payload structures.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::sync::ActorKind;

/// Notification type codes - matches database notification_types.code
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationTypeCode {
    TicketAssigned,
    TicketStatusChanged,
    CommentAdded,
    Mentioned,
    /// A ticket the recipient is assigned to was mentioned in a comment on
    /// another ticket. Information, not a request for action: in-app +
    /// email by default, never push.
    TicketReferenced,
    TicketCreatedRequester,
    DocPageUpdated,
    AssetLowStock,
    SlaBreached,
    LoanDueSoon,
    LoanOverdue,
    /// A request waits for the recipient's approval.
    ApprovalRequested,
    /// The recipient's request was approved, declined or skipped.
    ApprovalDecided,
    /// A new request waits for triage (`services::triage`): for the
    /// workspace's staff.
    TicketAwaitingTriage,
}

impl NotificationTypeCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TicketAssigned => "ticket_assigned",
            Self::TicketStatusChanged => "ticket_status_changed",
            Self::CommentAdded => "comment_added",
            Self::Mentioned => "mentioned",
            Self::TicketReferenced => "ticket_referenced",
            Self::TicketCreatedRequester => "ticket_created_requester",
            Self::DocPageUpdated => "doc_page_updated",
            Self::AssetLowStock => "asset_low_stock",
            Self::SlaBreached => "sla_breached",
            Self::LoanDueSoon => "loan_due_soon",
            Self::LoanOverdue => "loan_overdue",
            Self::ApprovalRequested => "approval_requested",
            Self::ApprovalDecided => "approval_decided",
            Self::TicketAwaitingTriage => "ticket_awaiting_triage",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "ticket_assigned" => Some(Self::TicketAssigned),
            "ticket_status_changed" => Some(Self::TicketStatusChanged),
            "comment_added" => Some(Self::CommentAdded),
            "mentioned" => Some(Self::Mentioned),
            "ticket_referenced" => Some(Self::TicketReferenced),
            "ticket_created_requester" => Some(Self::TicketCreatedRequester),
            "doc_page_updated" => Some(Self::DocPageUpdated),
            "asset_low_stock" => Some(Self::AssetLowStock),
            "sla_breached" => Some(Self::SlaBreached),
            "loan_due_soon" => Some(Self::LoanDueSoon),
            "loan_overdue" => Some(Self::LoanOverdue),
            "approval_requested" => Some(Self::ApprovalRequested),
            "approval_decided" => Some(Self::ApprovalDecided),
            "ticket_awaiting_triage" => Some(Self::TicketAwaitingTriage),
            _ => None,
        }
    }

    /// Get human-readable title for this notification type
    pub fn title(&self) -> &'static str {
        match self {
            Self::TicketAssigned => "Assigned to Ticket",
            Self::TicketStatusChanged => "Ticket Status Changed",
            Self::CommentAdded => "New Comment",
            Self::Mentioned => "Mentioned",
            Self::TicketReferenced => "Ticket Mentioned",
            Self::TicketCreatedRequester => "Ticket Created",
            Self::DocPageUpdated => "Documentation Page Updated",
            Self::AssetLowStock => "Low Stock Alert",
            Self::SlaBreached => "SLA Breached",
            Self::LoanDueSoon => "Loan Due Soon",
            Self::LoanOverdue => "Loan Overdue",
            Self::ApprovalRequested => "Approval Requested",
            Self::ApprovalDecided => "Approval Decided",
            Self::TicketAwaitingTriage => "New Request",
        }
    }

    /// Short "who did what" line for a context-enriched push body — combined with
    /// the entity's `context_title()` it reads e.g. "Alice mentioned you" under
    /// the ticket subject. Never includes message content. A non-human actor
    /// (`system` / `plugin`) or an empty name collapses to an actor-less phrase.
    pub fn push_body(&self, actor: &NotificationActor) -> String {
        let who = match actor.kind {
            ActorKind::User if !actor.name.trim().is_empty() => Some(actor.name.trim()),
            _ => None,
        };
        match self {
            Self::TicketAssigned => match who {
                Some(a) => format!("Assigned to you by {a}"),
                None => "Assigned to you".to_string(),
            },
            Self::CommentAdded => match who {
                Some(a) => format!("{a} commented"),
                None => "New comment".to_string(),
            },
            Self::Mentioned => match who {
                Some(a) => format!("{a} mentioned you"),
                None => "You were mentioned".to_string(),
            },
            Self::TicketReferenced => match who {
                Some(a) => format!("{a} mentioned your ticket"),
                None => "Your ticket was mentioned".to_string(),
            },
            Self::TicketStatusChanged => match who {
                Some(a) => format!("Status changed by {a}"),
                None => "Status changed".to_string(),
            },
            Self::TicketCreatedRequester => "Ticket created".to_string(),
            Self::DocPageUpdated => match who {
                Some(a) => format!("Updated by {a}"),
                None => "Page updated".to_string(),
            },
            Self::AssetLowStock => "Low stock".to_string(),
            Self::SlaBreached => "SLA target missed".to_string(),
            Self::LoanDueSoon => "Due back soon".to_string(),
            Self::LoanOverdue => "Overdue".to_string(),
            Self::ApprovalRequested => "Waiting for your approval".to_string(),
            Self::ApprovalDecided => "Approval decided".to_string(),
            Self::TicketAwaitingTriage => "New request".to_string(),
        }
    }
}

/// Delivery channel types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationChannel {
    InApp,
    Email,
    /// Mobile/web push (APNs/FCM). Delivered by `channels::push::PushChannel`
    /// when a push sender is configured; inert (is_available = false) until then.
    Push,
}

impl NotificationChannel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InApp => "in_app",
            Self::Email => "email",
            Self::Push => "push",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "in_app" => Some(Self::InApp),
            "email" => Some(Self::Email),
            "push" => Some(Self::Push),
            _ => None,
        }
    }

    /// Whether `digest` is a meaningful frequency for this channel. `digest`
    /// batches into a periodic summary — only the email channel consumes it;
    /// in_app is a real-time stream and push is instant-or-nothing, so those
    /// coerce a `digest` preference to `off` (the UI shouldn't offer it).
    pub fn supports_digest(&self) -> bool {
        matches!(self, Self::Email)
    }

    /// Whether `quiet` (deliver-but-don't-interrupt) is meaningful. Only in-app
    /// has an inbox that can hold a notification without interrupting; email and
    /// push are deliver-or-not, so they coerce a `quiet` preference to `instant`.
    pub fn supports_quiet(&self) -> bool {
        matches!(self, Self::InApp)
    }
}

/// Per-(user, type, channel) delivery frequency — replaces the binary
/// `enabled` toggle (migration 2026-07-15). Stored as a nullable `frequency`
/// column; a NULL row is read as the legacy boolean (`enabled ? Instant : Off`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationFrequency {
    /// Deliver immediately on this channel (in-app: toast + desktop interrupt).
    Instant,
    /// Deliver to the in-app inbox (bell + unseen badge) WITHOUT interrupting —
    /// no toast / desktop popup. In-app only (see `supports_quiet`); other
    /// channels coerce it to `Instant`.
    Quiet,
    /// Batch into a periodic summary (email only — see `supports_digest`).
    Digest,
    /// Never deliver on this channel.
    Off,
}

impl NotificationFrequency {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Instant => "instant",
            Self::Quiet => "quiet",
            Self::Digest => "digest",
            Self::Off => "off",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "instant" => Some(Self::Instant),
            "quiet" => Some(Self::Quiet),
            "digest" => Some(Self::Digest),
            "off" => Some(Self::Off),
            _ => None,
        }
    }

    /// Interpret a stored row: the `frequency` column if present, else the
    /// legacy `enabled` boolean (`true → Instant`, `false → Off`). This is the
    /// coalesce that lets the expand migration skip a backfill.
    pub fn from_row(frequency: Option<&str>, enabled: bool) -> Self {
        frequency.and_then(Self::from_str).unwrap_or(if enabled {
            Self::Instant
        } else {
            Self::Off
        })
    }

    /// The legacy `enabled` boolean to dual-write for this frequency, so an old
    /// instance mid-rollout still gates correctly (`Off → false`, else `true`).
    pub fn to_enabled(&self) -> bool {
        !matches!(self, Self::Off)
    }
}

/// Entity types that can be notification sources
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NotificationEntity {
    Ticket {
        id: i32,
        /// The number people know the ticket by. Absent on payloads queued
        /// before tickets had numbers.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        number: Option<i32>,
        title: String,
    },
    Comment {
        id: i32,
        ticket_id: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ticket_number: Option<i32>,
        ticket_title: String,
    },
    DocumentationPage {
        id: i32,
        title: String,
        slug: String,
    },
    /// Stock-tracked asset. The notification metadata carries
    /// the on-hand quantity at fire time, the configured
    /// threshold, and the unit so the in-app drop and the email
    /// can render a complete sentence without re-fetching.
    Asset { id: i32, name: String },
}

impl NotificationEntity {
    pub fn entity_type(&self) -> &'static str {
        match self {
            Self::Ticket { .. } => "ticket",
            Self::Comment { .. } => "comment",
            Self::DocumentationPage { .. } => "documentation_page",
            Self::Asset { .. } => "asset",
        }
    }

    pub fn entity_id(&self) -> i32 {
        match self {
            Self::Ticket { id, .. } => *id,
            Self::Comment { id, .. } => *id,
            Self::DocumentationPage { id, .. } => *id,
            Self::Asset { id, .. } => *id,
        }
    }

    /// Get the ticket ID (for navigation). Returns 0 for
    /// entities that aren't ticket-shaped; the frontend treats
    /// 0 as "no ticket link" and falls back to the entity's
    /// own detail route.
    pub fn ticket_id(&self) -> i32 {
        match self {
            Self::Ticket { id, .. } => *id,
            Self::Comment { ticket_id, .. } => *ticket_id,
            Self::DocumentationPage { .. } => 0,
            Self::Asset { .. } => 0,
        }
    }

    /// The ticket's number, for links people follow. `None` with no ticket,
    /// and on a payload queued before tickets had numbers: its id is not a
    /// number, so the link goes by id instead (see [`Self::ticket_route`]).
    pub fn ticket_number(&self) -> Option<i32> {
        match self {
            Self::Ticket { number, .. } => *number,
            Self::Comment { ticket_number, .. } => *ticket_number,
            Self::DocumentationPage { .. } => None,
            Self::Asset { .. } => None,
        }
    }

    /// The ticket's route: by number, or by id on a payload queued before
    /// tickets had numbers. `None` with no ticket.
    pub fn ticket_route(&self) -> Option<String> {
        match self {
            Self::Ticket { .. } | Self::Comment { .. } => Some(
                crate::utils::ticket_link::ticket_route_for(self.ticket_id(), self.ticket_number()),
            ),
            Self::DocumentationPage { .. } | Self::Asset { .. } => None,
        }
    }

    /// The human "what this is about" title for a context-enriched push: the
    /// ticket subject / page title / asset name. This is context, NEVER the
    /// message content itself (e.g. a comment's text), so an enriched push
    /// exposes only the subject line + who acted — the same information already
    /// present in the notification email.
    pub fn context_title(&self) -> String {
        match self {
            Self::Ticket { title, .. } => title.clone(),
            Self::Comment { ticket_title, .. } => ticket_title.clone(),
            Self::DocumentationPage { title, .. } => title.clone(),
            Self::Asset { name, .. } => name.clone(),
        }
    }
}

/// Actor who triggered the notification. A person is kept by key on the
/// notification row and in its history; their name and photo here are for
/// the deliveries made now, and readers fill them in as they are now
/// (`sync::user_rows`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationActor {
    pub uuid: Uuid,
    pub name: String,
    pub avatar_thumb: Option<String>,
    /// Origin of the trigger: a human `user`, or a non-human `system`
    /// (scheduled jobs, rule automations) / `plugin`. Drives actor-less
    /// phrasing in push bodies and the per-user "humans only" interrupt
    /// filter. `#[serde(default)]` reads a pre-`kind` payload as `User`.
    #[serde(default)]
    pub kind: ActorKind,
}

impl NotificationActor {
    /// The person behind it, if a person acted.
    pub fn person(&self) -> Option<Uuid> {
        (self.kind == ActorKind::User && !self.uuid.is_nil()).then_some(self.uuid)
    }

    /// The name shown for an actor that isn't a person.
    pub fn non_person_name(kind: ActorKind) -> &'static str {
        match kind {
            ActorKind::Plugin => "Plugin",
            ActorKind::Operator => "Nosdesk support",
            ActorKind::System | ActorKind::User => "System",
        }
    }
}

/// Core notification data structure - input to NotificationService
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPayload {
    pub notification_type: NotificationTypeCode,
    pub recipient_uuid: Uuid,
    pub actor: NotificationActor,
    pub entity: NotificationEntity,
    /// The workspace this notification belongs to: the workspace of the
    /// entity it's about (the ticket/doc/asset), NOT the recipient's
    /// "primary" workspace — a recipient may belong to several. Required so
    /// `persist_notification` can pin `app.workspace_id` for the RLS-scoped
    /// insert + sync emit without a resolve query, and so the row lands in
    /// the workspace the entity actually lives in.
    pub workspace_id: i32,
    pub title: String,
    /// The body as mail and push deliver it, naming people as they are when
    /// it is made. Deliveries keep it until the retention prune.
    pub body: Option<String>,
    /// The body as the notification row and its history keep it, when that
    /// differs from `body`: no one named, a mention as its person's key
    /// (`mentions::keyed_preview`). Readers name them as they are now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored_body: Option<String>,
    #[serde(default)]
    pub metadata: serde_json::Value,
    #[serde(default = "Utc::now")]
    pub created_at: DateTime<Utc>,
    /// The `sync_actions` row this was derived from. Makes the persist
    /// idempotent per (event, recipient, type); handler-raised payloads
    /// leave it unset.
    #[serde(default)]
    pub source_sync_id: Option<i64>,
}

impl NotificationPayload {
    pub fn new(
        notification_type: NotificationTypeCode,
        recipient_uuid: Uuid,
        actor: NotificationActor,
        entity: NotificationEntity,
        workspace_id: i32,
    ) -> Self {
        let title = notification_type.title().to_string();
        Self {
            notification_type,
            recipient_uuid,
            actor,
            entity,
            workspace_id,
            title,
            body: None,
            stored_body: None,
            metadata: serde_json::json!({}),
            created_at: Utc::now(),
            source_sync_id: None,
        }
    }

    pub fn from_sync_action(mut self, sync_id: i64) -> Self {
        self.source_sync_id = Some(sync_id);
        self
    }

    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// What the notification row and its history keep in place of the body
    /// (see [`Self::stored_body`]).
    pub fn with_stored_body(mut self, body: impl Into<String>) -> Self {
        self.stored_body = Some(body.into());
        self
    }

    /// The body the notification row and its history keep.
    pub fn body_to_store(&self) -> Option<String> {
        self.stored_body.clone().or_else(|| self.body.clone())
    }

    /// Replace the type's generic title, for a notification addressed to a
    /// requester rather than staff.
    /// Mark a requester status update as resolving the request, so the email
    /// asks whether it's fixed.
    pub fn resolving(mut self) -> Self {
        self.metadata["resolved"] = serde_json::Value::Bool(true);
        self
    }

    /// Whether [`Self::resolving`] was applied.
    pub fn is_resolving(&self) -> bool {
        self.metadata
            .get("resolved")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// The body for an email that may not name the ticket's own text (see
    /// `services::ticket_mail_redaction`). Without one, such an email says
    /// only that the request was updated.
    pub fn with_redacted_body(mut self, body: impl Into<String>) -> Self {
        self.metadata["redacted_body"] = serde_json::Value::String(body.into());
        self
    }

    /// See [`Self::with_redacted_body`].
    pub fn redacted_body(&self) -> Option<&str> {
        self.metadata.get("redacted_body").and_then(|v| v.as_str())
    }
}

/// Notification ready for delivery (after preference checks)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliverableNotification {
    pub id: Option<i32>,
    pub uuid: Uuid,
    pub payload: NotificationPayload,
    pub channels: Vec<NotificationChannel>,
}

/// SSE notification event sent to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationEvent {
    pub id: Uuid,
    pub notification_type: String,
    pub title: String,
    pub body: Option<String>,
    pub entity_type: String,
    pub entity_id: i32,
    pub ticket_id: i32,
    /// `None` on a notification queued before tickets had numbers: the app
    /// then routes by `ticket_id`.
    pub ticket_number: Option<i32>,
    pub actor: NotificationActor,
    #[serde(default)]
    pub metadata: serde_json::Value,
    pub timestamp: DateTime<Utc>,
    /// Whether the client should INTERRUPT (toast + desktop) for this event, vs
    /// let it land quietly in the bell. Reflects the recipient's RESOLVED in-app
    /// frequency (`instant` → true, `quiet` → false). Defaults to `true` on the
    /// legacy `From` path (which lacks the resolved frequency).
    #[serde(default = "default_true")]
    pub interrupts: bool,
}

fn default_true() -> bool {
    true
}

impl From<&DeliverableNotification> for NotificationEvent {
    fn from(notification: &DeliverableNotification) -> Self {
        Self {
            id: notification.uuid,
            notification_type: notification.payload.notification_type.as_str().to_string(),
            title: notification.payload.title.clone(),
            body: notification.payload.body.clone(),
            entity_type: notification.payload.entity.entity_type().to_string(),
            entity_id: notification.payload.entity.entity_id(),
            ticket_id: notification.payload.entity.ticket_id(),
            ticket_number: notification.payload.entity.ticket_number(),
            actor: notification.payload.actor.clone(),
            metadata: notification.payload.metadata.clone(),
            timestamp: notification.payload.created_at,
            interrupts: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequency_roundtrip_and_enabled_mapping() {
        for f in [
            NotificationFrequency::Instant,
            NotificationFrequency::Digest,
            NotificationFrequency::Off,
        ] {
            assert_eq!(NotificationFrequency::from_str(f.as_str()), Some(f));
        }
        assert!(NotificationFrequency::Instant.to_enabled());
        assert!(NotificationFrequency::Digest.to_enabled());
        assert!(!NotificationFrequency::Off.to_enabled());
        assert_eq!(NotificationFrequency::from_str("bogus"), None);
    }

    #[test]
    fn frequency_from_row_coalesces_column_then_legacy_bool() {
        // Explicit frequency column wins.
        assert_eq!(
            NotificationFrequency::from_row(Some("digest"), false),
            NotificationFrequency::Digest
        );
        // NULL column → derive from the legacy enabled bool.
        assert_eq!(
            NotificationFrequency::from_row(None, true),
            NotificationFrequency::Instant
        );
        assert_eq!(
            NotificationFrequency::from_row(None, false),
            NotificationFrequency::Off
        );
        // Garbage column value → also falls back to the bool (defensive).
        assert_eq!(
            NotificationFrequency::from_row(Some("weird"), true),
            NotificationFrequency::Instant
        );
    }

    #[test]
    fn only_email_supports_digest() {
        assert!(NotificationChannel::Email.supports_digest());
        assert!(!NotificationChannel::InApp.supports_digest());
        assert!(!NotificationChannel::Push.supports_digest());
    }

    #[test]
    fn push_channel_roundtrips() {
        assert_eq!(
            NotificationChannel::from_str("push"),
            Some(NotificationChannel::Push)
        );
        assert_eq!(NotificationChannel::Push.as_str(), "push");
    }

    #[test]
    fn notification_type_code_roundtrip() {
        let variants = [
            NotificationTypeCode::TicketAssigned,
            NotificationTypeCode::TicketStatusChanged,
            NotificationTypeCode::CommentAdded,
            NotificationTypeCode::Mentioned,
            NotificationTypeCode::TicketCreatedRequester,
            NotificationTypeCode::DocPageUpdated,
        ];
        for variant in &variants {
            let s = variant.as_str();
            let parsed = NotificationTypeCode::from_str(s).unwrap();
            assert_eq!(*variant, parsed);
        }
    }

    #[test]
    fn notification_type_code_unknown_returns_none() {
        assert!(NotificationTypeCode::from_str("unknown").is_none());
        assert!(NotificationTypeCode::from_str("").is_none());
    }

    #[test]
    fn notification_type_titles() {
        let variants = [
            NotificationTypeCode::TicketAssigned,
            NotificationTypeCode::TicketStatusChanged,
            NotificationTypeCode::CommentAdded,
            NotificationTypeCode::Mentioned,
            NotificationTypeCode::TicketCreatedRequester,
            NotificationTypeCode::DocPageUpdated,
        ];
        for variant in &variants {
            assert!(!variant.title().is_empty(), "{:?} has empty title", variant);
        }
    }

    #[test]
    fn notification_channel_roundtrip() {
        let channels = [NotificationChannel::InApp, NotificationChannel::Email];
        for ch in &channels {
            let s = ch.as_str();
            let parsed = NotificationChannel::from_str(s).unwrap();
            assert_eq!(*ch, parsed);
        }
    }

    #[test]
    fn notification_entity_ticket_methods() {
        let entity = NotificationEntity::Ticket {
            id: 42,
            number: Some(7),
            title: "Test".to_string(),
        };
        assert_eq!(entity.entity_type(), "ticket");
        assert_eq!(entity.entity_id(), 42);
        assert_eq!(entity.ticket_id(), 42);
        assert_eq!(entity.ticket_number(), Some(7));
        assert_eq!(entity.ticket_route().as_deref(), Some("/tickets/7"));
    }

    #[test]
    fn a_payload_queued_before_numbers_links_by_id() {
        let entity: NotificationEntity =
            serde_json::from_value(serde_json::json!({ "type": "ticket", "id": 42, "title": "T" }))
                .expect("deserialize");
        assert_eq!(entity.ticket_number(), None);
        assert_eq!(entity.ticket_route().as_deref(), Some("/tickets/id/42"));
        let entity: NotificationEntity = serde_json::from_value(serde_json::json!({
            "type": "comment", "id": 10, "ticket_id": 42, "ticket_title": "T"
        }))
        .expect("deserialize");
        assert_eq!(entity.ticket_number(), None);
        assert_eq!(entity.ticket_route().as_deref(), Some("/tickets/id/42"));
    }

    #[test]
    fn notification_entity_comment_methods() {
        let entity = NotificationEntity::Comment {
            id: 10,
            ticket_id: 42,
            ticket_number: Some(7),
            ticket_title: "Test".to_string(),
        };
        assert_eq!(entity.entity_type(), "comment");
        assert_eq!(entity.entity_id(), 10);
        assert_eq!(entity.ticket_id(), 42);
    }

    #[test]
    fn notification_payload_builder() {
        let actor = NotificationActor {
            uuid: Uuid::new_v4(),
            name: "Actor".to_string(),
            avatar_thumb: None,
            kind: ActorKind::User,
        };
        let entity = NotificationEntity::Ticket {
            id: 1,
            number: None,
            title: "T".to_string(),
        };
        let payload = NotificationPayload::new(
            NotificationTypeCode::TicketAssigned,
            Uuid::new_v4(),
            actor,
            entity,
            1,
        );
        // Defaults
        assert!(payload.body.is_none());
        assert_eq!(payload.metadata, serde_json::json!({}));
        assert_eq!(payload.title, "Assigned to Ticket");

        // Builder methods
        let payload = payload.with_body("body text");
        assert_eq!(payload.body.as_deref(), Some("body text"));
    }

    #[test]
    fn deliverable_to_event_conversion() {
        let actor = NotificationActor {
            uuid: Uuid::new_v4(),
            name: "Actor".to_string(),
            avatar_thumb: None,
            kind: ActorKind::User,
        };
        let entity = NotificationEntity::Comment {
            id: 5,
            ticket_id: 10,
            ticket_number: Some(3),
            ticket_title: "Ticket".to_string(),
        };
        let notif_uuid = Uuid::new_v4();
        let deliverable = DeliverableNotification {
            id: Some(1),
            uuid: notif_uuid,
            payload: NotificationPayload::new(
                NotificationTypeCode::CommentAdded,
                Uuid::new_v4(),
                actor,
                entity,
                1,
            )
            .with_body("hello"),
            channels: vec![NotificationChannel::InApp],
        };

        let event = NotificationEvent::from(&deliverable);
        assert_eq!(event.id, notif_uuid);
        assert_eq!(event.notification_type, "comment_added");
        assert_eq!(event.entity_type, "comment");
        assert_eq!(event.entity_id, 5);
        assert_eq!(event.ticket_id, 10);
        assert_eq!(event.body.as_deref(), Some("hello"));
    }

    #[test]
    fn push_body_names_human_actor_but_omits_non_human() {
        let human = NotificationActor {
            uuid: Uuid::new_v4(),
            name: "Alice".to_string(),
            avatar_thumb: None,
            kind: ActorKind::User,
        };
        let system = NotificationActor {
            uuid: Uuid::nil(),
            name: "System".to_string(),
            avatar_thumb: None,
            kind: ActorKind::System,
        };
        // A human actor is named in the "who did what" phrase.
        assert_eq!(
            NotificationTypeCode::Mentioned.push_body(&human),
            "Alice mentioned you"
        );
        // A non-human actor collapses to the actor-less phrase — driven by
        // `kind`, not by the actor's name string.
        assert_eq!(
            NotificationTypeCode::Mentioned.push_body(&system),
            "You were mentioned"
        );
        // A user actor with a blank name also collapses.
        let nameless = NotificationActor {
            uuid: Uuid::new_v4(),
            name: "  ".to_string(),
            avatar_thumb: None,
            kind: ActorKind::User,
        };
        assert_eq!(
            NotificationTypeCode::TicketAssigned.push_body(&nameless),
            "Assigned to you"
        );
    }
}
