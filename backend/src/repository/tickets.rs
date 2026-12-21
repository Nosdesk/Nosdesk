use diesel::prelude::*;
use diesel::result::Error;
use diesel::QueryResult;
use serde_json::json;
use std::sync::Arc;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::*;
use crate::schema::*;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;
use crate::utils::storage::Storage;

/// Resolve a ticket's immutable UUID to its integer id, or `None` if
/// no live ticket has it. Used by the collab layer to map a UUID-keyed
/// doc_id to the integer id the persistence layer uses.
pub fn id_by_uuid(conn: &mut DbConnection, uuid: Uuid) -> QueryResult<Option<i32>> {
    tickets::table
        .filter(tickets::uuid.eq(uuid))
        .select(tickets::id)
        .first::<i32>(conn)
        .optional()
}

/// The workspace that owns the resource with this UUID, or `None` when no row
/// has it. Backs the collab image serve route, which derives the workspace
/// from the resource because a direct browser file load carries no workspace
/// selection header. Intended to be called elevated (BYPASSRLS): it reveals
/// only a workspace id, and the caller gates on membership plus the document
/// ACL under that workspace's pin.
pub fn workspace_id_by_uuid(conn: &mut DbConnection, uuid: Uuid) -> QueryResult<Option<i32>> {
    tickets::table
        .filter(tickets::uuid.eq(uuid))
        .select(tickets::workspace_id)
        .first::<i32>(conn)
        .optional()
}

/// [`workspace_id_by_uuid`] by integer id, for the ticket file routes. Same
/// contract: call it elevated.
pub fn workspace_id_by_id(conn: &mut DbConnection, id: i32) -> QueryResult<Option<i32>> {
    tickets::table
        .filter(tickets::id.eq(id))
        .select(tickets::workspace_id)
        .first::<i32>(conn)
        .optional()
}

/// Inverse of [`id_by_uuid`]: the immutable UUID for an integer id, or
/// `None` if no live ticket has it. Used when building a UUID-keyed
/// collab doc_id from an integer id (e.g. revision restore).
pub fn uuid_by_id(conn: &mut DbConnection, id: i32) -> QueryResult<Option<Uuid>> {
    tickets::table
        .filter(tickets::id.eq(id))
        .select(tickets::uuid)
        .first::<Uuid>(conn)
        .optional()
}

/// Observer fired after `update_ticket_partial` commits a change.
/// Implementor reindexes so title / status / priority / requester
/// changes land in search regardless of which handler made them.
pub trait TicketUpdatedObserver: Send + Sync {
    fn ticket_updated(&self, ticket: &Ticket, article: Option<&ArticleContent>);
}

/// Observer fired after a ticket is deleted via
/// `delete_ticket_with_cleanup`. Implementor removes the ticket
/// from the search index.
pub trait TicketDeletedObserver: Send + Sync {
    fn ticket_deleted(&self, ticket_id: i32);
}

// ============= Helper Functions for Enum Parsing =============

/// The priority an imported ticket names; medium if it names none we know.
fn parse_ticket_priority(priority: &str) -> TicketPriority {
    TicketPriority::parse(priority).unwrap_or_default()
}

// Get all tickets
pub fn get_all_tickets(conn: &mut DbConnection) -> QueryResult<Vec<Ticket>> {
    tickets::table.load(conn)
}

