//! SLA on and off (F2, decision 16).
//!
//! - A new workspace starts with SLA off, its Default policy kept ready, and
//!   seeding an existing workspace again never turns its SLA off. A new
//!   install's first workspace starts off too.
//! - With SLA off the engine times nothing: no targets, no pill, nothing in
//!   the SLA counts, and a policy edit restamps nothing. The admin's
//!   per-policy counts still answer.
//! - The breach sweep skips a workspace with SLA off, even when its stale
//!   targets are the oldest in the scan, and stamps a breach only when the
//!   timer, computed now, is past its target.
//! - Switching SLA on or off writes no ticket, however many there are: the
//!   workspace records when SLA came back on and its data fence moves. A
//!   ticket created before then is untimed, whether it was open or reopened
//!   later, until someone turns its SLA on, which times it from then with its
//!   old pause and breaches gone, under either clock. New tickets are timed.
//! - The untouched-Default prompt shows only while SLA is on and the Default
//!   policy is exactly as seeded.

use std::collections::HashMap;
use std::sync::Arc;

use actix_web::http::{Method, StatusCode};
use chrono::NaiveDateTime;
use diesel::prelude::*;
use diesel::sql_types::BigInt;
use serde_json::Value;
use tokio::sync::RwLock;

use backend::db::DbConnection;
use backend::models::{Feature, FeatureState, NewTicket};
use backend::repository::workspace_features as features;
use backend::services::notifications::NotificationService;
use backend::sync::actor::{ActorContext, BOOTSTRAP_WORKSPACE_ID};
use backend::sync::session::{run_in_workspace, with_actor_context};

use crate::common;
use crate::workspace_features::{bootstrap_meta, call_json, in_ws, seed, set, Fixture};

/// The current time at Postgres's microsecond precision, so a timestamp a test
/// writes compares equal to the one it reads back on platforms whose clock
/// carries nanoseconds.
fn now_us() -> chrono::NaiveDateTime {
    use chrono::SubsecRound;
    chrono::Utc::now().naive_utc().trunc_subsecs(6)
}

const REF: &str = "test:sla_off";

/// A ticket made the way the app makes one, in the state named.
fn ticket_in(f: &Fixture, state: &str, title: &str) -> i32 {
    in_ws(f, |c| {
        use backend::schema::workflow_states;
        let state_id: i32 = workflow_states::table
            .filter(workflow_states::name.eq(state))
            .select(workflow_states::id)
            .first(c)?;
        backend::repository::tickets::create_ticket(
            c,
            NewTicket {
                title: title.to_string(),
                workflow_state_id: state_id,
                ..Default::default()
            },
        )
        .map(|t| t.id)
    })
}

#[derive(Debug, Queryable, PartialEq)]
struct SlaRow {
    sla_override: String,
    response_target: Option<NaiveDateTime>,
    resolution_target: Option<NaiveDateTime>,
    response_breached: Option<NaiveDateTime>,
    resolution_breached: Option<NaiveDateTime>,
    updated_at: NaiveDateTime,
}

fn sla_row(conn: &mut DbConnection, workspace_id: i32, id: i32) -> SlaRow {
    use backend::schema::tickets;
    run_ws(conn, workspace_id, |c| {
        tickets::table
            .find(id)
            .select((
                tickets::sla_override,
                tickets::sla_response_target_at,
                tickets::sla_resolution_target_at,
                tickets::sla_response_breached_at,
                tickets::sla_resolution_breached_at,
                tickets::updated_at,
            ))
            .first(c)
    })
}

fn run_ws<T>(
    conn: &mut DbConnection,
    workspace_id: i32,
    op: impl FnOnce(&mut DbConnection) -> QueryResult<T>,
) -> T {
    let actor = ActorContext::system(REF).with_workspace(workspace_id);
    with_actor_context::<_, diesel::result::Error>(conn, &actor, op).expect("in the workspace")
}

