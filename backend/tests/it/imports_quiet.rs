//! Every import is quiet by one mechanism: its writes carry an import
//! reference (`sync::actor::IMPORT_REF_PREFIX`), which the notification, rule
//! and webhook outbox triggers skip, while `sync_actions` (the pool, the
//! activity feed, search, plugins) still records them.
//!
//! One test per import kind, each against outboxes that would fire: a live
//! rule in the workspace, tickets with a requester and an assignee, and an
//! ordinary write beside it that does reach every outbox. The helpdesk import
//! (`imports_helpdesk`), mail from before a channel connected
//! (`channel_backlog`) and the workspace archive (`workspace_import_apply`)
//! assert the same in their own files.

use diesel::prelude::*;
use diesel::sql_types::{BigInt, Text};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::models::{NewTicket, TicketUpdate};
use backend::repository::{tickets, workflow_states};
use backend::services::imports::{self, csv_parser, ImportContext, ImportType};
use backend::sync::actor::ActorContext;
use backend::sync::session::{run_in_workspace, with_actor_context};

use crate::common::{fixture_path, TestDb, TestPool};
use crate::imports_assets::import_workspaces;
use crate::imports_docs_flow::{checked, committed, handbook, id_of, uploaded};

const OUTBOXES: [&str; 3] = ["notification_outbox", "rule_event_outbox", "webhook_outbox"];
const REF: &str = "test:imports_quiet";

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn count(conn: &mut PgConnection, sql: &str, bind: &str) -> i64 {
    diesel::sql_query(sql)
        .bind::<Text, _>(bind)
        .get_result::<Count>(conn)
        .expect(sql)
        .n
}

