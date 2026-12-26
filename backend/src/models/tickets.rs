use super::assets::Asset;
use super::comments::CommentWithAttachments;
use super::projects::Project;
use super::serialize_optional_uuid_as_string;
use super::users::UserInfoWithAvatar;
use super::workflow_states::WorkflowState;
use chrono::{DateTime, NaiveDateTime, NaiveTime, Utc};
use diesel::deserialize::{self, FromSql};
use diesel::pg::{Pg, PgValue};
use diesel::prelude::*;
use diesel::serialize::{self, IsNull, Output, ToSql};
use serde::{Deserialize, Serialize};
use std::io::Write;
use uuid::Uuid;

// === Ticket watchers =========================================
//
// Lets a user opt into notifications for a ticket without being
// the requester or assignee. See migration
// `2026-05-09-320000_ticket_watchers`.

#[derive(Debug, Clone, Serialize, Deserialize, Insertable, Queryable)]
#[diesel(table_name = crate::schema::ticket_watchers)]
pub struct TicketWatcher {
    pub ticket_id: i32,
    pub user_uuid: Uuid,
    pub created_at: DateTime<Utc>,
    /// `true` when the watcher was added implicitly (e.g.
    /// auto-watch on first comment), `false` when the user
    /// explicitly toggled the bell. Used by the future "stop
    /// auto-watching" preference.
    pub auto_added: bool,
    /// Per-watch preference. `true` (default) means the watcher
    /// is notified for both public replies and internal notes;
    /// `false` mutes internal-note notifications only. Mentions
    /// ignore this flag because they are explicit pings rather
    /// than implicit fan-out.
    pub notify_on_internal_notes: bool,
    pub workspace_id: i32,
    /// Who put them on the request: the acting user the insert ran as, `None`
    /// for a system write and for rows from before it was recorded. Read by
    /// `services::ticket_mail_redaction`. Server-side only; `None` inserts the
    /// column default.
    #[serde(default, skip_serializing)]
    pub added_by: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Insertable)]
#[diesel(table_name = crate::schema::ticket_watchers)]
pub struct NewTicketWatcher {
    pub ticket_id: i32,
    pub user_uuid: Uuid,
    pub auto_added: bool,
}

#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    Copy,
    PartialEq,
    diesel::deserialize::FromSqlRow,
    diesel::expression::AsExpression,
)]
#[diesel(sql_type = crate::schema::sql_types::TicketPriority)]
#[derive(Default)]
pub enum TicketPriority {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    #[default]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "urgent")]
    Urgent,
}

impl TicketPriority {
    /// Every priority, least severe first.
    pub const ALL: [TicketPriority; 5] = [
        TicketPriority::None,
        TicketPriority::Low,
        TicketPriority::Medium,
        TicketPriority::High,
        TicketPriority::Urgent,
    ];

    /// Severity, 0 (none) to 4 (urgent). Sort by this, not by the database
    /// enum, whose order puts urgent below high.
    pub fn rank(self) -> i32 {
        match self {
            TicketPriority::None => 0,
            TicketPriority::Low => 1,
            TicketPriority::Medium => 2,
            TicketPriority::High => 3,
            TicketPriority::Urgent => 4,
        }
    }

    /// The priority a piece of text names, ignoring case and surrounding
    /// space, with the legacy "normal" read as medium. `None` for anything
    /// else; each caller decides what an unknown value means for it.
    pub fn parse(text: &str) -> Option<TicketPriority> {
        let text = text.trim().to_ascii_lowercase();
        if text == "normal" {
            return Some(TicketPriority::Medium);
        }
        TicketPriority::ALL.into_iter().find(|p| p.as_str() == text)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            TicketPriority::None => "none",
            TicketPriority::Low => "low",
            TicketPriority::Medium => "medium",
            TicketPriority::High => "high",
            TicketPriority::Urgent => "urgent",
        }
    }
}

impl ToSql<crate::schema::sql_types::TicketPriority, Pg> for TicketPriority {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        out.write_all(self.as_str().as_bytes())?;
        Ok(IsNull::No)
    }
}

/// Format the bytes in `comments.content` are stored as. Lets the
/// outbound dispatcher choose the right transformation when relaying a
/// comment through a channel that needs a specific representation.
///
/// Stored as `VARCHAR(16)` rather than a Postgres `ENUM` so a future
/// channel-specific value (e.g. Slack `mrkdwn`) can be added by Rust
/// code alone, without an `ALTER TYPE` migration. An unknown string in
/// the DB is treated as a hard error so a typo in the inbound pipeline
/// is caught at the boundary instead of corrupting reply rendering.
#[derive(
    Debug,
    Serialize,
    Deserialize,
    Clone,
    Copy,
    PartialEq,
    Eq,
    diesel::deserialize::FromSqlRow,
    diesel::expression::AsExpression,
)]
#[diesel(sql_type = diesel::sql_types::Text)]
#[serde(rename_all = "lowercase")]
pub enum ContentFormat {
    /// Rich HTML — what the ProseMirror editor produces.
    Html,
    /// CommonMark Markdown, as a script or integration may send it. The
    /// comment API converts it to HTML on the way in
    /// (`services::comment_markdown`), so new rows don't store it.
    Markdown,
    /// Pre-formatted plaintext. Inbound emails store their `body_text`
    /// here directly; whitespace is significant.
    Plaintext,
}

impl ContentFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Markdown => "markdown",
            Self::Plaintext => "plaintext",
        }
    }
}

impl Default for ContentFormat {
    /// HTML matches the ProseMirror editor — the only path that
    /// currently *creates* comments through the API.
    fn default() -> Self {
        Self::Html
    }
}

impl ToSql<diesel::sql_types::Text, Pg> for ContentFormat {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        out.write_all(self.as_str().as_bytes())?;
        Ok(IsNull::No)
    }
}

impl FromSql<diesel::sql_types::Text, Pg> for ContentFormat {
    fn from_sql(bytes: PgValue) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"html" => Ok(Self::Html),
            b"markdown" => Ok(Self::Markdown),
            b"plaintext" => Ok(Self::Plaintext),
            other => {
                Err(format!("unknown content_format: {}", String::from_utf8_lossy(other)).into())
            }
        }
    }
}

impl FromSql<crate::schema::sql_types::TicketPriority, Pg> for TicketPriority {
    fn from_sql(bytes: PgValue) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"none" => Ok(TicketPriority::None),
            b"low" => Ok(TicketPriority::Low),
            b"medium" => Ok(TicketPriority::Medium),
            b"high" => Ok(TicketPriority::High),
            b"urgent" => Ok(TicketPriority::Urgent),
            _ => Err("Unrecognized enum variant".into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Identifiable, Queryable)]