/// A ticket, a month old and being worked on, whose response target, stored
/// on the row, passed `hours_ago`: overdue by the policy as well as by its
/// stored target.
fn overdue_ticket(conn: &mut DbConnection, workspace_id: i32, hours_ago: i64) -> i32 {
    use backend::schema::{tickets, workflow_states};
    run_ws(conn, workspace_id, |c| {
        let state: i32 = workflow_states::table
            .filter(workflow_states::name.eq("In Progress"))
            .select(workflow_states::id)
            .first(c)?;
        let past = now_us() - chrono::Duration::hours(hours_ago);
        let id: i32 = diesel::insert_into(tickets::table)
            .values(&NewTicket {
                title: format!("Overdue {hours_ago}h"),
                workflow_state_id: state,
                ..Default::default()
            })
            .returning(tickets::id)
            .get_result(c)?;
        diesel::update(tickets::table.find(id))
            .set((
                tickets::created_at.eq(now_us() - chrono::Duration::days(30)),
                tickets::sla_response_target_at.eq(Some(past)),
            ))
            .execute(c)?;
        Ok(id)
    })
}

fn sla_state(f: &Fixture) -> FeatureState {
    in_ws(f, |c| features::state(c, f.ws.workspace_id, Feature::Sla))
}

/// The newest sync id in the workspace's feed.
fn newest_sync_id(f: &Fixture) -> i64 {
    use backend::schema::sync_actions;
    in_ws(f, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .unwrap_or(0)
}

/// The workspace's events after `after`: (event type, ticket id, data).
fn events_after(f: &Fixture, after: i64) -> Vec<(String, String, Value)> {
    use backend::schema::sync_actions;
    in_ws(f, |c| {
        sync_actions::table
            .filter(sync_actions::sync_id.gt(after))
            .order(sync_actions::sync_id.asc())
            .select((
                sync_actions::event_type,
                sync_actions::aggregate_id,
                sync_actions::data,
            ))
            .load::<(String, String, Value)>(c)
    })
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn count(conn: &mut DbConnection, sql: &str, bind: i64) -> i64 {
    diesel::sql_query(sql)
        .bind::<BigInt, _>(bind)
        .get_result::<Count>(conn)
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
        .n
}

fn notifications_service(pool: &common::TestPool) -> Arc<NotificationService> {
    Arc::new(NotificationService::new(
        pool.clone(),
        Arc::new(RwLock::new(HashMap::new())),
    ))
}

#[actix_web::test]
async fn a_new_workspace_starts_with_sla_off_and_its_default_policy_ready() {
    let db = common::TestDb::new();
    let f = seed(&db);
    assert_eq!(sla_state(&f), FeatureState::Off, "seeded off");
    let policies: i64 = in_ws(&f, |c| {
        backend::schema::sla_policies::table.count().get_result(c)
    });
    assert_eq!(policies, 1, "the Default policy is kept ready");
    let meta = bootstrap_meta(&f, f.ws.admin_uuid).await;
    assert_eq!(meta["sla_enabled"], false, "{meta}");
    assert_eq!(meta["features"]["sla"], "off");

    // Seeding again (the demo seed, an import's reset of a used workspace)
    // never turns a workspace's SLA off.
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);
    in_ws(&f, |c| {
        backend::services::seed::seed_workspace_defaults(c, None)
    });
    assert_eq!(sla_state(&f), FeatureState::Shown);
}

#[actix_web::test]
async fn a_new_install_starts_its_first_workspace_with_sla_off() {
    use backend::services::admin_setup::{create_initial_admin, InitialAdminInput};
    let db = common::TestDb::new();
    let pool = db.pool_with_size(2);
    create_initial_admin(
        &mut pool.get().expect("conn"),
        InitialAdminInput {
            name: "Ada Admin",
            email: "ada@example.com",
            password_hash: "$2b$12$abcdefghijklmnopqrstuuv0123456789abcdefghijklmnopqrstu",
            regional: None,
        },
    )
    .expect("create the first administrator");
    let state = run_in_workspace(&pool, REF, BOOTSTRAP_WORKSPACE_ID, |c| {
        features::state(c, BOOTSTRAP_WORKSPACE_ID, Feature::Sla)
    })
    .expect("state");
    assert_eq!(state, FeatureState::Off);
}

#[actix_web::test]
async fn with_sla_off_the_engine_times_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);
    assert_eq!(sla_state(&f), FeatureState::Off);
    let ws = f.ws.workspace_id;

    let ticket = ticket_in(&f, "In Progress", "Printer offline");
    let row = sla_row(&mut f.pool.get().expect("conn"), ws, ticket);
    assert_eq!(row.sla_override, "auto", "no client shows SLA removed");
    assert_eq!((row.response_target, row.resolution_target), (None, None));

    let pill = in_ws(&f, |c| {
        let t = backend::repository::tickets::get_ticket_by_id(c, ticket)?;
        Ok(backend::services::sla::pill_json_for_ticket(c, &t))
    });
    assert_eq!(pill, Value::Null);
    assert_eq!(
        in_ws(&f, |c| backend::services::sla::restamp_open_tickets(c, ws)),
        0,
        "a policy edit times nothing"
    );

    // The bootstrap row carries no pill, and the SLA counts are empty.
    let uri = format!(
        "/api/sync/bootstrap?groups=workspace:{ws},user:{}&schema=test",
        f.ws.admin_uuid
    );
    let (status, body) =
        crate::workspace_features::call(&f, f.ws.admin_uuid, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    let row = body
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|l| l["__model__"] == "ticket" && l["id"] == ticket)
        .expect("the ticket's row");
    assert_eq!(row["sla"], Value::Null, "{row}");
    let (status, summary) = call_json(
        &f,
        f.ws.admin_uuid,
        Method::GET,
        "/api/sla/workspace-summary",
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "an older app's widget still gets an answer"
    );
    assert_eq!(summary["total"], 0, "{summary}");
    assert_eq!(summary["matched"], 0, "{summary}");

    // The admin's per-policy counts still answer, so policies can be set up
    // before SLA is turned on.
    let (status, matches) = call_json(
        &f,
        f.ws.admin_uuid,
        Method::GET,
        "/api/admin/sla/policies/matches",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{matches}");
    let matched: i64 = matches
        .as_object()
        .expect("counts by policy")
        .values()
        .filter_map(|c| c["matched"].as_i64())
        .sum();
    assert!(matched >= 1, "the open ticket is covered: {matches}");
}