/// Sync rows the run wrote, and how many of them each outbox took.
fn written_and_outboxed(conn: &mut PgConnection, run: Uuid) -> (i64, Vec<(&'static str, i64)>) {
    let reference = format!("import:{run}");
    let events = count(
        conn,
        "SELECT count(*) AS n FROM sync_actions WHERE actor_ref = $1",
        &reference,
    );
    let outboxed = OUTBOXES
        .iter()
        .map(|outbox| {
            let n = count(
                conn,
                &format!(
                    "SELECT count(*) AS n FROM {outbox} o \
                     JOIN sync_actions s ON s.sync_id = o.sync_id WHERE s.actor_ref = $1"
                ),
                &reference,
            );
            (*outbox, n)
        })
        .collect();
    (events, outboxed)
}

fn assert_quiet(conn: &mut PgConnection, run: Uuid, kind: &str) {
    let (events, outboxed) = written_and_outboxed(conn, run);
    assert!(events > 0, "{kind}: the import recorded sync events");
    for (outbox, n) in outboxed {
        assert_eq!(n, 0, "{kind}: {outbox} took {n} of the import's rows");
    }
}

/// A rule that would run on every new ticket, so the rule outbox enqueues
/// what reaches it.
fn live_rule(conn: &mut PgConnection, workspace_id: i32) {
    diesel::sql_query(
        "INSERT INTO rules (workspace_id, name, trigger_kind, trigger_config, actions, state) VALUES \
         ($1, 'On create', 'ticket_created', '{}'::jsonb, \
          '[{\"kind\":\"set_priority\",\"config\":{\"priority\":\"high\"}}]'::jsonb, 'live')",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .execute(conn)
    .expect("live rule");
}

/// An ordinary ticket with a requester and an assignee reaches every outbox:
/// the control that makes the zeros meaningful.
fn assert_ordinary_ticket_reaches_every_outbox(
    conn: &mut DbConnection,
    actor: &ActorContext,
    requester: Uuid,
    assignee: Uuid,
) {
    let own = with_actor_context::<_, diesel::result::Error>(conn, actor, |c| {
        let state = workflow_states::default_state(c)?;
        tickets::create_ticket(
            c,
            NewTicket {
                title: "Ordinary".into(),
                workflow_state_id: state.id,
                requester_uuid: Some(requester),
                assignee_uuid: Some(assignee),
                ..Default::default()
            },
        )
    })
    .expect("ordinary ticket");
    for outbox in OUTBOXES {
        let n = count(
            conn,
            &format!(
                "SELECT count(*) AS n FROM {outbox} o JOIN sync_actions s ON s.sync_id = o.sync_id \
                 WHERE s.aggregate_id = $1 AND s.event_type = 'ticket.created'"
            ),
            &own.id.to_string(),
        );
        assert_eq!(n, 1, "an ordinary ticket reaches {outbox}");
    }
    assert_eq!(own.sla_override, "auto", "an ordinary ticket keeps its SLA");
}

fn user_by_email(conn: &mut PgConnection, email: &str) -> Uuid {
    #[derive(QueryableByName)]
    struct U {
        #[diesel(sql_type = diesel::sql_types::Uuid)]
        user_uuid: Uuid,
    }
    diesel::sql_query("SELECT user_uuid FROM user_emails WHERE lower(email) = $1")
        .bind::<Text, _>(email)
        .get_result::<U>(conn)
        .expect(email)
        .user_uuid
}

/// People, tickets, assets and sites from spreadsheets: every row the
/// commit writes is recorded and credited to the admin who committed it, and
/// none reaches an outbox. Imported tickets land with SLA off, and an agent
/// can switch it back on per ticket.
#[test]
fn a_spreadsheet_import_is_quiet_for_every_type() {
    let db = TestDb::new();
    let mut conn = db.conn();
    live_rule(&mut conn, 1);
    let admin_ctx = crate::common::workspace_admin_import_ctx(&mut conn);
    let admin = admin_ctx.actor.expect("admin");
    let actor = ActorContext::user(admin, None).with_workspace(1);
    let commit = |conn: &mut DbConnection, t: ImportType, fixture: &str| -> Uuid {
        let parsed = csv_parser::parse_file(&fixture_path(fixture)).expect("parse");
        let ctx = ImportContext {
            actor: Some(admin),
            job_id: Uuid::now_v7(),
            options: Default::default(),
        };
        with_actor_context::<_, imports::CommitError>(conn, &actor, |c| {
            imports::commit(c, t, &parsed, &ctx)
        })
        .expect(fixture);
        ctx.job_id
    };

    let users = commit(&mut conn, ImportType::Users, "imports/users_valid.csv");
    assert_quiet(&mut conn, users, "users");

    let ticket_run = commit(&mut conn, ImportType::Tickets, "imports/tickets_valid.csv");
    assert_quiet(&mut conn, ticket_run, "tickets");
    // The admin keeps the attribution: only the reference marks the import.
    let not_theirs = count(
        &mut conn,
        &format!(
            "SELECT count(*) AS n FROM sync_actions WHERE actor_ref = $1 \
             AND (actor_kind <> 'user' OR actor_uuid IS DISTINCT FROM '{admin}'::uuid)"
        ),
        &format!("import:{ticket_run}"),
    );
    assert_eq!(not_theirs, 0, "the committing admin is the actor");

    let assets = commit(&mut conn, ImportType::Assets, "imports/assets_valid.csv");
    assert_quiet(&mut conn, assets, "assets");

    let sites = commit(&mut conn, ImportType::Sites, "imports/sites_valid.csv");
    assert_quiet(&mut conn, sites, "sites");

    // SLA off on every imported ticket.
    let with_sla = count(
        &mut conn,
        "SELECT count(*) AS n FROM tickets WHERE submitted_via = $1 AND sla_override <> 'none'",
        backend::models::CSV_IMPORT,
    );
    assert_eq!(with_sla, 0, "imported tickets land with SLA off");

    // The per-ticket switch turns it back on.
    let imported: i32 = {
        #[derive(QueryableByName)]
        struct Id {
            #[diesel(sql_type = diesel::sql_types::Integer)]
            id: i32,
        }
        diesel::sql_query("SELECT id FROM tickets WHERE submitted_via = $1 ORDER BY id LIMIT 1")
            .bind::<Text, _>(backend::models::CSV_IMPORT)
            .get_result::<Id>(&mut *conn)
            .expect("an imported ticket")
            .id
    };
    let switched = with_actor_context::<_, tickets::TicketWriteError>(&mut conn, &actor, |c| {
        tickets::update_ticket_partial(
            c,
            imported,
            TicketUpdate {
                sla_override: Some("auto".into()),
                ..Default::default()
            },
            None,
        )
    })
    .expect("switch SLA on");
    assert_eq!(switched.sla_override, "auto");

    let requester = user_by_email(&mut conn, "alex.kim@example.com");
    let assignee = user_by_email(&mut conn, "jordan.lee@example.com");
    assert_ordinary_ticket_reaches_every_outbox(&mut conn, &actor, requester, assignee);
}

/// A documentation import's pages reach the sync feed and no outbox.
#[actix_web::test]
async fn a_documentation_import_is_quiet() {
    let db = TestDb::new();
    let pool: TestPool = db.pool_with_size(4);
    let seeded = import_workspaces(&pool);
    let ws = &seeded.a;
    live_rule(&mut pool.get().expect("conn"), ws.workspace_id);
    let id = id_of(&uploaded(&pool, ws, "IT-Handbook.zip", &handbook()).await);
    checked(&pool, ws, &id, serde_json::json!({})).await;
    let job = committed(&pool, ws, &id, serde_json::json!({})).await;
    assert_eq!(job["status"], "done", "{job}");

    let run: Uuid = id.parse().expect("job id");
    assert_quiet(&mut pool.get().expect("conn"), run, "documentation");

    // Control: an ordinary write in the same workspace reaches the webhook
    // outbox, which takes every row it isn't told to skip.
    let own = run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        let state = workflow_states::default_state(c)?;
        tickets::create_ticket(
            c,
            NewTicket {
                title: "Ordinary".into(),
                workflow_state_id: state.id,
                requester_uuid: Some(ws.member_uuid),
                ..Default::default()
            },
        )
    })
    .expect("ordinary ticket");
    let reached = count(
        &mut pool.get().expect("conn"),
        "SELECT count(*) AS n FROM webhook_outbox o JOIN sync_actions s ON s.sync_id = o.sync_id \
         WHERE s.aggregate_id = $1 AND s.event_type = 'ticket.created'",
        &own.id.to_string(),
    );
    assert_eq!(reached, 1);
}

