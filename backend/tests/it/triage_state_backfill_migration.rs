//! The triage backfill (`2026-11-29-000000_triage_state_backfill`) marks
//! triaged every untriaged ticket someone has handled: assigned, out of its
//! workspace's default state, or finished. An unassigned ticket still in the
//! default state, and one in a triage-category state, stay untriaged. Run
//! again, it changes nothing.

use diesel::connection::SimpleConnection;
use diesel::sql_types::{Integer, Nullable, Text, Uuid as SqlUuid};
use diesel::{QueryableByName, RunQueryDsl};
use uuid::Uuid;

use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

use crate::common;

const UP: &str = include_str!("../../migrations/2026-11-29-000000_triage_state_backfill/up.sql");

#[derive(QueryableByName)]
struct Id {
    #[diesel(sql_type = Integer)]
    id: i32,
}

#[derive(QueryableByName)]
struct Triage {
    #[diesel(sql_type = Nullable<Text>)]
    triage_state: Option<String>,
}

/// The first state of `category` in `workspace`.
fn state(conn: &mut common::TestPooledConn, workspace: i32, category: &str) -> i32 {
    diesel::sql_query(
        "SELECT id FROM workflow_states WHERE workspace_id = $1 \
         AND category::text = $2 ORDER BY position LIMIT 1",
    )
    .bind::<Integer, _>(workspace)
    .bind::<Text, _>(category)
    .get_result::<Id>(conn)
    .unwrap_or_else(|e| panic!("no {category} state in workspace {workspace}: {e}"))
    .id
}

/// The default state of `workspace`.
fn default_state(conn: &mut common::TestPooledConn, workspace: i32) -> i32 {
    diesel::sql_query("SELECT id FROM workflow_states WHERE workspace_id = $1 AND is_default")
        .bind::<Integer, _>(workspace)
        .get_result::<Id>(conn)
        .expect("a default state")
        .id
}

/// A ticket in `workspace` as the pipeline opened it, then moved or assigned.
fn ticket(
    conn: &mut common::TestPooledConn,
    seed: &common::WorkspaceSeed,
    state: i32,
    assignee: Option<Uuid>,
    triage: Option<&str>,
) -> i32 {
    let actor = ActorContext::user(seed.admin_uuid, None).with_workspace(seed.workspace_id);
    with_actor_context::<_, diesel::result::Error>(conn, &actor, |c| {
        diesel::sql_query(
            "INSERT INTO tickets (title, workflow_state_id, assignee_uuid, triage_state) \
             VALUES ('Leaking tap', $1, $2, $3) RETURNING id",
        )
        .bind::<Integer, _>(state)
        .bind::<Nullable<SqlUuid>, _>(assignee)
        .bind::<Nullable<Text>, _>(triage)
        .get_result::<Id>(c)
        .map(|r| r.id)
    })
    .expect("insert ticket")
}

fn triage_of(conn: &mut common::TestPooledConn, ticket: i32) -> Option<String> {
    diesel::sql_query("SELECT triage_state FROM tickets WHERE id = $1")
        .bind::<Integer, _>(ticket)
        .get_result::<Triage>(conn)
        .expect("read ticket")
        .triage_state
}

#[test]
fn handled_tickets_are_marked_triaged_and_unhandled_ones_still_wait() {
    let db = common::TestDb::new();
    let mut conn = db.conn();
    let seeded = common::seed_two_workspaces(&mut conn);
    let (a, b) = (&seeded.a, &seeded.b);
    let staff = Some(a.admin_uuid);

    let default = default_state(&mut conn, a.workspace_id);
    let active = state(&mut conn, a.workspace_id, "active");
    let done = state(&mut conn, a.workspace_id, "done");
    let triage = state(&mut conn, a.workspace_id, "triage");

    let waiting = ticket(&mut conn, a, default, None, Some("untriaged"));
    let assigned = ticket(&mut conn, a, default, staff, Some("untriaged"));
    let moved = ticket(&mut conn, a, active, None, Some("untriaged"));
    let finished = ticket(&mut conn, a, done, None, Some("untriaged"));
    let in_triage = ticket(&mut conn, a, triage, staff, Some("untriaged"));
    let never_marked = ticket(&mut conn, a, active, None, None);

    // Workspace b moves its default from Backlog to In Progress, so its
    // default is its own: a ticket left in Backlog has moved off it, and one
    // in In Progress still waits.
    let b_backlog = default_state(&mut conn, b.workspace_id);
    let b_off_default = ticket(&mut conn, b, b_backlog, None, Some("untriaged"));
    let b_active = state(&mut conn, b.workspace_id, "active");
    let actor = ActorContext::user(b.admin_uuid, None).with_workspace(b.workspace_id);
    with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
        diesel::sql_query(
            "UPDATE workflow_states SET is_default = (id = $2) WHERE workspace_id = $1",
        )
        .bind::<Integer, _>(b.workspace_id)
        .bind::<Integer, _>(b_active)
        .execute(c)
    })
    .expect("move b's default");
    let b_default = ticket(&mut conn, b, b_active, None, Some("untriaged"));

    conn.batch_execute(UP).expect("run the backfill");

    let untriaged = Some("untriaged".to_string());
    let triaged = Some("triaged".to_string());
    assert_eq!(
        triage_of(&mut conn, waiting),
        untriaged,
        "unhandled: still waits"
    );
    assert_eq!(triage_of(&mut conn, assigned), triaged, "assigned");
    assert_eq!(
        triage_of(&mut conn, moved),
        triaged,
        "out of the default state"
    );
    assert_eq!(triage_of(&mut conn, finished), triaged, "done");
    assert_eq!(
        triage_of(&mut conn, in_triage),
        untriaged,
        "a triage-category state still waits, as the Triage view listed it"
    );
    assert_eq!(
        triage_of(&mut conn, never_marked),
        None,
        "only untriaged rows move"
    );
    assert_eq!(
        triage_of(&mut conn, b_off_default),
        triaged,
        "no longer in b's default state"
    );
    assert_eq!(
        triage_of(&mut conn, b_default),
        untriaged,
        "in b's own default state"
    );

    // Run again: nothing moves.
    conn.batch_execute(UP).expect("run the backfill again");
    assert_eq!(triage_of(&mut conn, waiting), untriaged);
    assert_eq!(triage_of(&mut conn, b_default), untriaged);
}