#[actix_web::test]
async fn the_breach_sweep_skips_a_workspace_with_sla_off() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let both = common::seed_two_workspaces(&mut conn);
    let (off, on) = (both.a.workspace_id, both.b.workspace_id);
    common::sla_on(&mut conn, on);
    // More stale targets than one sweep scans, all older than the live one:
    // left in the scan they would crowd it out.
    let stale: Vec<i32> = (0..101)
        .map(|_| overdue_ticket(&mut conn, off, 5))
        .collect();
    let live = overdue_ticket(&mut conn, on, 1);
    drop(conn);

    backend::services::scheduled_jobs::detect_sla_breaches(
        pool.clone(),
        notifications_service(&pool),
    )
    .await
    .expect("sweep");

    let mut conn = pool.get().expect("conn");
    assert!(
        sla_row(&mut conn, on, live).response_breached.is_some(),
        "the workspace with SLA on is swept"
    );
    for id in stale {
        assert_eq!(
            sla_row(&mut conn, off, id).response_breached,
            None,
            "ticket {id}"
        );
    }
    let told = run_ws(&mut conn, off, |c| {
        use backend::schema::{notification_types, notifications};
        notifications::table
            .inner_join(notification_types::table)
            .filter(notification_types::code.eq("sla_breached"))
            .filter(notifications::workspace_id.eq(off))
            .count()
            .get_result::<i64>(c)
    });
    assert_eq!(told, 0, "no one is told of a breach while SLA is off");
}

/// How many audit rows the tickets table has.
fn ticket_audit_rows(conn: &mut DbConnection) -> i64 {
    count(
        conn,
        "SELECT count(*) AS n FROM audit_log WHERE table_name = 'tickets' AND $1 = $1",
        0,
    )
}

/// The workspace's data fence: its data epoch and its resync floor.
fn fence(conn: &mut DbConnection, workspace_id: i32) -> (Option<uuid::Uuid>, Option<i64>) {
    use backend::schema::workspaces;
    workspaces::table
        .find(workspace_id)
        .select((workspaces::data_epoch, workspaces::resync_floor))
        .first(conn)
        .expect("fence")
}