pub fn get_ticket_by_id(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<Ticket> {
    tickets::table.find(ticket_id).first(conn)
}

/// Whether `user_uuid` is on the ticket: its requester, a watcher, or staff
/// in its workspace.
pub fn is_on_ticket(conn: &mut DbConnection, ticket_id: i32, user_uuid: Uuid) -> QueryResult<bool> {
    let ticket = get_ticket_by_id(conn, ticket_id)?;
    if ticket.requester_uuid == Some(user_uuid)
        || crate::repository::ticket_watchers::is_watching(conn, ticket_id, &user_uuid)?
    {
        return Ok(true);
    }
    Ok(
        crate::repository::workspaces::membership(conn, ticket.workspace_id, user_uuid)?
            .is_some_and(|m| WorkspaceRole::from_db(&m.role).is_staff()),
    )
}

/// The ticket's number, or `None` once it no longer exists.
pub fn number_of(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<Option<i32>> {
    tickets::table
        .find(ticket_id)
        .select(tickets::number)
        .first(conn)
        .optional()
}

/// The numbers of the tickets `ids` in `workspace_id`, by id.
pub fn numbers_of(
    conn: &mut DbConnection,
    workspace_id: i32,
    ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, i32>> {
    tickets::table
        .filter(tickets::workspace_id.eq(workspace_id))
        .filter(tickets::id.eq_any(ids))
        .select((tickets::id, tickets::number))
        .load::<(i32, i32)>(conn)
        .map(|rows| rows.into_iter().collect())
}

/// The numbers of the tickets `ids` in the connection's pinned workspace, by id.
pub fn numbers_in_pinned_workspace(
    conn: &mut DbConnection,
    ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, i32>> {
    tickets::table
        .filter(tickets::workspace_id.eq(crate::repository::pinned_workspace()))
        .filter(tickets::id.eq_any(ids))
        .select((tickets::id, tickets::number))
        .load::<(i32, i32)>(conn)
        .map(|rows| rows.into_iter().collect())
}

/// The ids of the tickets numbered `numbers` in the connection's pinned
/// workspace, by number. Numbers no ticket has are absent.
pub fn ids_for_numbers_in_pinned_workspace(
    conn: &mut DbConnection,
    numbers: &[i32],
) -> QueryResult<std::collections::HashMap<i32, i32>> {
    tickets::table
        .filter(tickets::workspace_id.eq(crate::repository::pinned_workspace()))
        .filter(tickets::number.eq_any(numbers))
        .select((tickets::number, tickets::id))
        .load::<(i32, i32)>(conn)
        .map(|rows| rows.into_iter().collect())
}

/// The id of the ticket numbered `number` in `workspace_id`.
pub fn id_for_number(
    conn: &mut DbConnection,
    workspace_id: i32,
    number: i32,
) -> QueryResult<Option<i32>> {
    tickets::table
        .filter(tickets::workspace_id.eq(workspace_id))
        .filter(tickets::number.eq(number))
        .select(tickets::id)
        .first(conn)
        .optional()
}

/// Typed annotation describing where a ticket originated, attached
/// to the `ticket.created` sync_actions row so the activity feed can
/// render richer phrasing than "System created this ticket".
///
/// Every field is optional so callers can populate just what they
/// know. The activity renderer walks the populated fields in
/// priority order (channel → portal → bare) and picks the most
/// specific phrasing it can support. Adding a new origin type
/// (assignment-rule auto-create, API token, scheduled job) only
/// needs a new `source` value plus a renderer branch — no schema
/// change, no migration.
#[derive(Debug, Clone, Default)]
pub struct TicketCreationAnnotation {
    /// Origin tag the renderer switches on. Conventional values:
    ///   * `"channel:<provider>"` — inbound channel ingest
    ///     (e.g. `"channel:email_imap"`).
    ///   * `"guest_portal"` — public submission form.
    ///   * `"api"` — programmatic create via an API token.
    /// Unknown values fall through to a generic "Created" line.
    pub source: Option<String>,
    /// Subject line for email-sourced tickets. Useful in the rare
    /// case the original sender's address differs from the
    /// ticket's requester record (forwarded messages, list-bots).
    pub subject: Option<String>,
}

/// The denormalised `workflow_state` object every ticket sync payload
/// must carry. The kanban renderer drops any card whose nested state is
/// absent (`toCardData` returns null), so a `ticket.created` /
/// `ticket.updated` emit that ships only the flat `workflow_state_id`
/// makes the card vanish until the next bootstrap. This is the single
/// source of truth for the nested shape; bootstrap builds the same
/// object from its batched state map.
pub fn workflow_state_json(state: &WorkflowState) -> serde_json::Value {
    json!({
        "id": state.id,
        "name": state.name,
        "category": state.category.as_str(),
        "color": state.color,
    })
}

/// Resolve a ticket's workflow state and serialise it for a single-row
/// emit. Returns `Value::Null` only when the state row is missing (a
/// hard-deleted state); the frontend tolerates null and the card waits
/// for the next bootstrap rather than rendering against a phantom.
fn workflow_state_payload(
    conn: &mut DbConnection,
    workflow_state_id: i32,
) -> QueryResult<serde_json::Value> {
    let state: Option<WorkflowState> = workflow_states::table
        .find(workflow_state_id)
        .first(conn)
        .optional()?;
    Ok(state
        .map(|s| workflow_state_json(&s))
        .unwrap_or(serde_json::Value::Null))
}

/// A ticket as its sync row: the ticket columns the bootstrap sends, the nested
/// workflow state and the SLA pill as it stands. Creation, field updates and
/// merges send it, so a client's pool row stays whole whichever of them
/// changed it. Reads only.
///
/// It carries no `previous_*` keys: the notification deriver treats their
/// presence as "this write changed the field", so they belong to the writes
/// that do.
pub fn ticket_sync_row(conn: &mut DbConnection, ticket: &Ticket) -> QueryResult<serde_json::Value> {
    let sla = crate::services::sla::pill_json_for_ticket(conn, ticket);
    ticket_sync_row_with_sla(conn, ticket, sla)
}

/// `ticket_sync_row` with a pill the caller has just recomputed and stamped.
fn ticket_sync_row_with_sla(
    conn: &mut DbConnection,
    ticket: &Ticket,
    sla: serde_json::Value,
) -> QueryResult<serde_json::Value> {
    let on_since = crate::repository::workspace_features::sla_on_since(conn, ticket.workspace_id)?;
    let sla_untimed = crate::services::sla::is_untimed(ticket, on_since);
    Ok(json!({
        "id": ticket.id,
        "number": ticket.number,
        "uuid": ticket.uuid,
        "title": ticket.title,
        // Nested state so a move relocates the card on every client: the
        // pool shallow-merges, and the kanban groups by
        // `workflow_state.category`. The flat id stays the write source of
        // truth.
        "workflow_state": workflow_state_payload(conn, ticket.workflow_state_id)?,
        "workflow_state_id": ticket.workflow_state_id,
        "priority": ticket.priority.as_str(),
        "requester_uuid": ticket.requester_uuid,
        "assignee_uuid": ticket.assignee_uuid,
        "category_id": ticket.category_id,
        "client_id": ticket.client_id,
        "triage_state": ticket.triage_state,
        "spam_suspected": ticket.spam_suspected,
        "verification_state": ticket.verification_state,
        "approval_state": ticket.approval_state,
        "due_date": ticket.due_date,
        "start_date": ticket.start_date,
        "due_time": ticket.due_time,
        "start_time": ticket.start_time,
        "rank": ticket.rank,
        "estimate_minutes": ticket.estimate_minutes,
        "resolution_notes": ticket.resolution_notes,
        "created_by": ticket.created_by,
        "closed_by": ticket.closed_by,
        "closed_at": ticket.closed_at,
        "submitted_via": ticket.submitted_via,
        "origin_channel_id": ticket.origin_channel_id,
        "sla": sla,
        "sla_override": ticket.sla_override,
        // Untimed (`services::sla::timing`): the ticket offers "turn SLA on".
        "sla_untimed": sla_untimed,
        "recurrence_rule": ticket.recurrence_rule,
        "recurrence_template_id": ticket.recurrence_template_id,
        "created_at": ticket.created_at,
        "updated_at": ticket.updated_at,
        "last_activity_at": ticket.updated_at,
    }))
}

/// The `ticket.created` payload: the ticket's sync row, plus how it was
/// created. Shared by creation and by the release of a guest ticket on email
/// confirmation, so the two can't drift.
fn ticket_created_data(
    conn: &mut DbConnection,
    ticket: &Ticket,
    created_via: serde_json::Value,
) -> QueryResult<serde_json::Value> {
    let mut data = ticket_sync_row(conn, ticket)?;
    if let Some(obj) = data.as_object_mut() {
        // A ticket created with an assignee is an assignment; the null
        // previous value is what lets the deriver see it without a special
        // case. Status is not: a fresh ticket's state is nobody's change.
        obj.insert("previous_assignee_uuid".into(), serde_json::Value::Null);
        obj.insert("created_via".into(), created_via);
    }
    Ok(data)
}

// sync-audit-only: provenance for mail redaction on the server; the ticket's next emit carries it
/// Stamp `ticket_id` as a token's after an API token set its title or
/// requester: its text may now be a website relaying a stranger's form
/// (`services::ticket_mail_redaction`). An imported ticket takes its import's
/// token variant ([`crate::models::by_token`]), so it stays history for rule
/// clocks and acknowledgements; anything else becomes `"api"`.
pub fn mark_filed_by_token(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<usize> {
    let via: Option<String> = tickets::table
        .find(ticket_id)
        .select(tickets::submitted_via)
        .for_no_key_update()
        .first(conn)?;
    diesel::update(tickets::table.find(ticket_id))
        .set(tickets::submitted_via.eq(crate::models::by_token(via.as_deref())))
        .execute(conn)
}

/// Bare create — UI handlers, the import binary, and any caller
/// without specific channel/portal context land here.
pub fn create_ticket(conn: &mut DbConnection, new_ticket: NewTicket) -> QueryResult<Ticket> {
    create_ticket_with_annotation(conn, new_ticket, TicketCreationAnnotation::default(), None)
}

// sync-audit-only: takes a lock and writes nothing
/// Holds, until the transaction ends, the lock that makes "New ticket" one at
/// a time per requester, so two presses that arrive together find or make the
/// same blank ticket.
pub fn lock_blank_ticket(conn: &mut DbConnection, requester: Uuid) -> QueryResult<()> {
    diesel::sql_query("SELECT pg_advisory_xact_lock(hashtext('blank-ticket:' || $1))")
        .bind::<diesel::sql_types::Text, _>(requester.to_string())
        .execute(conn)
        .map(|_| ())
}

/// How many open tickets in the pinned workspace have a due date with no
/// time: each ends at midnight in the workspace time zone, so a change of
/// zone moves when it falls due (`services::ticket_dates::due_instant`).
pub fn count_open_with_bare_due_date(conn: &mut DbConnection) -> QueryResult<i64> {
    tickets::table
        .filter(tickets::workspace_id.eq(crate::repository::pinned_workspace()))
        .filter(tickets::closed_at.is_null())
        .filter(tickets::due_date.is_not_null())
        .filter(tickets::due_time.is_null())
        .count()
        .get_result(conn)
}

/// The requester's blank ticket: one "New ticket" made for them that nothing
/// has touched since (any edit, comment or description moves `updated_at`
/// past `blank_at`), and that is still open.
pub fn blank_ticket_for(conn: &mut DbConnection, requester: Uuid) -> QueryResult<Option<Ticket>> {
    tickets::table
        .filter(tickets::requester_uuid.eq(requester))
        .filter(tickets::blank_at.eq(tickets::updated_at.nullable()))
        .filter(tickets::closed_at.is_null())
        .order(tickets::id.desc())
        .first(conn)
        .optional()
}

// sync-audit-only: blank_at is not in the sync row; modified moves only by the time the creating request took
/// Marks a ticket "New ticket" has just made, once everything that goes with
/// making it (its description) is written: `updated_at` and `blank_at` take
/// the same moment, after every write so far. The rules engine marks it again
/// after a rule's automated write, which isn't its requester touching it.
pub fn mark_blank(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<Ticket> {
    let at = chrono::Utc::now().naive_utc();
    diesel::update(tickets::table.find(ticket_id))
        .set((tickets::updated_at.eq(at), tickets::blank_at.eq(Some(at))))
        .get_result(conn)
}

/// Create a ticket and link it to a project in one transaction, so
/// the `project_tickets` row exists before `groups::for_ticket`
/// runs. That ordering is what puts `project:<id>` in the
/// `ticket.created` event's groups, which is the only way the new
/// card shows up live on the kanban board (no lazy-fetch exists for
/// tickets missing from the board's pool).
pub fn create_ticket_in_project(
    conn: &mut DbConnection,
    new_ticket: NewTicket,
    project_id: i32,
) -> QueryResult<Ticket> {
    create_ticket_with_annotation(
        conn,
        new_ticket,
        TicketCreationAnnotation::default(),
        Some(project_id),
    )
}

/// Create with explicit origin annotation. Channel adapters and the
/// guest portal handler use this; everything else stays on the bare
/// `create_ticket`.
///
/// When `link_project_id` is `Some`, the `project_tickets` row is
/// inserted before the `ticket.created` emit so the event fans out
/// to the `project:<id>` group, and a `project_ticket.added` event
/// is emitted afterwards to reach the project pool (mirrors
/// `add_ticket_to_project`).
pub fn create_ticket_with_annotation(
    conn: &mut DbConnection,
    new_ticket: NewTicket,
    annotation: TicketCreationAnnotation,
    link_project_id: Option<i32>,
) -> QueryResult<Ticket> {
    create_ticket_acknowledged(conn, new_ticket, annotation, link_project_id, true)
}

/// [`create_ticket_with_annotation`], saying whether the requester hears
/// "we've received your request". `false` stamps `created_via.acknowledge`,
/// which the notification deriver reads; the workspace's own setting
/// (`site_settings.requester_ack_enabled`) applies on top.
pub fn create_ticket_acknowledged(
    conn: &mut DbConnection,
    new_ticket: NewTicket,
    annotation: TicketCreationAnnotation,
    link_project_id: Option<i32>,
    acknowledge: bool,
) -> QueryResult<Ticket> {
    conn.transaction(|conn| {
        let mut new_ticket = crate::services::triage::opening(new_ticket);
        // Who the job is for, set once as it opens: the requester's client,
        // else the client whose domain their address is at (staff's label,
        // which grants nothing).
        if new_ticket.client_id.is_none() {
            new_ticket.client_id = crate::repository::places::clients::for_new_ticket(
                conn,
                &crate::repository::places::PlaceReader::System,
                new_ticket.requester_uuid,
                None,
            )?;
        }
        // Imported history lands with SLA off, before the stamp below reads
        // it (`initial_sla_override`).
        let sla_override = crate::models::initial_sla_override(new_ticket.submitted_via.as_deref());
        let ticket: Ticket = diesel::insert_into(tickets::table)
            .values((&new_ticket, tickets::sla_override.eq(sla_override)))
            .get_result(conn)?;
        // Link to the project BEFORE computing groups so
        // `for_ticket` reads the fresh `project_tickets` row and
        // includes `project:<id>` in the `ticket.created` groups.
        let project_display_order: Option<i32> = if let Some(project_id) = link_project_id {
            // Mirror add_ticket_to_project's display_order: max + 1.
            let max_order: Option<i32> = project_tickets::table
                .filter(project_tickets::project_id.eq(project_id))
                .select(diesel::dsl::max(project_tickets::display_order))
                .first(conn)?;
            let new_order = max_order.unwrap_or(0) + 1;
            diesel::insert_into(project_tickets::table)
                .values(&NewProjectTicket {
                    project_id,
                    ticket_id: ticket.id,
                    display_order: new_order,
                })
                .execute(conn)?;
            Some(new_order)
        } else {
            None
        };
        // A policy that covers the new ticket gives it its targets now, so
        // it can breach without waiting for its first edit. That may also
        // start its clock, so the row is read again for the event. A guest
        // ticket waiting for confirmation gets none until it's released.
        crate::services::sla::recompute_and_stamp_sla_for_ticket(conn, &ticket);
        let ticket: Ticket = tickets::table.find(ticket.id).first(conn)?;
        let groups = groups::for_ticket(conn, &ticket)?;
        // `created_via` is an additive nested object: legacy
        // consumers that look at the existing top-level fields keep
        // working; the activity renderer reads `created_via.source`
        // and friends when present. Always emitted (even when all
        // annotation fields are None) so the renderer can rely on a
        // stable shape rather than probing for missing keys. The sender
        // is the ticket's `requester_uuid`, never their address or name:
        // history holds keys.
        let mut created_via = json!({
            "source": annotation.source,
            "subject": annotation.subject,
        });
        if !acknowledge {
            created_via["acknowledge"] = json!(false);
        }
        let data = ticket_created_data(conn, &ticket, created_via)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Ticket,
                aggregate_id: ticket.id.to_string(),
                op: SyncOp::Insert,
                event_type: "ticket.created",
                data,
                groups,
                causation_id: None,
            },
        )?;
        // A request type that needs approval starts its round now. A guest
        // ticket waiting for email confirmation starts when it's released,
        // and an imported one is history, not a request: it starts none.
        let mut ticket = ticket;
        if ticket.verification_state.as_deref() != Some(groups::PENDING_VERIFICATION)
            && !ticket.is_imported()
        {
            ticket.approval_state =
                crate::repository::ticket_approvals::start_for_new_request(conn, &ticket)?;
            ticket.rules_held_at = tickets::table
                .find(ticket.id)
                .select(tickets::rules_held_at)
                .first(conn)?;
        }
        // Emit the association event so the project pool sees the
        // link land (mirrors add_ticket_to_project). The ticket.created
        // event above already reached project:<id> for the card itself.
        if let (Some(project_id), Some(display_order)) = (link_project_id, project_display_order) {
            emit::record(
                conn,
                SyncEmit {
                    aggregate: SyncAggregate::ProjectTicket,
                    aggregate_id: format!("{}:{}", project_id, ticket.id),
                    op: SyncOp::Insert,
                    event_type: "project_ticket.added",
                    data: json!({
                        "project_id": project_id,
                        "ticket_id": ticket.id,
                        "display_order": display_order,
                    }),
                    groups: {
                        let mut g = groups::for_project(project_id);
                        g.push(format!("ticket:{}", ticket.id));
                        g
                    },
                    causation_id: None,
                },
            )?;
        }
        Ok(ticket)
    })
}

// sync-audit-only: moves the pinned workspace's ticket number sequence; writes no row
/// Move the pinned workspace's ticket numbers past `through`, so a ticket
/// opened here from now on can't take a number up to it: a helpdesk import
/// keeping the source's numbers reserves them before its first ticket.
pub fn reserve_numbers(conn: &mut DbConnection, through: i32) -> QueryResult<()> {
    diesel::sql_query("SELECT public.reserve_ticket_numbers($1)")
        .bind::<diesel::sql_types::Integer, _>(through)
        .execute(conn)
        .map(|_| ())
}

/// Whether `workspace_id` already has a ticket numbered `number`.
pub fn number_taken(conn: &mut DbConnection, workspace_id: i32, number: i32) -> QueryResult<bool> {
    diesel::select(diesel::dsl::exists(
        tickets::table
            .filter(tickets::workspace_id.eq(workspace_id))
            .filter(tickets::number.eq(number)),
    ))
    .get_result(conn)
}

/// Write a ticket a helpdesk import brings across: history, not a request.
///
/// Unlike [`create_ticket_with_annotation`] it keeps the source's dates,
/// number and closing, and it starts nothing: no SLA targets (the row says
/// `sla_override = 'none'`), no approval round. It sends one
/// `ticket.created` so every client's pool and the activity feed see the
/// ticket, with `created_via` naming the source and `imported: true`. Run
/// it under an `import:<job>` actor reference and the notification, rule and
/// webhook outboxes skip that event.
///
/// The requester (who is also its creator) is one of the workspace's people,
/// and the assignee (who is also its closer) can work tickets here, as for
/// every other import; either refusal reads as [`ensure_requester`]'s and
/// [`crate::repository::assignees::ensure_assignable`]'s do.
pub fn import_ticket(
    conn: &mut DbConnection,
    workspace_id: i32,
    row: NewImportedTicket,
    source: &str,
) -> QueryResult<Ticket> {
    conn.transaction(|conn| {
        for person in [row.requester_uuid, row.created_by].into_iter().flatten() {
            ensure_requester(conn, workspace_id, person)?;
        }
        for staff in [row.assignee_uuid, row.closed_by].into_iter().flatten() {
            crate::repository::assignees::ensure_assignable(conn, workspace_id, staff)?;
        }
        let ticket: Ticket = diesel::insert_into(tickets::table)
            .values(&row)
            .get_result(conn)?;
        let groups = groups::for_ticket(conn, &ticket)?;
        let created_via = json!({
            "source": format!("import:{source}"),
            "subject": serde_json::Value::Null,
            "imported": true,
        });
        let data = ticket_created_data(conn, &ticket, created_via)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Ticket,
                aggregate_id: ticket.id.to_string(),
                op: SyncOp::Insert,
                event_type: "ticket.created",
                data,
                groups,
                causation_id: None,
            },
        )?;
        Ok(ticket)
    })
}

/// The requester's newest pending request in `workspace_id` written within
/// `window` before or at `minted_at`: the one a guest confirmation minted then,
/// from before tokens named their tickets, was sent for. Pinned to the
/// workspace by the caller.
pub fn pending_ticket_filed_before(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    workspace_id: i32,
    minted_at: chrono::DateTime<chrono::Utc>,
    window: chrono::Duration,
) -> QueryResult<Option<i32>> {
    tickets::table
        .filter(tickets::workspace_id.eq(workspace_id))
        .filter(tickets::requester_uuid.eq(Some(user_uuid)))
        .filter(tickets::verification_state.eq(groups::PENDING_VERIFICATION))
        .filter(tickets::created_at.le(minted_at))
        .filter(tickets::created_at.ge(minted_at - window))
        .order((tickets::created_at.desc(), tickets::id.desc()))
        .select(tickets::id)
        .first(conn)
        .optional()
}

/// Flip the given user's `verification_state = 'pending'` tickets among
/// `ticket_ids` over to `'verified'` and return the newly-released tickets.
///
/// Called by the request form's confirmation with the tickets its token names.
/// Only those: another pending ticket naming the same address may be a
/// stranger's, and confirming your own request mustn't vouch for it.
///
/// While pending, a ticket's events were held (no workspace audience; see
/// `groups::for_ticket`), so this is where the workspace first hears of it:
/// one `ticket.created` with the full audience, carrying the `created_via`
/// the held one recorded (who submitted it, from where), then the rest of
/// what it held (the description, its files) through `sync::hold::release`.
pub fn verify_pending_tickets_for_user(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    ticket_ids: &[i32],
) -> QueryResult<Vec<Ticket>> {
    release_pending_tickets(conn, user_uuid, ticket_ids, Some("verified"))
}

/// [`verify_pending_tickets_for_user`] for requests that rode along on a
/// confirmation sent for another (`reset_tokens::name_ticket_on_outstanding_confirmation`):
/// released, so live, but with no verification state, since the click proves
/// the mailbox, not that its holder wrote them. A request-form ticket with no
/// state is stranger provenance (`services::ticket_mail_redaction`), so mail
/// about it stays redacted until they write on it.
pub fn release_unconfirmed_tickets_for_user(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    ticket_ids: &[i32],
) -> QueryResult<Vec<Ticket>> {
    release_pending_tickets(conn, user_uuid, ticket_ids, None)
}

fn release_pending_tickets(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    ticket_ids: &[i32],
    state: Option<&str>,
) -> QueryResult<Vec<Ticket>> {
    if ticket_ids.is_empty() {
        return Ok(Vec::new());
    }
    conn.transaction(|conn| {
        let released: Vec<Ticket> = diesel::update(
            tickets::table
                .filter(tickets::id.eq_any(ticket_ids))
                .filter(tickets::requester_uuid.eq(Some(user_uuid)))
                .filter(tickets::verification_state.eq(groups::PENDING_VERIFICATION)),
        )
        .set((
            tickets::verification_state.eq(state),
            tickets::updated_at.eq(chrono::Utc::now().naive_utc()),
        ))
        .get_results(conn)?;
        // Released, it joins the workspace's SLA: its clock and targets
        // start now (they were held while it waited).
        let released = released
            .into_iter()
            .map(|ticket| {
                crate::services::sla::recompute_and_stamp_sla_on_release(conn, &ticket);
                tickets::table.find(ticket.id).first::<Ticket>(conn)
            })
            .collect::<QueryResult<Vec<Ticket>>>()?;
        for ticket in &released {
            let created_via = held_created_via(conn, ticket.id)?
                .unwrap_or_else(|| json!({ "source": "guest_portal", "subject": ticket.title }));
            let data = ticket_created_data(conn, ticket, created_via)?;
            let groups = groups::for_ticket(conn, ticket)?;
            emit::record(
                conn,
                SyncEmit {
                    aggregate: SyncAggregate::Ticket,
                    aggregate_id: ticket.id.to_string(),
                    op: SyncOp::Insert,
                    event_type: "ticket.created",
                    data,
                    groups,
                    causation_id: None,
                },
            )?;
            crate::sync::hold::release(conn, ticket)?;
            crate::repository::ticket_approvals::start_for_new_request(conn, ticket)?;
        }
        Ok(released)
    })
}

// sync-audit-only: takes a transaction-scoped advisory lock, writes nothing
/// Serialise request-form submissions for `email` (compared lowercase) until
/// the caller's transaction ends, so two at once can't both pass the
/// [`count_pending_for_requester`] cap or both make an account for it. Must run
/// inside a transaction.
pub fn lock_guest_submissions_for(conn: &mut DbConnection, email: &str) -> QueryResult<()> {
    diesel::sql_query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind::<diesel::sql_types::Text, _>(format!(
            "guest_submission:{}",
            email.trim().to_lowercase()
        ))
        .execute(conn)
        .map(|_| ())
}

/// How many of `requester`'s tickets are still waiting for their email to be
/// confirmed.
pub fn count_pending_for_requester(conn: &mut DbConnection, requester: Uuid) -> QueryResult<i64> {
    tickets::table
        .filter(tickets::requester_uuid.eq(Some(requester)))
        .filter(tickets::verification_state.eq(groups::PENDING_VERIFICATION))
        .count()
        .get_result(conn)
}

/// The `created_via` of a ticket's held `ticket.created` (recorded while it
/// was pending), if there is one.
fn held_created_via(
    conn: &mut DbConnection,
    ticket_id: i32,
) -> QueryResult<Option<serde_json::Value>> {
    use crate::schema::sync_actions;
    let data: Option<serde_json::Value> = sync_actions::table
        .filter(sync_actions::aggregate_id.eq(ticket_id.to_string()))
        .filter(sync_actions::event_type.eq("ticket.created"))
        .filter(sync_actions::groups.contains(vec![Some(format!("ticket:{ticket_id}"))]))
        .order(sync_actions::sync_id.asc())
        .select(sync_actions::data)
        .first(conn)
        .optional()?;
    Ok(data.and_then(|d| d.get("created_via").cloned()))
}

/// The event a reorder records ([`crate::models::TicketUpdate::sets_only_rank`]):
/// one of the [`QUIET_TICKET_EVENTS`].
pub const RANK_CHANGED: &str = "ticket.rank_changed";

/// The event [`record_activity`] records: one of the [`QUIET_TICKET_EVENTS`].
/// The activity that moved it (a reply) has its own event; lists sorted by
/// last activity move the ticket.
pub const LAST_ACTIVITY_MOVED: &str = "ticket.last_activity_moved";

/// Ticket events that are no change a person reads: the pool applies them
/// like any update, and everything that reports activity leaves them out,
/// reading this one set: the ticket's activity feed, the notification
/// deriver, the rules engine, the webhook mapping, and an import's check for
/// tickets touched since. A new quiet event joins here, nowhere else.
pub const QUIET_TICKET_EVENTS: &[&str] = &[RANK_CHANGED, LAST_ACTIVITY_MOVED];

/// Whether `event_type` is one of the [`QUIET_TICKET_EVENTS`].
pub fn is_quiet_ticket_event(event_type: &str) -> bool {
    QUIET_TICKET_EVENTS.contains(&event_type)
}

/// Record activity on a ticket that changes none of its fields (a reply, a
/// new revision of its description): `updated_at`, which a ticket's sync row
/// sends as `last_activity_at` too, moves to now, and one quiet
/// [`LAST_ACTIVITY_MOVED`] event carries both to every client. A bare
/// `updated_at` bump would move the ticket in lists only for the next
/// snapshot, never live. Writes nothing else and checks nothing: a reply on
/// a merged ticket still records its activity.
pub fn record_activity(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<Ticket> {
    let ticket: Ticket = diesel::update(tickets::table.find(ticket_id))
        .set(tickets::updated_at.eq(diesel::dsl::now))
        .get_result(conn)?;
    let groups = groups::for_ticket(conn, &ticket)?;
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::Ticket,
            aggregate_id: ticket.id.to_string(),
            op: SyncOp::Update,
            event_type: LAST_ACTIVITY_MOVED,
            data: json!({
                "id": ticket.id,
                "updated_at": ticket.updated_at,
                "last_activity_at": ticket.updated_at,
            }),
            groups,
            causation_id: None,
        },
    )?;
    Ok(ticket)
}

/// The event an update records: the most specific one for what it changes.
/// Each raises the `ticket.updated` webhook (`WebhookEventType::from_sync_action`).
fn update_event_type(update: &crate::models::TicketUpdate) -> &'static str {
    if update.workflow_state_id.is_some() {
        "ticket.workflow_state_changed"
    } else if update.assignee_uuid.is_some() {
        "ticket.assignee_changed"
    } else if update.priority.is_some() {
        "ticket.priority_changed"
    } else if update.title.is_some() {
        "ticket.title_changed"
    } else if update.category_id.is_some() {
        "ticket.category_changed"
    } else if update.verification_state.is_some() {
        "ticket.verification_changed"
    } else if update.resolution_notes.is_some() {
        "ticket.resolution_notes_changed"
    } else {
        "ticket.updated"
    }
}

