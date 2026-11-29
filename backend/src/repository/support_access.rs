//! Nosdesk support's access to one workspace (docs/plans/support-access.md):
//! the insert-only access log, and the operator projections the support and
//! ops routes return.
//!
//! Every read and write here is on FORCE-RLS tenant tables, so the caller
//! MUST run it with the workspace pinned (`with_actor_context`). The
//! projections return ids, enums, numbers and masked addresses only: no
//! titles, names or other text a customer or their senders wrote.

use std::collections::BTreeMap;

use diesel::dsl::count_star;
use diesel::prelude::*;

use crate::db::DbConnection;
use crate::models::{
    NewSupportAccessLogEntry, SupportAccessLogEntry, SupportChannelRow, SupportPersonRow,
    SupportTicketRow, WorkflowStateCategory, WorkspaceSetup,
};
use crate::schema::{
    channel_messages, channels, email_suppressions, rules, support_access_log, tickets,
    user_emails, workflow_states, workspace_members,
};

// sync-audit-only: the access log is itself the record of the call; it is not workspace content and never syncs
/// Record one support call. Runs before the handler, in its own committed
/// transaction; a unique violation on `cp_request_id` means the token was
/// already used.
pub fn insert_log_entry(
    conn: &mut DbConnection,
    entry: &NewSupportAccessLogEntry,
) -> QueryResult<i64> {
    diesel::insert_into(support_access_log::table)
        .values(entry)
        .returning(support_access_log::id)
        .get_result(conn)
}

/// The workspace's access log, newest first, optionally for one grant and
/// before an id (for paging).
pub fn list_log(
    conn: &mut DbConnection,
    workspace_id: i32,
    grant: Option<uuid::Uuid>,
    before: Option<i64>,
    limit: i64,
) -> QueryResult<Vec<SupportAccessLogEntry>> {
    let mut q = support_access_log::table
        .filter(support_access_log::workspace_id.eq(workspace_id))
        .select(SupportAccessLogEntry::as_select())
        .order(support_access_log::id.desc())
        .limit(limit)
        .into_boxed();
    if let Some(grant) = grant {
        q = q.filter(support_access_log::grant_id.eq(grant));
    }
    if let Some(before) = before {
        q = q.filter(support_access_log::id.lt(before));
    }
    q.load(conn)
}

/// One page of the workspace's tickets, most recently updated first, and
/// the total. Metadata only.
pub fn tickets_page(
    conn: &mut DbConnection,
    workspace_id: i32,
    offset: i64,
    limit: i64,
) -> QueryResult<(Vec<SupportTicketRow>, i64)> {
    let total: i64 = tickets::table
        .filter(tickets::workspace_id.eq(workspace_id))
        .select(count_star())
        .first(conn)?;
    let rows = tickets::table
        .inner_join(workflow_states::table.on(workflow_states::id.eq(tickets::workflow_state_id)))
        .filter(tickets::workspace_id.eq(workspace_id))
        .order((tickets::updated_at.desc(), tickets::id.desc()))
        .offset(offset)
        .limit(limit)
        .select((
            tickets::number,
            workflow_states::category,
            tickets::priority,
            tickets::assignee_uuid,
            tickets::requester_uuid,
            tickets::submitted_via,
            tickets::created_at,
            tickets::updated_at,
            tickets::closed_at,
            tickets::spam_suspected,
        ))
        .load::<SupportTicketRow>(conn)?;
    Ok((rows, total))
}

// members-any-status: support sees removed members too, with removed_at, to explain history
/// One page of the workspace's members, oldest first, and the total. A
/// masked primary address stands in for the person; no names.
pub fn people_page(
    conn: &mut DbConnection,
    workspace_id: i32,
    offset: i64,
    limit: i64,
) -> QueryResult<(Vec<SupportPersonRow>, i64)> {
    let total: i64 = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .select(count_star())
        .first(conn)?;
    let members: Vec<(
        uuid::Uuid,
        String,
        chrono::DateTime<chrono::Utc>,
        Option<chrono::DateTime<chrono::Utc>>,
        Option<chrono::DateTime<chrono::Utc>>,
    )> = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .order((
            workspace_members::invited_at.asc(),
            workspace_members::user_uuid.asc(),
        ))
        .offset(offset)
        .limit(limit)
        .select((
            workspace_members::user_uuid,
            workspace_members::role,
            workspace_members::invited_at,
            workspace_members::accepted_at,
            workspace_members::removed_at,
        ))
        .load(conn)?;
    let uuids: Vec<uuid::Uuid> = members.iter().map(|m| m.0).collect();
    let primaries: BTreeMap<uuid::Uuid, String> = user_emails::table
        .filter(user_emails::user_uuid.eq_any(&uuids))
        .filter(user_emails::is_primary.eq(true))
        .select((user_emails::user_uuid, user_emails::email))
        .load::<(uuid::Uuid, String)>(conn)?
        .into_iter()
        .collect();
    let rows = members
        .into_iter()
        .map(
            |(user_uuid, role, invited_at, accepted_at, removed_at)| SupportPersonRow {
                email_masked: primaries.get(&user_uuid).map(|e| mask_email(e)),
                user_uuid,
                role,
                invited_at,
                accepted_at,
                removed_at,
            },
        )
        .collect();
    Ok((rows, total))
}