/// The ticket's row in a fresh bootstrap, as `viewer` gets it.
async fn bootstrap_row(f: &Fixture, ticket: i32) -> Value {
    let uri = format!(
        "/api/sync/bootstrap?groups=workspace:{},user:{}&schema=test",
        f.ws.workspace_id, f.ws.admin_uuid
    );
    let (status, body) =
        crate::workspace_features::call(f, f.ws.admin_uuid, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK);
    body.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|l| l["__model__"] == "ticket" && l["id"] == ticket)
        .expect("the ticket's row")
}

/// An agent's write to one ticket, through the one ticket write path.
fn update(f: &Fixture, id: i32, change: backend::models::TicketUpdate) -> backend::models::Ticket {
    let actor = ActorContext::user(f.ws.admin_uuid, None).with_workspace(f.ws.workspace_id);
    with_actor_context::<_, backend::repository::tickets::TicketWriteError>(
        &mut f.pool.get().expect("conn"),
        &actor,
        |c| backend::repository::tickets::update_ticket_partial(c, id, change, None),
    )
    .expect("update the ticket")
}

fn turn_sla_on(f: &Fixture, id: i32) -> backend::models::Ticket {
    update(
        f,
        id,
        backend::models::TicketUpdate {
            sla_override: Some("auto".into()),
            ..Default::default()
        },
    )
}

fn pill(f: &Fixture, id: i32) -> Value {
    in_ws(f, |c| {
        let t = backend::repository::tickets::get_ticket_by_id(c, id)?;
        Ok(backend::services::sla::pill_json_for_ticket(c, &t))
    })
}

/// Switching SLA on, then off, in a workspace with many tickets writes no
/// ticket and sends no ticket event: the workspace records when SLA came
/// back on, and its resync floor rises so every client takes a fresh
/// snapshot. The data epoch stays, so no client wipes its cache, its unsent
/// writes or its documents. The tickets it already had are untimed; one
/// opened after is timed.
#[actix_web::test]
async fn switching_sla_writes_no_ticket_and_raises_the_resync_floor() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    let older: Vec<i32> = (0..40)
        .map(|i| {
            let state = if i % 2 == 0 { "In Progress" } else { "Done" };
            ticket_in(&f, state, &format!("Ticket {i}"))
        })
        .collect();

    let mut conn = f.pool.get().expect("conn");
    let audited = ticket_audit_rows(&mut conn);
    let (epoch, floor) = fence(&mut conn, ws);
    drop(conn);
    let before_on = newest_sync_id(&f);
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);

    let mut conn = f.pool.get().expect("conn");
    assert_eq!(
        ticket_audit_rows(&mut conn),
        audited,
        "no ticket is written"
    );
    assert!(
        events_after(&f, before_on).is_empty(),
        "no ticket event is sent"
    );
    let (epoch_on, floor_on) = fence(&mut conn, ws);
    assert_eq!(
        epoch_on, epoch,
        "the data epoch stays: clients keep what they hold"
    );
    assert!(
        floor_on > floor,
        "the resync floor rises: {floor:?} to {floor_on:?}"
    );
    drop(conn);
    assert!(
        in_ws(&f, |c| features::sla_on_since(c, ws)).is_some(),
        "the workspace records when SLA came back on"
    );
    for id in &older {
        assert_eq!(pill(&f, *id), Value::Null, "ticket {id} is untimed");
    }
    let row = bootstrap_row(&f, older[0]).await;
    assert_eq!(row["sla_untimed"], true, "{row}");
    assert_eq!(row["sla"], Value::Null, "{row}");

    let new = ticket_in(&f, "In Progress", "Opened after");
    let row = bootstrap_row(&f, new).await;
    assert_eq!(row["sla_untimed"], false, "{row}");
    assert!(row["sla"].is_object(), "a new ticket is timed: {row}");

    let audited = ticket_audit_rows(&mut f.pool.get().expect("conn"));
    let before_off = newest_sync_id(&f);
    let (status, _) = set(&f, "sla", "off").await;
    assert_eq!(status, StatusCode::OK);
    let mut conn = f.pool.get().expect("conn");
    assert_eq!(
        ticket_audit_rows(&mut conn),
        audited,
        "off writes no ticket"
    );
    assert!(events_after(&f, before_off).is_empty());
    let (epoch_off, floor_off) = fence(&mut conn, ws);
    assert_eq!(epoch_off, epoch, "the data epoch still stays");
    assert!(floor_off > floor_on, "the floor rises again");
}

