//! The dashboard's SLA health counts use the rule the ticket list's header
//! and chips use (the client's `slaBucket`): open tickets only, breached
//! before at risk before paused before on track. A finished ticket's pill
//! says its clock stopped, and still says paused for 1.1.11 clients; no
//! count reads it as paused. Before, every Done or Cancelled ticket counted
//! as paused in the list header.

use chrono::{Duration, NaiveDateTime, Utc};
use diesel::prelude::*;
use serde_json::Value;

use backend::models::{NewTicket, Ticket, TicketPriority};
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

use crate::common::{self, WorkspaceSeed};

fn pinned(ws: &WorkspaceSeed) -> ActorContext {
    ActorContext::user(ws.admin_uuid, None).with_workspace(ws.workspace_id)
}

/// The workspace's default policy measures a 60 minute response on a
/// calendar that never closes, its clock starting on activation.
fn round_the_clock_policy(conn: &mut backend::db::DbConnection) -> QueryResult<()> {
    use backend::schema::{sla_policies, working_calendars};
    let all_day = serde_json::json!(["00:00", "23:59"]);
    let schedule = serde_json::json!({
        "mon": [all_day], "tue": [all_day], "wed": [all_day], "thu": [all_day],
        "fri": [all_day], "sat": [all_day], "sun": [all_day],
    });
    diesel::update(working_calendars::table)
        .set(working_calendars::schedule.eq(schedule))
        .execute(conn)?;
    diesel::update(sla_policies::table.filter(sla_policies::is_default.eq(true)))
        .set((
            sla_policies::target_response_minutes.eq(Some(60)),
            sla_policies::target_resolution_minutes.eq(None::<i32>),
            sla_policies::clock_start.eq("activated"),
        ))
        .execute(conn)?;
    Ok(())
}

/// A ticket in `state`, opened `age` ago with its clock running since then.
fn ticket(
    conn: &mut backend::db::DbConnection,
    state: &str,
    age: Duration,
    clock_started: bool,
) -> QueryResult<i32> {
    use backend::schema::{tickets, workflow_states};
    let state_id: i32 = workflow_states::table
        .filter(workflow_states::name.eq(state))
        .select(workflow_states::id)
        .first(conn)?;
    let id: i32 = diesel::insert_into(tickets::table)
        .values(&NewTicket {
            title: format!("{state} ticket"),
            workflow_state_id: state_id,
            priority: TicketPriority::Medium,
            ..Default::default()
        })
        .returning(tickets::id)
        .get_result(conn)?;
    let opened = (Utc::now() - age).naive_utc();
    diesel::update(tickets::table.find(id))
        .set((
            tickets::created_at.eq(opened),
            tickets::sla_clock_started_at.eq(clock_started.then_some(opened)),
        ))
        .execute(conn)?;
    Ok(id)
}

/// The client's `slaBucket` over a ticket's pill, as the list applies it:
/// a finished ticket, or a stopped clock, is in no bucket.
fn client_bucket(terminal: bool, pill: &Value) -> &'static str {
    if pill.is_null() || terminal || pill["stopped"] == true {
        return "none";
    }
    if pill["breached"] == true {
        return "breached";
    }
    if !pill["met_at"].is_null() {
        return "on-track";
    }
    if pill["paused"] == true {
        return "paused";
    }
    let at = |k: &str| {
        chrono::DateTime::parse_from_rfc3339(pill[k].as_str().expect(k))
            .expect(k)
            .timestamp()
    };
    let now = Utc::now().timestamp();
    let remaining = at("target_at") - now;
    if remaining < 0 {
        "breached"
    } else if remaining * 4 < at("target_at") - at("start_at") {
        "at-risk"
    } else {
        "on-track"
    }
}