/// Why `update_ticket_partial` didn't save.
#[derive(Debug, thiserror::Error)]
pub enum TicketWriteError {
    /// The new assignee can't work tickets in the ticket's workspace (see
    /// `repository::assignees`).
    #[error("{INELIGIBLE_ASSIGNEE}")]
    IneligibleAssignee(Uuid),
    /// The ticket was merged into another one, where its work continues.
    #[error("{MERGED_TICKET}")]
    Merged,
    /// The update's plan fields break a rule of the plan (a time with no
    /// date, a size or rank out of range; `services::ticket_plan`).
    #[error(transparent)]
    Plan(#[from] crate::services::ticket_plan::PlanError),
    #[error(transparent)]
    Database(#[from] diesel::result::Error),
}

/// What a caller is told when an assignee is refused.
pub const INELIGIBLE_ASSIGNEE: &str = "Only agents and admins can be assigned tickets";

/// Why a requester who isn't one of the workspace's people is refused. The
/// refusal reads as a reference to no record, as a uuid no account has does,
/// so it says nothing about accounts in other workspaces.
const UNKNOWN_REQUESTER: &str = "the requester is not one of the workspace's people";

/// Refuse `user` as the requester of a ticket in `workspace_id` unless they
/// are one of its people (`repository::directory`). Accounts are shared
/// across workspaces, so a uuid alone could name anyone in the deployment.
pub fn ensure_requester(
    conn: &mut DbConnection,
    workspace_id: i32,
    user: Uuid,
) -> Result<(), TicketWriteError> {
    if crate::repository::directory::is_person(conn, workspace_id, user)? {
        Ok(())
    } else {
        Err(unknown_requester())
    }
}

/// [`ensure_requester`] in the workspace the connection is pinned to, for a
/// ticket that doesn't exist yet. Refuses when nothing is pinned.
pub fn ensure_requester_here(conn: &mut DbConnection, user: Uuid) -> Result<(), TicketWriteError> {
    match crate::sync::session::current_workspace_id(conn)? {
        Some(workspace_id) => ensure_requester(conn, workspace_id, user),
        None => Err(unknown_requester()),
    }
}

/// Why a client that isn't a live one of the workspace's is refused: it
/// reads as a reference to no record, as a client of another workspace does.
const UNKNOWN_CLIENT: &str = "the client is not one of the workspace's live clients";

/// Refuse `client` as a ticket's unless it is a live client of the pinned
/// workspace.
fn ensure_client(conn: &mut DbConnection, client: i32) -> Result<(), TicketWriteError> {
    use crate::repository::places::{clients, PlaceError, PlaceReader};
    match clients::require_live(conn, &PlaceReader::System, client) {
        Ok(_) => Ok(()),
        Err(PlaceError::Db(e)) => Err(TicketWriteError::Database(e)),
        Err(_) => Err(TicketWriteError::Database(
            diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::ForeignKeyViolation,
                Box::new(UNKNOWN_CLIENT.to_string()),
            ),
        )),
    }
}

fn unknown_requester() -> TicketWriteError {
    TicketWriteError::Database(diesel::result::Error::DatabaseError(
        diesel::result::DatabaseErrorKind::ForeignKeyViolation,
        Box::new(UNKNOWN_REQUESTER.to_string()),
    ))
}

/// What a caller is told when it writes to a merged ticket.
pub const MERGED_TICKET: &str = "This ticket was merged into another one, so it can't be changed";

/// For a caller in a `QueryResult` context. A refused assignee reads as a
/// check violation, so it still surfaces as the caller's mistake rather than a
/// server fault; callers that assign match `TicketWriteError` instead.
impl From<TicketWriteError> for diesel::result::Error {
    fn from(err: TicketWriteError) -> Self {
        match err {
            TicketWriteError::IneligibleAssignee(_) => diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::CheckViolation,
                Box::new(INELIGIBLE_ASSIGNEE.to_string()),
            ),
            TicketWriteError::Merged => diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::CheckViolation,
                Box::new(MERGED_TICKET.to_string()),
            ),
            TicketWriteError::Plan(e) => diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::CheckViolation,
                Box::new(e.to_string()),
            ),
            TicketWriteError::Database(e) => e,
        }
    }
}

/// Save a change to a ticket: the one write path for ticket edits. Records
/// the matching `ticket.*` sync action (with the fields whose value it
/// changed as `changed_fields`, and the previous assignee and state when they
/// can change), recomputes the SLA pill, starts an approval round on a move
/// into a request type that needs one, and reindexes through `observer`. A new assignee must be able to work tickets in the ticket's
/// workspace; keeping the current one is never refused.
pub fn update_ticket_partial(
    conn: &mut DbConnection,
    ticket_id: i32,
    mut ticket_update: crate::models::TicketUpdate,
    observer: Option<&dyn TicketUpdatedObserver>,
) -> Result<Ticket, TicketWriteError> {
    // Defense in depth against no-op title commits. The InlineEdit header
    // now commits once per edit session rather than per keystroke, but a
    // blur with the value unchanged (or a stale client) can still PATCH the
    // same title back. Drop a title that matches what's stored so it neither
    // writes nor emits a spurious `ticket.title_changed` audit event.
    if let Some(ref new_title) = ticket_update.title {
        let current = get_ticket_by_id(conn, ticket_id)?;
        if &current.title == new_title {
            ticket_update.title = None;
        }
    }

    // Log the cardinality of the change set, not its values. `title`
    // and `resolution_notes` carry user-typed customer text;
    // value-level reconstruction belongs in audit_log, not in
    // tracing output. Counted from the changeset itself, so no column can be
    // left out of the count (`spam_suspected` once was, and "not spam" saved
    // nothing).
    let count = ticket_update.changed_columns().count();
    debug!(ticket_id, count, "Updating ticket");

    // Nothing left to change (e.g. a title-only commit that matched the
    // stored value was dropped above). Return the current row untouched:
    // no UPDATE, no sync_action, no audit event. Also avoids Diesel's
    // empty-changeset error on a `.set()` with all-None fields.
    if count == 0 {
        return Ok(get_ticket_by_id(conn, ticket_id)?);
    }

    let mut reorder = false;
    let (result, next_occurrence) = conn.transaction::<_, TicketWriteError, _>(|conn| {
        // Read and lock the row first. The lock is FOR NO KEY UPDATE, the one
        // the UPDATE below takes anyway: FOR UPDATE would also wait on the
        // key-share lock every insert referencing the ticket holds (a comment,
        // an attachment), and a reply that reopens a closed ticket, having
        // already bumped `updated_at`, then deadlocked against a second reply.
        let locked = tickets::table
            .find(ticket_id)
            .for_no_key_update()
            .first::<Ticket>(conn)?;
        // Into or out of triage, on this write (`services::triage`).
        crate::services::triage::on_update(conn, &locked, &mut ticket_update)?;
        // A merged ticket is closed for good: its conversation and work moved
        // to the ticket it was merged into. Checked under the lock, which a
        // merge also takes on the ticket, so a write racing a merge sees it
        // once the merge commits.
        if crate::repository::ticket_merge::is_merge_source(conn, ticket_id)? {
            return Err(TicketWriteError::Merged);
        }
        // The plan's rules, against the ticket as it stands: a cleared date
        // takes its time, and a ticket that leaves its day or its person
        // leaves its place.
        crate::services::ticket_plan::apply_to_update(&mut ticket_update, &locked)?;
        // A reorder is no activity: it leaves `updated_at` where it was (the
        // tickets trigger does the same for a write that changes only
        // `rank`) and records the quiet event.
        reorder = ticket_update.sets_only_rank(&locked);
        if reorder {
            ticket_update.updated_at = None;
        }
        // The notification deriver decides "actually changed" from the
        // before/after pair in `data`, so a write that can change the
        // assignee or workflow state records what it was; the lock means two
        // saves that close the ticket at once see one close between them.
        let previous = (ticket_update.assignee_uuid.is_some()
            || ticket_update.workflow_state_id.is_some())
        .then_some(&locked);
        if let (Some(Some(assignee)), Some(previous)) = (ticket_update.assignee_uuid, &previous) {
            if previous.assignee_uuid != Some(assignee) {
                crate::repository::assignees::ensure_assignable(
                    conn,
                    previous.workspace_id,
                    assignee,
                )?;
            }
        }
        // A new requester is one of the ticket's workspace's people.
        if let Some(Some(requester)) = ticket_update.requester_uuid {
            if locked.requester_uuid != Some(requester) {
                ensure_requester(conn, locked.workspace_id, requester)?;
            }
        }
        // A client named is a live one of the workspace's. A new requester
        // gives a ticket with no client theirs (`clients::for_new_ticket`),
        // and never replaces one the ticket has.
        if let Some(Some(client)) = ticket_update.client_id {
            if locked.client_id != Some(client) {
                ensure_client(conn, client)?;
            }
        } else if ticket_update.client_id.is_none() && locked.client_id.is_none() {
            if let Some(Some(requester)) = ticket_update.requester_uuid {
                if locked.requester_uuid != Some(requester) {
                    ticket_update.client_id = crate::repository::places::clients::for_new_ticket(
                        conn,
                        &crate::repository::places::PlaceReader::System,
                        Some(requester),
                        None,
                    )?
                    .map(Some);
                }
            }
        }
        // Whether the ticket was untimed before this write (`services::sla::timing`):
        // SLA removed by hand, imported, or created before SLA was turned back on.
        let was_untimed = ticket_update.sla_override.as_deref() == Some("auto") && {
            let on_since =
                crate::repository::workspace_features::sla_on_since(conn, locked.workspace_id)?;
            crate::services::sla::is_untimed(&locked, on_since)
        };
        let result: Ticket = diesel::update(tickets::table.find(ticket_id))
            .set(&ticket_update)
            .get_result(conn)?;
        // Turning an untimed ticket's SLA on times it from now: measured from
        // its creation it would breach the moment it was turned on, and the
        // breach sweep would tell people about history. Its clock starts now
        // and the old clock's pause goes. Its breach marks stay: they are
        // history reports count, and the pill reads only marks from its
        // current clock (`services::sla::compute_pill`).
        let result = if was_untimed {
            // The clock `on_since` reads (`workspace_features::sla_clock_now`).
            let now = Some(crate::repository::workspace_features::sla_clock_now(conn)?);
            let none: Option<chrono::NaiveDateTime> = None;
            diesel::update(tickets::table.find(ticket_id))
                .set((
                    tickets::sla_timed_from.eq(now),
                    tickets::sla_clock_started_at.eq(now),
                    tickets::sla_paused_at.eq(none),
                ))
                .get_result(conn)?
        } else {
            result
        };
        let groups = groups::for_ticket(conn, &result)?;
        // Pick the most-specific event_type that matches what changed.
        // The full updated row goes in `data` regardless so consumers
        // don't have to query back.
        let event_type = if reorder {
            RANK_CHANGED
        } else {
            update_event_type(&ticket_update)
        };
        // Recompute the SLA pill when a field that feeds policy
        // matching or pause state changes — workflow_state_id drives
        // the paused flag (via the state's category), priority and
        // category_id drive policy matching. Including the fresh pill
        // in the sync_action's `data` lets the frontend pool
        // shallow-merge it into the card without waiting for the next
        // bootstrap; this is what makes the "compute-on-read, no
        // refresh required" architectural claim true for collaborative
        // sessions, not just first-load. `Value::Null` is a valid pill
        // payload (no policy matches the new shape), and merging it
        // correctly clears a stale pill from the card. Any other change
        // sends the pill as it stands.
        let pill_affecting = ticket_update.workflow_state_id.is_some()
            || ticket_update.priority.is_some()
            || ticket_update.category_id.is_some()
            || ticket_update.sla_override.is_some();
        let sla = if pill_affecting {
            match &previous {
                Some(previous) if previous.workflow_state_id != result.workflow_state_id => {
                    crate::services::sla::recompute_and_stamp_sla_after_state_change(
                        conn,
                        &result,
                        previous.workflow_state_id,
                    )
                }
                _ => crate::services::sla::recompute_and_stamp_sla_for_ticket(conn, &result),
            }
        } else {
            crate::services::sla::pill_json_for_ticket(conn, &result)
        };
        let mut data = ticket_sync_row_with_sla(conn, &result, sla)?;
        if let Some(obj) = data.as_object_mut() {
            if let Some(previous) = &previous {
                obj.insert(
                    "previous_assignee_uuid".into(),
                    json!(previous.assignee_uuid),
                );
                obj.insert(
                    "previous_workflow_state_id".into(),
                    json!(previous.workflow_state_id),
                );
            }
            // What the update changed, for consumers that filter on it (event
            // rules); the event type names only the most specific of them. A
            // field set to the value it had is left out.
            let category_changed = locked.workflow_state_id != result.workflow_state_id
                && crate::repository::workflow_states::category_of(conn, locked.workflow_state_id)?
                    != crate::repository::workflow_states::category_of(
                        conn,
                        result.workflow_state_id,
                    )?;
            obj.insert(
                "changed_fields".into(),
                json!(ticket_update.changed_fields(&locked, &result, category_changed)),
            );
        }
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Ticket,
                aggregate_id: result.id.to_string(),
                op: SyncOp::Update,
                event_type,
                data,
                groups,
                causation_id: None,
            },
        )?;
        // Moved into a request type that needs approval: start its round.
        if matches!(ticket_update.category_id, Some(Some(_))) {
            crate::repository::ticket_approvals::start_if_required(conn, &result)?;
        }
        // A recurring ticket this write closed gets its next occurrence.
        let next_occurrence = match &previous {
            Some(previous) if ticket_update.workflow_state_id.is_some() => {
                next_occurrence_on_close(conn, previous, &result)
            }
            _ => None,
        };
        Ok((result, next_occurrence))
    })?;

    // A reorder changes nothing search reads.
    if let Some(observer) = observer.filter(|_| !reorder) {
        // Fetch any associated article content so the observer can
        // reindex with the body text intact, not just the metadata.
        let article =
            crate::repository::article_content::get_article_content_by_ticket_id(conn, ticket_id)
                .ok();
        observer.ticket_updated(&result, article.as_ref());
        if let Some(next) = &next_occurrence {
            observer.ticket_updated(next, None);
        }
    }

    Ok(result)
}