/// Turning SLA on for one ticket that predates SLA coming back on times it
/// from then, under either clock: the pause its old clock left is gone, its
/// target is ahead, and it isn't breached. The old clock's breach marks stay,
/// for reports.
#[actix_web::test]
async fn turning_sla_on_for_one_ticket_times_it_from_then() {
    for clock in ["created", "activated"] {
        let db = common::TestDb::new();
        let f = seed(&db);
        let ws = f.ws.workspace_id;
        in_ws(&f, |c| {
            use backend::schema::sla_policies;
            diesel::update(sla_policies::table)
                .set(sla_policies::clock_start.eq(clock))
                .execute(c)
        });
        common::sla_on(&mut f.pool.get().expect("conn"), ws);
        let id = ticket_in(&f, "In Progress", "Old laptop");
        // A month old, with what an old clock leaves: started, paused,
        // breached on both timers.
        let month = now_us() - chrono::Duration::days(30);
        let week = now_us() - chrono::Duration::days(7);
        in_ws(&f, |c| {
            use backend::schema::tickets;
            diesel::update(tickets::table.find(id))
                .set((
                    tickets::created_at.eq(month),
                    tickets::sla_clock_started_at.eq(Some(month)),
                    tickets::sla_paused_at.eq(Some(week)),
                    tickets::sla_response_breached_at.eq(Some(week)),
                    tickets::sla_resolution_breached_at.eq(Some(week)),
                ))
                .execute(c)
        });
        let (status, _) = set(&f, "sla", "off").await;
        assert_eq!(status, StatusCode::OK);
        let (status, _) = set(&f, "sla", "shown").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            pill(&f, id),
            Value::Null,
            "{clock}: untimed after switch-on"
        );

        let on = turn_sla_on(&f, id);
        let now = now_us();
        assert!(on
            .sla_timed_from
            .is_some_and(|t| now - t < chrono::Duration::minutes(5)));
        assert_eq!(on.sla_paused_at, None, "{clock}");
        assert_eq!(
            (on.sla_response_breached_at, on.sla_resolution_breached_at),
            (Some(week), Some(week)),
            "{clock}: the old breach marks stay"
        );
        let row = sla_row(&mut f.pool.get().expect("conn"), ws, id);
        assert!(
            row.resolution_target.is_some_and(|t| t > now),
            "{clock}: timed from now: {row:?}"
        );
        let pill = pill(&f, id);
        assert_eq!(pill["breached"], false, "{clock}: {pill}");
        let row = bootstrap_row(&f, id).await;
        assert_eq!(row["sla_untimed"], false, "{clock}: {row}");
        let marks = sla_row(&mut f.pool.get().expect("conn"), ws, id);
        assert_eq!(
            (marks.response_breached, marks.resolution_breached),
            (Some(week), Some(week)),
            "{clock}: the recompute keeps them too"
        );
    }
}

/// Removing a ticket's SLA and turning it back on, twice, keeps the breach
/// marks its first clock left, which reports count, while the pill reads only
/// the clock running now.
#[actix_web::test]
async fn toggling_a_tickets_sla_keeps_earlier_breach_marks() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    common::sla_on(&mut f.pool.get().expect("conn"), ws);
    let id = ticket_in(&f, "In Progress", "Projector");
    let month = now_us() - chrono::Duration::days(30);
    let week = now_us() - chrono::Duration::days(7);
    in_ws(&f, |c| {
        use backend::schema::tickets;
        diesel::update(tickets::table.find(id))
            .set((
                tickets::created_at.eq(month),
                tickets::sla_clock_started_at.eq(Some(month)),
                tickets::sla_response_breached_at.eq(Some(week)),
                tickets::sla_resolution_breached_at.eq(Some(week)),
            ))
            .execute(c)
    });
    assert_eq!(pill(&f, id)["breached"], true, "the first clock breached");

    let remove = || backend::models::TicketUpdate {
        sla_override: Some("none".into()),
        ..Default::default()
    };
    let mut timed_from = None;
    for round in 1..=2 {
        update(&f, id, remove());
        assert_eq!(pill(&f, id), Value::Null, "round {round}: removed");
        let on = turn_sla_on(&f, id);
        assert!(on.sla_timed_from > timed_from, "round {round}: a new clock");
        timed_from = on.sla_timed_from;
        let marks = sla_row(&mut f.pool.get().expect("conn"), ws, id);
        assert_eq!(
            (marks.response_breached, marks.resolution_breached),
            (Some(week), Some(week)),
            "round {round}: the first clock's marks stay"
        );
        let now_pill = pill(&f, id);
        assert_eq!(now_pill["breached"], false, "round {round}: {now_pill}");
    }
}