#[diesel(table_name = crate::schema::tickets)]
pub struct Ticket {
    pub id: i32,
    pub title: String,
    pub priority: TicketPriority,
    #[serde(
        serialize_with = "serialize_optional_uuid_as_string",
        rename = "requester"
    )]
    pub requester_uuid: Option<Uuid>,
    #[serde(
        serialize_with = "serialize_optional_uuid_as_string",
        rename = "assignee"
    )]
    pub assignee_uuid: Option<Uuid>,
    #[serde(rename = "created")] // Map to frontend field name
    pub created_at: NaiveDateTime,
    #[serde(rename = "modified")] // Map to frontend field name
    pub updated_at: NaiveDateTime,
    pub created_by: Option<Uuid>,
    pub closed_at: Option<NaiveDateTime>,
    pub closed_by: Option<Uuid>,
    pub category_id: Option<i32>,
    pub submitted_via: Option<String>,
    pub verification_state: Option<String>,
    /// FK to the channel this ticket originated from (email mailbox, Slack
    /// workspace, etc.). Null for tickets submitted via the normal UI or
    /// the guest web form.
    pub origin_channel_id: Option<i32>,
    pub workflow_state_id: i32,
    /// Triage lifecycle, independent of workflow_state. NULL means
    /// "not in the triage flow" (i.e. already triaged into a cycle
    /// or directly worked). The Triage saved view filters on
    /// `triage_state = 'untriaged' AND ticket not in any cycle`.
    pub triage_state: Option<String>,
    /// Calendar deadline. NULL when the ticket has no committed
    /// due date; calendar views only render the ones with a value.
    /// Uses NaiveDateTime to match the surrounding closed_at /
    /// created_at columns; the SQL column is TIMESTAMPTZ but
    /// timezone gets normalised at the API boundary.
    pub due_date: Option<NaiveDateTime>,
    /// RFC 5545 RRULE string. NULL means the ticket isn't on a
    /// recurring schedule. Closing a ticket with a rule spawns the
    /// next occurrence (services::recurrence::materialise_next).
    pub recurrence_rule: Option<String>,
    /// First ticket in the series. NULL on the original; subsequent
    /// occurrences point back at the template so the audit reads
    /// "this ticket was generated from #N".
    pub recurrence_template_id: Option<i32>,
    /// Free-text "what fixed this?" capture. Surfaced prominently
    /// on the detail view once the ticket lands in a terminal
    /// workflow state. Separate from the comment thread because
    /// the resolution is a structured fact, not a discussion. Empty
    /// string normalises to NULL at the API boundary so the UI can
    /// use a single null-check.
    pub resolution_notes: Option<String>,
    pub workspace_id: i32,
    /// Wall-clock moment of the first non-internal staff comment on
    /// this ticket. Stamped idempotently by `repository::comments`
    /// (UPDATE ... WHERE first_response_at IS NULL) so concurrent
    /// first replies don't race. Feeds the SLA engine's response
    /// timer: the response target is met when `first_response_at <=
    /// target_at`; before the first response, the timer counts down
    /// toward breach exactly like the resolution timer.
    pub first_response_at: Option<NaiveDateTime>,
    /// Materialised response-timer target — the wall-clock instant
    /// the response SLA breaches. NULL when the timer doesn't apply
    /// (no `target_response_minutes` configured), has already been
    /// met (`first_response_at` is set), or the ticket is paused
    /// (non-active workflow state). The breach-detection job scans
    /// `WHERE sla_response_target_at <= NOW() AND
    /// sla_response_breached_at IS NULL` via a partial index. Kept
    /// fresh by `services::sla::recompute_and_stamp_sla_for_ticket`
    /// on every mutation that could change it.
    pub sla_response_target_at: Option<NaiveDateTime>,
    /// Idempotency stamp for the response breach. NULL until the
    /// detection job first observes a breach; once set, the partial
    /// index excludes the row from the scan so a follow-up tick
    /// doesn't re-fire the notification.
    pub sla_response_breached_at: Option<NaiveDateTime>,
    /// Materialised resolution-timer target. Same semantics as
    /// `sla_response_target_at` but for the resolution SLA (no `met`
    /// concept — resolution is satisfied by closing the ticket,
    /// which is a separate concern).
    pub sla_resolution_target_at: Option<NaiveDateTime>,
    /// Idempotency stamp for the resolution breach.
    pub sla_resolution_breached_at: Option<NaiveDateTime>,
    /// Stable, never-recycled identity. Unlike the integer `id` (which
    /// a DB reset recycles), this UUID is minted once at creation, so
    /// it's the safe key for collaborative-document caches keyed
    /// `ws-{workspaceUuid}_ticket-{uuid}`.
    pub uuid: Uuid,
    /// True when the ticket opened from inbound mail the provider flagged as
    /// spam. The ticket still opens (we never drop a customer request) but is
    /// badged + low-priority for triage. Cleared via a normal ticket update
    /// ("not spam").
    pub spam_suspected: bool,
    /// Optional planning start for the gantt timeline. NULL means
    /// unplanned; the gantt falls back to created_at for a bar's left
    /// edge. A planning field, distinct from the factual created_at.
    pub start_date: Option<NaiveDateTime>,
    /// P2 SLA clock: the effective start of the SLA window (also pushed forward
    /// by paused business time, so pausing subtracts). NULL = the clock has
    /// never started; for an `activated`-clock policy that means `not_started`
    /// (no pill). Set when the ticket first enters a non-pausing state.
    pub sla_clock_started_at: Option<NaiveDateTime>,
    /// When the current SLA pause began, so a resume can add the paused business
    /// time back onto `sla_clock_started_at`. NULL = not currently paused.
    pub sla_paused_at: Option<NaiveDateTime>,
    /// Per-ticket SLA override: `"auto"` (normal policy resolution) or `"none"`
    /// (this ticket has no SLA regardless of matching policies — the manual
    /// escape hatch, short-circuited at the top of `compute_pill`).
    pub sla_override: String,
    /// Where an approval stands: `None` (no approval involved), `pending`,
    /// `approved`, `declined` or `skipped`.
    pub approval_state: Option<String>,
    /// The ticket's number within its workspace: what people quote, and what
    /// links and email subjects carry. Assigned by the database on insert; `id`
    /// stays the internal key.
    pub number: i32,
    /// The requester was staff when the ticket was raised (set by the
    /// `ticket_raised_by_staff` trigger, never by app code). Organisation
    /// sharing in the portal leaves these out unless the workspace includes
    /// them. Server-side only.
    #[serde(skip_serializing, default)]
    pub raised_by_staff: bool,
    /// When "New ticket" made this blank ticket for its requester; it is still
    /// blank while `updated_at` equals it. Server-side only.
    #[serde(skip_serializing, default)]
    pub blank_at: Option<NaiveDateTime>,
    /// When the request was held for approval with its `ticket_created`
    /// rules waiting: set when it is made pending in a workspace that holds
    /// waiting requests, and kept, so its `ticket.created` never runs them.
    /// Server-side only.
    #[serde(skip_serializing, default)]
    pub rules_held_at: Option<NaiveDateTime>,
    /// When the approval that let a held request go ahead released its
    /// `ticket_created` rules, which that decision's event runs. Set once.
    /// Server-side only.
    #[serde(skip_serializing, default)]
    pub rules_released_at: Option<NaiveDateTime>,
    /// The time of day of the deadline, a floating wall-clock time of
    /// `due_date` (`"14:30:00"`). NULL means by the end of that day. Only set
    /// with a due date; clearing the date clears it.
    pub due_time: Option<NaiveTime>,
    /// The time of day of the planned start, on `start_date`. NULL means
    /// some time that day.
    pub start_time: Option<NaiveTime>,
    /// A fractional index key: the ticket's place among its day's jobs,
    /// compared byte by byte. NULL means not placed by hand. Cleared when the
    /// ticket moves to another day or another assignee without a place
    /// (`services::ticket_plan`).
    pub rank: Option<String>,
    /// How long the job takes, in minutes. NULL means not sized.
    pub estimate_minutes: Option<i32>,
    /// When someone last turned this ticket's SLA on after it was untimed
    /// (removed by hand, imported, or created before SLA was turned back on in
    /// its workspace): it is timed from then (`services::sla::timing`).
    pub sla_timed_from: Option<NaiveDateTime>,
    /// Who the job is for: a client, set once when the ticket opens
    /// (`repository::places::clients::for_new_ticket`) and staff's to change
    /// after. Must stay the LAST field to match `schema.rs` column order
    /// (positional Queryable).
    pub client_id: Option<i32>,
}

/// `submitted_via` of a ticket an API token created. The server sets it; a
/// body can't. See `services::ticket_mail_redaction`.
pub const SUBMITTED_VIA_API: &str = "api";

/// `submitted_via` of a ticket the anonymous request form created.
pub const SUBMITTED_VIA_GUEST: &str = "guest";

/// `submitted_via` of a ticket a CSV import made.
pub const CSV_IMPORT: &str = "csv_import";

/// `submitted_via` of a ticket a CSV import made that an API token committed.
/// History like any import, and also stranger provenance: a token may be
/// relaying rows a stranger wrote (`services::ticket_mail_redaction`).
pub const CSV_IMPORT_BY_TOKEN: &str = "csv_import_api";