/// The next occurrence of a recurring ticket, when this write is the one that
/// closed it: its state moved from one that doesn't close the ticket into one
/// that does (Done or Cancelled). Runs in a savepoint, so a state or rule that
/// can't be read, or an occurrence that can't be made, is logged and the close
/// still saves.
fn next_occurrence_on_close(
    conn: &mut DbConnection,
    previous: &Ticket,
    closed: &Ticket,
) -> Option<Ticket> {
    closed.recurrence_rule.as_ref()?;
    match conn.transaction(|conn| create_next_occurrence(conn, previous, closed)) {
        Ok(next) => next,
        Err(e) => {
            warn!(ticket_id = closed.id, error = ?e, "Failed to materialise next recurring occurrence");
            None
        }
    }
}

/// The occurrence after `closed`: a clean copy of it in the default state,
/// due on the rule's next date at the same due time, the same size, carrying
/// the rule so the series continues and the series' first ticket as its
/// template. It has no start date, so no start time, and no place in a day:
/// it lands unplaced. `None` unless this write closed the ticket, and `None`
/// while the series already has an open occurrence or a ticket due on or after
/// the next date, so a series has one open occurrence at a time and never
/// repeats or goes back a date (a reopen and close again, even in a later
/// period, makes none). An assignee who can no longer work tickets isn't
/// carried over; an unassigned occurrence goes through the assignment rules,
/// as every new ticket does.
fn create_next_occurrence(
    conn: &mut DbConnection,
    previous: &Ticket,
    closed: &Ticket,
) -> Result<Option<Ticket>, TicketWriteError> {
    use crate::repository::workflow_states::category_of;
    let Some(rule) = closed.recurrence_rule.as_deref() else {
        return Ok(None);
    };
    let closes =
        |category: Option<WorkflowStateCategory>| category.is_some_and(|c| c.closes_ticket());
    if closes(category_of(conn, previous.workflow_state_id)?)
        || !closes(category_of(conn, closed.workflow_state_id)?)
    {
        return Ok(None);
    }
    // A due date anchors the series: the next one is a period after it, at
    // the same time of day (midnight, as the app stores a due date as a
    // day). Counting from created_at instead put it on the due day itself
    // at creation's time of day. A ticket closed late still comes back a
    // period after its old due date, which can be in the past.
    let template_id = closed.recurrence_template_id.unwrap_or(closed.id);
    let (series_start, after, effective_rule) = match closed.due_date {
        // A series due near a month end keeps the first ticket's day: Jan 31
        // gives Feb 28, then Mar 31 (see `keep_month_end_day`).
        Some(due) => {
            let anchor = if template_id == closed.id {
                Some(due)
            } else {
                tickets::table
                    .find(template_id)
                    .select(tickets::due_date)
                    .first::<Option<chrono::NaiveDateTime>>(conn)
                    .optional()?
                    .flatten()
            }
            .unwrap_or(due);
            (
                due,
                due,
                crate::services::recurrence::keep_month_end_day(rule, anchor.date()),
            )
        }
        None => (
            closed.created_at,
            closed.closed_at.unwrap_or(closed.created_at),
            rule.to_string(),
        ),
    };
    // A due date is a day: a series with none counts from creation's time
    // of day, and its next occurrence is due on the day that lands on.
    let next_due = match crate::services::recurrence::next_occurrence_naive(
        &effective_rule,
        series_start,
        after,
    ) {
        Ok(Some(next_due)) => next_due.date().and_time(chrono::NaiveTime::MIN),
        // The series ran out (UNTIL passed).
        Ok(None) => return Ok(None),
        Err(e) => {
            warn!(ticket_id = closed.id, rule = %rule, error = ?e, "Recurrence rule failed to parse on close");
            return Ok(None);
        }
    };
    let pending: i64 = tickets::table
        .inner_join(workflow_states::table.on(workflow_states::id.eq(tickets::workflow_state_id)))
        .filter(tickets::workspace_id.eq(closed.workspace_id))
        .filter(
            tickets::recurrence_template_id
                .eq(template_id)
                .or(tickets::id.eq(template_id)),
        )
        .filter(tickets::id.ne(closed.id))
        .filter(
            workflow_states::category
                .ne_all(vec![
                    WorkflowStateCategory::Done,
                    WorkflowStateCategory::Cancelled,
                    WorkflowStateCategory::Merged,
                ])
                .or(tickets::due_date.ge(next_due)),
        )
        .count()
        .get_result(conn)?;
    if pending > 0 {
        return Ok(None);
    }
    let assignee_uuid = match closed.assignee_uuid {
        Some(assignee)
            if crate::repository::assignees::is_assignable(
                conn,
                closed.workspace_id,
                assignee,
            )? =>
        {
            Some(assignee)
        }
        _ => None,
    };
    let open_state = crate::repository::workflow_states::default_state(conn)?.id;
    // Its `ticket.created` runs the rules engine, which assigns it when it
    // carries no assignee.
    let next = create_ticket(
        conn,
        NewTicket {
            title: closed.title.clone(),
            workflow_state_id: open_state,
            priority: closed.priority,
            requester_uuid: closed.requester_uuid,
            assignee_uuid,
            category_id: closed.category_id,
            due_date: Some(next_due),
            due_time: closed.due_time,
            estimate_minutes: closed.estimate_minutes,
            recurrence_rule: Some(rule.to_string()),
            recurrence_template_id: Some(template_id),
            // Its text is the closed ticket's, so it keeps where that came
            // from (services::ticket_mail_redaction), but not an import's
            // mark: a recurrence is a new request, not history. Anything a
            // token filed or wrote comes back as a token's ticket.
            submitted_via: match closed.submitted_via.as_deref() {
                via if crate::models::is_by_token(via) => {
                    Some(crate::models::SUBMITTED_VIA_API.to_string())
                }
                via => via
                    .filter(|via| !crate::models::is_imported_via(Some(via)))
                    .map(str::to_string),
            },
            verification_state: closed
                .verification_state
                .clone()
                .filter(|state| state == "verified"),
            ..Default::default()
        },
    )?;
    info!(
        ticket_id = closed.id,
        template_id,
        next_due = %next_due,
        "Materialised next recurring occurrence"
    );
    Ok(Some(next))
}

/// Comprehensive ticket deletion that cleans up all associated data and files
/// Result of `delete_ticket_with_cleanup`: how many ticket rows
/// the delete affected (0 or 1), plus the list of storage paths
/// the caller should clean up asynchronously after the txn commits.
/// Splitting the DB and storage halves lets the handler run the
/// DB part inside `TenantConn::run` (one txn, RLS-pinned) and do
/// the storage I/O afterwards without holding the connection.
pub struct DeletedTicket {
    pub rows_affected: usize,
    /// Paths in the ticket's workspace storage scope: attachments and the
    /// originals of emailed comments.
    pub attachment_paths: Vec<String>,
}

/// Delete a ticket and all its dependent rows in a single
/// transaction. Returns the affected row count plus the attachment
/// storage paths the caller should sweep after commit.
///
/// The function is intentionally sync and does NOT open its own
/// `conn.transaction(...)` / call `session::set_actor` — callers
/// are expected to wrap via `TenantConn::run` (or
/// `session::with_actor_context`) so the actor + workspace GUCs
/// land on the surrounding transaction and the RLS policies see
/// them. The async storage cleanup and the search observer
/// notification happen at the call site, after commit.
pub fn delete_ticket_with_cleanup(
    conn: &mut DbConnection,
    ticket_id: i32,
) -> QueryResult<DeletedTicket> {
    // 0. Capture the row + sync groups BEFORE we start deleting children,
    // so the emitted ticket.deleted event has the correct group fan-out
    // (project memberships are about to be cascade-removed) and still
    // resolves on a row that exists.
    let pre_delete = tickets::table
        .find(ticket_id)
        .first::<Ticket>(conn)
        .optional()?;
    let pre_groups = match pre_delete.as_ref() {
        Some(t) => groups::for_ticket(conn, t)?,
        None => Vec::new(),
    };

    // 1. First, get all comments for this ticket to find attachments
    // System audience: this collects attachment storage paths before deleting
    // them, so a viewer-filtered read would leave orphaned files behind.
    let comments = crate::repository::comments::get_comments_by_ticket_id(
        conn,
        ticket_id,
        crate::repository::ticket_visibility::CommentAudience::system(),
    )?;

    // 2. Collect all attachment paths for file cleanup, and the stored
    // original of each emailed comment (a path in the same scope).
    let mut attachment_paths = Vec::new();
    for comment in &comments {
        attachment_paths.extend(comment.raw_source_uri.clone());
        let attachments =
            crate::repository::comments::get_attachments_by_comment_id(conn, comment.id)?;
        for attachment in &attachments {
            // Extract the storage path from the URL
            if let Some(storage_path) = extract_storage_path_from_url(&attachment.url) {
                attachment_paths.push(storage_path);
            }
            // Delete the attachment record
            diesel::delete(crate::schema::attachments::table.find(attachment.id)).execute(conn)?;
        }
    }

    // 3. Delete all comments for this ticket
    diesel::delete(
        crate::schema::comments::table.filter(crate::schema::comments::ticket_id.eq(ticket_id)),
    )
    .execute(conn)?;

    // 4. Delete linked tickets relationships
    diesel::delete(
        crate::schema::linked_tickets::table.filter(
            crate::schema::linked_tickets::ticket_id
                .eq(ticket_id)
                .or(crate::schema::linked_tickets::linked_ticket_id.eq(ticket_id)),
        ),
    )
    .execute(conn)?;

    // 5. Delete ticket-device relationships
    diesel::delete(
        crate::schema::ticket_assets::table
            .filter(crate::schema::ticket_assets::ticket_id.eq(ticket_id)),
    )
    .execute(conn)?;

    // 6. Delete ticket-project relationships
    diesel::delete(
        crate::schema::project_tickets::table
            .filter(crate::schema::project_tickets::ticket_id.eq(ticket_id)),
    )
    .execute(conn)?;

    // 7. Delete article content
    diesel::delete(
        crate::schema::article_contents::table
            .filter(crate::schema::article_contents::ticket_id.eq(ticket_id)),
    )
    .execute(conn)?;

    // 8. Finally, delete the ticket itself
    let result = diesel::delete(tickets::table.find(ticket_id)).execute(conn)?;

    if result > 0 {
        // Emit only when the row actually existed; pre_delete is None
        // for repeated DELETE calls, in which case the result is 0
        // and we'd be emitting a phantom event.
        if let Some(deleted) = &pre_delete {
            emit::record(
                conn,
                SyncEmit {
                    aggregate: SyncAggregate::Ticket,
                    aggregate_id: ticket_id.to_string(),
                    op: SyncOp::Delete,
                    event_type: "ticket.deleted",
                    data: json!({ "id": ticket_id, "number": deleted.number }),
                    groups: pre_groups,
                    causation_id: None,
                },
            )?;
        }
    }

    Ok(DeletedTicket {
        rows_affected: result,
        attachment_paths,
    })
}

