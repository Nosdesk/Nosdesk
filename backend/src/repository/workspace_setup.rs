//! The facts the Setup page reads (`GET /api/admin/setup`): what the
//! workspace's channels, team, devices, request form, sign-in and imports
//! hold right now. Reads only, each a fact with its date where it has one;
//! the handler turns them into the page's rows.
//!
//! Every read here is on FORCE-RLS tenant tables and also filters on the
//! workspace explicitly, so the caller runs it with the workspace pinned
//! (`TenantConn`) and gets the same answer under a bypass context.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use diesel::dsl::{count_star, max, min};
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{
    Channel, RuleApplicationStatus, RuleState, RuleTriggerKind, CHANNEL_DIRECTION_INBOUND,
    CHANNEL_DIRECTION_OUTBOUND, INBOUND_ADDRESS_STATUS_ACTIVE,
};
use crate::schema::{
    channel_messages, channels, import_jobs, inbound_addresses, notification_types,
    rule_applications, rules, tickets, user_push_devices, users, workspace_identity_providers,
    workspace_import_jobs, workspace_members, workspace_notification_defaults,
};

/// Roles that answer tickets. Mirrors `repository::workspaces`.
const STAFF_ROLES: [&str; 3] = ["owner", "admin", "agent"];

/// Each channel's newest inbound message, by channel. Read from
/// `channel_messages` (the `channel_messages_inbound_received` index), not
/// `channels.last_polled_at`, which every state update writes, errors
/// included, and which forwarding and managed channels never write.
pub fn last_inbound_by_channel(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> QueryResult<BTreeMap<i32, DateTime<Utc>>> {
    Ok(channel_messages::table
        .filter(channel_messages::workspace_id.eq(workspace_id))
        .filter(channel_messages::direction.eq(CHANNEL_DIRECTION_INBOUND))
        .group_by(channel_messages::channel_id)
        .select((
            channel_messages::channel_id,
            max(channel_messages::received_at),
        ))
        .load::<(i32, Option<DateTime<Utc>>)>(conn)?
        .into_iter()
        .filter_map(|(id, at)| at.map(|at| (id, at)))
        .collect())
}

/// The newest reply the workspace sent out through a channel.
pub fn last_outbound(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> QueryResult<Option<DateTime<Utc>>> {
    channel_messages::table
        .filter(channel_messages::workspace_id.eq(workspace_id))
        .filter(channel_messages::direction.eq(CHANNEL_DIRECTION_OUTBOUND))
        .select(max(channel_messages::received_at))
        .first(conn)
}

/// A channel with what Setup says about it.
pub struct ChannelFacts {
    pub channel: Channel,
    /// For a forwarding channel, the token its address is built from.
    pub forward_token: Option<String>,
    pub last_received_at: Option<DateTime<Utc>>,
}

/// The workspace's channels, oldest first.
pub fn channels(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<Vec<ChannelFacts>> {
    let rows: Vec<Channel> = channels::table
        .filter(channels::workspace_id.eq(workspace_id))
        .order(channels::id.asc())
        .load(conn)?;
    let received = last_inbound_by_channel(conn, workspace_id)?;
    let tokens: BTreeMap<i32, String> = inbound_addresses::table
        .filter(inbound_addresses::workspace_id.eq(workspace_id))
        .filter(inbound_addresses::status.eq(INBOUND_ADDRESS_STATUS_ACTIVE))
        .order(inbound_addresses::id.asc())
        .select((inbound_addresses::channel_id, inbound_addresses::token))
        .load::<(i32, String)>(conn)?
        .into_iter()
        .collect();
    Ok(rows
        .into_iter()
        .map(|channel| ChannelFacts {
            forward_token: tokens.get(&channel.id).cloned(),
            last_received_at: received.get(&channel.id).copied(),
            channel,
        })
        .collect())
}

/// Whether the workspace holds any ticket.
pub fn has_tickets(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<bool> {
    diesel::select(diesel::dsl::exists(
        tickets::table.filter(tickets::workspace_id.eq(workspace_id)),
    ))
    .get_result(conn)
}

/// A staff member, by name.
pub struct StaffMember {
    pub uuid: Uuid,
    pub name: String,
}

/// The workspace's team: staff who have joined, and invites not yet taken up.
pub struct TeamFacts {
    /// Joined staff, oldest membership first.
    pub staff: Vec<StaffMember>,
    pub pending_invites: i64,
    pub oldest_invite_at: Option<DateTime<Utc>>,
}

pub fn team(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<TeamFacts> {
    let current = || {
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::role.eq_any(STAFF_ROLES))
            .filter(workspace_members::removed_at.is_null())
    };
    let staff = current()
        .filter(workspace_members::accepted_at.is_not_null())
        .inner_join(users::table.on(users::uuid.eq(workspace_members::user_uuid)))
        .filter(users::deleted_at.is_null())
        .order((workspace_members::invited_at.asc(), users::name.asc()))
        .select((users::uuid, users::name))
        .load::<(Uuid, String)>(conn)?
        .into_iter()
        .map(|(uuid, name)| StaffMember { uuid, name })
        .collect();
    let (pending_invites, oldest_invite_at) = current()
        .filter(workspace_members::accepted_at.is_null())
        .select((count_star(), min(workspace_members::invited_at)))
        .first::<(i64, Option<DateTime<Utc>>)>(conn)?;
    Ok(TeamFacts {
        staff,
        pending_invites,
        oldest_invite_at,
    })
}

/// The platforms (`ios`, `android`) of `user`'s live devices in the
/// workspace, one per device.
pub fn device_platforms(
    conn: &mut DbConnection,
    workspace_id: i32,
    user: Uuid,
) -> QueryResult<Vec<String>> {
    user_push_devices::table
        .filter(user_push_devices::workspace_id.eq(workspace_id))
        .filter(user_push_devices::user_uuid.eq(user))
        .filter(user_push_devices::revoked_at.is_null())
        .order(user_push_devices::created_at.asc())
        .select(user_push_devices::platform)
        .load(conn)
}

/// The workspace's stored defaults for one notification type, as
/// `(channel, frequency, locked)`, with the type's own default channels and
/// whether it interrupts. `None` when no such type exists.
pub type TypeDefaults = (serde_json::Value, bool, Vec<(String, String, bool)>);

pub fn notification_defaults(
    conn: &mut DbConnection,
    workspace_id: i32,
    type_code: &str,
) -> QueryResult<Option<TypeDefaults>> {
    let Some((type_id, default_channels, interrupts)) = notification_types::table
        .filter(notification_types::code.eq(type_code))
        .select((
            notification_types::id,
            notification_types::default_channels,
            notification_types::interrupts,
        ))
        .first::<(i32, serde_json::Value, bool)>(conn)
        .optional()?
    else {
        return Ok(None);
    };
    let rows = workspace_notification_defaults::table
        .filter(workspace_notification_defaults::workspace_id.eq(workspace_id))
        .filter(workspace_notification_defaults::notification_type_id.eq(type_id))
        .select((
            workspace_notification_defaults::channel,
            workspace_notification_defaults::frequency,
            workspace_notification_defaults::locked,
        ))
        .load(conn)?;
    Ok(Some((default_channels, interrupts, rows)))
}

/// The display names of the requester sign-in providers that are on.
pub fn requester_sign_in(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<Vec<String>> {
    workspace_identity_providers::table
        .filter(workspace_identity_providers::workspace_id.eq(workspace_id))
        .filter(workspace_identity_providers::enabled.eq(true))
        .order(workspace_identity_providers::id.asc())
        .select(workspace_identity_providers::display_name)
        .load(conn)
}

/// What has been brought into the workspace.
pub struct ImportFacts {
    /// Imports that finished and weren't removed: spreadsheets, documentation,
    /// directories, helpdesks and other Nosdesk workspaces together.
    pub completed: i64,
    pub last_completed_at: Option<DateTime<Utc>>,
    /// Any import ever started, finished or not.
    pub any: bool,
}

pub fn imports(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<ImportFacts> {
    let (completed, last_completed_at) = import_jobs::table
        .filter(import_jobs::workspace_id.eq(workspace_id))
        .filter(import_jobs::completed_at.is_not_null())
        .filter(import_jobs::removed_at.is_null())
        .select((count_star(), max(import_jobs::completed_at)))
        .first::<(i64, Option<DateTime<Utc>>)>(conn)?;
    let (archives, last_archive_at) = workspace_import_jobs::table
        .filter(workspace_import_jobs::workspace_id.eq(workspace_id))
        .filter(workspace_import_jobs::applied_at.is_not_null())
        .filter(workspace_import_jobs::reset_at.is_null())
        .select((count_star(), max(workspace_import_jobs::applied_at)))
        .first::<(i64, Option<DateTime<Utc>>)>(conn)?;
    let started: i64 = import_jobs::table
        .filter(import_jobs::workspace_id.eq(workspace_id))
        .select(count_star())
        .first(conn)?;
    let archives_started: i64 = workspace_import_jobs::table
        .filter(workspace_import_jobs::workspace_id.eq(workspace_id))
        .select(count_star())
        .first(conn)?;
    Ok(ImportFacts {
        completed: completed + archives,
        last_completed_at: last_completed_at.max(last_archive_at),
        any: started + archives_started > 0,
    })
}

/// How far back Setup looks for a routing rule's failures.
pub const ROUTING_FAILURE_WINDOW: chrono::Duration = chrono::Duration::days(7);

/// A rule that can assign a new request as it arrives: a `ticket_created`
/// rule, not archived, with an `assign` step.
pub struct RoutingRule {
    pub id: i32,
    pub name: String,
    pub state: RuleState,
    /// Requests the rule failed on since `since` (each counted once).
    pub failed_tickets: i64,
    /// The newest of those failures' recorded reason.
    pub last_failure_reason: Option<String>,
}

/// Whether one of a rule's steps assigns the ticket.
fn assigns(actions: &serde_json::Value) -> bool {
    actions.as_array().is_some_and(|steps| {
        steps
            .iter()
            .any(|step| step.get("kind").and_then(|k| k.as_str()) == Some("assign"))
    })
}

/// The workspace's live and dry-run routing rules, in the order the engine
/// runs them (priority, then age), each with its failures since `since`.
/// Drafts, paused and archived rules route nothing, so they aren't here.
pub fn routing_rules(
    conn: &mut DbConnection,
    workspace_id: i32,
    since: DateTime<Utc>,
) -> QueryResult<Vec<RoutingRule>> {
    let candidates: Vec<(i32, String, RuleState, serde_json::Value)> = rules::table
        .filter(rules::workspace_id.eq(workspace_id))
        .filter(rules::archived_at.is_null())
        .filter(rules::trigger_kind.eq(RuleTriggerKind::TicketCreated))
        .filter(rules::state.eq_any([RuleState::Live, RuleState::DryRun]))
        .order((rules::priority.asc(), rules::id.asc()))
        .select((rules::id, rules::name, rules::state, rules::actions))
        .load(conn)?;
    let routing: Vec<_> = candidates
        .into_iter()
        .filter(|(_, _, _, actions)| assigns(actions))
        .collect();
    let ids: Vec<i32> = routing.iter().map(|(id, ..)| *id).collect();
    // Newest first, so a rule's first row carries its latest reason.
    let failures: Vec<(i32, i32, Option<String>)> = if ids.is_empty() {
        Vec::new()
    } else {
        rule_applications::table
            .filter(rule_applications::workspace_id.eq(workspace_id))
            .filter(rule_applications::rule_id.eq_any(&ids))
            .filter(rule_applications::status.eq(RuleApplicationStatus::Failed))
            .filter(rule_applications::applied_at.ge(since))
            .order(rule_applications::applied_at.desc())
            .select((
                rule_applications::rule_id,
                rule_applications::ticket_id,
                rule_applications::failure_reason,
            ))
            .load(conn)?
    };
    Ok(routing
        .into_iter()
        .map(|(id, name, state, _)| {
            let mine = failures.iter().filter(|(rule, ..)| *rule == id);
            let tickets: std::collections::BTreeSet<i32> =
                mine.clone().map(|(_, ticket, _)| *ticket).collect();
            RoutingRule {
                id,
                name,
                state,
                failed_tickets: tickets.len() as i64,
                last_failure_reason: mine.into_iter().next().and_then(|(.., r)| r.clone()),
            }
        })
        .collect())
}
