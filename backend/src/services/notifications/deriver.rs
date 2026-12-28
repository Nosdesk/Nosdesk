//! Notifications derived from `sync_actions`.
//!
//! A ticket assignment, a status change and a comment are facts recorded in
//! the event log by every write path (REST, sync push, bulk, automations).
//! Deriving the notification from the row, rather than from whichever handler
//! happened to perform the write, is what keeps a new write path from silently
//! losing it. `docs/plans/notifications-from-sync-actions.md` has the design.
//!
//! Two stages. [`derive`] is pure and reads only the row: it produces
//! [`Intent`]s and is unit tested on literal rows. [`resolve`] turns an intent
//! into payloads and is the only part that queries (actor display, watchers,
//! the internal-note staff gate, status categories).

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde_json::Value;
use uuid::Uuid;

use super::mentions::{parse_mentions, strip_html_for_preview, truncate_preview};
use super::types::{
    NotificationActor, NotificationEntity, NotificationPayload, NotificationTypeCode,
};
use crate::db::DbConnection;
use crate::repository;
use crate::sync::ActorKind;

/// The columns of a `sync_actions` row the deriver reads.
#[derive(Debug, Clone)]
pub struct SyncActionRow {
    pub sync_id: i64,
    pub workspace_id: i32,
    pub event_type: String,
    pub data: Value,
    pub actor_uuid: Option<Uuid>,
    pub actor_kind: String,
    pub occurred_at: DateTime<Utc>,
}

/// What a row means for notifications, before anyone is looked up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    /// `assignee` now owns the ticket and did not do it themselves.
    Assigned {
        ticket_id: i32,
        ticket_title: String,
        assignee: Uuid,
    },
    /// The workflow state moved; whether the requester hears about it depends
    /// on the state *category* changing, which needs a lookup.
    StatusChanged {
        ticket_id: i32,
        ticket_title: String,
        requester: Uuid,
        previous_state_id: i32,
        state_id: i32,
    },
    /// A ticket was opened with a requester who didn't arrive through an email
    /// channel (that path sends its own auto-acknowledgement). Whether they
    /// hear about it depends on their not being staff, which needs a lookup.
    Created {
        ticket_id: i32,
        ticket_title: String,
        requester: Uuid,
    },
    /// A request opened waiting for triage (`services::triage::pages_team`);
    /// the workspace's staff hear about it.
    AwaitingTriage {
        ticket_id: i32,
        ticket_title: String,
    },
    /// A comment landed. Recipients and mentions are resolved against the
    /// ticket's watchers and, for an internal note, its staff.
    Commented {
        ticket_id: i32,
        ticket_title: String,
        comment_id: i32,
        commenter: Uuid,
        is_internal: bool,
        requester: Option<Uuid>,
        assignee: Option<Uuid>,
        mentions: Vec<Uuid>,
        /// The comment as stored. Its preview is made when the
        /// notification is, with mentions named as the people are then.
        content: String,
    },
    /// A request waits for these approvers.
    ApprovalRequested {
        ticket_id: i32,
        ticket_title: String,
        approvers: Vec<Uuid>,
    },
    /// A request's approval concluded (approved, declined or skipped).
    ApprovalDecided {
        ticket_id: i32,
        ticket_title: String,
        requester: Uuid,
        state: String,
        comment: Option<String>,
    },
    /// A comment on `source_ticket_id` mentioned the ticket `assignee` owns.
    Referenced {
        ticket_id: i32,
        source_ticket_id: i32,
        comment_id: i32,
        is_internal: bool,
        assignee: Uuid,
    },
}

impl Intent {
    /// The ticket the intent is about.
    fn ticket_id(&self) -> i32 {
        match self {
            Intent::Assigned { ticket_id, .. }
            | Intent::StatusChanged { ticket_id, .. }
            | Intent::Created { ticket_id, .. }
            | Intent::AwaitingTriage { ticket_id, .. }
            | Intent::Commented { ticket_id, .. }
            | Intent::ApprovalRequested { ticket_id, .. }
            | Intent::ApprovalDecided { ticket_id, .. }
            | Intent::Referenced { ticket_id, .. } => *ticket_id,
        }
    }
}

fn uuid_at(data: &Value, key: &str) -> Option<Uuid> {
    data.get(key)
        .and_then(Value::as_str)
        .and_then(|s| Uuid::parse_str(s).ok())
}

fn i32_at(data: &Value, key: &str) -> Option<i32> {
    data.get(key)
        .and_then(Value::as_i64)
        .and_then(|v| i32::try_from(v).ok())
}

fn str_at<'a>(data: &'a Value, key: &str) -> Option<&'a str> {
    data.get(key).and_then(Value::as_str)
}