/// The skip lives in the database's trigger functions as they stand, not
/// only in the migration that first added it: a later migration replacing
/// one of them must keep it.
#[test]
fn every_outbox_trigger_skips_import_writes() {
    let db = TestDb::new();
    let mut conn = db.conn();
    for function in [
        "notification_outbox_enqueue",
        "rule_event_outbox_enqueue",
        "webhook_outbox_enqueue",
    ] {
        #[derive(QueryableByName)]
        struct Def {
            #[diesel(sql_type = Text)]
            def: String,
        }
        let def = diesel::sql_query(
            "SELECT pg_get_functiondef(p.oid) AS def FROM pg_proc p \
             JOIN pg_namespace n ON n.oid = p.pronamespace \
             WHERE n.nspname = 'public' AND p.proname = $1",
        )
        .bind::<Text, _>(function)
        .get_result::<Def>(&mut *conn)
        .expect(function)
        .def;
        let skip = format!(
            "IF NEW.actor_ref LIKE '{}%' THEN",
            backend::sync::actor::IMPORT_REF_PREFIX
        );
        assert!(
            def.contains(&skip),
            "{function} skips import writes:\n{def}"
        );
    }
}

/// The workspace's default policy, made strict (30 minutes to respond, an
/// hour to resolve) and counting from creation; other policies stand aside.
fn strict_default_policy(conn: &mut DbConnection, workspace_id: i32) {
    diesel::sql_query("DELETE FROM sla_policies WHERE workspace_id = $1 AND NOT is_default")
        .bind::<diesel::sql_types::Integer, _>(workspace_id)
        .execute(conn)
        .expect("others aside");
    let updated = diesel::sql_query(
        "UPDATE sla_policies SET target_response_minutes = 30, target_resolution_minutes = 60, \
         no_sla = false, clock_start = 'created', priority_filter = NULL, \
         category_id_filter = NULL, assignee_group_id_filter = NULL \
         WHERE workspace_id = $1 AND is_default",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .execute(conn)
    .expect("policy");
    if updated == 0 {
        diesel::sql_query(
            "INSERT INTO sla_policies (name, target_response_minutes, target_resolution_minutes, \
             is_default, workspace_id, no_sla, clock_start) \
             VALUES ('Fast', 30, 60, true, $1, false, 'created')",
        )
        .bind::<diesel::sql_types::Integer, _>(workspace_id)
        .execute(conn)
        .expect("policy");
    }
}

/// Switching SLA on for an old imported ticket starts its clock then: no
/// instant breach and nothing for the breach sweep to tell. An ordinary
/// ticket as old is past its target, the control.
#[actix_web::test]
async fn switching_sla_on_for_an_imported_ticket_starts_its_clock_then() {
    use backend::schema::tickets as columns;
    crate::common::ensure_test_keyring();
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::seed_two_workspaces(&mut conn).a;
    crate::common::sla_on(&mut conn, ws.workspace_id);
    strict_default_policy(&mut conn, ws.workspace_id);
    let actor = ActorContext::user(ws.admin_uuid, None).with_workspace(ws.workspace_id);
    let open = |c: &mut DbConnection, via: Option<&str>| -> i32 {
        let state = backend::repository::workflow_states::first_in_category(
            c,
            backend::models::WorkflowStateCategory::Active,
        )
        .expect("active state");
        let t = tickets::create_ticket(
            c,
            NewTicket {
                title: "Old".into(),
                workflow_state_id: state.id,
                requester_uuid: Some(ws.member_uuid),
                submitted_via: via.map(str::to_string),
                ..Default::default()
            },
        )
        .expect("ticket");
        t.id
    };
    let (imported, ordinary) =
        with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            Ok((open(c, Some(backend::models::CSV_IMPORT)), open(c, None)))
        })
        .expect("tickets");
    // A year old, both.
    diesel::sql_query(
        "UPDATE tickets SET created_at = now() - interval '365 days' WHERE id = ANY($1)",
    )
    .bind::<diesel::sql_types::Array<diesel::sql_types::Integer>, _>(vec![imported, ordinary])
    .execute(&mut conn)
    .expect("backdate");

    let switched = with_actor_context::<_, tickets::TicketWriteError>(&mut conn, &actor, |c| {
        tickets::update_ticket_partial(
            c,
            imported,
            TicketUpdate {
                sla_override: Some("auto".into()),
                ..Default::default()
            },
            None,
        )
    })
    .expect("switch on");
    let started = switched.sla_clock_started_at.expect("the clock started");
    assert!(chrono::Utc::now().naive_utc() - started < chrono::Duration::minutes(5));
    // Recompute the ordinary one under the policy too.
    with_actor_context::<_, tickets::TicketWriteError>(&mut conn, &actor, |c| {
        tickets::update_ticket_partial(
            c,
            ordinary,
            TicketUpdate {
                priority: Some(backend::models::TicketPriority::High),
                ..Default::default()
            },
            None,
        )
    })
    .expect("touch ordinary");

    let target = |c: &mut DbConnection, id: i32| -> Option<chrono::NaiveDateTime> {
        columns::table
            .find(id)
            .select(columns::sla_resolution_target_at)
            .first(c)
            .expect("target")
    };
    let now = chrono::Utc::now().naive_utc();
    assert!(
        target(&mut conn, imported).expect("a target") > now,
        "counts from now"
    );
    assert!(
        target(&mut conn, ordinary).expect("a target") < now,
        "the control breached"
    );
    drop(conn);

    let notifications =
        std::sync::Arc::new(backend::services::notifications::NotificationService::new(
            pool.clone(),
            std::sync::Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        ));
    backend::services::scheduled_jobs::detect_sla_breaches(pool.clone(), notifications)
        .await
        .expect("sweep");
    let breached = |id: i32| -> bool {
        columns::table
            .find(id)
            .select(columns::sla_resolution_breached_at)
            .first::<Option<chrono::NaiveDateTime>>(&mut pool.get().expect("conn"))
            .expect("breached")
            .is_some()
    };
    assert!(!breached(imported), "nothing for the sweep to tell");
    assert!(breached(ordinary), "the control is breached");
}

