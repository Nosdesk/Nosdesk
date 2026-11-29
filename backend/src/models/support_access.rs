//! Rows and API shapes for Nosdesk support's access to a workspace
//! (docs/plans/support-access.md). Operator projections: ids, enums,
//! numbers and masked addresses, never customer free text.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::Serialize;
use uuid::Uuid;

use crate::models::{TicketPriority, WorkflowStateCategory};

/// One row of the customer-visible support access log.
#[derive(Debug, Clone, Queryable, Selectable, Serialize)]
#[diesel(table_name = crate::schema::support_access_log)]
pub struct SupportAccessLogEntry {
    /// The row's number in its workspace, from 1. The global `id` stays in
    /// the product.
    pub seq: i64,
    pub at: DateTime<Utc>,
    pub grant_id: Uuid,
    pub session_id: Option<Uuid>,
    pub origin: String,
    pub operator_label: String,
    pub channel: String,
    pub class: String,
    pub tool: String,
    pub target_kind: String,
    pub target_id: Option<String>,
    pub page_size: Option<i32>,
    pub text_included: bool,
    pub reason: String,
}

/// The row the support gate writes before a support handler runs.
/// `workspace_id` comes from the pinned workspace's column default.
#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = crate::schema::support_access_log)]
pub struct NewSupportAccessLogEntry {
    pub grant_id: Uuid,
    pub session_id: Option<Uuid>,
    pub origin: String,
    pub cp_operator_id: Uuid,
    pub operator_label: String,
    pub channel: String,
    pub class: String,
    pub tool: String,
    pub target_kind: String,
    pub target_id: Option<String>,
    pub page_size: Option<i32>,
    pub text_included: bool,
    pub reason: String,
    pub cp_request_id: Uuid,
}

/// A ticket as support sees it: metadata only, no title or text.
#[derive(Debug, Clone, Queryable, Serialize)]
pub struct SupportTicketRow {
    pub number: i32,
    pub state_category: WorkflowStateCategory,
    pub priority: TicketPriority,
    pub assignee_uuid: Option<Uuid>,
    pub requester_uuid: Option<Uuid>,
    pub submitted_via: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub spam_suspected: bool,
}

/// A member as support sees it: a masked address, no name.
#[derive(Debug, Clone, Serialize)]
pub struct SupportPersonRow {
    pub user_uuid: Uuid,
    pub role: String,
    pub email_masked: Option<String>,
    pub invited_at: DateTime<Utc>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub removed_at: Option<DateTime<Utc>>,
}

/// One channel in the setup view: its id, kind and state, no name.
#[derive(Debug, Clone, Serialize)]
pub struct SupportChannelRow {
    pub id: i32,
    pub kind: String,
    pub enabled: bool,
    /// When the channel last checked for mail (IMAP poll, Graph sync); NULL
    /// for push channels that never poll.
    pub last_polled_at: Option<DateTime<Utc>>,
    /// When the channel last brought in an inbound message.
    pub last_received_at: Option<DateTime<Utc>>,
}

/// How many of a kind of channel are on and off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ChannelCounts {
    pub enabled: i64,
    pub disabled: i64,
}

/// A workspace's setup in counts and enums, for the operator's aggregate
/// view. No ids and no times: those need a grant (`support/channels`).
#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceSetup {
    /// Current members by role.
    pub members_by_role: std::collections::BTreeMap<String, i64>,
    /// Members since removed, of any role.
    pub removed_members: i64,
    pub tickets_by_state_category: std::collections::BTreeMap<String, i64>,
    pub channels_by_kind: std::collections::BTreeMap<String, ChannelCounts>,
    pub rules: i64,
    pub email_suppressions: i64,
}