/// Pure: the intents a row carries. Keyed on the before/after pairs in
/// `data`, not on `event_type`, because a combined update is labelled by its
/// most specific field and would otherwise mask the assignment underneath.
pub fn derive(row: &SyncActionRow) -> Vec<Intent> {
    let data = &row.data;
    let mut intents = Vec::new();

    // A quiet ticket event notifies nobody, whatever its row carries.
    if crate::repository::tickets::is_quiet_ticket_event(&row.event_type) {
        return intents;
    }

    // Imported history never gets here: its rows carry an import reference,
    // which the outbox trigger skips (`sync::actor::IMPORT_REF_PREFIX`).
    if row.event_type == "comment.created" {
        let commenter = uuid_at(data, "user_uuid");
        let (Some(comment_id), Some(ticket_id), Some(commenter)) =
            (i32_at(data, "id"), i32_at(data, "ticket_id"), commenter)
        else {
            return intents;
        };
        let content = str_at(data, "content").unwrap_or_default();
        let mentions = parse_mentions(content)
            .into_iter()
            .filter(|u| *u != commenter)
            .collect();
        intents.push(Intent::Commented {
            ticket_id,
            ticket_title: str_at(data, "ticket_title").unwrap_or_default().to_string(),
            comment_id,
            commenter,
            is_internal: data
                .get("is_internal")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            requester: uuid_at(data, "ticket_requester_uuid"),
            assignee: uuid_at(data, "ticket_assignee_uuid"),
            mentions,
            content: content.to_string(),
        });
        return intents;
    }

    if row.event_type == "ticket_reference.added" {
        // The recipient is stamped on the row at write time so no ticket
        // read is needed here; the actor is the commenter.
        if let (Some(ticket_id), Some(source_ticket_id), Some(comment_id), Some(assignee)) = (
            i32_at(data, "ticket_id"),
            i32_at(data, "source_ticket_id"),
            i32_at(data, "comment_id"),
            uuid_at(data, "referenced_assignee_uuid"),
        ) {
            if Some(assignee) != row.actor_uuid {
                intents.push(Intent::Referenced {
                    ticket_id,
                    source_ticket_id,
                    comment_id,
                    is_internal: data
                        .get("is_internal")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    assignee,
                });
            }
        }
        return intents;
    }

    if row.event_type == "ticket.approval_requested" {
        if let Some(ticket_id) = i32_at(data, "id") {
            let approvers: Vec<Uuid> = data
                .get("approver_uuids")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .filter_map(|s| Uuid::parse_str(s).ok())
                        .collect()
                })
                .unwrap_or_default();
            if str_at(data, "approval_state") == Some("pending") && !approvers.is_empty() {
                intents.push(Intent::ApprovalRequested {
                    ticket_id,
                    ticket_title: str_at(data, "title").unwrap_or_default().to_string(),
                    approvers,
                });
            }
        }
        return intents;
    }

    if row.event_type == "ticket.approval_decided" {
        // Only the conclusion reaches the requester, not each approver's part.
        if let (Some(ticket_id), Some(requester), Some(state)) = (
            i32_at(data, "id"),
            uuid_at(data, "requester_uuid"),
            str_at(data, "approval_state"),
        ) {
            if state != "pending" {
                intents.push(Intent::ApprovalDecided {
                    ticket_id,
                    ticket_title: str_at(data, "title").unwrap_or_default().to_string(),
                    requester,
                    state: state.to_string(),
                    comment: str_at(data, "comment").map(str::to_string),
                });
            }
        }
        return intents;
    }

    // Ticket rows. Both keys are only ever written by the writes that can
    // change the field; their presence is the signal, their value the
    // comparison.
    let Some(ticket_id) = i32_at(data, "id") else {
        return intents;
    };
    let ticket_title = str_at(data, "title").unwrap_or_default().to_string();
    // `created_via.acknowledge: false` is a ticket filed with
    // `acknowledge: false` (`POST /api/tickets`).
    let acknowledged = data
        .get("created_via")
        .and_then(|c| c.get("acknowledge"))
        .and_then(Value::as_bool)
        != Some(false);
    if row.event_type == "ticket.created"
        && acknowledged
        && data.get("origin_channel_id").is_none_or(Value::is_null)
    {
        if let Some(requester) = uuid_at(data, "requester_uuid") {
            intents.push(Intent::Created {
                ticket_id,
                ticket_title: ticket_title.clone(),
                requester,
            });
        }
    }

    if row.event_type == "ticket.created" && crate::services::triage::pages_team(data) {
        intents.push(Intent::AwaitingTriage {
            ticket_id,
            ticket_title: ticket_title.clone(),
        });
    }

    if data.get("previous_assignee_uuid").is_some() {
        let previous = uuid_at(data, "previous_assignee_uuid");
        let current = uuid_at(data, "assignee_uuid");
        if let Some(assignee) = current {
            if Some(assignee) != previous && Some(assignee) != row.actor_uuid {
                intents.push(Intent::Assigned {
                    ticket_id,
                    ticket_title: ticket_title.clone(),
                    assignee,
                });
            }
        }
    }

    if data.get("previous_workflow_state_id").is_some() {
        let previous = i32_at(data, "previous_workflow_state_id");
        let current = i32_at(data, "workflow_state_id");
        if let (Some(previous_state_id), Some(state_id)) = (previous, current) {
            if previous_state_id != state_id {
                if let Some(requester) = uuid_at(data, "requester_uuid") {
                    if Some(requester) != row.actor_uuid {
                        intents.push(Intent::StatusChanged {
                            ticket_id,
                            ticket_title,
                            requester,
                            previous_state_id,
                            state_id,
                        });
                    }
                }
            }
        }
    }

    intents
}

/// The requester acknowledgement from the workspace's template
/// (`site_settings.requester_ack_template`), which takes the email channel
/// auto-ack's variables.
fn acknowledgement_from_template(
    template: &str,
    number: i32,
    ticket_title: &str,
    customer_name: &str,
    app_name: &str,
) -> String {
    let number = number.to_string();
    let first_name = crate::utils::template_variables::first_name(customer_name);
    crate::utils::template_variables::substitute(
        template,
        &[
            ("ticket_id", number.as_str()),
            ("ticket_title", ticket_title),
            ("customer_name", customer_name),
            ("customer_first_name", first_name.as_str()),
            ("app_name", app_name),
        ],
    )
}

/// The notification actor for a row. A human actor is looked up for their
/// display name; system, plugin and support actors carry none. Nosdesk
/// support is named as such, never as a person.
fn actor_for(conn: &mut DbConnection, row: &SyncActionRow) -> NotificationActor {
    let kind = actor_kind_of(&row.actor_kind);
    if kind == ActorKind::User {
        if let Some(uuid) = row.actor_uuid {
            if let Ok(user) = crate::repository::get_user_by_uuid(&uuid, conn) {
                return NotificationActor {
                    uuid,
                    name: user.name,
                    avatar_thumb: user.avatar_thumb,
                    kind,
                };
            }
        }
    }
    NotificationActor {
        uuid: row.actor_uuid.unwrap_or_else(Uuid::nil),
        name: non_person_actor_name(kind).to_string(),
        avatar_thumb: None,
        kind,
    }
}