#[actix_web::test]
async fn the_dashboard_counts_open_tickets_by_the_list_rule_and_a_closed_ticket_is_stopped() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let ws = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn")).a;
    common::sla_on(
        &mut db.pool_with_size(1).get().expect("conn"),
        ws.workspace_id,
    );
    // The app's own role, as in production.
    let pool = db.runtime_pool(4);
    let mut conn = pool.get().expect("conn");

    let (scan, pills) =
        with_actor_context::<_, diesel::result::Error>(&mut conn, &pinned(&ws), |c| {
            use backend::schema::tickets;
            round_the_clock_policy(c)?;
            let ids = [
                ticket(c, "In Progress", Duration::minutes(120), true)?, // breached
                ticket(c, "In Progress", Duration::minutes(50), true)?,  // at risk
                ticket(c, "In Progress", Duration::minutes(5), true)?,   // on track
                ticket(c, "In Review", Duration::minutes(10), true)?,    // paused
                ticket(c, "Backlog", Duration::minutes(10), false)?,     // not started
                ticket(c, "Done", Duration::minutes(120), true)?,
                ticket(c, "Cancelled", Duration::minutes(120), true)?,
                ticket(c, "Merged", Duration::minutes(120), true)?,
            ];
            // The In Review ticket paused five minutes ago; the cancelled one
            // breached before it was cancelled, and the breach job stamped it.
            let five_ago: NaiveDateTime = (Utc::now() - Duration::minutes(5)).naive_utc();
            diesel::update(tickets::table.find(ids[3]))
                .set(tickets::sla_paused_at.eq(Some(five_ago)))
                .execute(c)?;
            let stamp = (Utc::now() - Duration::minutes(59)).naive_utc();
            diesel::update(tickets::table.find(ids[6]))
                .set(tickets::sla_response_breached_at.eq(Some(stamp)))
                .execute(c)?;

            let mut pills = Vec::new();
            for id in ids {
                let ticket: Ticket = tickets::table.find(id).first(c)?;
                let terminal =
                    backend::services::sla::StateClock::of_state_id(c, ticket.workflow_state_id)
                        == backend::services::sla::StateClock::Stopped;
                pills.push((
                    terminal,
                    backend::services::sla::pill_json_for_ticket(c, &ticket),
                ));
            }
            let scan = backend::services::sla::scan_open_ticket_buckets(c, 10_000)?;
            Ok((scan, pills))
        })
        .expect("scan");

    // A finished ticket's pill says stopped, and paused as 1.1.11 clients
    // expect.
    for (terminal, pill) in pills.iter().filter(|(t, _)| *t) {
        assert!(terminal);
        assert_eq!(pill["paused"], true, "{pill}");
        assert_eq!(pill["stopped"], true, "{pill}");
    }
    // The open In Review ticket is the one paused.
    assert_eq!(pills[3].1["paused"], true, "{}", pills[3].1);
    assert_eq!(pills[3].1["stopped"], false, "{}", pills[3].1);

    let count = |bucket: &str| {
        pills
            .iter()
            .filter(|(terminal, pill)| client_bucket(*terminal, pill) == bucket)
            .count() as i64
    };
    let summary = &scan.workspace_total;
    assert_eq!(
        (
            summary.breached,
            summary.at_risk,
            summary.paused,
            summary.on_track
        ),
        (1, 1, 1, 1),
        "{summary:?}"
    );
    assert_eq!(summary.breached, count("breached"), "breached");
    assert_eq!(summary.at_risk, count("at-risk"), "at risk");
    assert_eq!(summary.paused, count("paused"), "paused");
    assert_eq!(summary.on_track, count("on-track"), "on track");
    // Tracked is what its link lists: the tickets in a bucket, so the four
    // add up to it. The not-started one is matched but not tracked; no
    // finished ticket is either.
    assert_eq!(
        summary.total,
        summary.breached + summary.at_risk + summary.paused + summary.on_track,
        "{summary:?}"
    );
    assert_eq!(summary.total, 4, "{summary:?}");
    assert_eq!(
        summary.total,
        ["breached", "at-risk", "paused", "on-track"]
            .iter()
            .map(|b| count(b))
            .sum::<i64>(),
        "the tickets the Tracked link's SLA chips list"
    );
    assert_eq!(summary.matched, 5, "{summary:?}");
}
