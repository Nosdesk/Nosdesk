//! Triage: whether a ticket waits for someone on the team to look at it, and
//! how it gets in and out. The client keeps the same definition in
//! `packages/core/src/sync/views/triage.ts` (the Triage view, the nav badge).
//!
//! A ticket waits for triage when it isn't done, cancelled or merged, isn't
//! held back while it waits for approval, and either its `triage_state` is
//! `untriaged`, or it sits in a `triage`-category state with no
//! `triage_state` at all (moved there by hand).
//!
//! In: a request opens untriaged ([`opening`]), and a move into a
//! `triage`-category state puts a ticket back. Out: staff assigning it,
//! moving it to another state, setting its request type, or marking it
//! triaged. All of it is decided in `update_ticket_partial`, against the row
//! it locked ([`on_update`]), so the change rides the update's one write and
//! one sync action.

use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{NewTicket, Ticket, TicketUpdate, WorkflowStateCategory};

pub const UNTRIAGED: &str = "untriaged";
pub const TRIAGED: &str = "triaged";

/// The `submitted_via` of a request someone sends in: the portal, the request
/// form and help widget, and an API token. A ticket from an inbound channel
/// carries `origin_channel_id` instead.
const REQUEST_SOURCES: [&str; 3] = [
    "portal",
    crate::models::SUBMITTED_VIA_GUEST,
    crate::models::SUBMITTED_VIA_API,
];

/// Whether a new ticket opens awaiting triage: a request sent in from outside
/// the team (or filed by someone who doesn't handle tickets, which
/// `NewTicket::as_filed_by` marks), with nobody assigned. The next occurrence
/// of a recurring ticket carries its series' source but isn't a new request.
pub fn opens_untriaged(new: &NewTicket) -> bool {
    if new.assignee_uuid.is_some() || new.recurrence_template_id.is_some() {
        return false;
    }
    new.triage_state.as_deref() == Some(UNTRIAGED)
        || new.origin_channel_id.is_some()
        || new
            .submitted_via
            .as_deref()
            .is_some_and(|via| REQUEST_SOURCES.contains(&via))
}

/// `new` as it is written: marked untriaged when it opens awaiting triage.
/// A state the caller set is kept.
pub fn opening(mut new: NewTicket) -> NewTicket {
    if new.triage_state.is_none() && opens_untriaged(&new) {
        new.triage_state = Some(UNTRIAGED.to_string());
    }
    new
}

/// The definition, for the server's own readers (the new-request
/// notification). `category` is the ticket's state's; `approvals_held` is the
/// workspace's "hold waiting requests back" setting.
pub fn is_awaiting(
    triage_state: Option<&str>,
    category: Option<WorkflowStateCategory>,
    approval_state: Option<&str>,
    approvals_held: bool,
) -> bool {
    let Some(category) = category else {
        return false;
    };
    if matches!(
        category,
        WorkflowStateCategory::Done
            | WorkflowStateCategory::Cancelled
            | WorkflowStateCategory::Merged
    ) {
        return false;
    }
    if approvals_held && approval_state == Some("pending") {
        return false;
    }
    triage_state == Some(UNTRIAGED)
        // INTERIM(backfill of triage_state with sync events): the legacy
        // branch, for tickets that sat in a triage state before 1.1.12 (and
        // ones staff open there). `on_update` marks every later move into a
        // triage state untriaged, so once those rows carry the mark this
        // branch goes, here and in the client's predicate. compat(app < 1.2.0)
        || (triage_state.is_none() && category == WorkflowStateCategory::Triage)
}

/// [`is_awaiting`] for a ticket as stored.
pub fn ticket_is_awaiting(conn: &mut DbConnection, ticket: &Ticket) -> QueryResult<bool> {
    let category = crate::repository::workflow_states::category_of(conn, ticket.workflow_state_id)?;
    Ok(is_awaiting(
        ticket.triage_state.as_deref(),
        category,
        ticket.approval_state.as_deref(),
        crate::repository::ticket_approvals::holds_waiting_requests(conn)?,
    ))
}

/// Whether a new request pages the team: it opened awaiting triage, nobody
/// is assigned, and it isn't held for its sender to confirm, old mail, or
/// suspected spam (which still waits in triage for someone to review).
/// Read from a `ticket.created` row's data.
pub fn pages_team(data: &serde_json::Value) -> bool {
    let str_at = |key: &str| data.get(key).and_then(serde_json::Value::as_str);
    str_at("triage_state") == Some(UNTRIAGED)
        && data
            .get("assignee_uuid")
            .is_none_or(serde_json::Value::is_null)
        && str_at("verification_state") != Some(crate::sync::groups::PENDING_VERIFICATION)
        && str_at("submitted_via") != Some(crate::models::EMAIL_BACKLOG)
        && data
            .get("spam_suspected")
            .and_then(serde_json::Value::as_bool)
            != Some(true)
}