/// `submitted_via` of a ticket opened by mail its mailbox held before the
/// email channel connected (a backlog the admin asked for).
pub const EMAIL_BACKLOG: &str = "email_backlog";

/// `submitted_via` of a ticket a helpdesk import brought across from another
/// system (Zendesk, ...). The source is on the id map and the creation event.
pub const HELPDESK_IMPORT: &str = "import";

/// [`EMAIL_BACKLOG`] after an API token set its title or requester.
pub const EMAIL_BACKLOG_BY_TOKEN: &str = "email_backlog_api";

/// [`HELPDESK_IMPORT`] after an API token set its title or requester.
pub const HELPDESK_IMPORT_BY_TOKEN: &str = "import_api";

/// What a ticket that came in `submitted_via` this way becomes once an API
/// token sets its title or requester: an import keeps being history, as its
/// token variant, and anything else becomes [`SUBMITTED_VIA_API`].
pub fn by_token(submitted_via: Option<&str>) -> &'static str {
    match submitted_via {
        Some(CSV_IMPORT | CSV_IMPORT_BY_TOKEN) => CSV_IMPORT_BY_TOKEN,
        Some(EMAIL_BACKLOG | EMAIL_BACKLOG_BY_TOKEN) => EMAIL_BACKLOG_BY_TOKEN,
        Some(HELPDESK_IMPORT | HELPDESK_IMPORT_BY_TOKEN) => HELPDESK_IMPORT_BY_TOKEN,
        _ => SUBMITTED_VIA_API,
    }
}

/// Whether an API token filed a ticket that came in `submitted_via` this way,
/// or set its title or requester: stranger provenance
/// (`services::ticket_mail_redaction`), since a token may be relaying what a
/// stranger wrote.
pub fn is_by_token(submitted_via: Option<&str>) -> bool {
    matches!(
        submitted_via,
        Some(
            SUBMITTED_VIA_API
                | CSV_IMPORT_BY_TOKEN
                | EMAIL_BACKLOG_BY_TOKEN
                | HELPDESK_IMPORT_BY_TOKEN
        )
    )
}

/// Whether a ticket that came in `submitted_via` this way is imported
/// history ([`Ticket::is_imported`]). For readers that have the value but
/// not the ticket, such as an event's data.
pub fn is_imported_via(submitted_via: Option<&str>) -> bool {
    matches!(
        submitted_via,
        Some(
            CSV_IMPORT
                | CSV_IMPORT_BY_TOKEN
                | EMAIL_BACKLOG
                | EMAIL_BACKLOG_BY_TOKEN
                | HELPDESK_IMPORT
                | HELPDESK_IMPORT_BY_TOKEN
        )
    )
}

/// The `sla_override` a ticket that came in `submitted_via` this way starts
/// with: `none` for imported history (an old ticket measured from its original
/// creation would breach the moment it landed, and the breach sweep notifies
/// outside the outboxes), `auto` for everything else. Agents switch SLA on per
/// ticket. Every ticket insert reads it here.
pub fn initial_sla_override(submitted_via: Option<&str>) -> &'static str {
    if is_imported_via(submitted_via) {
        "none"
    } else {
        "auto"
    }
}

/// Insert payload for a ticket a helpdesk import writes: history, so it
/// carries the dates, number and closing the source recorded, which
/// [`NewTicket`] leaves to the database. Only
/// `repository::tickets::import_ticket` writes it.
#[derive(Debug, Insertable)]
#[diesel(table_name = crate::schema::tickets)]
pub struct NewImportedTicket {
    pub title: String,
    pub workflow_state_id: i32,
    pub priority: TicketPriority,
    pub requester_uuid: Option<Uuid>,
    pub assignee_uuid: Option<Uuid>,
    pub category_id: Option<i32>,
    pub submitted_via: Option<String>,
    pub created_by: Option<Uuid>,
    /// The source's number, when the workspace has room for it. None takes
    /// the next number, as any new ticket does.
    pub number: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    /// Kept as given by the closing trigger. None for an open ticket.
    pub closed_at: Option<NaiveDateTime>,
    pub closed_by: Option<Uuid>,
    pub first_response_at: Option<NaiveDateTime>,
    /// [`initial_sla_override`]: `none`.
    pub sla_override: String,
    /// The client the source named for the ticket (a Zendesk organization
    /// mapped to a client), else none.
    pub client_id: Option<i32>,
}

impl Ticket {
    /// A ticket an import brought in from another system, or old mail a
    /// newly connected mailbox brought in: history, not a request. It
    /// starts no approval round, runs no `ticket_created` rules and tells
    /// its requester nothing.
    pub fn is_imported(&self) -> bool {
        is_imported_via(self.submitted_via.as_deref())
    }
}

/// Merge metadata for a ticket that was merged into another (the satellite of
/// the old `tickets.merged_*` columns). 1:1 with merge-source tickets, keyed
/// by the source `ticket_id`; absent for the ~99% of tickets never merged.
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable, Insertable)]
#[diesel(table_name = crate::schema::ticket_merges)]
#[diesel(primary_key(ticket_id))]
pub struct TicketMerge {
    pub ticket_id: i32,
    pub merged_into_ticket_id: i32,
    pub merged_at: NaiveDateTime,
    #[serde(serialize_with = "serialize_optional_uuid_as_string")]
    pub merged_by_user_uuid: Option<Uuid>,
    pub merge_reason: Option<String>,
    pub workspace_id: i32,
}

/// Insert shape for a new merge record. `workspace_id` fills from the RLS GUC.
#[derive(Debug, Insertable)]
#[diesel(table_name = crate::schema::ticket_merges)]
pub struct NewTicketMerge {
    pub ticket_id: i32,
    pub merged_into_ticket_id: i32,
    pub merged_at: NaiveDateTime,
    pub merged_by_user_uuid: Option<Uuid>,
    pub merge_reason: Option<String>,
}

// Ticket implementation removed - serialization now handled by serde attributes

/// Insert payload for `tickets`, and the body of `POST` and `PUT
/// /api/tickets`. The columns the server owns are never read from a body
/// (`skip_deserializing`): a request can't set them, and a body that carries
/// them in another shape (a ticket as GET returns it) still parses.
/// `Default` is implemented so call
/// sites can write `NewTicket { title: ..., workflow_state_id: ...,
/// ..Default::default() }` without spelling out every nullable
/// field. Adding a new optional column on `tickets` then becomes a
/// one-line model change instead of a sweep across every caller.
///
/// Not a changeset: an update goes through `TicketUpdate` (a PUT body becomes
/// one through [`NewTicket::changes_from`]), so there is one ticket write path.
#[derive(Debug, Default, Serialize, Deserialize, Insertable)]
#[diesel(table_name = crate::schema::tickets)]
pub struct NewTicket {
    pub title: String,
    pub workflow_state_id: i32,
    pub priority: TicketPriority,
    pub requester_uuid: Option<Uuid>,
    pub assignee_uuid: Option<Uuid>,
    pub category_id: Option<i32>,
    #[serde(skip_deserializing)]
    pub submitted_via: Option<String>,
    #[serde(skip_deserializing)]
    pub verification_state: Option<String>,
    #[serde(skip_deserializing)]
    pub origin_channel_id: Option<i32>,
    #[serde(skip_deserializing)]
    pub triage_state: Option<String>,
    /// A calendar day, read by `ticket_dates::parse_day` like every date a
    /// client writes.
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::day_option"
    )]
    pub due_date: Option<NaiveDateTime>,
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::day_option"
    )]
    pub start_date: Option<NaiveDateTime>,
    pub recurrence_rule: Option<String>,
    #[serde(skip_deserializing)]
    pub recurrence_template_id: Option<i32>,
    pub resolution_notes: Option<String>,
    /// Defaults false; set true by the inbound pipeline when the source
    /// message was flagged as spam.
    #[serde(skip_deserializing)]
    pub spam_suspected: bool,
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::time_option"
    )]
    pub due_time: Option<NaiveTime>,
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::time_option"
    )]
    pub start_time: Option<NaiveTime>,
    pub estimate_minutes: Option<i32>,
    /// `false` on `POST /api/tickets` files the ticket without the
    /// requester's acknowledgement. Not a column, and never serialized.
    #[serde(default, skip_serializing)]
    #[diesel(skip_insertion)]
    pub acknowledge: Option<bool>,
    /// Who the job is for. The server sets it when the ticket opens
    /// (`repository::places::clients::for_new_ticket`) unless the writer
    /// named one; staff change it after with an update.
    #[serde(skip_deserializing)]
    pub client_id: Option<i32>,
}