/// A new request waiting for triage, for each of the workspace's owners and
/// admins but whoever opened it and whoever sent it in, unless whoever sent
/// it in is the only one of them and didn't open it (`triage::pages_among`). Read again as it stands now: a
/// rule may have assigned it, or the workspace hold it for approval, since
/// the row was written, and then it pages nobody. Nor does a ticket flagged
/// as suspected spam, which still waits in triage.
fn awaiting_triage(
    conn: &mut DbConnection,
    row: &SyncActionRow,
    ticket_id: i32,
    ticket_title: String,
    number: i32,
) -> QueryResult<Vec<NotificationPayload>> {
    let Ok(ticket) = repository::tickets::get_ticket_by_id(conn, ticket_id) else {
        return Ok(Vec::new());
    };
    if ticket.assignee_uuid.is_some()
        || ticket.spam_suspected
        || !crate::services::triage::ticket_is_awaiting(conn, &ticket)?
    {
        return Ok(Vec::new());
    }
    let actor = actor_for(conn, row);
    let staff = crate::services::triage::pages_among(
        crate::services::triage::staff_to_page(conn, row.workspace_id, None)?,
        row.actor_uuid,
        ticket.requester_uuid,
    );
    Ok(staff
        .into_iter()
        .map(|recipient| {
            NotificationPayload::new(
                NotificationTypeCode::TicketAwaitingTriage,
                recipient,
                actor.clone(),
                NotificationEntity::Ticket {
                    id: ticket_id,
                    number: Some(number),
                    title: ticket_title.clone(),
                },
                row.workspace_id,
            )
            .with_title("New request")
            .with_body(format!("Request #{number} came in: {ticket_title}"))
            .from_sync_action(row.sync_id)
        })
        .collect())
}

/// The actor kind a `sync_actions.actor_kind` string names. Anything
/// unrecognised reads as a person, as rows from before the column did.
fn actor_kind_of(raw: &str) -> ActorKind {
    match raw {
        "system" => ActorKind::System,
        "plugin" => ActorKind::Plugin,
        "operator" => ActorKind::Operator,
        _ => ActorKind::User,
    }
}

/// The display name for an actor that isn't looked up as a person.
fn non_person_actor_name(kind: ActorKind) -> &'static str {
    NotificationActor::non_person_name(kind)
}

/// Staff of `workspace_id` among `candidates`: platform admins, or members
/// with an owner/admin/agent seat. Scoped to *this* workspace; the earlier
/// hard-coded workspace 1 stripped every internal-note recipient elsewhere.
fn staff_among(
    conn: &mut DbConnection,
    workspace_id: i32,
    candidates: &[Uuid],
) -> QueryResult<HashSet<Uuid>> {
    use crate::schema::{users, workspace_members};
    if candidates.is_empty() {
        return Ok(HashSet::new());
    }
    users::table
        .filter(users::uuid.eq_any(candidates))
        .filter(
            users::platform_role
                .eq("platform_admin")
                .or(diesel::dsl::exists(
                    workspace_members::table
                        .filter(workspace_members::user_uuid.eq(users::uuid))
                        .filter(workspace_members::workspace_id.eq(workspace_id))
                        .filter(workspace_members::role.eq_any(vec!["owner", "admin", "agent"]))
                        .filter(workspace_members::removed_at.is_null()),
                )),
        )
        .select(users::uuid)
        .load::<Uuid>(conn)
        .map(|v| v.into_iter().collect())
}

/// Who among `candidates` still belongs to the workspace: an active member,
/// or a platform admin, and not a deleted account. Someone removed keeps their
/// watcher and assignee rows, and must not keep hearing about the tickets
/// through them.
fn still_in_workspace(
    conn: &mut DbConnection,
    workspace_id: i32,
    candidates: &[Uuid],
) -> QueryResult<HashSet<Uuid>> {
    use crate::schema::{users, workspace_members};
    if candidates.is_empty() {
        return Ok(HashSet::new());
    }
    users::table
        .filter(users::uuid.eq_any(candidates))
        .filter(users::deleted_at.is_null())
        .filter(
            users::platform_role
                .eq("platform_admin")
                .or(diesel::dsl::exists(
                    workspace_members::table
                        .filter(workspace_members::user_uuid.eq(users::uuid))
                        .filter(workspace_members::workspace_id.eq(workspace_id))
                        .filter(workspace_members::removed_at.is_null()),
                )),
        )
        .select(users::uuid)
        .load::<Uuid>(conn)
        .map(|v| v.into_iter().collect())
}

/// Payloads for one intent: the ticket's requester (who may have written in
/// from an account with no membership here), and everyone else only while
/// they still belong to the row's workspace. Runs on a connection pinned to
/// that workspace, so watcher and membership reads are RLS-scoped.
pub fn resolve(
    conn: &mut DbConnection,
    row: &SyncActionRow,
    intent: Intent,
) -> QueryResult<Vec<NotificationPayload>> {
    let requester = repository::tickets::get_ticket_by_id(conn, intent.ticket_id())
        .ok()
        .and_then(|t| t.requester_uuid);
    let mut out = resolve_for_anyone(conn, row, intent)?;
    let others: Vec<Uuid> = out
        .iter()
        .map(|p| p.recipient_uuid)
        .filter(|u| Some(*u) != requester)
        .collect();
    let current = still_in_workspace(conn, row.workspace_id, &others)?;
    out.retain(|p| Some(p.recipient_uuid) == requester || current.contains(&p.recipient_uuid));
    Ok(out)
}