/// A ticket created while SLA was off stays untimed when it is reopened after
/// SLA comes back on, and the breach sweep never takes a stale target it
/// carries as a candidate.
#[actix_web::test]
async fn a_ticket_from_while_off_stays_untimed_and_is_never_a_breach_candidate() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    let finished = ticket_in(&f, "Done", "Closed while off");
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);

    let open_state: i32 = in_ws(&f, |c| {
        use backend::schema::workflow_states;
        workflow_states::table
            .filter(workflow_states::name.eq("In Progress"))
            .select(workflow_states::id)
            .first(c)
    });
    update(
        &f,
        finished,
        backend::models::TicketUpdate {
            workflow_state_id: Some(open_state),
            ..Default::default()
        },
    );
    let row = sla_row(&mut f.pool.get().expect("conn"), ws, finished);
    assert_eq!(
        (row.response_target, row.resolution_target),
        (None, None),
        "reopened, it is still untimed"
    );
    assert_eq!(pill(&f, finished), Value::Null);

    // A stale target left on the row, long past: the ticket is untimed, so
    // the sweep never takes it as a candidate. Nothing is stamped or written.
    let past = now_us() - chrono::Duration::days(3);
    in_ws(&f, |c| {
        use backend::schema::tickets;
        diesel::update(tickets::table.find(finished))
            .set(tickets::sla_response_target_at.eq(Some(past)))
            .execute(c)
    });
    backend::services::scheduled_jobs::detect_sla_breaches(
        f.pool.clone(),
        notifications_service(&f.pool),
    )
    .await
    .expect("sweep");
    let row = sla_row(&mut f.pool.get().expect("conn"), ws, finished);
    assert_eq!(row.response_breached, None, "no breach is stamped");
    assert_eq!(
        row.response_target,
        Some(past),
        "not a candidate, so not touched"
    );
}

/// The prompt to turn off an untouched Default policy shows only while SLA
/// is on and the policy and its calendar are exactly as seeded.
#[actix_web::test]
async fn the_untouched_default_prompt_follows_the_policy_and_the_switch() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let prompt = |view: &Value| view["prompts"]["sla_default_untouched"].clone();
    let admin_view = || async {
        let (status, view) = call_json(
            &f,
            f.ws.admin_uuid,
            Method::GET,
            "/api/admin/workspace/features",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{view}");
        view
    };

    assert_eq!(
        prompt(&admin_view().await),
        false,
        "SLA is off: nothing to turn off"
    );
    common::sla_on(&mut f.pool.get().expect("conn"), f.ws.workspace_id);
    assert_eq!(
        prompt(&admin_view().await),
        true,
        "on, with the Default as seeded"
    );

    in_ws(&f, |c| {
        use backend::schema::sla_policies;
        diesel::update(sla_policies::table)
            .set(sla_policies::target_response_minutes.eq(Some(60)))
            .execute(c)
    });
    assert_eq!(
        prompt(&admin_view().await),
        false,
        "an edited policy is the admin's own"
    );
    in_ws(&f, |c| {
        use backend::schema::sla_policies;
        diesel::update(sla_policies::table)
            .set(sla_policies::target_response_minutes.eq(Some(240)))
            .execute(c)
    });
    assert_eq!(prompt(&admin_view().await), true);
    in_ws(&f, |c| {
        use backend::schema::working_calendars;
        diesel::update(working_calendars::table)
            .set(working_calendars::timezone.eq("Australia/Sydney"))
            .execute(c)
    });
    assert_eq!(
        prompt(&admin_view().await),
        false,
        "a calendar set to the team's zone"
    );
}