/// The columns of a ticket a client sets, split from a `NewTicket` by
/// [`NewTicket::into_client_columns`]. POST takes them as a new ticket, PUT as
/// changes to an existing one.
struct ClientTicketColumns {
    title: String,
    workflow_state_id: i32,
    priority: TicketPriority,
    requester_uuid: Option<Uuid>,
    assignee_uuid: Option<Uuid>,
    category_id: Option<i32>,
    due_date: Option<NaiveDateTime>,
    start_date: Option<NaiveDateTime>,
    recurrence_rule: Option<String>,
    resolution_notes: Option<String>,
    due_time: Option<NaiveTime>,
    start_time: Option<NaiveTime>,
    estimate_minutes: Option<i32>,
}

impl NewTicket {
    /// The client's columns, dropping the ones the server owns: where the
    /// ticket came from (`submitted_via`, `origin_channel_id`), guest
    /// verification (`verification_state`), the
    /// inbound pipeline's `triage_state` and `spam_suspected`, and the
    /// recurrence scheduler's `recurrence_template_id`. The same fields carry
    /// `#[serde(skip_deserializing)]` on `NewTicket`, so a body can't set them
    /// either; change both together. Destructured field by field so that adding a column to
    /// `NewTicket` fails to compile here until someone decides who may set it.
    fn into_client_columns(self) -> ClientTicketColumns {
        let Self {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            category_id,
            submitted_via: _,
            verification_state: _,
            origin_channel_id: _,
            triage_state: _,
            due_date,
            start_date,
            recurrence_rule,
            recurrence_template_id: _,
            resolution_notes,
            spam_suspected: _,
            due_time,
            start_time,
            estimate_minutes,
            acknowledge: _,
            client_id: _,
        } = self;
        ClientTicketColumns {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            category_id,
            due_date,
            start_date,
            recurrence_rule,
            resolution_notes,
            due_time,
            start_time,
            estimate_minutes,
        }
    }

    /// What a whole-row `PUT /api/tickets/{id}` changes on `existing`, as the
    /// partial update PATCH and sync push save.
    ///
    /// The columns the server owns are dropped first, so a body that leaves
    /// them out or echoes them leaves them as they are, and so does a
    /// `spam_suspected: false`, since the body once had to carry that field
    /// whatever the caller meant; "not spam" is PATCH's. Then a client column
    /// the body leaves out stays as it is, as it did when PUT wrote the body as
    /// a changeset, and one that differs from the stored value is set.
    #[must_use]
    pub fn changes_from(self, existing: &Ticket) -> TicketUpdate {
        let ClientTicketColumns {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            category_id,
            due_date,
            start_date,
            recurrence_rule,
            resolution_notes,
            due_time,
            start_time,
            estimate_minutes,
        } = self.into_client_columns();
        fn differs<T: PartialEq>(new: T, old: &T) -> Option<T> {
            (new != *old).then_some(new)
        }
        fn given_and_differs<T: PartialEq>(new: Option<T>, old: &Option<T>) -> Option<Option<T>> {
            new.filter(|v| old.as_ref() != Some(v)).map(Some)
        }
        TicketUpdate {
            title: differs(title, &existing.title),
            workflow_state_id: differs(workflow_state_id, &existing.workflow_state_id),
            priority: differs(priority, &existing.priority),
            requester_uuid: given_and_differs(requester_uuid, &existing.requester_uuid),
            assignee_uuid: given_and_differs(assignee_uuid, &existing.assignee_uuid),
            category_id: given_and_differs(category_id, &existing.category_id),
            due_date: given_and_differs(due_date, &existing.due_date),
            start_date: given_and_differs(start_date, &existing.start_date),
            recurrence_rule: given_and_differs(recurrence_rule, &existing.recurrence_rule),
            resolution_notes: given_and_differs(resolution_notes, &existing.resolution_notes),
            due_time: given_and_differs(due_time, &existing.due_time),
            start_time: given_and_differs(start_time, &existing.start_time),
            estimate_minutes: given_and_differs(estimate_minutes, &existing.estimate_minutes),
            ..TicketUpdate::default()
        }
    }

    /// A ticket a client is creating, without the columns the server owns.
    #[must_use]
    pub fn without_server_columns(self) -> Self {
        let ClientTicketColumns {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            category_id,
            due_date,
            start_date,
            recurrence_rule,
            resolution_notes,
            due_time,
            start_time,
            estimate_minutes,
        } = self.into_client_columns();
        Self {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            category_id,
            due_date,
            start_date,
            recurrence_rule,
            resolution_notes,
            due_time,
            start_time,
            estimate_minutes,
            ..Self::default()
        }
    }

    /// A ticket filed by someone who doesn't handle tickets, as the portal
    /// files one: theirs, in the default state, with only the title and the
    /// category they chose (the handler checks they can see it).
    #[must_use]
    pub fn as_filed_by(self, requester: Uuid, default_state_id: i32) -> Self {
        Self {
            title: self.title,
            category_id: self.category_id,
            workflow_state_id: default_state_id,
            requester_uuid: Some(requester),
            // Their own request, which waits for the team (`services::triage`).
            triage_state: Some(crate::services::triage::UNTRIAGED.to_string()),
            ..Self::default()
        }
    }
}

/// The `changed_fields` entry for a move to a state in another category: a rule
/// on the ticket's status reads the state's category.
pub const WORKFLOW_STATE_CATEGORY_FIELD: &str = "ticket.workflow_state.category";

/// The `changed_fields` entry for a change to a ticket's tags.
pub const TAG_IDS_FIELD: &str = "ticket.tag_ids";

/// A ticket's plan: when it is due and planned, its place in a day and its
/// size. A client writes them the same way on every path.
pub const PLAN_FIELDS: [&str; 6] = [
    "due_date",
    "start_date",
    "due_time",
    "start_time",
    "rank",
    "estimate_minutes",
];

// Add a new struct for partial ticket updates
#[derive(Debug, Default, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = crate::schema::tickets)]
pub struct TicketUpdate {
    pub title: Option<String>,
    pub workflow_state_id: Option<i32>,
    pub priority: Option<TicketPriority>,
    pub requester_uuid: Option<Option<Uuid>>,
    pub assignee_uuid: Option<Option<Uuid>>,
    pub updated_at: Option<NaiveDateTime>,
    pub closed_at: Option<Option<NaiveDateTime>>,
    pub verification_state: Option<Option<String>>,
    pub origin_channel_id: Option<Option<i32>>,
    pub category_id: Option<Option<i32>>,
    pub triage_state: Option<Option<String>>,
    /// A calendar day (`ticket_dates::parse_day`); `null` clears it, and
    /// its time with it.
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::day_double_option"
    )]
    pub due_date: Option<Option<NaiveDateTime>>,
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::day_double_option"
    )]
    pub start_date: Option<Option<NaiveDateTime>>,
    pub recurrence_rule: Option<Option<String>>,
    pub recurrence_template_id: Option<Option<i32>>,
    /// `Option<Option<String>>` semantics — outer None = leave as-is,
    /// `Some(None)` = clear, `Some(Some(s))` = set. Empty string
    /// normalises to `Some(None)` at the handler boundary so the
    /// UI can post a single shape regardless of intent.
    pub resolution_notes: Option<Option<String>>,
    /// Cleared to `false` by the "not spam" action; never set true via the API
    /// (only the inbound pipeline flags spam).
    pub spam_suspected: Option<bool>,
    /// Per-ticket SLA override: `"auto"` / `"none"`. Outer `None` leaves it
    /// unchanged; `Some(_)` sets it. A change recomputes the pill (see
    /// `pill_affecting` in `update_ticket_partial`).
    pub sla_override: Option<String>,
    /// The plan (`services::ticket_plan`): `null` clears each.
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::time_double_option"
    )]
    pub due_time: Option<Option<NaiveTime>>,
    #[serde(
        default,
        deserialize_with = "crate::services::ticket_dates::serde_plan::time_double_option"
    )]
    pub start_time: Option<Option<NaiveTime>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub rank: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub estimate_minutes: Option<Option<i32>>,
    /// Who the job is for: a live client of the workspace, or `null` for
    /// none. Staff only, as every column but the title.
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub client_id: Option<Option<i32>>,
}