fn resolve_for_anyone(
    conn: &mut DbConnection,
    row: &SyncActionRow,
    intent: Intent,
) -> QueryResult<Vec<NotificationPayload>> {
    let workspace_id = row.workspace_id;
    let mut out = Vec::new();
    // The text names the ticket by its number; a ticket that's gone gets none.
    let Some(number) = repository::tickets::number_of(conn, intent.ticket_id())? else {
        return Ok(out);
    };
    match intent {
        Intent::Assigned {
            ticket_id,
            ticket_title,
            assignee,
        } => {
            let actor = actor_for(conn, row);
            let body = if actor.kind == ActorKind::User {
                format!("You have been assigned to ticket #{number}")
            } else {
                format!("You have been auto-assigned to ticket #{number}")
            };
            out.push(
                NotificationPayload::new(
                    NotificationTypeCode::TicketAssigned,
                    assignee,
                    actor,
                    NotificationEntity::Ticket {
                        id: ticket_id,
                        number: Some(number),
                        title: ticket_title,
                    },
                    workspace_id,
                )
                .with_body(body)
                .from_sync_action(row.sync_id),
            );
        }
        Intent::Created {
            ticket_id,
            ticket_title,
            requester,
        } => {
            // Staff file their own tickets from the app; the acknowledgement is
            // for the people they help. The workspace may not send one at all.
            let is_staff = staff_among(conn, workspace_id, &[requester])
                .map(|s| s.contains(&requester))
                .unwrap_or(true);
            let settings = repository::site_settings::get_site_settings(conn).ok();
            let enabled = settings.as_ref().is_none_or(|s| s.requester_ack_enabled);
            if !is_staff && enabled {
                let actor = actor_for(conn, row);
                let customer_name = repository::users::find_active_by_uuid(&requester, conn)
                    .map(|u| u.name)
                    .unwrap_or_default();
                let template = settings
                    .as_ref()
                    .and_then(|s| s.requester_ack_template.as_deref())
                    .filter(|t| !t.trim().is_empty());
                let app_name = settings.as_ref().map(|s| s.app_name.as_str()).unwrap_or("");
                // The redacted body is what the requester gets when a stranger
                // may have filed the request and they haven't written on it: the
                // number for the title, no name (services::ticket_mail_redaction).
                // The notification row keeps the acknowledgement without
                // their name; the mail greets them by it.
                let (body, stored_body, redacted_body) = match template {
                    Some(template) => (
                        acknowledgement_from_template(
                            template,
                            number,
                            &ticket_title,
                            &customer_name,
                            app_name,
                        ),
                        acknowledgement_from_template(
                            &crate::utils::template_variables::without_variables(
                                template,
                                crate::utils::template_variables::NAME_VARIABLES,
                            ),
                            number,
                            &ticket_title,
                            "",
                            app_name,
                        ),
                        acknowledgement_from_template(
                            &crate::utils::template_variables::without_variables(
                                template,
                                crate::utils::template_variables::NAME_VARIABLES,
                            ),
                            number,
                            &format!("#{number}"),
                            "",
                            app_name,
                        ),
                    ),
                    None => {
                        let body = format!(
                            "We've received your request #{number}. The team will reply by email."
                        );
                        (body.clone(), body.clone(), body)
                    }
                };
                out.push(
                    NotificationPayload::new(
                        NotificationTypeCode::TicketCreatedRequester,
                        requester,
                        actor,
                        NotificationEntity::Ticket {
                            id: ticket_id,
                            number: Some(number),
                            title: ticket_title.clone(),
                        },
                        workspace_id,
                    )
                    .with_title("Request received")
                    .with_body(body)
                    .with_stored_body(stored_body)
                    .with_redacted_body(redacted_body)
                    .from_sync_action(row.sync_id),
                );
            }
        }
        Intent::AwaitingTriage {
            ticket_id,
            ticket_title,
        } => out.extend(awaiting_triage(conn, row, ticket_id, ticket_title, number)?),
        Intent::ApprovalRequested {
            ticket_id,
            ticket_title,
            approvers,
        } => {
            let actor = actor_for(conn, row);
            for approver in approvers {
                out.push(
                    NotificationPayload::new(
                        NotificationTypeCode::ApprovalRequested,
                        approver,
                        actor.clone(),
                        NotificationEntity::Ticket {
                            id: ticket_id,
                            number: Some(number),
                            title: ticket_title.clone(),
                        },
                        workspace_id,
                    )
                    .with_title("Approval needed")
                    .with_body(format!(
                        "Request #{number}: {ticket_title} is waiting for your approval."
                    ))
                    .with_redacted_body(format!("Request #{number} is waiting for your approval."))
                    .from_sync_action(row.sync_id),
                );
            }
        }
        Intent::ApprovalDecided {
            ticket_id,
            ticket_title,
            requester,
            state,
            comment,
        } => {
            let actor = actor_for(conn, row);
            // `named` is how the request is referred to: with its title, or
            // by number alone for mail that leaves the title out.
            let decided = |named: &str| match state.as_str() {
                "declined" => (
                    "Request declined",
                    match comment.as_deref() {
                        Some(reason) => format!("Your request {named} was declined. {reason}"),
                        None => format!("Your request {named} was declined."),
                    },
                ),
                "skipped" => (
                    "Request can go ahead",
                    format!("Your request {named} can go ahead. The team will take it from here."),
                ),
                _ => (
                    "Request approved",
                    format!("Your request {named} was approved. The team will take it from here."),
                ),
            };
            let (title, body) = decided(&format!("#{number}: {ticket_title}"));
            let (_, redacted_body) = decided(&format!("#{number}"));
            out.push(
                NotificationPayload::new(
                    NotificationTypeCode::ApprovalDecided,
                    requester,
                    actor,
                    NotificationEntity::Ticket {
                        id: ticket_id,
                        number: Some(number),
                        title: ticket_title,
                    },
                    workspace_id,
                )
                .with_title(title)
                .with_body(body)
                .with_redacted_body(redacted_body)
                .from_sync_action(row.sync_id),
            );
        }
        Intent::StatusChanged {
            ticket_id,
            ticket_title,
            requester,
            previous_state_id,
            state_id,
        } => {
            // The requester hears about a change of *category* (open to
            // resolved), not a move between two states of the same kind.
            let category_of = |conn: &mut DbConnection, id: i32| {
                crate::repository::workflow_states::category_of(conn, id)
                    .ok()
                    .flatten()
                    .map(|c| c.as_str())
                    .unwrap_or("backlog")
            };
            let before = category_of(conn, previous_state_id);
            let after = category_of(conn, state_id);
            // A declined request closes as cancelled; the decline notification
            // (with its reason) already tells the requester.
            let declined = after == "cancelled"
                && crate::repository::tickets::get_ticket_by_id(conn, ticket_id)
                    .map(|t| t.approval_state.as_deref() == Some("declined"))
                    .unwrap_or(false);
            if before != after && !declined {
                // Say it the way the workspace names it, not the category behind it.
                let state_name = crate::repository::workflow_states::find_by_id(conn, state_id)
                    .ok()
                    .flatten()
                    .map(|s| s.name)
                    .unwrap_or_else(|| after.to_string());
                let actor = actor_for(conn, row);
                let update = NotificationPayload::new(
                    NotificationTypeCode::TicketStatusChanged,
                    requester,
                    actor,
                    NotificationEntity::Ticket {
                        id: ticket_id,
                        number: Some(number),
                        title: ticket_title,
                    },
                    workspace_id,
                )
                .with_title("Your request was updated")
                .with_body(format!("Request #{number} is now {state_name}."))
                .with_redacted_body(format!("Request #{number} is now {state_name}."))
                .from_sync_action(row.sync_id);
                // Resolved: the email asks whether it's fixed.
                out.push(if after == "done" {
                    update.resolving()
                } else {
                    update
                });
            }
        }
        Intent::Commented {
            ticket_id,
            ticket_title,
            comment_id,
            commenter,
            is_internal,
            requester,
            assignee,
            mut mentions,
            content,
        } => {
            // A mention stores the person's key. Mail and push deliver the
            // preview naming them as each recipient may know of them (a
            // requester reads "Someone" for anyone outside their roster);
            // the notification keeps their key, and whoever reads it names
            // them as they are then.
            let keyed = super::mentions::key_only(&content).into_owned();
            let mentioned_people = super::mentions::parse_mentions(&keyed);
            let preview_for = |conn: &mut DbConnection, recipient: Uuid| -> QueryResult<String> {
                let reader = repository::users::reader_in_pinned(conn, recipient)?;
                let names = repository::users::display_names_for(conn, &reader, &mentioned_people)?;
                Ok(truncate_preview(
                    &strip_html_for_preview(&super::mentions::with_names(&keyed, &names)),
                    100,
                ))
            };
            let stored_preview = super::mentions::keyed_preview(&content, 100);
            // Recipients, in the order the handler built them: requester,
            // assignee, then watchers; never the commenter, never someone
            // already being mentioned.
            let mut recipients: Vec<Uuid> = Vec::new();
            for candidate in [requester, assignee].into_iter().flatten() {
                if candidate != commenter
                    && !recipients.contains(&candidate)
                    && !mentions.contains(&candidate)
                {
                    recipients.push(candidate);
                }
            }
            let watchers = if is_internal {
                crate::repository::ticket_watchers::watcher_uuids_for_internal_notify(
                    conn, ticket_id,
                )
            } else {
                crate::repository::ticket_watchers::watcher_uuids(conn, ticket_id)
            }
            .unwrap_or_default();
            for watcher in watchers {
                if watcher != commenter
                    && !recipients.contains(&watcher)
                    && !mentions.contains(&watcher)
                {
                    recipients.push(watcher);
                }
            }

            // An internal note is staff-only. Without this gate a requester
            // mentioned in one would be told about a comment they cannot see.
            if is_internal {
                let candidates: Vec<Uuid> =
                    recipients.iter().chain(mentions.iter()).copied().collect();
                let staff = staff_among(conn, workspace_id, &candidates)?;
                recipients.retain(|u| staff.contains(u));
                mentions.retain(|u| staff.contains(u));
            }

            let actor = actor_for(conn, row);
            let entity = || NotificationEntity::Comment {
                id: comment_id,
                ticket_id,
                ticket_number: Some(number),
                ticket_title: ticket_title.clone(),
            };
            for recipient in recipients {
                let preview = preview_for(conn, recipient)?;
                out.push(
                    NotificationPayload::new(
                        NotificationTypeCode::CommentAdded,
                        recipient,
                        actor.clone(),
                        entity(),
                        workspace_id,
                    )
                    .with_body(&preview)
                    .with_stored_body(&stored_preview)
                    .from_sync_action(row.sync_id),
                );
            }
            for mentioned in mentions {
                let preview = preview_for(conn, mentioned)?;
                out.push(
                    NotificationPayload::new(
                        NotificationTypeCode::Mentioned,
                        mentioned,
                        actor.clone(),
                        entity(),
                        workspace_id,
                    )
                    .with_body(&preview)
                    .with_stored_body(&stored_preview)
                    .from_sync_action(row.sync_id),
                );
            }
        }
        Intent::Referenced {
            ticket_id: _,
            source_ticket_id,
            comment_id,
            is_internal,
            assignee,
        } => {
            // Same gate as an internal note's mentions: staff only.
            if is_internal && !staff_among(conn, workspace_id, &[assignee])?.contains(&assignee) {
                return Ok(out);
            }
            // The notification opens the comment that made the mention, so
            // its entity is the source ticket; the body names the one the
            // recipient owns. The title is read here, under the row's
            // workspace pin, rather than carried on the event.
            let Ok(source) = repository::tickets::get_ticket_by_id(conn, source_ticket_id) else {
                return Ok(out);
            };
            let actor = actor_for(conn, row);
            out.push(
                NotificationPayload::new(
                    NotificationTypeCode::TicketReferenced,
                    assignee,
                    actor,
                    NotificationEntity::Comment {
                        id: comment_id,
                        ticket_id: source_ticket_id,
                        ticket_number: Some(source.number),
                        ticket_title: source.title,
                    },
                    workspace_id,
                )
                .with_body(format!(
                    "Ticket #{number} was mentioned in a comment on #{}",
                    source.number
                ))
                .from_sync_action(row.sync_id),
            );
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const A: &str = "0192aaaa-0000-7000-8000-00000000000a";
    const B: &str = "0192aaaa-0000-7000-8000-00000000000b";
    const C: &str = "0192aaaa-0000-7000-8000-00000000000c";

    fn u(s: &str) -> Uuid {
        Uuid::parse_str(s).unwrap()
    }

    #[test]
    fn an_operator_row_is_nosdesk_support_never_a_person() {
        assert_eq!(actor_kind_of("operator"), ActorKind::Operator);
        assert_eq!(
            non_person_actor_name(ActorKind::Operator),
            "Nosdesk support"
        );
        assert_eq!(actor_kind_of("system"), ActorKind::System);
        assert_eq!(actor_kind_of("plugin"), ActorKind::Plugin);
        assert_eq!(actor_kind_of("user"), ActorKind::User);
    }

    fn row(event_type: &str, data: Value, actor: Option<&str>) -> SyncActionRow {
        SyncActionRow {
            sync_id: 42,
            workspace_id: 1,
            event_type: event_type.to_string(),
            data,
            actor_uuid: actor.map(u),
            actor_kind: "user".into(),
            occurred_at: Utc::now(),
        }
    }

    #[test]
    fn notification_text_quotes_the_ticket_number() {
        use crate::test_helpers::{setup_test_connection, TestFixtures};
        let mut conn = setup_test_connection();
        let assignee = TestFixtures::create_user(&mut conn, "Assignee", "technician");
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer jammed", None, None);
        let ticket = TestFixtures::renumber_ticket(&mut conn, ticket);
        let mut r = row("ticket.assignee_changed", json!({}), None);
        r.actor_kind = "system".into();

        let payloads = resolve(
            &mut conn,
            &r,
            Intent::Assigned {
                ticket_id: ticket.id,
                ticket_title: ticket.title.clone(),
                assignee: assignee.uuid,
            },
        )
        .unwrap();
        assert_eq!(payloads.len(), 1);
        assert_eq!(
            payloads[0].body.as_deref(),
            Some(format!("You have been auto-assigned to ticket #{}", ticket.number).as_str())
        );
    }

    /// Kyle's default for a workspace of one: the owner emails their own
    /// support address to try it, the request opens unassigned in Triage,
    /// and the owner is told it came in. Nobody is assigned.
    #[test]
    fn a_workspace_of_one_hears_about_its_owners_own_test_email() {
        use crate::schema::{tickets, workspace_members};
        use crate::test_helpers::{setup_test_connection, TestFixtures};
        let mut conn = setup_test_connection();
        let owner = TestFixtures::create_user(&mut conn, "Owner", "technician");
        diesel::update(workspace_members::table)
            .filter(workspace_members::workspace_id.eq(1))
            .filter(workspace_members::user_uuid.eq(owner.uuid))
            .set(workspace_members::role.eq("owner"))
            .execute(&mut conn)
            .unwrap();
        diesel::update(workspace_members::table)
            .filter(workspace_members::workspace_id.eq(1))
            .filter(workspace_members::user_uuid.ne(owner.uuid))
            .filter(workspace_members::removed_at.is_null())
            .set(workspace_members::removed_at.eq(Some(Utc::now())))
            .execute(&mut conn)
            .unwrap();
        assert_eq!(
            crate::services::triage::staff_to_page(&mut conn, 1, None).unwrap(),
            vec![owner.uuid],
            "the owner is the workspace's only owner or admin"
        );
        let ticket = TestFixtures::create_ticket(&mut conn, "Testing", Some(owner.uuid), None);
        let ticket: crate::models::Ticket = diesel::update(tickets::table.find(ticket.id))
            .set(tickets::triage_state.eq(Some(crate::services::triage::UNTRIAGED)))
            .get_result(&mut conn)
            .unwrap();
        let ticket = TestFixtures::renumber_ticket(&mut conn, ticket);
        assert_eq!(ticket.assignee_uuid, None);
        // Inbound mail is the channel pipeline's write, not a person's.
        let mut r = row("ticket.created", json!({}), None);
        r.actor_kind = "system".into();

        let payloads = resolve(
            &mut conn,
            &r,
            Intent::AwaitingTriage {
                ticket_id: ticket.id,
                ticket_title: ticket.title.clone(),
            },
        )
        .unwrap();
        let to: Vec<Uuid> = payloads.iter().map(|p| p.recipient_uuid).collect();
        assert_eq!(to, vec![owner.uuid]);
        assert_eq!(payloads[0].title, "New request");

        // An agent isn't told about new requests: the owner still is.
        TestFixtures::create_user(&mut conn, "Agent", "technician");
        let page = |conn: &mut DbConnection| -> Vec<Uuid> {
            resolve(
                conn,
                &r,
                Intent::AwaitingTriage {
                    ticket_id: ticket.id,
                    ticket_title: ticket.title.clone(),
                },
            )
            .unwrap()
            .iter()
            .map(|p| p.recipient_uuid)
            .collect()
        };
        assert_eq!(page(&mut conn), vec![owner.uuid]);

        // With an admin there too, the owner's own request pages only them.
        let admin = TestFixtures::create_user(&mut conn, "Admin", "admin");
        assert_eq!(page(&mut conn), vec![admin.uuid]);
    }

    #[test]
    fn comment_notifications_skip_people_who_left_but_keep_the_requester() {
        use crate::repository::workspaces::{remove_membership, SeatWriteAuthority};
        use crate::test_helpers::{setup_test_connection, TestFixtures};
        let mut conn = setup_test_connection();
        let requester = TestFixtures::create_user(&mut conn, "Requester", "user");
        let watcher = TestFixtures::create_user(&mut conn, "Watcher", "technician");
        let former = TestFixtures::create_user(&mut conn, "Former agent", "technician");
        let commenter = TestFixtures::create_user(&mut conn, "Agent", "technician");
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(requester.uuid), None);
        let ticket = TestFixtures::renumber_ticket(&mut conn, ticket);
        for w in [watcher.uuid, former.uuid] {
            crate::repository::ticket_watchers::add_watcher(&mut conn, ticket.id, w, true).unwrap();
        }
        for gone in [former.uuid, requester.uuid] {
            remove_membership(
                &mut conn,
                ticket.workspace_id,
                gone,
                SeatWriteAuthority::ControlPlane,
            )
            .unwrap();
        }

        let payloads = resolve(
            &mut conn,
            &row(
                "comment.created",
                json!({}),
                Some(&commenter.uuid.to_string()),
            ),
            Intent::Commented {
                ticket_id: ticket.id,
                ticket_title: ticket.title.clone(),
                comment_id: 1,
                commenter: commenter.uuid,
                is_internal: false,
                requester: Some(requester.uuid),
                assignee: Some(former.uuid),
                mentions: Vec::new(),
                content: "Fixed".into(),
            },
        )
        .unwrap();
        let mut to: Vec<Uuid> = payloads.iter().map(|p| p.recipient_uuid).collect();
        to.sort();
        let mut expected = vec![requester.uuid, watcher.uuid];
        expected.sort();
        assert_eq!(to, expected);
    }

    #[test]
    fn assignment_derives_when_the_pair_differs() {
        let r = row(
            "ticket.assignee_changed",
            json!({"id": 7, "title": "T", "assignee_uuid": A, "previous_assignee_uuid": null}),
            Some(B),
        );
        assert_eq!(
            derive(&r),
            vec![Intent::Assigned {
                ticket_id: 7,
                ticket_title: "T".into(),
                assignee: u(A)
            }]
        );
    }

    #[test]
    fn a_full_row_without_the_previous_key_is_not_an_assignment() {
        // Every ticket emitter carries assignee_uuid; only the writes that can
        // change it carry previous_assignee_uuid.
        let r = row(
            "ticket.tag_ids",
            json!({"id": 7, "title": "T", "assignee_uuid": A}),
            Some(B),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn a_reorder_notifies_nobody() {
        // A reorder's row is the whole ticket with no previous_* keys.
        let r = row(
            "ticket.rank_changed",
            json!({"id": 7, "title": "T", "assignee_uuid": A, "rank": "a1", "requester_uuid": B}),
            Some(B),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn a_reply_moving_the_last_activity_notifies_nobody() {
        let r = row(
            "ticket.last_activity_moved",
            json!({"id": 7, "updated_at": "2026-11-28T09:00:00", "last_activity_at": "2026-11-28T09:00:00"}),
            Some(B),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn unchanged_assignee_is_not_an_assignment() {
        let r = row(
            "ticket.updated",
            json!({"id": 7, "title": "T", "assignee_uuid": A, "previous_assignee_uuid": A}),
            Some(B),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn self_assignment_is_silent() {
        let r = row(
            "ticket.assignee_changed",
            json!({"id": 7, "title": "T", "assignee_uuid": A, "previous_assignee_uuid": null}),
            Some(A),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn unassignment_is_silent() {
        let r = row(
            "ticket.assignee_changed",
            json!({"id": 7, "title": "T", "assignee_uuid": null, "previous_assignee_uuid": A}),
            Some(B),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn combined_update_labelled_by_status_still_derives_the_assignment() {
        let r = row(
            "ticket.workflow_state_changed",
            json!({
                "id": 7, "title": "T", "requester_uuid": C,
                "assignee_uuid": A, "previous_assignee_uuid": null,
                "workflow_state_id": 3, "previous_workflow_state_id": 2
            }),
            Some(B),
        );
        let intents = derive(&r);
        assert_eq!(intents.len(), 2);
        assert!(matches!(intents[0], Intent::Assigned { assignee, .. } if assignee == u(A)));
        assert!(matches!(
            intents[1],
            Intent::StatusChanged { requester, previous_state_id: 2, state_id: 3, .. } if requester == u(C)
        ));
    }

    #[test]
    fn status_change_by_the_requester_is_silent() {
        let r = row(
            "ticket.workflow_state_changed",
            json!({
                "id": 7, "title": "T", "requester_uuid": C,
                "workflow_state_id": 3, "previous_workflow_state_id": 2
            }),
            Some(C),
        );
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn created_with_assignee_is_an_assignment_and_not_a_status_change() {
        let r = row(
            "ticket.created",
            json!({"id": 7, "title": "T", "assignee_uuid": A, "previous_assignee_uuid": null,
                   "workflow_state_id": 1, "requester_uuid": C}),
            Some(B),
        );
        let intents = derive(&r);
        assert_eq!(intents.len(), 2);
        assert!(matches!(intents[0], Intent::Created { .. }));
        assert!(matches!(intents[1], Intent::Assigned { .. }));
    }

    #[test]
    fn a_new_ticket_acknowledges_its_requester_unless_it_came_by_email() {
        let base = json!({"id": 7, "title": "T", "requester_uuid": C, "workflow_state_id": 1});
        let r = row("ticket.created", base.clone(), Some(C));
        assert!(matches!(derive(&r)[..], [Intent::Created { .. }]));

        let mut by_email = base.clone();
        by_email["origin_channel_id"] = json!(3);
        assert!(derive(&row("ticket.created", by_email, None)).is_empty());

        let no_requester = json!({"id": 7, "title": "T", "workflow_state_id": 1});
        assert!(derive(&row("ticket.created", no_requester, Some(B))).is_empty());
    }

    #[test]
    fn a_ticket_filed_with_acknowledge_false_tells_its_requester_nothing() {
        let quiet = json!({"id": 7, "title": "T", "requester_uuid": C, "workflow_state_id": 1,
                           "created_via": {"source": null, "acknowledge": false}});
        assert!(derive(&row("ticket.created", quiet, Some(B))).is_empty());
        let told = json!({"id": 7, "title": "T", "requester_uuid": C, "workflow_state_id": 1,
                          "created_via": {"source": null}});
        assert!(matches!(
            derive(&row("ticket.created", told, Some(B)))[..],
            [Intent::Created { .. }]
        ));
    }

    /// Resolve the acknowledgement of a new ticket titled `title` for a
    /// requester named `name`.
    fn acknowledgement(
        conn: &mut DbConnection,
        title: &str,
        name: &str,
    ) -> (crate::models::Ticket, Vec<NotificationPayload>) {
        use crate::test_helpers::TestFixtures;
        let requester = TestFixtures::create_user(conn, name, "user");
        let ticket = TestFixtures::create_ticket(conn, title, Some(requester.uuid), None);
        let ticket = TestFixtures::renumber_ticket(conn, ticket);
        let payloads = resolve(
            conn,
            &row("ticket.created", json!({}), None),
            Intent::Created {
                ticket_id: ticket.id,
                ticket_title: ticket.title.clone(),
                requester: requester.uuid,
            },
        )
        .unwrap();
        (ticket, payloads)
    }

    #[test]
    fn the_acknowledgement_names_the_request_by_number_and_not_its_title() {
        let mut conn = crate::test_helpers::setup_test_connection();
        let (ticket, payloads) =
            acknowledgement(&mut conn, "Claim your prize at evil.example", "Sam");
        assert_eq!(payloads.len(), 1);
        let body = payloads[0].body.as_deref().unwrap();
        assert_eq!(
            body,
            format!(
                "We've received your request #{}. The team will reply by email.",
                ticket.number
            )
        );
        assert_eq!(payloads[0].redacted_body(), Some(body));
    }

    #[test]
    fn a_workspace_that_turned_the_acknowledgement_off_sends_none() {
        let mut conn = crate::test_helpers::setup_test_connection();
        crate::repository::site_settings::update_site_settings(
            &mut conn,
            crate::models::UpdateSiteSettings {
                requester_ack_enabled: Some(false),
                ..Default::default()
            },
        )
        .unwrap();
        let (_, payloads) = acknowledgement(&mut conn, "Printer", "Sam");
        assert!(payloads.is_empty());
    }

    #[test]
    fn the_acknowledgement_template_fills_in_and_its_redacted_copy_leaves_the_title_and_name_out() {
        let mut conn = crate::test_helpers::setup_test_connection();
        crate::repository::site_settings::update_site_settings(
            &mut conn,
            crate::models::UpdateSiteSettings {
                requester_ack_template: Some(Some(
                    "Hi {{customer_first_name}}, {{ticket_title}} is #{{ticket_id}}.".into(),
                )),
                ..Default::default()
            },
        )
        .unwrap();
        let (ticket, payloads) = acknowledgement(&mut conn, "Printer jammed", "Sam Jones");
        let n = ticket.number;
        assert_eq!(
            payloads[0].body.as_deref(),
            Some(format!("Hi Sam, Printer jammed is #{n}.").as_str())
        );
        assert_eq!(
            payloads[0].redacted_body(),
            Some(format!("Hi, #{n} is #{n}.").as_str())
        );
    }

    #[test]
    fn comment_carries_mentions_in_both_syntaxes_minus_the_commenter() {
        let content = format!(
            r#"<p><span data-mention="true" data-uuid="{A}" data-name="Alex">@Alex</span> and @[Bo]({B}) and @[Me]({C})</p>"#
        );
        let r = row(
            "comment.created",
            json!({
                "id": 9, "ticket_id": 7, "user_uuid": C, "is_internal": true,
                "content": content, "ticket_title": "T",
                "ticket_requester_uuid": B, "ticket_assignee_uuid": A
            }),
            Some(C),
        );
        let intents = derive(&r);
        assert_eq!(intents.len(), 1);
        let Intent::Commented {
            ref mentions,
            is_internal,
            requester,
            assignee,
            ref content,
            ..
        } = intents[0]
        else {
            panic!("expected Commented");
        };
        assert_eq!(mentions, &vec![u(A), u(B)]);
        assert!(is_internal);
        assert_eq!(requester, Some(u(B)));
        assert_eq!(assignee, Some(u(A)));
        assert_eq!(
            truncate_preview(&strip_html_for_preview(content), 100),
            "@Alex and @Bo and @Me"
        );
    }

    #[test]
    fn comment_without_identifiers_derives_nothing() {
        let r = row("comment.created", json!({"content": "orphan"}), Some(C));
        assert!(derive(&r).is_empty());
    }

    #[test]
    fn reference_goes_to_the_referenced_assignee_unless_they_wrote_it() {
        let data = json!({
            "ticket_id": 7, "source_ticket_id": 3, "comment_id": 9,
            "is_internal": true, "referenced_assignee_uuid": A
        });
        let intents = derive(&row("ticket_reference.added", data.clone(), Some(C)));
        assert_eq!(
            intents,
            vec![Intent::Referenced {
                ticket_id: 7,
                source_ticket_id: 3,
                comment_id: 9,
                is_internal: true,
                assignee: u(A),
            }]
        );
        assert!(derive(&row("ticket_reference.added", data, Some(A))).is_empty());
    }

    #[test]
    fn reference_to_an_unassigned_ticket_derives_nothing() {
        let r = row(
            "ticket_reference.added",
            json!({"ticket_id": 7, "source_ticket_id": 3, "comment_id": 9,
                   "is_internal": false, "referenced_assignee_uuid": null}),
            Some(C),
        );
        assert!(derive(&r).is_empty());
    }
}
