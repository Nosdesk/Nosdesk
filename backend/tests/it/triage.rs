//! Triage, end to end: an emailed request opens untriaged and pages the
//! workspace's owners and admins (not its agents, whoever opened it, nor
//! whoever sent it), each by their own notification preferences; and a ticket leaves triage the moment
//! someone on the team assigns it, moves it or marks it triaged, through the
//! one sync action that write records, while a requester's reply that
//! reopens it leaves it waiting.

#![allow(clippy::expect_used)]

use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use backend::db::DbConnection;
use backend::models::{TicketUpdate, WorkflowStateCategory};
use backend::services::notifications::deriver::{derive, resolve, Intent, SyncActionRow};
use backend::services::notifications::preferences::PreferenceService;
use backend::services::notifications::types::{
    NotificationChannel, NotificationFrequency, NotificationTypeCode,
};
use backend::sync::actor::ActorContext;
use backend::sync::session::{run_in_workspace, with_actor_context};

use crate::channel_backlog::{message, opened, years_ago, Inbox};
use crate::common;

const REF: &str = "test:triage";
const TYPE: NotificationTypeCode = NotificationTypeCode::TicketAwaitingTriage;

/// A staff member seated in the inbox's workspace with `role`.
fn staff(inbox: &Inbox, name: &str, role: &str) -> Uuid {
    let mut c = inbox._db.as_ref().expect("sandbox").conn();
    let user = common::insert_plain_user(&mut c, name);
    common::seat(&mut c, inbox.ws.workspace_id, user, role);
    user
}

/// The sync actions recorded for `ticket`, oldest first.
fn actions(inbox: &Inbox, ticket: i32) -> Vec<SyncActionRow> {
    use backend::schema::sync_actions as s;
    #[allow(clippy::type_complexity)]
    let rows: Vec<(
        i64,
        i32,
        String,
        serde_json::Value,
        Option<Uuid>,
        String,
        chrono::DateTime<Utc>,
    )> = run_in_workspace(&inbox.pool, REF, inbox.ws.workspace_id, |c| {
        s::table
            .filter(s::aggregate_id.eq(ticket.to_string()))
            .filter(s::event_type.like("ticket.%"))
            .order(s::sync_id.asc())
            .select((
                s::sync_id,
                s::workspace_id,
                s::event_type,
                s::data,
                s::actor_uuid,
                s::actor_kind,
                s::occurred_at,
            ))
            .load(c)
    })
    .expect("sync actions");
    rows.into_iter()
        .map(
            |(sync_id, workspace_id, event_type, data, actor_uuid, actor_kind, occurred_at)| {
                SyncActionRow {
                    sync_id,
                    workspace_id,
                    event_type,
                    data,
                    actor_uuid,
                    actor_kind,
                    occurred_at,
                }
            },
        )
        .collect()
}

fn created(inbox: &Inbox, ticket: i32) -> SyncActionRow {
    actions(inbox, ticket)
        .into_iter()
        .find(|r| r.event_type == "ticket.created")
        .expect("ticket.created")
}

fn enqueued(inbox: &Inbox, sync_id: i64) -> bool {
    use backend::schema::notification_outbox as o;
    let n: i64 = o::table
        .filter(o::sync_id.eq(sync_id))
        .count()
        .get_result(&mut inbox._db.as_ref().expect("sandbox").conn())
        .expect("outbox");
    n == 1
}

/// Who the row pages about a new request, as the outbox dispatcher resolves it.
fn paged(inbox: &Inbox, row: &SyncActionRow) -> Vec<Uuid> {
    let intents: Vec<Intent> = derive(row)
        .into_iter()
        .filter(|i| matches!(i, Intent::AwaitingTriage { .. }))
        .collect();
    let mut to: Vec<Uuid> = intents
        .into_iter()
        .flat_map(|intent| {
            run_in_workspace(&inbox.pool, REF, row.workspace_id, |c| {
                resolve(c, row, intent)
            })
            .expect("resolve")
        })
        .inspect(|p| assert_eq!(p.notification_type, TYPE))
        .map(|p| p.recipient_uuid)
        .collect();
    to.sort();
    to
}

fn triage_state(inbox: &Inbox, ticket: i32) -> Option<String> {
    inbox.ticket(ticket).triage_state
}

/// Write `update` to `ticket` as `actor` would, through the one write path.
fn update_as(inbox: &Inbox, actor: Uuid, ticket: i32, update: TicketUpdate) {
    let mut conn = inbox.pool.get().expect("conn");
    let ctx = ActorContext::user(actor, None).with_workspace(inbox.ws.workspace_id);
    with_actor_context(&mut conn, &ctx, |c: &mut DbConnection| {
        backend::repository::tickets::update_ticket_partial(c, ticket, update, None)
            .map_err(diesel::result::Error::from)
    })
    .expect("update");
}