/// A ticket update sets a column only the server sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerOwnedColumn;

impl std::fmt::Display for ServerOwnedColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the change sets a field only the server sets")
    }
}

impl std::error::Error for ServerOwnedColumn {}

impl TicketUpdate {
    /// The update as a client may make it: REST PATCH and PUT, and sync push.
    /// The server sets `closed_at` (from the workflow state) and `updated_at`,
    /// and the inbound pipeline and recurrence scheduler own provenance,
    /// verification, triage and the spam flag, so an update naming them is
    /// refused. Two exceptions: clearing the spam flag ("not spam"), and
    /// marking the ticket triaged ("Mark as triaged"; `services::triage`).
    /// Destructured field by field so that adding a column to `TicketUpdate`
    /// fails to compile here until someone decides whether clients may set it.
    pub fn client_columns(self) -> Result<Self, ServerOwnedColumn> {
        let Self {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            updated_at: _,
            closed_at,
            verification_state,
            origin_channel_id,
            category_id,
            triage_state,
            due_date,
            start_date,
            recurrence_rule,
            recurrence_template_id,
            resolution_notes,
            spam_suspected,
            sla_override,
            due_time,
            start_time,
            rank,
            estimate_minutes,
            client_id,
        } = self;
        if closed_at.is_some()
            || verification_state.is_some()
            || origin_channel_id.is_some()
            || triage_state
                .as_ref()
                .is_some_and(|t| t.as_deref() != Some(crate::services::triage::TRIAGED))
            || recurrence_template_id.is_some()
            || spam_suspected == Some(true)
        {
            return Err(ServerOwnedColumn);
        }
        Ok(Self {
            title,
            triage_state,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            category_id,
            due_date,
            start_date,
            recurrence_rule,
            resolution_notes,
            spam_suspected,
            sla_override,
            due_time,
            start_time,
            rank,
            estimate_minutes,
            client_id,
            ..Self::default()
        })
    }

    /// The columns the update sets. `updated_at` is the server's stamp, not a
    /// change, so it isn't listed.
    pub fn changed_columns(&self) -> impl Iterator<Item = &'static str> {
        let Self {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            updated_at: _,
            closed_at,
            verification_state,
            origin_channel_id,
            category_id,
            triage_state,
            due_date,
            start_date,
            recurrence_rule,
            recurrence_template_id,
            resolution_notes,
            spam_suspected,
            sla_override,
            due_time,
            start_time,
            rank,
            estimate_minutes,
            client_id,
        } = self;
        [
            ("title", title.is_some()),
            ("workflow_state_id", workflow_state_id.is_some()),
            ("priority", priority.is_some()),
            ("requester_uuid", requester_uuid.is_some()),
            ("assignee_uuid", assignee_uuid.is_some()),
            ("closed_at", closed_at.is_some()),
            ("verification_state", verification_state.is_some()),
            ("origin_channel_id", origin_channel_id.is_some()),
            ("category_id", category_id.is_some()),
            ("triage_state", triage_state.is_some()),
            ("due_date", due_date.is_some()),
            ("start_date", start_date.is_some()),
            ("recurrence_rule", recurrence_rule.is_some()),
            ("recurrence_template_id", recurrence_template_id.is_some()),
            ("resolution_notes", resolution_notes.is_some()),
            ("spam_suspected", spam_suspected.is_some()),
            ("sla_override", sla_override.is_some()),
            ("due_time", due_time.is_some()),
            ("start_time", start_time.is_some()),
            ("rank", rank.is_some()),
            ("estimate_minutes", estimate_minutes.is_some()),
            ("client_id", client_id.is_some()),
        ]
        .into_iter()
        .filter_map(|(column, set)| set.then_some(column))
    }

    /// The `changed_fields` of the update's sync action: each column it set
    /// whose value differs between `before` and `after`, named as a rule's
    /// `reads_set` names it (`ticket.<column>`), sorted. A column set to the
    /// value it already had is left out. `category_changed` (the workflow
    /// state moved to another category) adds `ticket.workflow_state.category`,
    /// which a rule on the ticket's status reads.
    pub fn changed_fields(
        &self,
        before: &Ticket,
        after: &Ticket,
        category_changed: bool,
    ) -> Vec<String> {
        let Self {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            updated_at: _,
            closed_at,
            verification_state,
            origin_channel_id,
            category_id,
            triage_state,
            due_date,
            start_date,
            recurrence_rule,
            recurrence_template_id,
            resolution_notes,
            spam_suspected,
            sla_override,
            due_time,
            start_time,
            // A place in a day is no field a rule reads, and reordering is no
            // change a rule reacts to (`sets_only_rank`).
            rank: _,
            estimate_minutes,
            client_id,
        } = self;
        let mut fields: Vec<String> = [
            ("title", title.is_some() && before.title != after.title),
            (
                "workflow_state_id",
                workflow_state_id.is_some() && before.workflow_state_id != after.workflow_state_id,
            ),
            (
                "priority",
                priority.is_some() && before.priority != after.priority,
            ),
            (
                "requester_uuid",
                requester_uuid.is_some() && before.requester_uuid != after.requester_uuid,
            ),
            (
                "assignee_uuid",
                assignee_uuid.is_some() && before.assignee_uuid != after.assignee_uuid,
            ),
            (
                "closed_at",
                closed_at.is_some() && before.closed_at != after.closed_at,
            ),
            (
                "verification_state",
                verification_state.is_some()
                    && before.verification_state != after.verification_state,
            ),
            (
                "origin_channel_id",
                origin_channel_id.is_some() && before.origin_channel_id != after.origin_channel_id,
            ),
            (
                "category_id",
                category_id.is_some() && before.category_id != after.category_id,
            ),
            (
                "triage_state",
                triage_state.is_some() && before.triage_state != after.triage_state,
            ),
            (
                "due_date",
                due_date.is_some() && before.due_date != after.due_date,
            ),
            (
                "start_date",
                start_date.is_some() && before.start_date != after.start_date,
            ),
            (
                "recurrence_rule",
                recurrence_rule.is_some() && before.recurrence_rule != after.recurrence_rule,
            ),
            (
                "recurrence_template_id",
                recurrence_template_id.is_some()
                    && before.recurrence_template_id != after.recurrence_template_id,
            ),
            (
                "resolution_notes",
                resolution_notes.is_some() && before.resolution_notes != after.resolution_notes,
            ),
            (
                "spam_suspected",
                spam_suspected.is_some() && before.spam_suspected != after.spam_suspected,
            ),
            (
                "sla_override",
                sla_override.is_some() && before.sla_override != after.sla_override,
            ),
            (
                "due_time",
                due_time.is_some() && before.due_time != after.due_time,
            ),
            (
                "start_time",
                start_time.is_some() && before.start_time != after.start_time,
            ),
            (
                "estimate_minutes",
                estimate_minutes.is_some() && before.estimate_minutes != after.estimate_minutes,
            ),
            (
                "client_id",
                client_id.is_some() && before.client_id != after.client_id,
            ),
        ]
        .into_iter()
        .filter(|(_, changed)| *changed)
        .map(|(column, _)| format!("ticket.{column}"))
        .collect();
        if category_changed {
            fields.push(WORKFLOW_STATE_CATEGORY_FIELD.to_string());
        }
        fields.sort_unstable();
        fields
    }

    /// Whether the update changes nothing but the title: all that someone who
    /// doesn't handle tickets may change on a ticket they can see.
    pub fn changes_only_title(&self) -> bool {
        self.changed_columns().all(|column| column == "title")
    }

    /// The plan fields a REST body names ([`PLAN_FIELDS`]), decoded as a sync
    /// push patch is, so both paths share one write rule for dates and times
    /// (`services::ticket_dates`). The body's other keys are left out.
    pub fn plan_from_json(body: &serde_json::Value) -> Result<Self, serde_json::Error> {
        let plan: serde_json::Map<String, serde_json::Value> = PLAN_FIELDS
            .iter()
            .filter_map(|&field| body.get(field).map(|v| (field.to_string(), v.clone())))
            .collect();
        serde_json::from_value(serde_json::Value::Object(plan))
    }

    /// Whether the update is a reorder of `before`: it sets `rank`, and every
    /// other column it sets keeps the value `before` has (a drop within the
    /// same day names that day again). A reorder is no activity: it records
    /// `ticket.rank_changed`, which the activity feed, notifications, rules
    /// and webhooks leave out, and leaves `updated_at` where it was.
    pub fn sets_only_rank(&self, before: &Ticket) -> bool {
        fn keeps<T: PartialEq>(set: &Option<T>, current: &T) -> bool {
            set.as_ref().is_none_or(|v| v == current)
        }
        let Self {
            title,
            workflow_state_id,
            priority,
            requester_uuid,
            assignee_uuid,
            updated_at: _,
            closed_at,
            verification_state,
            origin_channel_id,
            category_id,
            triage_state,
            due_date,
            start_date,
            recurrence_rule,
            recurrence_template_id,
            resolution_notes,
            spam_suspected,
            sla_override,
            due_time,
            start_time,
            rank,
            estimate_minutes,
            client_id,
        } = self;
        rank.is_some()
            && keeps(title, &before.title)
            && keeps(workflow_state_id, &before.workflow_state_id)
            && keeps(priority, &before.priority)
            && keeps(requester_uuid, &before.requester_uuid)
            && keeps(assignee_uuid, &before.assignee_uuid)
            && keeps(closed_at, &before.closed_at)
            && keeps(verification_state, &before.verification_state)
            && keeps(origin_channel_id, &before.origin_channel_id)
            && keeps(category_id, &before.category_id)
            && keeps(triage_state, &before.triage_state)
            && keeps(due_date, &before.due_date)
            && keeps(start_date, &before.start_date)
            && keeps(recurrence_rule, &before.recurrence_rule)
            && keeps(recurrence_template_id, &before.recurrence_template_id)
            && keeps(resolution_notes, &before.resolution_notes)
            && keeps(spam_suspected, &before.spam_suspected)
            && keeps(sla_override, &before.sla_override)
            && keeps(due_time, &before.due_time)
            && keeps(start_time, &before.start_time)
            && keeps(estimate_minutes, &before.estimate_minutes)
            && keeps(client_id, &before.client_id)
    }
}