/// Sets `update.triage_state` for what the update does to the ticket's place
/// in triage. `locked` is the row as `update_ticket_partial` locked it.
///
/// - An update that names `triage_state` (marking it triaged) keeps it.
/// - A move into a `triage`-category state puts the ticket in triage.
/// - An untriaged ticket leaves triage when it is assigned to someone (only
///   the team and the assignment rules can assign, whoever's request the
///   rules run in), or moved to another state or given another request type
///   by anyone but someone who doesn't handle tickets: a requester's reply
///   that reopens their request, or their rating that closes it, leaves it
///   waiting.
pub fn on_update(
    conn: &mut DbConnection,
    locked: &Ticket,
    update: &mut TicketUpdate,
) -> QueryResult<()> {
    if update.triage_state.is_some() {
        return Ok(());
    }
    let moved_to = update
        .workflow_state_id
        .filter(|state| *state != locked.workflow_state_id);
    if let Some(state) = moved_to {
        if crate::repository::workflow_states::category_of(conn, state)?
            == Some(WorkflowStateCategory::Triage)
        {
            if locked.triage_state.as_deref() != Some(UNTRIAGED) {
                update.triage_state = Some(Some(UNTRIAGED.to_string()));
            }
            return Ok(());
        }
    }
    if locked.triage_state.as_deref() != Some(UNTRIAGED) {
        return Ok(());
    }
    let assigned = matches!(update.assignee_uuid, Some(Some(a)) if locked.assignee_uuid != Some(a));
    let recategorised = update
        .category_id
        .is_some_and(|category| category != locked.category_id);
    if assigned
        || ((moved_to.is_some() || recategorised) && actor_triages(conn, locked.workspace_id)?)
    {
        update.triage_state = Some(Some(TRIAGED.to_string()));
    }
    Ok(())
}

/// Whether the connection's actor (`app.actor_kind`, `app.actor_uuid`) takes a
/// ticket out of triage: a person who handles tickets in `workspace_id`, or
/// the system (a rule, an automation). Someone who doesn't handle tickets
/// never does.
fn actor_triages(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<bool> {
    #[derive(diesel::QueryableByName)]
    struct Actor {
        #[diesel(sql_type = diesel::sql_types::Text)]
        kind: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        uuid: String,
    }
    let actor: Actor = diesel::sql_query(
        "SELECT COALESCE(current_setting('app.actor_kind', true), '') AS kind, \
                COALESCE(current_setting('app.actor_uuid', true), '') AS uuid",
    )
    .get_result(conn)?;
    match (actor.kind.as_str(), Uuid::parse_str(&actor.uuid)) {
        ("user", Ok(user)) => crate::repository::assignees::is_assignable(conn, workspace_id, user),
        _ => Ok(true),
    }
}

/// Who answers for the workspace's new requests: the roles a new request
/// pages. Agents see each one in Triage and pick it up from there, but
/// aren't told about every request that arrives.
pub const PAGED_ROLES: [&str; 2] = ["owner", "admin"];

/// The people a new request pages: the workspace's current owners and
/// admins ([`PAGED_ROLES`]), other than `actor`.
pub fn staff_to_page(
    conn: &mut DbConnection,
    workspace_id: i32,
    actor: Option<Uuid>,
) -> QueryResult<Vec<Uuid>> {
    use crate::schema::{users, workspace_members};
    let mut staff: Vec<Uuid> = workspace_members::table
        .inner_join(users::table.on(users::uuid.eq(workspace_members::user_uuid)))
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::removed_at.is_null())
        .filter(workspace_members::role.eq_any(PAGED_ROLES))
        .filter(users::deleted_at.is_null())
        .select(users::uuid)
        .load(conn)?;
    staff.retain(|u| Some(*u) != actor);
    staff.sort_unstable();
    staff.dedup();
    Ok(staff)
}