/// Spawn the post-commit cleanup that ticket deletion needs: file
/// removal in storage and a search-index observer notification.
/// Fire-and-forget; failures are logged but don't propagate.
pub fn spawn_delete_cleanup(
    deleted: DeletedTicket,
    ticket_id: i32,
    storage: Arc<dyn Storage>,
    observer: Option<&dyn TicketDeletedObserver>,
) {
    if deleted.rows_affected > 0 {
        if let Some(observer) = observer {
            observer.ticket_deleted(ticket_id);
        }
    }

    tokio::spawn(async move {
        for path in deleted.attachment_paths {
            if let Err(e) = storage.delete_file(&path).await {
                warn!(path, error = ?e, "Failed to delete file during ticket cleanup");
            }
        }
    });
}

/// Extract storage path from attachment URL
/// Converts /uploads/tickets/123/filename.ext to tickets/123/filename.ext
pub(crate) fn extract_storage_path_from_url(url: &str) -> Option<String> {
    url.strip_prefix("/uploads/")
        .filter(|r| r.starts_with("tickets/") || r.starts_with("temp/"))
        .map(String::from)
}

// Composite operations for tickets
pub fn get_complete_ticket(
    conn: &mut DbConnection,
    ticket_id: i32,
    reader: crate::repository::ticket_visibility::TicketReader,
) -> Result<CompleteTicket, Error> {
    let audience = reader.audience();
    // Get the main ticket first
    let ticket = get_ticket_by_id(conn, ticket_id)?;
    debug!(id = ticket.id, title = %ticket.title, "Found ticket");

    // Look up complete user data for requester and assignee
    let requester_user = ticket
        .requester_uuid
        .as_ref()
        .and_then(|uuid| crate::repository::get_user_by_uuid(uuid, conn).ok())
        .map(crate::models::UserInfoWithAvatar::from);

    let assignee_user = ticket
        .assignee_uuid
        .as_ref()
        .and_then(|uuid| crate::repository::get_user_by_uuid(uuid, conn).ok())
        .map(UserInfoWithAvatar::from);

    // Devices associated with this ticket through the junction table, as
    // the reader gets them: a requester never gets a raw asset row.
    let mut devices = get_devices_for_ticket(conn, ticket_id).unwrap_or_default();
    if let crate::repository::ticket_visibility::TicketReader::Requester { .. } = reader {
        crate::services::assets::projection::requester_rows(conn, &reader.places(), &mut devices);
    }

    // Delegate to the enriched assembler so the comments embedded in
    // a `CompleteTicket` carry the same `from_address`, attachments
    // and user payload as the standalone `/tickets/:id/comments`
    // endpoint. Two parallel implementations meant the channel-sourced
    // sender's email was missing here.
    let comments_with_attachments =
        crate::repository::comments::get_comments_with_attachments_by_ticket_id(
            conn, ticket_id, audience,
        )?;

    // Get article content (now handled by Yjs collaborative editing)
    let article_content: Option<String> = None;

    // Get linked tickets
    let linked_tickets =
        crate::repository::linked_tickets::get_linked_tickets(conn, ticket_id).unwrap_or_default();
    debug!(
        ticket_id,
        count = linked_tickets.len(),
        "Found linked tickets"
    );

    // Get projects for this ticket
    let projects =
        crate::repository::projects::get_projects_for_ticket(conn, ticket_id).unwrap_or_default();
    debug!(
        ticket_id,
        count = projects.len(),
        "Found projects for ticket"
    );

    // Cycle membership for the sidebar pill. Embed the cycle row
    // (name + state + ids) so the frontend renders the chip
    // without a separate fetch — the cycles store is per-project
    // keyed and the detail view doesn't know the cycle's project
    // up-front. Best-effort: a query failure here shouldn't fail
    // the whole detail load.
    let cycle = crate::repository::cycles::cycle_id_for_ticket(conn, ticket_id)
        .ok()
        .flatten()
        .and_then(|cid| {
            use crate::schema::cycles;
            cycles::table
                .find(cid)
                .select((
                    cycles::id,
                    cycles::uuid,
                    cycles::project_id,
                    cycles::name,
                    cycles::state,
                ))
                .first::<(i32, Uuid, i32, String, String)>(conn)
                .ok()
                .map(
                    |(id, uuid, project_id, name, state)| crate::models::TicketCycleSummary {
                        id,
                        uuid,
                        project_id,
                        name,
                        state,
                    },
                )
        });

    // SLA pill — mirrors the bootstrap stream's per-ticket
    // computation so the detail sidebar shows the same Breached /
    // At Risk / On Track / Paused state the list view does. The
    // SLA context (policies + calendars + holidays) is small, so
    // loading the full set for one ticket is cheap; the alternative
    // (a per-ticket policy lookup) would still need the calendar
    // and holiday rows.
    let sla = crate::repository::sla::load_for_pill_computation(conn)
        .ok()
        .and_then(|ctx| {
            let group_ids = ticket
                .assignee_uuid
                .and_then(|u| crate::repository::groups::get_group_ids_for_user(conn, &u).ok())
                .unwrap_or_default();
            let policy = crate::services::sla::pick_policy(&ctx.policies, &ticket, &group_ids)?;
            let calendar = crate::services::sla::calendar_for_policy(policy, &ctx.calendars_by_id)?;
            let holidays = ctx
                .holidays_by_calendar
                .get(&calendar.id)
                .cloned()
                .unwrap_or_default();
            // What the ticket's state does to the clock: its category
            // stops a finished ticket, and the admin's per-state pause flag
            // pauses the rest. Missing row → paused, as in the bootstrap.
            let clock =
                crate::services::sla::StateClock::of_state_id(conn, ticket.workflow_state_id);
            crate::services::sla::compute_pill(
                &ticket,
                clock,
                policy,
                calendar,
                &holidays,
                chrono::Utc::now(),
                ctx.on_since,
            )
        })
        .and_then(|pill| serde_json::to_value(pill).ok())
        .unwrap_or(serde_json::Value::Null);

    let on_since = crate::repository::workspace_features::sla_on_since(conn, ticket.workspace_id)?;
    let sla_untimed = crate::services::sla::is_untimed(&ticket, on_since);
    let tag_ids = crate::repository::tags::tag_ids_for_ticket(conn, ticket_id).unwrap_or_default();
    let watcher_uuids =
        crate::repository::ticket_watchers::watcher_uuids(conn, ticket_id).unwrap_or_default();
    let workflow_state = workflow_state_payload(conn, ticket.workflow_state_id)?;

    Ok(CompleteTicket {
        ticket,
        workflow_state,
        requester_user,
        assignee_user,
        devices,
        comments: comments_with_attachments,
        article_content,
        linked_tickets,
        projects,
        cycle,
        sla,
        sla_untimed,
        tag_ids,
        watcher_uuids,
    })
}

// Import from JSON. The assignee is checked like a CSV import's: one who
// can't work tickets in this workspace fails the ticket's import.
///
/// `submitted_via` stamps the new ticket: `"api"` for an API token.
pub fn import_ticket_from_json(
    conn: &mut DbConnection,
    ticket_json: &TicketJson,
    submitted_via: Option<&str>,
) -> Result<Ticket, TicketWriteError> {
    // The import format carries a coarse status string from the source
    // system. Map it to a workflow-state category and pick that category's
    // lowest-position state; unknown strings fall back to the workspace
    // default. This mapping is local to the importer: it translates foreign
    // data, it is not a status field the app itself round-trips.
    use crate::models::WorkflowStateCategory;
    use crate::repository::workflow_states::{default_state, first_in_category};
    let workflow_state = match ticket_json.status.as_str() {
        "open" => first_in_category(conn, WorkflowStateCategory::Backlog)?,
        "in-progress" => first_in_category(conn, WorkflowStateCategory::Active)?,
        "closed" => first_in_category(conn, WorkflowStateCategory::Done)?,
        _ => default_state(conn)?,
    };
    let priority = parse_ticket_priority(&ticket_json.priority);
    let assignee_uuid = if ticket_json.assignee.is_empty() {
        None
    } else {
        Uuid::parse_str(&ticket_json.assignee).ok()
    };
    if let Some(assignee) = assignee_uuid {
        crate::repository::assignees::ensure_assignable_here(conn, assignee)?;
    }
    // One of this workspace's people, as for any requester a caller names.
    let requester = Uuid::parse_str(&ticket_json.requester).unwrap_or_else(|_| Uuid::now_v7());
    ensure_requester_here(conn, requester)?;

    // Create the ticket
    let new_ticket = NewTicket {
        title: ticket_json.title.clone(),
        workflow_state_id: workflow_state.id,
        priority,
        requester_uuid: Some(requester),
        assignee_uuid,
        submitted_via: submitted_via.map(str::to_string),
        ..Default::default()
    };

    let ticket = create_ticket(conn, new_ticket)?;

    // Create device if present (without ticket association).
    // hostname / warranty_status moved into the `attributes`
    // JSONB blob in Pass B, so the ticket-import shape that
    // still carries them as top-level keys gets translated
    // here before insert.
    if let Some(device_json) = &ticket_json.device {
        let mut attrs = serde_json::Map::new();
        if !device_json.hostname.is_empty() {
            attrs.insert(
                "hostname".to_string(),
                serde_json::Value::String(device_json.hostname.clone()),
            );
        }
        if !device_json.warranty_status.is_empty() {
            attrs.insert(
                "warranty_status".to_string(),
                serde_json::Value::String(device_json.warranty_status.clone()),
            );
        }
        let new_device = NewAsset {
            name: device_json.name.clone(),
            serial_number: Some(device_json.serial_number.clone()),
            manufacturer: None,
            model: Some(device_json.model.clone()),
            location: None,
            notes: None,
            primary_user_uuid: None,
            purchase_date: None,
            asset_tag: None,
            kind: "device".to_string(),
            attributes: serde_json::Value::Object(attrs),
            quantity: None,
            unit: None,
            external_sync_source: None,
            low_stock_threshold: None,
            created_by: None,
            purchase_cost_minor: None,
            purchase_cost_currency: None,
        };

        crate::repository::assets::create_device(conn, new_device)?;
    }

    // Create comments and attachments if present
    if let Some(comments_json) = &ticket_json.comments {
        // Default system user UUID for imported comments
        let default_user_uuid = Uuid::parse_str("00000000-0000-0000-0000-000000000001")
            .unwrap_or_else(|_| Uuid::now_v7());

        for comment_json in comments_json {
            let new_comment = NewComment {
                content: comment_json.content.clone(),
                ticket_id: ticket.id,
                user_uuid: default_user_uuid,
                ..Default::default()
            };

            let comment = crate::repository::comments::create_comment(conn, new_comment, None)?;

            // Create attachments for this comment
            for attachment_json in &comment_json.attachments {
                let new_attachment = NewAttachment {
                    url: attachment_json.url.clone(),
                    name: attachment_json.name.clone(),
                    file_size: None,
                    mime_type: None,
                    checksum: None,
                    comment_id: Some(comment.id),
                    uploaded_by: None,
                    transcription: None,
                };

                crate::repository::comments::create_attachment(conn, new_attachment)?;
            }
        }
    }

    // Create article content if present
    if ticket_json.article_content.is_some() {
        let new_article_content = NewArticleContent {
            ticket_id: ticket.id,
            yjs_state_vector: None,
            yjs_document: None,
            yjs_client_id: None,
        };

        crate::repository::article_content::create_article_content(conn, new_article_content)?;
    }

    Ok(ticket)
}

// Ticket-Asset relationship functions
pub fn add_device_to_ticket(
    conn: &mut DbConnection,
    ticket_id: i32,
    device_id: i32,
) -> QueryResult<TicketAsset> {
    conn.transaction(|conn| {
        let row: TicketAsset = diesel::insert_into(ticket_assets::table)
            .values(&NewTicketAsset {
                ticket_id,
                asset_id: device_id,
            })
            .get_result(conn)?;
        // Junction aggregate row so the pool-native ticket detail view
        // derives linked assets (Phase 2). Composite key ticket_id:asset_id,
        // routed to the ticket + asset groups. The webhook outbox maps
        // `ticket_asset.added` to the `asset.linked` webhook.
        let parent: Ticket = tickets::table.find(ticket_id).first(conn)?;
        let mut link_groups = crate::sync::groups::for_ticket(conn, &parent)?;
        link_groups.push(format!("asset:{device_id}"));
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::TicketAsset,
                aggregate_id: format!("{ticket_id}:{device_id}"),
                op: SyncOp::Insert,
                event_type: "ticket_asset.added",
                data: json!({ "ticket_id": ticket_id, "asset_id": device_id }),
                groups: link_groups,
                causation_id: None,
            },
        )?;
        Ok(row)
    })
}