#[derive(Debug, Serialize, Deserialize, Identifiable, Queryable, Associations)]
#[diesel(table_name = crate::schema::ticket_assets)]
#[diesel(belongs_to(Ticket))]
#[diesel(belongs_to(Asset, foreign_key = asset_id))]
#[diesel(primary_key(ticket_id, asset_id))]
pub struct TicketAsset {
    pub ticket_id: i32,
    pub asset_id: i32,
    pub created_at: NaiveDateTime,
    pub created_by: Option<Uuid>,
    pub workspace_id: i32,
}

#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name = crate::schema::ticket_assets)]
pub struct NewTicketAsset {
    pub ticket_id: i32,
    pub asset_id: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CompleteTicket {
    #[serde(flatten)]
    pub ticket: Ticket,
    /// The ticket's workflow state, nested as in its sync row, so a client
    /// that puts this response in its pool keeps the ticket in its lists.
    #[serde(default)]
    pub workflow_state: serde_json::Value,
    pub requester_user: Option<UserInfoWithAvatar>, // Complete requester data
    pub assignee_user: Option<UserInfoWithAvatar>,  // Complete assignee data
    pub devices: Vec<Asset>,
    pub comments: Vec<CommentWithAttachments>,
    pub article_content: Option<String>,
    pub linked_tickets: Vec<i32>,
    pub projects: Vec<Project>,
    /// Cycle membership, when the ticket belongs to one. Embeds
    /// the cycle's name + state so the detail sidebar can render
    /// the chip without a separate `/api/cycles` round-trip
    /// (the frontend cycles store is per-project keyed and the
    /// detail view doesn't necessarily know the cycle's project
    /// up-front). `None` for tickets not in any cycle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<TicketCycleSummary>,
    /// SLA pill payload — same shape `services::sla::compute_pill`
    /// produces for the bootstrap stream. Null when no policy /
    /// calendar matches the ticket. Lets the detail sidebar
    /// render the countdown / breach state without a second
    /// round-trip to recompute.
    #[serde(skip_serializing_if = "serde_json::Value::is_null")]
    pub sla: serde_json::Value,
    /// Untimed (`services::sla::timing`): the ticket offers "turn SLA on".
    #[serde(default)]
    pub sla_untimed: bool,
    /// Tag ids attached to the ticket. Frontend resolves each
    /// id to a `Tag` row via the workspace tag store. Empty
    /// array when no tags are attached. Sorted ascending for
    /// stable rendering.
    pub tag_ids: Vec<i32>,
    /// Uuids of users watching the ticket. Drives the watch /
    /// unwatch toggle button + the watchers list in the sidebar.
    /// Sorted by watch-creation time so the list reads
    /// chronologically. Comment notifications fan out to this
    /// set in addition to the requester / assignee.
    pub watcher_uuids: Vec<uuid::Uuid>,
}

/// Trimmed cycle projection for embedding inside a ticket detail
/// response. Carries the fields the sidebar pill renders (name +
/// state) plus the ids needed for navigation. Mirrors what the
/// frontend's `Cycle` type exposes minus the heavy fields
/// (snapshots, holiday lists) the pill never reads.
#[derive(Debug, Serialize, Deserialize)]
pub struct TicketCycleSummary {
    pub id: i32,
    pub uuid: Uuid,
    pub project_id: i32,
    pub name: String,
    pub state: String,
}

// Simplified ticket for lists - includes user info but not heavy data like comments
#[derive(Debug, Serialize, Deserialize)]
pub struct TicketListItem {
    #[serde(flatten)]
    pub ticket: Ticket,
    pub requester_user: Option<UserInfoWithAvatar>, // Complete requester data
    pub assignee_user: Option<UserInfoWithAvatar>,  // Complete assignee data
}

// JSON import struct that matches the structure in tickets.json
#[derive(Debug, Serialize, Deserialize)]
pub struct TicketJson {
    pub id: i32,
    pub title: String,
    pub status: String,
    pub priority: String,
    pub created: String,
    pub modified: String,
    pub assignee: String,
    pub requester: String,
    pub device: Option<AssetJson>,
    pub comments: Option<Vec<CommentJson>>,
    pub article_content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AssetJson {
    pub id: String,
    pub name: String,
    pub hostname: String,
    #[serde(rename = "serialNumber")]
    pub serial_number: String,
    pub model: String,
    #[serde(rename = "warrantyStatus")]
    pub warranty_status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CommentJson {
    pub id: i32,
    pub content: String,
    pub user_uuid: String,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    pub attachments: Vec<AttachmentJson>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AttachmentJson {
    pub url: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TicketsJson {
    pub tickets: Vec<TicketJson>,
}

// LinkedTicket model
#[derive(Debug, Serialize, Deserialize, Identifiable, Associations, Queryable)]
#[diesel(table_name = crate::schema::linked_tickets)]
#[diesel(primary_key(ticket_id, linked_ticket_id))]
#[diesel(belongs_to(Ticket, foreign_key = ticket_id))]
pub struct LinkedTicket {
    pub ticket_id: i32,
    pub linked_ticket_id: i32,
    /// One of `blocks` / `blocked_by` / `related` / `duplicate_of`.
    /// Locked at the DB layer by `linked_tickets_relation_type_check`.
    pub relation_type: String,
    pub description: Option<String>,
    pub created_at: NaiveDateTime,
    pub created_by: Option<Uuid>,
    pub workspace_id: i32,
}

/// A comment's reference to another ticket (`comment_ticket_references`).
/// The source ticket is `comments.ticket_id`; no copy is kept here because a
/// merge moves comments between tickets.
#[derive(Debug, Insertable)]
#[diesel(table_name = crate::schema::comment_ticket_references)]
pub struct NewCommentTicketReference {
    pub comment_id: i32,
    pub referenced_ticket_id: i32,
}

#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name = crate::schema::linked_tickets)]
pub struct NewLinkedTicket {
    pub ticket_id: i32,
    pub linked_ticket_id: i32,
    /// One of `blocks` / `blocked_by` / `related` / `duplicate_of`,
    /// locked by `linked_tickets_relation_type_check`. The DB default
    /// is `related`; the column is spelled out here so the merge path
    /// can write `duplicate_of` edges directly.
    pub relation_type: String,
    /// Optional context for the relationship (e.g. the merge reason).
    pub description: Option<String>,
    /// Actor who created the edge. NULL for system-created links.
    pub created_by: Option<Uuid>,
}

// Frontend-compatible version of CompleteTicket
#[derive(Debug, Serialize)]
pub struct CompleteTicketResponse {
    pub id: i32,
    pub title: String,
    /// Legacy three-bucket status string derived from the workflow state's
    /// category. Kept for frontend wire compatibility while the UI is
    /// migrated to read `workflow_state_id` and the joined `workflow_state`
    /// directly. Remove once the frontend stops reading it.
    pub status: String,
    pub workflow_state_id: i32,
    pub workflow_state: Option<WorkflowState>,
    pub priority: TicketPriority,
    pub requester: String,
    pub assignee: String,
    pub created: String,
    pub modified: String,
    pub devices: Vec<Asset>,
    pub comments: Vec<CommentWithAttachments>,
    pub article_content: Option<String>,
    pub linked_tickets: Vec<i32>,
    pub projects: Vec<Project>,
}

impl CompleteTicketResponse {}

#[cfg(test)]
mod priority_tests {
    use super::TicketPriority;

    #[test]
    fn priorities_rank_by_severity() {
        let ranks: Vec<i32> = TicketPriority::ALL.iter().map(|p| p.rank()).collect();
        assert_eq!(ranks, [0, 1, 2, 3, 4]);
        assert!(TicketPriority::Urgent.rank() > TicketPriority::High.rank());
    }

    #[test]
    fn one_parser_reads_every_spelling() {
        for p in TicketPriority::ALL {
            assert_eq!(TicketPriority::parse(p.as_str()), Some(p));
        }
        assert_eq!(
            TicketPriority::parse(" Urgent "),
            Some(TicketPriority::Urgent)
        );
        assert_eq!(
            TicketPriority::parse("normal"),
            Some(TicketPriority::Medium)
        );
        assert_eq!(TicketPriority::parse("critical"), None);
        assert_eq!(TicketPriority::parse(""), None);
    }
}

/// A ticket with every column set, for unit tests that need one.
#[cfg(test)]
pub fn test_ticket() -> Ticket {
    new_ticket_write_tests::existing_ticket()
}

#[cfg(test)]
mod new_ticket_write_tests {
    use super::*;

    /// A ticket with every staff-controlled column set to a recognisable
    /// value, so a column a body changes shows up as the body's value rather
    /// than this one.
    pub(super) fn existing_ticket() -> Ticket {
        let now = chrono::DateTime::UNIX_EPOCH.naive_utc();
        Ticket {
            id: 1,
            title: "As filed".into(),
            priority: TicketPriority::Low,
            requester_uuid: Some(Uuid::from_u128(1)),
            assignee_uuid: Some(Uuid::from_u128(2)),
            created_at: now,
            updated_at: now,
            created_by: Some(Uuid::from_u128(1)),
            closed_at: None,
            closed_by: None,
            category_id: Some(10),
            submitted_via: Some("email".into()),
            verification_state: Some("verified".into()),
            origin_channel_id: Some(20),
            workflow_state_id: 30,
            triage_state: Some("triaged".into()),
            due_date: Some(now),
            recurrence_rule: Some("FREQ=DAILY".into()),
            recurrence_template_id: Some(40),
            resolution_notes: Some("resolved by staff".into()),
            workspace_id: 1,
            first_response_at: None,
            sla_response_target_at: None,
            sla_response_breached_at: None,
            sla_resolution_target_at: None,
            sla_resolution_breached_at: None,
            uuid: Uuid::from_u128(4),
            spam_suspected: false,
            start_date: Some(now),
            sla_clock_started_at: None,
            sla_paused_at: None,
            sla_timed_from: None,
            client_id: Some(7),
            sla_override: "none".into(),
            approval_state: None,
            number: 1,
            raised_by_staff: false,
            blank_at: None,
            rules_held_at: None,
            rules_released_at: None,
            due_time: Some(chrono::NaiveTime::MIN),
            start_time: None,
            rank: Some("a0".into()),
            estimate_minutes: Some(30),
        }
    }

    /// What a requester might PUT to take over their own ticket: every
    /// staff-controlled column set to something of their choosing.
    fn hostile_body() -> NewTicket {
        NewTicket {
            title: "Retitled by the requester".into(),
            workflow_state_id: 99,
            priority: TicketPriority::High,
            requester_uuid: Some(Uuid::from_u128(999)),
            assignee_uuid: Some(Uuid::from_u128(998)),
            category_id: Some(997),
            submitted_via: Some("forged".into()),
            verification_state: Some("forged".into()),
            origin_channel_id: Some(995),
            triage_state: Some("forged".into()),
            due_date: None,
            start_date: None,
            recurrence_rule: Some("FREQ=HOURLY".into()),
            recurrence_template_id: Some(994),
            resolution_notes: Some("forged".into()),
            spam_suspected: true,
            due_time: None,
            start_time: None,
            estimate_minutes: None,
            acknowledge: Some(false),
            client_id: Some(993),
        }
    }

    /// The body of a client that read the ticket and sent it back.
    fn faithful_body(existing: &Ticket) -> NewTicket {
        NewTicket {
            title: existing.title.clone(),
            workflow_state_id: existing.workflow_state_id,
            priority: existing.priority,
            requester_uuid: existing.requester_uuid,
            assignee_uuid: existing.assignee_uuid,
            category_id: existing.category_id,
            submitted_via: existing.submitted_via.clone(),
            verification_state: existing.verification_state.clone(),
            origin_channel_id: existing.origin_channel_id,
            triage_state: existing.triage_state.clone(),
            due_date: existing.due_date,
            start_date: existing.start_date,
            recurrence_rule: existing.recurrence_rule.clone(),
            recurrence_template_id: existing.recurrence_template_id,
            resolution_notes: existing.resolution_notes.clone(),
            spam_suspected: existing.spam_suspected,
            due_time: existing.due_time,
            start_time: existing.start_time,
            estimate_minutes: existing.estimate_minutes,
            acknowledge: None,
            client_id: existing.client_id,
        }
    }

    #[test]
    fn a_put_changes_none_of_the_server_columns() {
        let existing = Ticket {
            spam_suspected: true,
            ..existing_ticket()
        };
        let body = NewTicket {
            spam_suspected: false,
            ..hostile_body()
        };
        let out = body
            .changes_from(&existing)
            .client_columns()
            .expect("only client columns");

        assert_eq!(out.verification_state, None);
        assert_eq!(out.origin_channel_id, None);
        assert_eq!(out.triage_state, None, "cannot self-triage");
        assert_eq!(out.recurrence_template_id, None);
        assert_eq!(out.closed_at, None);
        assert_eq!(out.spam_suspected, None, "a false spam flag clears nothing");
        // The client columns that differ are set.
        assert_eq!(out.title.as_deref(), Some("Retitled by the requester"));
        assert_eq!(out.workflow_state_id, Some(99));
        assert_eq!(out.priority, Some(TicketPriority::High));
        assert_eq!(out.assignee_uuid, Some(Some(Uuid::from_u128(998))));
        assert_eq!(out.category_id, Some(Some(997)));
        assert!(!out.changes_only_title(), "more than the title");
    }

    /// A requester resubmitting the row they were shown changes nothing, so
    /// the endpoint doesn't refuse a retitle that echoes the rest.
    #[test]
    fn resubmitting_the_current_values_changes_nothing() {
        let existing = existing_ticket();
        let out = faithful_body(&existing).changes_from(&existing);
        assert_eq!(out.changed_columns().count(), 0);

        let retitled = NewTicket {
            title: "Retitled".into(),
            ..faithful_body(&existing)
        };
        let out = retitled.changes_from(&existing);
        assert_eq!(out.changed_columns().collect::<Vec<_>>(), ["title"]);
        assert!(out.changes_only_title());
    }

    /// A body that leaves a column out leaves it as it is, as PUT did when it
    /// wrote the body as a changeset.
    #[test]
    fn a_column_left_out_stays_as_it_is() {
        let existing = existing_ticket();
        let body = NewTicket {
            title: existing.title.clone(),
            workflow_state_id: existing.workflow_state_id,
            priority: existing.priority,
            ..NewTicket::default()
        };
        let out = body.changes_from(&existing);
        assert_eq!(out.changed_columns().count(), 0);
    }

    #[test]
    fn a_client_may_clear_the_spam_flag_and_mark_triaged_and_set_no_other_server_column() {
        let not_spam = TicketUpdate {
            spam_suspected: Some(false),
            ..TicketUpdate::default()
        };
        assert!(not_spam.client_columns().is_ok());
        let triaged = TicketUpdate {
            triage_state: Some(Some("triaged".into())),
            ..TicketUpdate::default()
        };
        assert_eq!(
            triaged.client_columns().unwrap().triage_state,
            Some(Some("triaged".into())),
            "Mark as triaged"
        );
        for refused in [
            TicketUpdate {
                spam_suspected: Some(true),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                triage_state: Some(Some("untriaged".into())),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                triage_state: Some(None),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                verification_state: Some(None),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                closed_at: Some(None),
                ..TicketUpdate::default()
            },
        ] {
            assert_eq!(refused.client_columns().unwrap_err(), ServerOwnedColumn);
        }
    }

    #[test]
    fn a_new_ticket_takes_none_of_the_server_columns() {
        let out = hostile_body().without_server_columns();
        assert_eq!(out.submitted_via, None);
        assert_eq!(out.verification_state, None);
        assert_eq!(out.origin_channel_id, None);
        assert_eq!(out.triage_state, None);
        assert_eq!(out.recurrence_template_id, None);
        assert!(!out.spam_suspected);
        // Staff set the rest.
        assert_eq!(out.workflow_state_id, 99);
        assert_eq!(out.priority, TicketPriority::High);
        assert_eq!(out.assignee_uuid, Some(Uuid::from_u128(998)));
        assert_eq!(out.requester_uuid, Some(Uuid::from_u128(999)));
    }

    #[test]
    fn someone_who_doesnt_handle_tickets_files_their_own() {
        let me = Uuid::from_u128(5);
        let out = hostile_body().without_server_columns().as_filed_by(me, 7);
        assert_eq!(out.title, "Retitled by the requester");
        assert_eq!(out.category_id, Some(997));
        assert_eq!(out.requester_uuid, Some(me));
        assert_eq!(out.triage_state.as_deref(), Some("untriaged"));
        assert_eq!(out.workflow_state_id, 7);
        assert_eq!(out.assignee_uuid, None);
        assert_eq!(out.priority, TicketPriority::default());
        assert_eq!(out.recurrence_rule, None);
        assert_eq!(out.resolution_notes, None);
    }

    /// A client that reads a ticket can send the body straight back as a PUT.
    #[test]
    fn a_ticket_as_sent_reads_back_as_a_put_body() {
        let wire = serde_json::to_value(existing_ticket()).expect("serialize ticket");
        let body = serde_json::from_value::<NewTicket>(wire);
        assert!(body.is_ok(), "a GET body is a valid PUT body: {body:?}");
    }

    /// The columns the server owns aren't read from a body at all, so a value
    /// of the wrong shape for one can't fail the request.
    #[test]
    fn a_body_never_reads_the_server_columns() {
        let body: NewTicket = serde_json::from_value(serde_json::json!({
            "title": "Printer jammed",
            "workflow_state_id": 1,
            "priority": "low",
            "submitted_via": 5,
            "verification_state": [],
            "origin_channel_id": "x",
            "triage_state": {},
            "recurrence_template_id": "y",
            "spam_suspected": "yes",
        }))
        .expect("server columns are not parsed");
        assert_eq!(body.submitted_via, None);
        assert_eq!(body.verification_state, None);
        assert_eq!(body.origin_channel_id, None);
        assert_eq!(body.triage_state, None);
        assert_eq!(body.recurrence_template_id, None);
        assert!(!body.spam_suspected);
    }
}

#[cfg(test)]
mod changed_fields_tests {
    use super::*;

    fn stored() -> Ticket {
        super::new_ticket_write_tests::existing_ticket()
    }

    #[test]
    fn names_each_column_whose_value_changed() {
        let before = stored();
        let after = Ticket {
            priority: TicketPriority::High,
            assignee_uuid: None,
            ..stored()
        };
        let update = TicketUpdate {
            priority: Some(TicketPriority::High),
            assignee_uuid: Some(None),
            updated_at: Some(chrono::DateTime::UNIX_EPOCH.naive_utc()),
            ..TicketUpdate::default()
        };
        assert_eq!(
            update.changed_fields(&before, &after, false),
            ["ticket.assignee_uuid", "ticket.priority"]
        );
    }

    #[test]
    fn leaves_out_a_column_set_to_its_value() {
        let before = stored();
        let after = Ticket {
            title: "Renamed".into(),
            ..stored()
        };
        let update = TicketUpdate {
            title: Some("Renamed".into()),
            priority: Some(before.priority),
            category_id: Some(before.category_id),
            ..TicketUpdate::default()
        };
        assert_eq!(
            update.changed_fields(&before, &after, false),
            ["ticket.title"]
        );
        let echo = TicketUpdate {
            priority: Some(before.priority),
            ..TicketUpdate::default()
        };
        assert!(echo.changed_fields(&before, &before, false).is_empty());
    }

    #[test]
    fn a_move_names_the_category_only_when_it_changed() {
        let before = stored();
        let after = Ticket {
            workflow_state_id: before.workflow_state_id + 1,
            ..stored()
        };
        let update = TicketUpdate {
            workflow_state_id: Some(after.workflow_state_id),
            ..TicketUpdate::default()
        };
        assert_eq!(
            update.changed_fields(&before, &after, false),
            ["ticket.workflow_state_id"]
        );
        assert_eq!(
            update.changed_fields(&before, &after, true),
            [WORKFLOW_STATE_CATEGORY_FIELD, "ticket.workflow_state_id"]
        );
    }

    #[test]
    fn an_empty_update_names_nothing() {
        let before = stored();
        assert!(TicketUpdate::default()
            .changed_fields(&before, &before, false)
            .is_empty());
    }
}