fn state_in(inbox: &Inbox, category: WorkflowStateCategory) -> i32 {
    run_in_workspace(&inbox.pool, REF, inbox.ws.workspace_id, |c| {
        backend::repository::workflow_states::first_in_category(c, category).map(|s| s.id)
    })
    .expect("a state in the category")
}

#[actix_web::test]
async fn an_emailed_request_pages_each_owner_and_admin_by_their_own_preferences() {
    let inbox = Inbox::new();
    let ws = inbox.ws.workspace_id;
    let owner = staff(&inbox, "Owner", "owner");
    let admin = staff(&inbox, "Admin", "admin");
    staff(&inbox, "Agent", "agent");
    let no_email = staff(&inbox, "No email", "admin");
    let no_bell = staff(&inbox, "No bell", "admin");
    let removed = staff(&inbox, "Removed", "admin");
    diesel::update(
        backend::schema::workspace_members::table
            .filter(backend::schema::workspace_members::user_uuid.eq(removed)),
    )
    .set(backend::schema::workspace_members::removed_at.eq(Some(Utc::now())))
    .execute(&mut inbox._db.as_ref().expect("sandbox").conn())
    .expect("remove");

    let prefs = PreferenceService::new(inbox.pool.clone());
    prefs
        .set_preference(
            &no_email,
            &TYPE,
            NotificationChannel::Email,
            NotificationFrequency::Off,
        )
        .await
        .expect("email off");
    prefs
        .set_preference(
            &no_bell,
            &TYPE,
            NotificationChannel::InApp,
            NotificationFrequency::Off,
        )
        .await
        .expect("in-app off");

    let ticket = opened(
        inbox
            .receive(
                &message("Ada <ada@customer.example>", "Printer jammed", "triage-1"),
                Utc::now(),
            )
            .await,
    );
    assert_eq!(triage_state(&inbox, ticket).as_deref(), Some("untriaged"));
    assert_eq!(inbox.ticket(ticket).assignee_uuid, None);

    let row = created(&inbox, ticket);
    assert!(enqueued(&inbox, row.sync_id), "the new request is enqueued");
    let mut expected = vec![inbox.ws.admin_uuid, owner, admin, no_email, no_bell];
    expected.sort();
    assert_eq!(
        paged(&inbox, &row),
        expected,
        "the workspace's current owners and admins, not an agent, the requester, a plain member or someone removed"
    );

    let channels = |user: Uuid| {
        let prefs = &prefs;
        async move {
            let mut c = prefs
                .get_enabled_channels(&user, ws, &TYPE)
                .await
                .expect("channels");
            c.sort_by_key(|c| c.as_str());
            c
        }
    };
    use NotificationChannel::{Email, InApp};
    // No device is registered, so push has nowhere to go yet; it defaults on
    // (PUSH_DEFAULT_TYPES) once one is.
    assert_eq!(channels(admin).await, vec![Email, InApp], "the defaults");
    assert_eq!(channels(no_email).await, vec![InApp], "email turned off");
    assert_eq!(channels(no_bell).await, vec![Email], "in-app turned off");
}

#[actix_web::test]
async fn a_request_a_team_member_files_pages_the_other_admins() {
    let inbox = Inbox::new();
    let other_admin = staff(&inbox, "Other admin", "admin");
    staff(&inbox, "Agent", "agent");
    // A ticket an API token opened as the admin, for a requester.
    let mut conn = inbox.pool.get().expect("conn");
    let actor = ActorContext::user(inbox.ws.admin_uuid, None).with_workspace(inbox.ws.workspace_id);
    let ticket = with_actor_context(&mut conn, &actor, |c| {
        let open = backend::repository::workflow_states::default_state(c)?;
        backend::repository::tickets::create_ticket(
            c,
            backend::models::NewTicket {
                title: "VPN down".into(),
                workflow_state_id: open.id,
                requester_uuid: Some(inbox.ws.member_uuid),
                submitted_via: Some("api".into()),
                ..Default::default()
            },
        )
    })
    .expect("create");
    assert_eq!(ticket.triage_state.as_deref(), Some("untriaged"));
    assert_eq!(
        paged(&inbox, &created(&inbox, ticket.id)),
        vec![other_admin],
        "not the actor, nor an agent"
    );
}

#[actix_web::test]
async fn a_request_assigned_before_the_page_goes_out_pages_nobody() {
    let inbox = Inbox::new();
    let agent = staff(&inbox, "Agent", "agent");
    let ticket = opened(
        inbox
            .receive(
                &message("Ada <ada@customer.example>", "Laptop", "triage-2"),
                Utc::now(),
            )
            .await,
    );
    update_as(
        &inbox,
        inbox.ws.admin_uuid,
        ticket,
        TicketUpdate {
            assignee_uuid: Some(Some(agent)),
            ..Default::default()
        },
    );
    assert!(paged(&inbox, &created(&inbox, ticket)).is_empty());
}