/// Who among `staff` (every owner and admin, from [`staff_to_page`] with no
/// actor) a new request pages: all of them but whoever opened it in the app
/// (`actor`) and whoever sent it in (`requester`), who need no telling.
/// Unless the requester is the workspace's only owner or admin and didn't
/// open it themselves: a request never pages nobody because the one person
/// who answers for it sent it. In a workspace of one, the owner's own test
/// email to their address still tells them it arrived, as a customer's
/// would.
pub fn pages_among(
    mut staff: Vec<Uuid>,
    actor: Option<Uuid>,
    requester: Option<Uuid>,
) -> Vec<Uuid> {
    let sole_sender = requester.is_some_and(|r| staff == [r]);
    if !(sole_sender && actor != requester) {
        staff.retain(|u| Some(*u) != actor && Some(*u) != requester);
    }
    staff
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use WorkflowStateCategory as Cat;

    #[test]
    fn a_request_pages_everyone_but_its_requester_unless_nobody_else_is_there() {
        // `agent` here stands for a second owner or admin: agents are never
        // in `staff` (`staff_to_page`).
        let (owner, agent) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let guest = Some(Uuid::from_u128(9));
        assert_eq!(
            pages_among(vec![owner, agent], None, Some(owner)),
            vec![agent]
        );
        assert_eq!(
            pages_among(vec![owner, agent], None, None),
            vec![owner, agent]
        );
        assert_eq!(pages_among(vec![owner], None, guest), vec![owner]);
        // The one owner or admin sent it: they are still told.
        assert_eq!(pages_among(vec![owner], None, Some(owner)), vec![owner]);
        // Whoever opened it in the app is never told, nor is the sender
        // when someone else is there: an agent releasing the owner's held
        // mail pages nobody.
        assert!(pages_among(vec![owner], Some(owner), Some(owner)).is_empty());
        assert!(pages_among(vec![owner], Some(owner), guest).is_empty());
        assert!(pages_among(vec![owner, agent], Some(agent), Some(owner)).is_empty());
        assert!(pages_among(Vec::new(), None, Some(owner)).is_empty());
    }

    #[test]
    fn a_request_opens_untriaged() {
        let request = |via: &str| NewTicket {
            submitted_via: Some(via.into()),
            ..Default::default()
        };
        for via in ["portal", "guest", "api"] {
            assert_eq!(
                opening(request(via)).triage_state.as_deref(),
                Some(UNTRIAGED),
                "{via}"
            );
        }
        let mailed = NewTicket {
            submitted_via: Some("email_imap".into()),
            origin_channel_id: Some(3),
            ..Default::default()
        };
        assert_eq!(opening(mailed).triage_state.as_deref(), Some(UNTRIAGED));
    }

    #[test]
    fn a_ticket_the_team_makes_or_assigns_opens_out_of_triage() {
        let staff_made = NewTicket::default();
        assert_eq!(opening(staff_made).triage_state, None);
        let assigned = NewTicket {
            submitted_via: Some("api".into()),
            assignee_uuid: Some(Uuid::from_u128(1)),
            ..Default::default()
        };
        assert_eq!(opening(assigned).triage_state, None);
        let occurrence = NewTicket {
            submitted_via: Some("portal".into()),
            recurrence_template_id: Some(9),
            ..Default::default()
        };
        assert_eq!(opening(occurrence).triage_state, None);
        for via in ["csv_import", "import", "web"] {
            let imported = NewTicket {
                submitted_via: Some(via.into()),
                ..Default::default()
            };
            assert_eq!(opening(imported).triage_state, None, "{via}");
        }
        let kept = NewTicket {
            submitted_via: Some("portal".into()),
            triage_state: Some(TRIAGED.into()),
            ..Default::default()
        };
        assert_eq!(opening(kept).triage_state.as_deref(), Some(TRIAGED));
    }

    /// The shared case table, which the client's suite reads too
    /// (`frontend/src/utils/__tests__/awaitingTriage.spec.ts`).
    #[test]
    fn the_definition_gives_the_shared_verdicts() {
        #[derive(serde::Deserialize)]
        struct Case {
            category: Cat,
            triage_state: Option<String>,
            approval_state: Option<String>,
            awaiting: bool,
            held: bool,
        }
        #[derive(serde::Deserialize)]
        struct Table {
            cases: Vec<Case>,
        }
        let table: Table =
            serde_json::from_str(include_str!("../../tests/fixtures/awaiting_triage.json"))
                .expect("awaiting_triage.json");
        assert!(!table.cases.is_empty());
        for c in table.cases {
            let row = format!(
                "{:?} / {:?} / {:?}",
                c.category, c.triage_state, c.approval_state
            );
            let verdict = |held| {
                is_awaiting(
                    c.triage_state.as_deref(),
                    Some(c.category),
                    c.approval_state.as_deref(),
                    held,
                )
            };
            assert_eq!(verdict(false), c.awaiting, "{row}");
            assert_eq!(verdict(true), c.held, "{row} held");
        }
        assert!(!is_awaiting(Some(UNTRIAGED), None, None, false));
    }

    #[test]
    fn only_a_new_unassigned_confirmed_request_pages_the_team() {
        let row = |extra: serde_json::Value| {
            let mut data = json!({ "triage_state": "untriaged", "assignee_uuid": null });
            data.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            pages_team(&data)
        };
        assert!(row(json!({})));
        assert!(row(
            json!({ "verification_state": "verified", "submitted_via": "guest" })
        ));
        assert!(!row(json!({ "triage_state": null })));
        assert!(!row(json!({ "triage_state": "triaged" })));
        assert!(!row(
            json!({ "assignee_uuid": Uuid::from_u128(1).to_string() })
        ));
        assert!(!row(json!({ "verification_state": "pending" })));
        assert!(!row(json!({ "submitted_via": "email_backlog" })));
        assert!(row(json!({ "spam_suspected": false })));
        assert!(!row(json!({ "spam_suspected": true })));
    }

    mod on_update {
        use super::*;
        use crate::models::TicketUpdate;
        use crate::repository::workflow_states::first_in_category;
        use crate::test_helpers::{setup_test_connection, TestFixtures};

        fn untriaged(conn: &mut DbConnection) -> Ticket {
            let t = TestFixtures::create_ticket(conn, "Printer", None, None);
            diesel::update(crate::schema::tickets::table.find(t.id))
                .set(crate::schema::tickets::triage_state.eq(Some(UNTRIAGED)))
                .get_result(conn)
                .expect("mark untriaged")
        }

        fn save(conn: &mut DbConnection, t: &Ticket, update: TicketUpdate) -> Option<String> {
            crate::repository::tickets::update_ticket_partial(conn, t.id, update, None)
                .expect("save")
                .triage_state
        }

        fn as_requester(conn: &mut DbConnection) {
            let requester = TestFixtures::create_user(conn, "triage_requester", "user");
            diesel::sql_query(
                "SELECT set_config('app.actor_kind', 'user', true), \
                        set_config('app.actor_uuid', $1, true)",
            )
            .bind::<diesel::sql_types::Text, _>(requester.uuid.to_string())
            .execute(conn)
            .expect("actor");
        }

        #[test]
        fn a_new_request_type_takes_it_out_of_triage() {
            let mut conn = setup_test_connection();
            let t = untriaged(&mut conn);
            let category = TestFixtures::create_category(&mut conn, "Hardware");
            let update = TicketUpdate {
                category_id: Some(Some(category.id)),
                ..Default::default()
            };
            assert_eq!(save(&mut conn, &t, update).as_deref(), Some(TRIAGED));
        }

        #[test]
        fn a_move_into_a_triage_state_puts_it_back() {
            let mut conn = setup_test_connection();
            let t = TestFixtures::create_ticket(&mut conn, "Laptop", None, None);
            let triage = first_in_category(&mut conn, Cat::Triage).expect("a triage state");
            assert_ne!(
                triage.id, t.workflow_state_id,
                "the default state isn't a triage one"
            );
            let update = TicketUpdate {
                workflow_state_id: Some(triage.id),
                ..Default::default()
            };
            assert_eq!(save(&mut conn, &t, update).as_deref(), Some(UNTRIAGED));
        }

        #[test]
        fn an_assignment_in_a_requesters_request_still_triages_it() {
            // On 1.1.x the assignment rules run inside the request that
            // filed the ticket, as its requester.
            let mut conn = setup_test_connection();
            let agent = TestFixtures::create_user(&mut conn, "triage_agent", "technician");
            let t = untriaged(&mut conn);
            as_requester(&mut conn);
            let update = TicketUpdate {
                assignee_uuid: Some(Some(agent.uuid)),
                ..Default::default()
            };
            assert_eq!(save(&mut conn, &t, update).as_deref(), Some(TRIAGED));
        }

        #[test]
        fn a_requesters_state_change_leaves_it_waiting() {
            let mut conn = setup_test_connection();
            let t = untriaged(&mut conn);
            let done = first_in_category(&mut conn, Cat::Done).expect("a done state");
            as_requester(&mut conn);
            let update = TicketUpdate {
                workflow_state_id: Some(done.id),
                ..Default::default()
            };
            assert_eq!(save(&mut conn, &t, update).as_deref(), Some(UNTRIAGED));
        }

        #[test]
        fn a_resent_assignee_or_state_changes_nothing() {
            let mut conn = setup_test_connection();
            let agent = TestFixtures::create_user(&mut conn, "triage_agent2", "technician");
            let t = untriaged(&mut conn);
            let t: Ticket = diesel::update(crate::schema::tickets::table.find(t.id))
                .set(crate::schema::tickets::assignee_uuid.eq(Some(agent.uuid)))
                .get_result(&mut conn)
                .expect("assign by hand");
            let same = TicketUpdate {
                priority: Some(t.priority),
                assignee_uuid: Some(Some(agent.uuid)),
                workflow_state_id: Some(t.workflow_state_id),
                ..Default::default()
            };
            assert_eq!(save(&mut conn, &t, same).as_deref(), Some(UNTRIAGED));
        }
    }
}