/// A ticket that breached in an earlier spell, whose SLA was then turned on
/// again, breaches anew in the new spell: the sweep finds it, its earlier
/// mark is replaced by the new breach (a breach stays on record), and its
/// assignee is told once.
#[actix_web::test]
async fn a_breach_in_a_new_spell_is_stamped_and_told_once() {
    use backend::services::notifications::channels::in_app::InAppChannel;
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    common::sla_on(&mut f.pool.get().expect("conn"), ws);
    let id = ticket_in(&f, "In Progress", "Scanner jams");
    let ago = |days: i64| now_us() - chrono::Duration::days(days);
    in_ws(&f, |c| {
        use backend::schema::{sla_policies, tickets};
        // Only the response timer comes due.
        diesel::update(sla_policies::table)
            .set(sla_policies::target_resolution_minutes.eq(Some(100_000)))
            .execute(c)?;
        diesel::update(tickets::table.find(id))
            .set((
                tickets::assignee_uuid.eq(Some(f.ws.admin_uuid)),
                tickets::created_at.eq(ago(40)),
                tickets::sla_clock_started_at.eq(Some(ago(40))),
                tickets::sla_response_breached_at.eq(Some(ago(30))),
            ))
            .execute(c)
    });
    // Removed, then turned on again: a new spell.
    update(
        &f,
        id,
        backend::models::TicketUpdate {
            sla_override: Some("none".into()),
            ..Default::default()
        },
    );
    turn_sla_on(&f, id);
    // The new spell began ten days ago and its response target has passed.
    in_ws(&f, |c| {
        use backend::schema::tickets;
        diesel::update(tickets::table.find(id))
            .set((
                tickets::sla_timed_from.eq(Some(ago(10))),
                tickets::sla_clock_started_at.eq(Some(ago(10))),
                tickets::sla_response_target_at.eq(Some(now_us() - chrono::Duration::hours(1))),
            ))
            .execute(c)
    });

    let notifications = notifications_service(&f.pool);
    notifications.register_channel(Arc::new(InAppChannel::new()));
    let told = |f: &Fixture| {
        in_ws(f, |c| {
            use backend::schema::{notification_types, notifications};
            notifications::table
                .inner_join(notification_types::table)
                .filter(notification_types::code.eq("sla_breached"))
                .count()
                .get_result::<i64>(c)
        })
    };
    for _ in 0..2 {
        backend::services::scheduled_jobs::detect_sla_breaches(
            f.pool.clone(),
            notifications.clone(),
        )
        .await
        .expect("sweep");
    }
    let row = sla_row(&mut f.pool.get().expect("conn"), ws, id);
    assert!(
        row.response_breached.is_some_and(|b| b > ago(10)),
        "the new spell's breach replaces the earlier mark: {row:?}"
    );
    assert_eq!(told(&f), 1, "the assignee is told once");
}

/// A guest's ticket submitted while SLA was off and confirmed after it was
/// turned on is timed from its confirmation, as a new ticket is.
#[actix_web::test]
async fn a_guest_ticket_confirmed_after_switch_on_is_timed_from_then() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    let guest = in_ws(&f, |c| {
        use backend::schema::workflow_states;
        let state: i32 = workflow_states::table
            .filter(workflow_states::name.eq("In Progress"))
            .select(workflow_states::id)
            .first(c)?;
        backend::repository::tickets::create_ticket(
            c,
            NewTicket {
                title: "Guest asks for help".to_string(),
                workflow_state_id: state,
                requester_uuid: Some(f.ws.member_uuid),
                submitted_via: Some("guest".to_string()),
                verification_state: Some("pending".to_string()),
                ..Default::default()
            },
        )
        .map(|t| t.id)
    });
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(pill(&f, guest), Value::Null, "waiting, it has no SLA");

    in_ws(&f, |c| {
        backend::repository::tickets::verify_pending_tickets_for_user(c, f.ws.member_uuid, &[guest])
    });
    let confirmed = in_ws(&f, |c| {
        backend::repository::tickets::get_ticket_by_id(c, guest)
    });
    let now = now_us();
    assert!(
        confirmed
            .sla_timed_from
            .is_some_and(|t| now - t < chrono::Duration::minutes(5)),
        "timed from its confirmation: {:?}",
        confirmed.sla_timed_from
    );
    let row = sla_row(&mut f.pool.get().expect("conn"), ws, guest);
    assert!(
        row.response_target.is_some_and(|t| t > now),
        "its clock starts now: {row:?}"
    );
    assert!(pill(&f, guest).is_object());
}