// members-any-status: current members by role, removed members counted apart
/// The workspace's setup in numbers: members by role, tickets by state
/// category, channels by kind and state, live rules and suppressions.
pub fn workspace_setup(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<WorkspaceSetup> {
    let mut members_by_role = BTreeMap::new();
    let mut removed_members = 0;
    let roles: Vec<(String, bool)> = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .select((
            workspace_members::role,
            workspace_members::removed_at.is_not_null(),
        ))
        .load(conn)?;
    for (role, removed) in roles {
        if removed {
            removed_members += 1;
        } else {
            *members_by_role.entry(role).or_insert(0) += 1;
        }
    }

    let mut tickets_by_state_category = BTreeMap::new();
    let categories: Vec<WorkflowStateCategory> = tickets::table
        .inner_join(workflow_states::table.on(workflow_states::id.eq(tickets::workflow_state_id)))
        .filter(tickets::workspace_id.eq(workspace_id))
        .select(workflow_states::category)
        .load(conn)?;
    for category in categories {
        let key = serde_json::to_value(category)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        *tickets_by_state_category.entry(key).or_insert(0) += 1;
    }

    let polled: Vec<(i32, String, bool, Option<chrono::DateTime<chrono::Utc>>)> = channels::table
        .filter(channels::workspace_id.eq(workspace_id))
        .order(channels::id.asc())
        .select((
            channels::id,
            channels::provider,
            channels::enabled,
            channels::last_polled_at,
        ))
        .load(conn)?;
    let received: BTreeMap<i32, Option<chrono::DateTime<chrono::Utc>>> = channel_messages::table
        .filter(channel_messages::workspace_id.eq(workspace_id))
        .filter(channel_messages::direction.eq("inbound"))
        .group_by(channel_messages::channel_id)
        .select((
            channel_messages::channel_id,
            diesel::dsl::max(channel_messages::received_at),
        ))
        .load::<(i32, Option<chrono::DateTime<chrono::Utc>>)>(conn)?
        .into_iter()
        .collect();
    let channels = polled
        .into_iter()
        .map(|(id, kind, enabled, last_polled_at)| SupportChannelRow {
            id,
            kind,
            enabled,
            last_polled_at,
            last_received_at: received.get(&id).copied().flatten(),
        })
        .collect();

    let rules: i64 = rules::table
        .filter(rules::workspace_id.eq(workspace_id))
        .filter(rules::archived_at.is_null())
        .select(count_star())
        .first(conn)?;
    let email_suppressions: i64 = email_suppressions::table
        .filter(email_suppressions::workspace_id.eq(workspace_id))
        .select(count_star())
        .first(conn)?;

    Ok(WorkspaceSetup {
        members_by_role,
        tickets_by_state_category,
        removed_members,
        channels,
        rules,
        email_suppressions,
    })
}

/// `connor@onthego.plumbing` to `c***@onthego.plumbing`. Keeps the
/// domain, which is how support tells a customer's own people from their
/// senders; an address without one masks to `***`.
pub fn mask_email(email: &str) -> String {
    match email.rsplit_once('@') {
        Some((local, domain)) if !domain.is_empty() => {
            let first: String = local.chars().take(1).collect();
            format!("{first}***@{domain}")
        }
        _ => "***".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::mask_email;

    #[test]
    fn masks_keep_the_first_character_and_the_domain() {
        assert_eq!(
            mask_email("connor@onthego.plumbing"),
            "c***@onthego.plumbing"
        );
        assert_eq!(mask_email("@example.com"), "***@example.com");
        assert_eq!(mask_email("no-at-sign"), "***");
        assert_eq!(mask_email("é@x.test"), "é***@x.test");
    }
}