/// Switching an imported ticket's SLA off and on again never clears a
/// breach marked in an earlier spell: the mark stays for reports, while the
/// timers count the new spell from when it began and read no mark from
/// before it.
#[actix_web::test]
async fn toggling_sla_keeps_an_earlier_breach_and_times_the_new_spell_afresh() {
    use backend::schema::tickets as columns;
    crate::common::ensure_test_keyring();
    let db = TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::seed_two_workspaces(&mut conn).a;
    crate::common::sla_on(&mut conn, ws.workspace_id);
    strict_default_policy(&mut conn, ws.workspace_id);
    let actor = ActorContext::user(ws.admin_uuid, None).with_workspace(ws.workspace_id);
    let ticket = with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
        let state =
            workflow_states::first_in_category(c, backend::models::WorkflowStateCategory::Active)
                .expect("active state");
        Ok(tickets::create_ticket(
            c,
            NewTicket {
                title: "Old".into(),
                workflow_state_id: state.id,
                requester_uuid: Some(ws.member_uuid),
                submitted_via: Some(backend::models::CSV_IMPORT.to_string()),
                ..Default::default()
            },
        )
        .expect("ticket")
        .id)
    })
    .expect("ticket");
    let set_sla = |c: &mut DbConnection, sla: &str| {
        with_actor_context::<_, tickets::TicketWriteError>(c, &actor, |c| {
            tickets::update_ticket_partial(
                c,
                ticket,
                TicketUpdate {
                    sla_override: Some(sla.to_string()),
                    ..Default::default()
                },
                None,
            )
        })
        .expect("switch")
    };

    // A first spell that breached, as the sweep marks it.
    set_sla(&mut conn, "auto");
    diesel::sql_query(
        "UPDATE tickets SET sla_clock_started_at = now() - interval '3 hours', \
         sla_response_breached_at = now() - interval '2 hours', \
         sla_resolution_breached_at = now() - interval '2 hours' WHERE id = $1",
    )
    .bind::<diesel::sql_types::Integer, _>(ticket)
    .execute(&mut conn)
    .expect("first spell");
    let marks = |c: &mut DbConnection| {
        columns::table
            .find(ticket)
            .select((
                columns::sla_response_breached_at,
                columns::sla_resolution_breached_at,
            ))
            .first::<(Option<chrono::NaiveDateTime>, Option<chrono::NaiveDateTime>)>(c)
            .expect("marks")
    };
    let first = marks(&mut conn);
    assert!(first.0.is_some() && first.1.is_some());

    set_sla(&mut conn, "none");
    assert_eq!(marks(&mut conn), first, "switching off keeps them");
    let again = set_sla(&mut conn, "auto");
    assert_eq!(marks(&mut conn), first, "switching on again keeps them");
    let started = again.sla_clock_started_at.expect("the new spell started");
    assert!(
        started > first.1.expect("mark"),
        "the new spell began after"
    );

    // The timers count the new spell: not breached, targets ahead.
    let pill = backend::services::sla::pill_json_for_ticket(&mut conn, &again);
    for timer in ["response", "resolution"] {
        assert_eq!(pill[timer]["breached"], false, "{timer}: {pill}");
    }
    let target: Option<chrono::NaiveDateTime> = columns::table
        .find(ticket)
        .select(columns::sla_resolution_target_at)
        .first(&mut conn)
        .expect("target");
    assert!(target.expect("a target") > chrono::Utc::now().naive_utc());
}