#[actix_web::test]
async fn old_mail_a_newly_connected_inbox_brings_in_waits_untriaged_and_pages_nobody() {
    let inbox = Inbox::new();
    staff(&inbox, "Agent", "agent");
    let old = opened(
        inbox
            .receive(
                &message("Ada <ada@customer.example>", "Printer", "backlog-old"),
                years_ago(),
            )
            .await,
    );
    let stored = inbox.ticket(old);
    assert_eq!(stored.submitted_via.as_deref(), Some("email_backlog"));
    assert_eq!(stored.origin_channel_id, Some(inbox.channel.id));
    assert_eq!(stored.triage_state.as_deref(), Some("untriaged"));
    assert!(
        paged(&inbox, &created(&inbox, old)).is_empty(),
        "the mailbox's history pages nobody"
    );

    // New mail on the same inbox is a request and pages the admin, not the
    // agent.
    let new = opened(
        inbox
            .receive(
                &message("Bo <bo@customer.example>", "Laptop", "backlog-new"),
                Utc::now(),
            )
            .await,
    );
    assert_eq!(
        inbox.ticket(new).submitted_via.as_deref(),
        Some("email_imap")
    );
    assert_eq!(
        paged(&inbox, &created(&inbox, new)),
        vec![inbox.ws.admin_uuid]
    );
}

#[actix_web::test]
async fn a_request_flagged_as_suspected_spam_opens_untriaged_and_pages_nobody() {
    let inbox = Inbox::new();
    staff(&inbox, "Agent", "agent");
    let ticket = opened(
        inbox
            .receive_spam(
                &message("Win <prize@lottery.example>", "You won", "triage-spam"),
                Utc::now(),
            )
            .await,
    );
    let stored = inbox.ticket(ticket);
    assert!(stored.spam_suspected, "the flag rides onto the ticket");
    assert_eq!(stored.triage_state.as_deref(), Some("untriaged"));
    assert_eq!(stored.assignee_uuid, None);
    assert!(
        paged(&inbox, &created(&inbox, ticket)).is_empty(),
        "suspected spam waits in triage without paging anyone"
    );
}

#[actix_web::test]
async fn assigning_moving_or_marking_a_request_takes_it_out_of_triage_in_one_action() {
    let inbox = Inbox::new();
    let agent = staff(&inbox, "Agent", "agent");
    let active = state_in(&inbox, WorkflowStateCategory::Active);
    let receive = |id: &'static str| {
        let inbox = &inbox;
        async move {
            opened(
                inbox
                    .receive(
                        &message("Ada <ada@customer.example>", "Printer", id),
                        Utc::now(),
                    )
                    .await,
            )
        }
    };
    let changes = [
        TicketUpdate {
            assignee_uuid: Some(Some(agent)),
            ..Default::default()
        },
        TicketUpdate {
            workflow_state_id: Some(active),
            ..Default::default()
        },
        TicketUpdate {
            triage_state: Some(Some("triaged".into())),
            ..Default::default()
        },
    ];
    for (n, change) in changes.into_iter().enumerate() {
        let ticket = receive(["leave-1", "leave-2", "leave-3"][n]).await;
        let before = actions(&inbox, ticket).len();
        update_as(&inbox, agent, ticket, change);
        assert_eq!(
            triage_state(&inbox, ticket).as_deref(),
            Some("triaged"),
            "change {n}"
        );
        let after = actions(&inbox, ticket);
        assert_eq!(after.len(), before + 1, "one sync action for change {n}");
        let last = after.last().expect("the update's action");
        assert_eq!(
            last.data["triage_state"], "triaged",
            "change {n} carries the flag"
        );
    }
}

#[actix_web::test]
async fn a_requesters_reply_that_reopens_their_request_leaves_it_waiting() {
    let inbox = Inbox::new();
    let ticket = opened(
        inbox
            .receive(
                &message("Ada <ada@customer.example>", "Printer", "reopen-1"),
                Utc::now(),
            )
            .await,
    );
    let requester = inbox.ticket(ticket).requester_uuid.expect("a requester");
    let done = state_in(&inbox, WorkflowStateCategory::Done);
    // Their "it's fixed" closes it, as their rating would.
    update_as(
        &inbox,
        requester,
        ticket,
        TicketUpdate {
            workflow_state_id: Some(done),
            ..Default::default()
        },
    );
    assert_eq!(triage_state(&inbox, ticket).as_deref(), Some("untriaged"));
    // Their reply reopens it.
    let mut conn = inbox.pool.get().expect("conn");
    let actor = ActorContext::user(requester, None).with_workspace(inbox.ws.workspace_id);
    with_actor_context(&mut conn, &actor, |c| {
        backend::repository::comments::create_comment(
            c,
            backend::models::NewComment {
                content: "Still broken".into(),
                ticket_id: ticket,
                user_uuid: requester,
                ..Default::default()
            },
            None,
        )
    })
    .expect("reply");
    let reopened = inbox.ticket(ticket);
    assert_ne!(reopened.workflow_state_id, done, "the reply reopened it");
    assert_eq!(reopened.triage_state.as_deref(), Some("untriaged"));
}