pub fn remove_device_from_ticket(
    conn: &mut DbConnection,
    ticket_id: i32,
    device_id: i32,
) -> QueryResult<usize> {
    conn.transaction(|conn| {
        let count = diesel::delete(
            ticket_assets::table
                .filter(ticket_assets::ticket_id.eq(ticket_id))
                .filter(ticket_assets::asset_id.eq(device_id)),
        )
        .execute(conn)?;
        if count > 0 {
            let parent: Ticket = tickets::table.find(ticket_id).first(conn)?;
            let mut link_groups = crate::sync::groups::for_ticket(conn, &parent)?;
            link_groups.push(format!("asset:{device_id}"));
            emit::record(
                conn,
                SyncEmit {
                    aggregate: SyncAggregate::TicketAsset,
                    aggregate_id: format!("{ticket_id}:{device_id}"),
                    op: SyncOp::Delete,
                    event_type: "ticket_asset.removed",
                    data: json!({ "ticket_id": ticket_id, "asset_id": device_id }),
                    groups: link_groups,
                    causation_id: None,
                },
            )?;
        }
        Ok(count)
    })
}

/// Clear `user_uuid`, an account being purged, from every ticket that names
/// it (requester, assignee, creator, closer) and from the asset links it made.
/// Each ticket whose synced row changed gets `ticket.people_cleared` in its
/// own workspace, carrying its id and only the columns cleared on it, since
/// pools merge an update into the row they hold. The event has no
/// `previous_*` fields, so it raises no notification, and no webhook maps to
/// it: a requester with thousands of tickets would otherwise send thousands.
///
/// Called by [`purge_user`](crate::repository::users::purge_user) on a bypass
/// connection, which sees every workspace's tickets. Puts the caller's pin
/// back. Returns the number of tickets whose synced row changed.
pub fn clear_purged_person_from_tickets(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
) -> QueryResult<usize> {
    use std::collections::BTreeMap;

    conn.transaction(|conn| {
        let as_requester: Vec<(i32, i32)> =
            diesel::update(tickets::table.filter(tickets::requester_uuid.eq(user_uuid)))
                .set(tickets::requester_uuid.eq::<Option<Uuid>>(None))
                .returning((tickets::workspace_id, tickets::id))
                .get_results(conn)?;
        // A place in their day means nothing in anyone else's.
        let as_assignee: Vec<(i32, i32)> =
            diesel::update(tickets::table.filter(tickets::assignee_uuid.eq(user_uuid)))
                .set((
                    tickets::assignee_uuid.eq::<Option<Uuid>>(None),
                    tickets::rank.eq::<Option<String>>(None),
                ))
                .returning((tickets::workspace_id, tickets::id))
                .get_results(conn)?;
        // Neither column is in the ticket's sync row.
        diesel::update(tickets::table.filter(tickets::created_by.eq(user_uuid)))
            .set(tickets::created_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;
        diesel::update(tickets::table.filter(tickets::closed_by.eq(user_uuid)))
            .set(tickets::closed_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;
        // Nor is a link's creator in the ticket_asset sync row.
        diesel::update(ticket_assets::table.filter(ticket_assets::created_by.eq(user_uuid)))
            .set(ticket_assets::created_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;

        // workspace -> ticket id -> the columns cleared on that ticket.
        let mut cleared: BTreeMap<i32, BTreeMap<i32, serde_json::Map<String, serde_json::Value>>> =
            BTreeMap::new();
        for (columns, rows) in [
            (&["requester_uuid"][..], &as_requester),
            (&["assignee_uuid", "rank"][..], &as_assignee),
        ] {
            for &(workspace_id, ticket_id) in rows {
                cleared
                    .entry(workspace_id)
                    .or_default()
                    .entry(ticket_id)
                    .or_insert_with(|| {
                        let mut data = serde_json::Map::new();
                        data.insert("id".to_string(), json!(ticket_id));
                        data
                    })
                    .extend(
                        columns
                            .iter()
                            .map(|c| (c.to_string(), serde_json::Value::Null)),
                    );
            }
        }

        let mut changed = 0;
        for (workspace_id, in_workspace) in cleared {
            crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
                let ids: Vec<i32> = in_workspace.keys().copied().collect();
                let rows: Vec<Ticket> =
                    tickets::table.filter(tickets::id.eq_any(&ids)).load(conn)?;
                for ticket in &rows {
                    let Some(data) = in_workspace.get(&ticket.id) else {
                        continue;
                    };
                    let groups = groups::for_ticket(conn, ticket)?;
                    emit::record(
                        conn,
                        SyncEmit {
                            aggregate: SyncAggregate::Ticket,
                            aggregate_id: ticket.id.to_string(),
                            op: SyncOp::Update,
                            event_type: "ticket.people_cleared",
                            data: serde_json::Value::Object(data.clone()),
                            groups,
                            causation_id: None,
                        },
                    )?;
                }
                changed += rows.len();
                Ok::<_, Error>(())
            })?;
        }
        Ok(changed)
    })
}

pub fn get_devices_for_ticket(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<Vec<Asset>> {
    ticket_assets::table
        .inner_join(assets::table)
        .filter(ticket_assets::ticket_id.eq(ticket_id))
        .select(assets::all_columns)
        .load(conn)
}

/// Per-ticket affected-devices summary for the kanban / list / calendar
/// CardData payload. One round trip per bootstrap rather than N. Returns
/// `(count, first_device_id, first_device_name, first_device_kind,
/// first_device_os)` so
/// the consumer can build the spec'd `affected_devices` shape without
/// joining devices a second time. Tickets without any device link are
/// omitted; the consumer defaults those to `null`.
pub fn devices_summary_for_tickets(
    conn: &mut DbConnection,
    ticket_ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, (i64, i32, String, String, Option<String>)>> {
    use diesel::dsl::sql;
    use diesel::sql_types::BigInt;

    if ticket_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }

    // Per-ticket counts.
    let counts: Vec<(i32, i64)> = ticket_assets::table
        .filter(ticket_assets::ticket_id.eq_any(ticket_ids))
        .group_by(ticket_assets::ticket_id)
        .select((ticket_assets::ticket_id, sql::<BigInt>("COUNT(*)")))
        .load(conn)?;

    // Pick the lowest-id device per ticket as the "first" — stable
    // across reads, no NULLs to break sort. The kanban only renders
    // the count + name; if a richer "primary device" model arrives
    // (criticality-weighted, manual pin) we swap the picker here.
    //
    // OS used to live as its own column; Pass B moved it into the
    // attributes JSONB so the select extracts it via JSON path.
    let firsts: Vec<(i32, i32, String, String, Option<String>)> = ticket_assets::table
        .inner_join(assets::table)
        .filter(ticket_assets::ticket_id.eq_any(ticket_ids))
        .order((
            ticket_assets::ticket_id.asc(),
            ticket_assets::asset_id.asc(),
        ))
        .select((
            ticket_assets::ticket_id,
            assets::id,
            assets::name,
            assets::kind,
            sql::<diesel::sql_types::Nullable<diesel::sql_types::Text>>(
                "attributes->>'operating_system'",
            ),
        ))
        .distinct_on(ticket_assets::ticket_id)
        .load(conn)?;

    let mut by_count: std::collections::HashMap<i32, i64> = counts.into_iter().collect();
    let mut out = std::collections::HashMap::new();
    for (ticket_id, device_id, name, kind, os) in firsts {
        let count = by_count.remove(&ticket_id).unwrap_or(0);
        out.insert(ticket_id, (count, device_id, name, kind, os));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_priority_known_values() {
        assert_eq!(parse_ticket_priority("none"), TicketPriority::None);
        assert_eq!(parse_ticket_priority("low"), TicketPriority::Low);
        assert_eq!(parse_ticket_priority("medium"), TicketPriority::Medium);
        assert_eq!(parse_ticket_priority("high"), TicketPriority::High);
        assert_eq!(parse_ticket_priority("urgent"), TicketPriority::Urgent);
    }

    /// Whatever an update changes, the event it records raises the
    /// `ticket.updated` webhook.
    #[test]
    fn every_update_event_raises_the_ticket_updated_webhook() {
        use crate::services::webhooks::WebhookEventType;
        let one_column = [
            TicketUpdate {
                workflow_state_id: Some(1),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                assignee_uuid: Some(None),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                priority: Some(TicketPriority::High),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                title: Some("Retitled".into()),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                category_id: Some(None),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                verification_state: Some(None),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                resolution_notes: Some(Some("Fixed".into())),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                spam_suspected: Some(false),
                ..TicketUpdate::default()
            },
            TicketUpdate {
                due_date: Some(None),
                ..TicketUpdate::default()
            },
        ];
        for update in &one_column {
            let event = update_event_type(update);
            assert_eq!(
                WebhookEventType::from_sync_action(event),
                Some(WebhookEventType::TicketUpdated),
                "{event}"
            );
        }
    }

    #[test]
    fn parse_priority_unknown_defaults_to_medium() {
        assert_eq!(parse_ticket_priority("critical"), TicketPriority::Medium);
        assert_eq!(parse_ticket_priority(""), TicketPriority::Medium);
    }

    #[test]
    fn extract_storage_path_tickets() {
        assert_eq!(
            extract_storage_path_from_url("/uploads/tickets/abc.pdf"),
            Some("tickets/abc.pdf".into())
        );
    }

    #[test]
    fn extract_storage_path_temp() {
        assert_eq!(
            extract_storage_path_from_url("/uploads/temp/xyz.png"),
            Some("temp/xyz.png".into())
        );
    }

    #[test]
    fn extract_storage_path_unknown_returns_none() {
        assert_eq!(extract_storage_path_from_url("/other/path.pdf"), None);
        assert_eq!(
            extract_storage_path_from_url("https://example.com/file"),
            None
        );
    }

    // ---- Guest-submission helpers ----

    use crate::test_helpers::{setup_test_connection, TestFixtures};

    /// A merged ticket is closed for good: its conversation and work moved to
    /// the ticket it was merged into, so no write changes it.
    #[test]
    fn a_merged_ticket_refuses_changes() {
        let mut conn = setup_test_connection();
        let agent = TestFixtures::create_user(&mut conn, "merged_writes", "technician");
        let destination = TestFixtures::create_ticket(&mut conn, "Printer jammed", None, None);
        let source = TestFixtures::create_ticket(&mut conn, "Printer still jammed", None, None);
        TestFixtures::mark_merged(&mut conn, &source, &destination, agent.uuid);

        let refused = update_ticket_partial(
            &mut conn,
            source.id,
            crate::models::TicketUpdate {
                title: Some("Renamed after the merge".to_string()),
                resolution_notes: Some(Some("Fixed".to_string())),
                ..Default::default()
            },
            None,
        );
        assert!(
            refused.is_err(),
            "a merged ticket took a write: {refused:?}"
        );
        let after = get_ticket_by_id(&mut conn, source.id).unwrap();
        assert_eq!(after.title, "Printer still jammed");
        assert_eq!(after.resolution_notes, None);

        // The destination still takes writes.
        let renamed = update_ticket_partial(
            &mut conn,
            destination.id,
            crate::models::TicketUpdate {
                title: Some("Printer jammed on level 3".to_string()),
                ..Default::default()
            },
            None,
        )
        .expect("the destination is writable");
        assert_eq!(renamed.title, "Printer jammed on level 3");
    }

    #[test]
    fn partial_update_sets_start_date_and_emits_it() {
        use crate::schema::sync_actions;

        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "start_date", "user");
        let ticket =
            TestFixtures::create_ticket(&mut conn, "start date ticket", Some(user.uuid), None);

        let start = chrono::NaiveDate::from_ymd_opt(2026, 7, 6)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let updated = update_ticket_partial(
            &mut conn,
            ticket.id,
            TicketUpdate {
                start_date: Some(Some(start)),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(updated.start_date, Some(start));

        // The partial op-U carries start_date so the pool merge keeps
        // gantt bars live across clients.
        let data: serde_json::Value = sync_actions::table
            .filter(sync_actions::aggregate.eq(SyncAggregate::Ticket))
            .filter(sync_actions::aggregate_id.eq(ticket.id.to_string()))
            .filter(sync_actions::op.eq(SyncOp::Update))
            .order(sync_actions::sync_id.desc())
            .select(sync_actions::data)
            .first(&mut conn)
            .unwrap();
        assert_eq!(data["start_date"].as_str(), Some("2026-07-06T00:00:00"));

        // Clearing round-trips too.
        let cleared = update_ticket_partial(
            &mut conn,
            ticket.id,
            TicketUpdate {
                start_date: Some(None),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(cleared.start_date, None);
    }

    #[test]
    fn merged_workflow_state_is_seeded() {
        use crate::models::WorkflowStateCategory;
        use crate::schema::workflow_states;

        let mut conn = setup_test_connection();
        let (name, is_default, pauses_sla): (String, bool, bool) = workflow_states::table
            .filter(workflow_states::category.eq(WorkflowStateCategory::Merged))
            .filter(workflow_states::workspace_id.eq(1))
            .select((
                workflow_states::name,
                workflow_states::is_default,
                workflow_states::pauses_sla,
            ))
            .first(&mut conn)
            .expect("Merged workflow state must be seeded for workspace 1");

        assert_eq!(name, "Merged");
        // Not the workspace default (only one default allowed per workspace).
        assert!(!is_default);
        // Pauses SLA the same way other terminal states do.
        assert!(pauses_sla);
    }

    // (Merge metadata moved to the `ticket_merges` satellite; the merge
    // behaviour and its all-or-nothing integrity are covered by the merge
    // tests in `repository/ticket_merge.rs` + `tests/it/ticket_merge.rs`.)

    /// Insert a ticket with an explicit verification state. The shared
    /// fixture helper always passes `None`, which is the wrong shape for
    /// testing the pending-release path.
    fn insert_ticket_with_state(
        conn: &mut DbConnection,
        requester: Uuid,
        state: Option<&str>,
    ) -> Ticket {
        let default_state = crate::repository::workflow_states::default_state(conn)
            .expect("default workflow state must exist");
        let new_ticket = NewTicket {
            title: "T".into(),
            workflow_state_id: default_state.id,
            requester_uuid: Some(requester),
            submitted_via: Some("guest".into()),
            verification_state: state.map(|s| s.to_string()),
            ..Default::default()
        };
        diesel::insert_into(tickets::table)
            .values(&new_ticket)
            .get_result(conn)
            .expect("insert ticket")
    }

    #[test]
    fn verify_pending_flips_only_the_named_pending_tickets_of_the_requester() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "Alice", "user");
        let bob = TestFixtures::create_user(&mut conn, "Bob", "user");

        // Alice has three pending + one already-verified + one nullable
        // (authenticated) ticket. Bob has one pending. Only the two of
        // Alice's pending tickets the confirmation names flip: the third may
        // be a stranger's, filed under her address.
        let alice_pending_1 = insert_ticket_with_state(&mut conn, alice.uuid, Some("pending"));
        let alice_pending_2 = insert_ticket_with_state(&mut conn, alice.uuid, Some("pending"));
        let strangers = insert_ticket_with_state(&mut conn, alice.uuid, Some("pending"));
        let alice_verified = insert_ticket_with_state(&mut conn, alice.uuid, Some("verified"));
        let alice_null = insert_ticket_with_state(&mut conn, alice.uuid, None);
        let bob_pending = insert_ticket_with_state(&mut conn, bob.uuid, Some("pending"));

        let released = verify_pending_tickets_for_user(
            &mut conn,
            alice.uuid,
            &[alice_pending_1.id, alice_pending_2.id, bob_pending.id],
        )
        .expect("verify returns");

        let released_ids: Vec<i32> = released.iter().map(|t| t.id).collect();
        assert_eq!(released_ids.len(), 2);
        assert!(released_ids.contains(&alice_pending_1.id));
        assert!(released_ids.contains(&alice_pending_2.id));

        // Already-verified, null, and Bob's pending should be untouched.
        let mut fetch = |id| get_ticket_by_id(&mut conn, id).unwrap();
        assert_eq!(
            fetch(alice_verified.id).verification_state.as_deref(),
            Some("verified")
        );
        assert_eq!(fetch(alice_null.id).verification_state, None);
        for held in [bob_pending.id, strangers.id] {
            assert_eq!(fetch(held).verification_state.as_deref(), Some("pending"));
        }
    }

    #[test]
    fn verify_pending_noop_when_user_has_no_pending() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "NoPending", "user");
        let released = verify_pending_tickets_for_user(&mut conn, user.uuid, &[1, 2]).unwrap();
        assert!(released.is_empty());
    }

    // ---- Phase 3a: workspace isolation matrix ----
    //
    // Verifies the `tickets_workspace_isolation` RLS policy against
    // the GUC-driven session state. Every Phase 3c policy will reuse
    // the same template, but the matrix runs only here for now; once
    // 3c lands and 3f adds the per-table sweep, the shared isolation
    // harness can subsume this.

    use crate::sync::actor::ActorContext;
    use crate::sync::session::{with_actor_bypass_context, with_actor_context};

    /// Seed a second workspace + one ticket per workspace. Returns
    /// (ws1_ticket_id, ws2_ticket_id). Setup uses `bypass_context` so
    /// the seed crosses workspaces deliberately.
    fn seed_two_workspaces(conn: &mut DbConnection) -> (i32, i32) {
        let admin = ActorContext::system("rls.test");

        with_actor_bypass_context(conn, &admin, |c| {
            // Workspace 2 (workspace 1 already exists from the
            // bootstrap migration).
            diesel::sql_query(
                "INSERT INTO workspaces (id, slug, name) \
                 VALUES (2, 'other', 'Other Workspace')",
            )
            .execute(c)?;

            // Reset the workspaces sequence so subsequent inserts
            // don't collide with the explicit id=2. Postgres sequences
            // don't auto-advance on explicit inserts.
            diesel::sql_query("SELECT setval('workspaces_id_seq', 2, true)").execute(c)?;

            Ok::<(), diesel::result::Error>(())
        })
        .expect("seed workspace 2");

        let state = crate::repository::workflow_states::default_state(conn)
            .expect("default workflow state seeded");

        // Bootstrap workspace 1 ticket via the column default.
        let t1: Ticket = with_actor_context(conn, &admin.clone().with_workspace(1), |c| {
            let new = NewTicket {
                title: "ws1 ticket".into(),
                workflow_state_id: state.id,
                ..Default::default()
            };
            diesel::insert_into(tickets::table)
                .values(&new)
                .get_result::<Ticket>(c)
        })
        .expect("insert ws1 ticket");

        // Workspace 2 ticket needs an explicit workspace_id; raw SQL
        // because NewTicket doesn't carry workspace_id yet (the
        // column-default-from-GUC swap lands in 3c). Its workflow state
        // must be workspace 2's own, so it gets one first.
        let t2_id: i32 = with_actor_bypass_context(conn, &admin, |c| {
            #[derive(diesel::QueryableByName)]
            struct IdRow {
                #[diesel(sql_type = diesel::sql_types::Integer)]
                id: i32,
            }
            let ws2_state: IdRow = diesel::sql_query(
                "INSERT INTO workflow_states (workspace_id, name, category, color, position, is_default) \
                 VALUES (2, 'Backlog', 'backlog', 'gray', 0, true) RETURNING id",
            )
            .get_result(c)?;
            let row: IdRow = diesel::sql_query(
                "INSERT INTO tickets (title, workflow_state_id, priority, workspace_id) \
                 VALUES ('ws2 ticket', $1, 'medium', 2) RETURNING id",
            )
            .bind::<diesel::sql_types::Integer, _>(ws2_state.id)
            .get_result(c)?;
            Ok::<i32, diesel::result::Error>(row.id)
        })
        .expect("insert ws2 ticket");

        (t1.id, t2_id)
    }

    fn count_visible_tickets(conn: &mut DbConnection) -> i64 {
        tickets::table
            .count()
            .get_result::<i64>(conn)
            .expect("count tickets")
    }

    #[test]
    fn rls_workspace_1_sees_only_workspace_1_tickets() {
        let mut conn = setup_test_connection();
        let (t1, t2) = seed_two_workspaces(&mut conn);
        let actor = ActorContext::system("rls.test").with_workspace(1);

        let visible: Vec<i32> = with_actor_context(&mut conn, &actor, |c| {
            tickets::table.select(tickets::id).load::<i32>(c)
        })
        .expect("query tickets");

        assert!(visible.contains(&t1), "workspace 1 should see ws1 ticket");
        assert!(
            !visible.contains(&t2),
            "workspace 1 must NOT see ws2 ticket"
        );
    }

    #[test]
    fn rls_workspace_2_sees_only_workspace_2_tickets() {
        let mut conn = setup_test_connection();
        let (t1, t2) = seed_two_workspaces(&mut conn);
        let actor = ActorContext::system("rls.test").with_workspace(2);

        let visible: Vec<i32> = with_actor_context(&mut conn, &actor, |c| {
            tickets::table.select(tickets::id).load::<i32>(c)
        })
        .expect("query tickets");

        assert!(visible.contains(&t2), "workspace 2 should see ws2 ticket");
        assert!(
            !visible.contains(&t1),
            "workspace 2 must NOT see ws1 ticket"
        );
    }

    #[test]
    fn rls_unset_workspace_returns_no_rows() {
        let mut conn = setup_test_connection();
        let _ = seed_two_workspaces(&mut conn);
        // Explicitly clear the ambient workspace GUC: simulates the
        // production failure mode where neither the request middleware
        // nor a background-job operator pinned a workspace. Strict
        // policy returns zero rows rather than silently leaking.
        diesel::sql_query("SELECT set_config('app.workspace_id', '', false)")
            .execute(&mut conn)
            .expect("clear workspace GUC");
        let actor = ActorContext::system("rls.test");

        let count = with_actor_context(&mut conn, &actor, |c| {
            Ok::<i64, diesel::result::Error>(count_visible_tickets(c))
        })
        .expect("query tickets");

        assert_eq!(count, 0, "unset workspace must surface zero rows");
    }

    #[test]
    fn rls_bypass_context_sees_all_workspaces() {
        let mut conn = setup_test_connection();
        let (t1, t2) = seed_two_workspaces(&mut conn);
        let actor = ActorContext::system("rls.test");

        let visible: Vec<i32> = with_actor_bypass_context(&mut conn, &actor, |c| {
            tickets::table.select(tickets::id).load::<i32>(c)
        })
        .expect("query tickets");

        assert!(visible.contains(&t1));
        assert!(visible.contains(&t2));
    }

    #[test]
    fn rls_insert_with_mismatched_workspace_is_rejected() {
        let mut conn = setup_test_connection();
        let _ = seed_two_workspaces(&mut conn);
        let state = crate::repository::workflow_states::default_state(&mut conn)
            .expect("default workflow state seeded");
        let actor = ActorContext::system("rls.test").with_workspace(1);

        // While pinned to workspace 1, attempt to insert a row that
        // claims workspace 2. RLS WITH CHECK rejects as a policy
        // violation surfaced through Diesel as a generic db error.
        let result = with_actor_context(&mut conn, &actor, |c| {
            diesel::sql_query(
                "INSERT INTO tickets (title, workflow_state_id, priority, workspace_id) \
                 VALUES ('forbidden', $1, 'medium', 2)",
            )
            .bind::<diesel::sql_types::Integer, _>(state.id)
            .execute(c)
        });

        assert!(
            result.is_err(),
            "cross-workspace insert must fail the WITH CHECK"
        );
    }

    #[test]
    fn rls_update_cannot_reach_other_workspace_row() {
        let mut conn = setup_test_connection();
        let (_, t2) = seed_two_workspaces(&mut conn);
        let actor = ActorContext::system("rls.test").with_workspace(1);

        // A workspace 1 actor running UPDATE against a workspace 2
        // row sees the row filtered out by the USING clause, so the
        // UPDATE affects zero rows (silent no-op, by design of RLS).
        let affected = with_actor_context(&mut conn, &actor, |c| {
            diesel::update(tickets::table.filter(tickets::id.eq(t2)))
                .set(tickets::title.eq("tampered"))
                .execute(c)
        })
        .expect("update returns");

        assert_eq!(
            affected, 0,
            "workspace 1 actor must not be able to update workspace 2 rows"
        );

        // Verify the row wasn't touched (read via bypass).
        let admin = ActorContext::system("rls.test");
        let title: String = with_actor_bypass_context(&mut conn, &admin, |c| {
            tickets::table
                .filter(tickets::id.eq(t2))
                .select(tickets::title)
                .first::<String>(c)
        })
        .expect("read ws2 ticket via bypass");
        assert_eq!(title, "ws2 ticket");
    }

    // ---- Phase 3h.7: substrate-hardening regression tests ----
    //
    // Four cases the external review identified as missing from
    // the original 6-case matrix:
    //   1. stale-GUC-after-error — txn rollback must clear GUCs
    //      so a subsequent operation on the same conn doesn't
    //      inherit them.
    //   2. forgot-the-wrapper — a raw conn under nosdesk_app
    //      with no GUC set must see zero rows on every tenant
    //      table. Proves the strict-policy fail-closed
    //      guarantee in regression form.
    //   3. subquery-bypass attempt — `INSERT ... SELECT FROM ...`
    //      that tries to copy across workspaces must fail the
    //      WITH CHECK.
    //   4. bypass-context leak resistance — after a
    //      with_actor_bypass_context txn, the next
    //      with_actor_context call must NOT still see bypass /
    //      admin role. Proves the baseline-role-reset in
    //      set_actor works under savepoint nesting.

    #[test]
    fn rls_workspace_guc_clears_on_txn_rollback() {
        // The substrate uses txn-scoped set_config (the SET LOCAL
        // form). When the txn rolls back, the GUC must revert to
        // its pre-txn value. Without this guarantee, a panic
        // inside tc.run could leak the workspace context into the
        // next pool checkout.
        let mut conn = setup_test_connection();
        let actor = ActorContext::system("rls.test").with_workspace(2);

        // Run a closure that errors, forcing the savepoint to
        // roll back. with_actor_context inside this would have
        // set app.workspace_id = '2'; we want to confirm the
        // rollback reverts it.
        let _ = with_actor_context(&mut conn, &actor, |_c| {
            Err::<(), diesel::result::Error>(diesel::result::Error::RollbackTransaction)
        });

        // After rollback, the workspace GUC should be back at
        // the ambient '1' that setup_test_connection seeded.
        #[derive(diesel::QueryableByName)]
        struct GucReadback {
            #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Text>)]
            current_setting: Option<String>,
        }
        let row: GucReadback = diesel::sql_query(
            "SELECT current_setting('app.workspace_id', true) AS current_setting",
        )
        .get_result(&mut conn)
        .expect("read GUC");
        assert_eq!(
            row.current_setting.as_deref(),
            Some("1"),
            "workspace GUC must revert to ambient on txn rollback"
        );
    }

    #[test]
    fn rls_forgot_the_wrapper_returns_zero_rows() {
        // The contract: a code path that touches a tenant table
        // without going through TenantConn / with_actor_context
        // gets the strict policy's fail-closed empty result. This
        // is what guarantees that "forgot to wrap" surfaces as a
        // zero-row bug in staging rather than a silent cross-
        // tenant leak.
        let mut conn = setup_test_connection();
        let _ = seed_two_workspaces(&mut conn);

        // After seed_two_workspaces (which uses bypass internally
        // and leaves the role elevated to nosdesk_admin at the
        // outer-txn level), restore the production role baseline
        // and clear the ambient GUC. This is "fresh production
        // pool checkout": nosdesk_app + no workspace pinned.
        diesel::sql_query("SET LOCAL ROLE nosdesk_app")
            .execute(&mut conn)
            .expect("reset role");
        diesel::sql_query("SELECT set_config('app.workspace_id', '', false)")
            .execute(&mut conn)
            .expect("clear GUC");

        let count: i64 = tickets::table.count().get_result(&mut conn).expect("count");
        assert_eq!(
            count, 0,
            "no workspace GUC must surface zero rows; \
             if you weakened the policy to default-permit, this assert catches it"
        );
    }

    #[test]
    fn rls_insert_select_cross_workspace_is_rejected() {
        // Subquery bypass attempt: pinned to workspace 1, try
        // to INSERT a copy of a workspace 2 row by reading it
        // via SELECT inside the INSERT. The SELECT side returns
        // zero rows under the strict policy (USING clause), so
        // the INSERT inserts nothing — fail-closed. Even if the
        // SELECT side somehow leaked the workspace 2 row, the
        // WITH CHECK would reject the workspace_id = 2 insert
        // while pinned to 1. This is the belt-and-braces test.
        let mut conn = setup_test_connection();
        let (_, t2) = seed_two_workspaces(&mut conn);
        let actor = ActorContext::system("rls.test").with_workspace(1);

        let result = with_actor_context(&mut conn, &actor, |c| {
            // Try to copy the ws2 ticket as a new ws2 ticket
            // while pinned to ws1.
            diesel::sql_query(format!(
                "INSERT INTO tickets (title, workflow_state_id, priority, workspace_id) \
                 SELECT title, workflow_state_id, priority, 2 FROM tickets WHERE id = {}",
                t2
            ))
            .execute(c)
        });

        // The SELECT side filters to zero rows under workspace
        // 1's policy, so INSERT 0. That's fail-closed (no leak).
        // The result is Ok(0), not an error.
        let affected = result.expect("insert returns");
        assert_eq!(
            affected, 0,
            "subquery against another workspace's row must surface as zero-row insert"
        );

        // Also verify the policy rejects the explicit cross-
        // workspace INSERT (the same INSERT with VALUES rather
        // than SELECT): this case is the original 6-case
        // matrix's INSERT-rejection test in slightly different
        // form.
        let state =
            crate::repository::workflow_states::default_state(&mut conn).expect("default state");
        let direct_attempt = with_actor_context(&mut conn, &actor, |c| {
            diesel::sql_query(format!(
                "INSERT INTO tickets (title, workflow_state_id, priority, workspace_id) \
                 VALUES ('hop', {}, 'medium', 2)",
                state.id
            ))
            .execute(c)
        });
        assert!(
            direct_attempt.is_err(),
            "explicit cross-workspace INSERT must fail WITH CHECK"
        );
    }

    #[test]
    fn rls_bypass_does_not_leak_into_subsequent_actor_context() {
        // The bypass primitive elevates to nosdesk_admin via
        // SET LOCAL ROLE. Savepoint commit propagates SET LOCAL
        // to the outer txn (Postgres semantics), so without the
        // baseline-role reset in set_actor, a sequence of
        // (with_actor_bypass_context, with_actor_context) would
        // leave the second call still elevated, silently
        // bypassing RLS. Regression test for set_actor's
        // `SET LOCAL ROLE nosdesk_app` baseline.
        let mut conn = setup_test_connection();
        let (t1, t2) = seed_two_workspaces(&mut conn);

        // First, do a bypass — sees all rows.
        let admin = ActorContext::system("rls.test");
        let all_visible: Vec<i32> = with_actor_bypass_context(&mut conn, &admin, |c| {
            tickets::table.select(tickets::id).load::<i32>(c)
        })
        .expect("bypass query");
        assert!(all_visible.contains(&t1));
        assert!(all_visible.contains(&t2));

        // Now do a non-bypass call pinned to workspace 1. If
        // the bypass role leaked, this would see both tickets;
        // it must see only ws1.
        let actor = ActorContext::system("rls.test").with_workspace(1);
        let scoped_visible: Vec<i32> = with_actor_context(&mut conn, &actor, |c| {
            tickets::table.select(tickets::id).load::<i32>(c)
        })
        .expect("scoped query");
        assert!(scoped_visible.contains(&t1));
        assert!(
            !scoped_visible.contains(&t2),
            "bypass role must not leak into a subsequent scoped call; \
             set_actor's baseline reset is the defense"
        );
    }

    // ---- Phase 3i.2: UNIQUE-index workspace-composite guard ----
    //
    // Bytebase RLS footgun #8 (cross-tenant existence leak via
    // duplicate-key) is the threat. Phase 3h.8 caught named UNIQUE
    // constraints; this guard catches the rest by scanning
    // pg_indexes for UNIQUE indexes on tenant tables (tables with a
    // workspace_id column) where workspace_id is not part of the
    // indexed column list. Any hit is either a real leak, a Phase
    // 3i workspace-lifecycle blocker, or an intent-questionable
    // index that needs an explicit allowlist entry below.
    //
    // ALLOWLIST policy: add an entry only with a product decision
    // attached. The default is "make it composite." The allowlist
    // is small on purpose — each entry is a known cross-workspace
    // semantic that must be documented inline.
    #[test]
    fn no_unique_indexes_on_tenant_tables_omit_workspace_id() {
        let mut conn = setup_test_connection();

        // Pkeys + uuid-keyed unique indexes are intrinsically unique
        // by ID / by UUID-generation — no cross-tenant leak surface.
        // Composite-with-FK-to-tenant indexes are scoped through the
        // FK chain (e.g. channel_id, plugin_id, page_id all FK into
        // tenant tables). The intent-questionable allowlist below is
        // for indexes where the global UNIQUE shape is a deliberate
        // product decision documented elsewhere.
        let allowlist: &[&str] = &[
            // Real-world device serial numbers are globally unique by
            // manufacturer. Two tenants importing the same physical
            // device is a defensible global UNIQUE — flagged for
            // product decision but not a leak per se.
            "idx_asset_serial_unique",
            // APNs/FCM push tokens are assigned globally by Apple/Google and
            // identify one physical device. A token maps to exactly one device
            // row regardless of workspace (re-registration upserts on it), so
            // the UNIQUE is intentionally global, not per-workspace.
            "user_push_devices_token_key",
            // Session ids are random UUIDs minted once and looked up by id at
            // token validation, before any workspace is known; a session may
            // carry no workspace (account-proven) or the one it's bound to.
            "active_sessions_session_id_key",
            // P2 follow-up (per 3h.8 migration header): cross-workspace
            // notification prefs are a correctness question, not a
            // duplicate-key existence leak.
            "notification_preferences_user_uuid_notification_type_id_cha_key",
            // FK-chain-scoped composites: the indexed columns include
            // an FK to a tenant table, so cross-tenant collisions
            // can't happen through them.
            "cycles_one_active_per_project",
            "cycle_tickets_one_per_ticket",
            "documentation_page_embeddings_pkey",
            "documentation_page_tickets_pkey",
            "documentation_collection_pages_pkey",
            "documentation_collection_pages_page_id_key",
            "asset_audits_pkey",
            "channel_credentials_pkey",
            "channel_credentials_channel_id_credential_type_key",
            "channel_messages_pkey",
            "channel_messages_channel_id_external_id_direction_key",
            "category_group_visibility_pkey",
            "article_content_revisions_pkey",
            "article_content_revisions_article_content_id_revision_numbe_key",
            "device_groups_pkey",
            "documentation_revisions_pkey",
            "documentation_revisions_page_id_revision_number_key",
            "group_includes_pkey",
            "knowledge_gap_signals_pkey",
            "knowledge_gap_signals_gap_id_source_kind_source_ref_key",
            "linked_tickets_pkey",
            "outbound_emails_comment_id_key",
            "outbound_emails_message_id_key",
            "plugin_collection_schemas_plugin_id_collection_name_key",
            "plugin_data_plugin_id_data_type_key_key",
            "project_tickets_pkey",
            "ticket_devices_pkey",
            "ticket_tags_pkey",
            "ticket_watchers_pkey",
            // The inbound forwarding token is an opaque global capability: the
            // inbound webhook resolves it to a workspace cross-tenant (before
            // any workspace is known), so a global UNIQUE is the intended
            // design, not a leak. See repository/inbound_addresses.rs.
            "inbound_addresses_token_key",
            "user_groups_pkey",
            "user_ticket_views_user_uuid_ticket_id_key",
            "working_calendar_holidays_calendar_id_date_key",
            // FK-chain-scoped via page_id (serial PK on
            // documentation_pages, globally unique). A user
            // starring/subscribing-to the same page from two
            // workspaces is impossible because page_id itself is
            // globally unique.
            "documentation_starred_pages_user_uuid_page_id_key",
            "documentation_subscriptions_user_uuid_page_id_key",
            // Versioning child table keyed by (rule_id, version).
            // rule_id is a SERIAL PK on rules (globally unique across
            // the cluster, so it pins the workspace on its own) and
            // rule_versions.workspace_id is denormalised from the
            // parent purely for RLS, not identity. A composite
            // (workspace_id, rule_id, version) would be redundant.
            // Same shape as the documentation/article revision keys
            // above.
            "rule_versions_rule_id_version_key",
            // sync_actions.client_tx_id_idx is ON ONLY parent,
            // doesn't propagate to partitions. INSERTs route to
            // partitions, so the parent-only index doesn't
            // actively enforce. The intended idempotency check is
            // already cross-workspace by the client-supplied
            // tx_id semantic (client_tx_id is the caller's
            // dedup key; cross-workspace collisions are
            // structurally possible but operationally rare —
            // clients use UUIDs). Documented as Phase 3i
            // follow-up to make the index workspace-aware.
            "sync_actions_client_tx_id_idx",
        ];

        #[derive(diesel::QueryableByName, Debug)]
        struct LeakyIndex {
            #[diesel(sql_type = diesel::sql_types::Text)]
            tablename: String,
            #[diesel(sql_type = diesel::sql_types::Text)]
            indexname: String,
            #[diesel(sql_type = diesel::sql_types::Text)]
            indexdef: String,
        }

        // Find UNIQUE indexes on tenant tables (tables with
        // workspace_id) whose definition doesn't mention
        // workspace_id. Pkey + uuid-keyed indexes are
        // intrinsically unique; filter them out below.
        let candidates: Vec<LeakyIndex> = diesel::sql_query(
            "SELECT tablename, indexname, indexdef \
             FROM pg_indexes \
             WHERE schemaname = 'public' \
               AND tablename IN ( \
                 SELECT table_name FROM information_schema.columns \
                 WHERE column_name = 'workspace_id' AND table_schema = 'public' \
               ) \
               AND indexdef LIKE '%UNIQUE%' \
               AND indexdef NOT LIKE '%workspace_id%' \
               AND tablename NOT LIKE 'audit_log_%' \
               AND tablename NOT LIKE 'sync_actions_%' \
             ORDER BY tablename, indexname",
        )
        .load(&mut conn)
        .expect("query pg_indexes");

        let leaks: Vec<_> = candidates
            .into_iter()
            .filter(|row| {
                // Intrinsically unique by ID / UUID — no leak.
                !row.indexname.ends_with("_pkey")
                    && !row.indexname.ends_with("_uuid_key")
                    && !row.indexname.ends_with("_token_hash_key")
                    && !allowlist.contains(&row.indexname.as_str())
            })
            .collect();

        if !leaks.is_empty() {
            let mut msg = String::from(
                "UNIQUE indexes on tenant tables missing workspace_id (Bytebase footgun #8):\n",
            );
            for leak in &leaks {
                msg.push_str(&format!(
                    "  - {}.{}: {}\n",
                    leak.tablename, leak.indexname, leak.indexdef
                ));
            }
            msg.push_str(
                "\nFix: flip to composite (workspace_id, ...) in a migration, OR \
                 if globally-unique by intent, add to the allowlist in this test \
                 with a one-line product-decision comment.",
            );
            panic!("{}", msg);
        }
    }

    // ---- Phase 3i.7: substrate hardening regression tests ----

    #[test]
    fn nosdesk_app_grant_of_nosdesk_admin_has_inherit_option_false() {
        // The 3h.6 migration set the explicit INHERIT FALSE on the
        // GRANT nosdesk_admin TO nosdesk_app because Postgres 16+
        // tracks the inherit option on the membership row, not
        // just the role attribute. Without INHERIT FALSE on the
        // grant, nosdesk_app silently inherits BYPASSRLS via
        // membership and every RLS policy becomes optional. This
        // test reads the grant row directly so any future
        // migration that re-grants without INHERIT FALSE fails CI
        // before it ships.
        let mut conn = setup_test_connection();

        #[derive(diesel::QueryableByName)]
        struct InheritRow {
            #[diesel(sql_type = diesel::sql_types::Bool)]
            inherit_option: bool,
        }
        let row: InheritRow = diesel::sql_query(
            "SELECT m.inherit_option \
             FROM pg_auth_members m \
             JOIN pg_roles r ON r.oid = m.roleid \
             JOIN pg_roles g ON g.oid = m.member \
             WHERE r.rolname = 'nosdesk_admin' AND g.rolname = 'nosdesk_app'",
        )
        .get_result(&mut conn)
        .expect("nosdesk_app must be a member of nosdesk_admin");

        assert!(
            !row.inherit_option,
            "GRANT nosdesk_admin TO nosdesk_app must carry INHERIT FALSE; \
             without it, nosdesk_app picks up BYPASSRLS via membership and \
             every RLS policy becomes opt-in"
        );
    }

    #[test]
    fn audit_log_trigger_stamps_actor_uuid_from_guc() {
        // The substrate's audit_log_trigger reads the actor UUID
        // from app.actor_uuid (set by with_actor_context /
        // with_actor_bypass_context) and writes it into the
        // audit_log row. This is the only mechanism that ties an
        // INSERT/UPDATE/DELETE back to a specific user; if the
        // trigger ever stops reading the GUC, the audit trail
        // silently goes anonymous. Insert a ticket via
        // with_actor_context with a known user UUID, then read
        // audit_log via bypass and confirm the actor_uuid column
        // matches.
        let mut conn = setup_test_connection();
        let user_uuid = uuid::Uuid::now_v7();
        let state = crate::repository::workflow_states::default_state(&mut conn)
            .expect("default workflow state");

        let actor = ActorContext::user(user_uuid, None).with_workspace(1);
        let ticket = with_actor_context(&mut conn, &actor, |c| {
            let new = NewTicket {
                title: "audit trigger probe".into(),
                workflow_state_id: state.id,
                ..Default::default()
            };
            diesel::insert_into(tickets::table)
                .values(&new)
                .get_result::<Ticket>(c)
        })
        .expect("insert ticket under user actor");

        #[derive(diesel::QueryableByName)]
        struct AuditRow {
            #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Uuid>)]
            actor_uuid: Option<uuid::Uuid>,
        }
        let admin = ActorContext::system("rls.test");
        let row: AuditRow = with_actor_bypass_context(&mut conn, &admin, |c| {
            diesel::sql_query(
                "SELECT actor_uuid FROM audit_log \
                 WHERE table_name = 'tickets' AND op = 'I' AND pk_text = $1 \
                 ORDER BY occurred_at DESC LIMIT 1",
            )
            .bind::<diesel::sql_types::Text, _>(ticket.id.to_string())
            .get_result(c)
        })
        .expect("read audit_log row");

        assert_eq!(
            row.actor_uuid,
            Some(user_uuid),
            "audit_log trigger must stamp actor_uuid from the app.actor_uuid GUC"
        );
    }
}