/// Turning SLA on for an untimed ticket through the sync push, the path the
/// app's ticket view takes, times it from then.
#[actix_web::test]
async fn turning_sla_on_through_the_sync_push_times_the_ticket() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    let id = ticket_in(&f, "In Progress", "Opened while off");
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bootstrap_row(&f, id).await["sla_untimed"], true);

    let (status, body) = call_json(
        &f,
        f.ws.admin_uuid,
        Method::POST,
        "/api/sync/push",
        Some(serde_json::json!([{
            "tx_id": uuid::Uuid::now_v7().to_string(),
            "aggregate": "ticket",
            "model_id": id.to_string(),
            "op": "U",
            "patch": { "sla_override": "auto" },
        }])),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body["rejected"].as_array().is_none_or(|r| r.is_empty()),
        "{body}"
    );
    let row = sla_row(&mut f.pool.get().expect("conn"), ws, id);
    assert!(row.response_target.is_some(), "timed: {row:?}");
    let synced = bootstrap_row(&f, id).await;
    assert_eq!(synced["sla_untimed"], false, "{synced}");
    assert!(synced["sla"].is_object(), "{synced}");
}

/// An untimed ticket explains as untimed, with no policy.
#[actix_web::test]
async fn an_untimed_ticket_explains_as_untimed() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let id = ticket_in(&f, "In Progress", "Opened while off");
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);
    let uri = format!("/api/tickets/{id}/sla/explain");
    let (status, explain) = call_json(&f, f.ws.admin_uuid, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{explain}");
    assert_eq!(explain["untimed"], true, "{explain}");
    assert_eq!(explain["policy"], Value::Null, "{explain}");

    let new = ticket_in(&f, "In Progress", "Opened after");
    let uri = format!("/api/tickets/{new}/sla/explain");
    let (status, explain) = call_json(&f, f.ws.admin_uuid, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{explain}");
    assert_eq!(explain["untimed"], false, "{explain}");
    assert!(explain["policy"].is_object(), "{explain}");
}

/// Stale targets on tickets older than SLA's switch-on, more of them than
/// one sweep takes and older than any other, don't hold the sweep's slots:
/// the one ticket that is timed and late is breached on the first sweep.
#[actix_web::test]
async fn untimed_stale_targets_never_crowd_out_a_real_breach() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let ws = f.ws.workspace_id;
    let mut conn = f.pool.get().expect("conn");
    let stale: Vec<i32> = (0..101)
        .map(|_| overdue_ticket(&mut conn, ws, 48))
        .collect();
    let late = overdue_ticket(&mut conn, ws, 1);
    drop(conn);
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);
    // Someone turned SLA on for the late one ten days ago.
    in_ws(&f, |c| {
        use backend::schema::tickets;
        let ten_days = now_us() - chrono::Duration::days(10);
        diesel::update(tickets::table.find(late))
            .set(tickets::sla_timed_from.eq(Some(ten_days)))
            .execute(c)
    });
    // Its timed-from predates the switch-on, so make the switch-on older.
    in_ws(&f, |c| {
        use backend::schema::workspace_features;
        diesel::update(workspace_features::table.filter(workspace_features::feature.eq("sla")))
            .set(
                workspace_features::on_since
                    .eq(Some(chrono::Utc::now() - chrono::Duration::days(20))),
            )
            .execute(c)
    });

    backend::services::scheduled_jobs::detect_sla_breaches(
        f.pool.clone(),
        notifications_service(&f.pool),
    )
    .await
    .expect("sweep");
    let mut conn = f.pool.get().expect("conn");
    assert!(
        sla_row(&mut conn, ws, late).response_breached.is_some(),
        "the timed, late ticket is breached"
    );
    for id in stale {
        assert_eq!(
            sla_row(&mut conn, ws, id).response_breached,
            None,
            "ticket {id}"
        );
    }
}
