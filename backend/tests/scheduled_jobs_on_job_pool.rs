//! Every scheduled job runs cleanly on the pool production runs it on.
//!
//! The scheduler's registry (`backend::workers::scheduled_jobs`) is the job
//! list, so a new job is run here as soon as it is registered, and fails the
//! test until it is listed below as seeded or not exercised. Each job runs
//! once on `TestDb::job_pool` (the `nosdesk_app` role, no workspace pinned,
//! every checkout scrubbed), against data that gives it real work. A job must
//! neither return an error nor log a warning or error: several jobs catch a
//! failed row and only log it, so the log is where a silent failure shows.
//!
//! Its own binary: the partition jobs run their DDL over
//! `MIGRATION_DATABASE_URL`, as production's do, and setting that for one
//! test's database is only safe in a process of its own.

#![allow(clippy::expect_used)]

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use diesel::prelude::*;
use diesel::sql_types::{Integer, Uuid as SqlUuid};
use tokio::sync::RwLock;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::Layer;
use uuid::Uuid;

use backend::models::{NewNotification, NewTicket, NewWebhookDelivery};
use backend::repository::user_helpers::{find_or_create_guest_user, GuestUserResult};
use backend::services::notifications::NotificationService;
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

type Conn = backend::db::DbConnection;

/// Jobs this test seeds work for.
const SEEDED: &[&str] = &[
    "active_sessions.cleanup",
    "refresh_tokens.cleanup",
    "workspace_exports.cleanup",
    "notifications.digest",
    "notifications.auto_archive",
    "sync.partition_provisioner",
    "csp_reports.prune",
    "idempotency_keys.prune",
    "outbound_emails.sweep_leases",
    "security_events.prune",
    "webhook_deliveries.prune",
    "audit_log.drop_old_partitions",
    "users.purge_soft_deleted",
    "erasure_ledger.expire_keys",
    "erasure_ledger.retry_cleanup",
    "workspaces.purge_archived",
    "workspaces.purge_files",
    "sla.detect_breaches",
    "asset_loans.due_reminders",
    "guest_residue.cleanup",
    "attachments.sweep_unattached",
    "import_history.prune",
    "workspace_imports.prune",
    "helpdesk_import_copies.sweep",
    "rules.budget_sweep",
    "rules.elapsed_fire",
    "rules.elapsed_reconcile",
    "outbound_emails.prune_bodies",
    "channel_messages.prune_headers",
    "inbound_dead_letters.prune",
    "notifications.prune_archived",
    "search_query_log.prune",
    "email_raw.prune",
];

/// Jobs that still run here, but with nothing to do, and why.
const NOT_EXERCISED: &[(&str, &str)] = &[
    ("msgraph.delta_sync", "needs a Microsoft Graph tenant"),
    ("ldap.nightly_reconcile", "needs an LDAP directory"),
    ("dkim.reverify_domains", "needs DNS for a sending domain"),
    (
        "sync_actions.drop_old_partitions",
        "keeps everything unless SYNC_ACTIONS_RETENTION_DAYS is set; tests/it/partition_prune.rs covers the drop",
    ),
    (
        "users.backfill_thumbnails",
        "needs avatar image files in storage",
    ),
    (
        "branding.email_logo_copies",
        "needs logo image files in storage",
    ),
    (
        "upload_spool.sweep",
        "sweeps local spool files, not the database; services::upload_intake tests cover it",
    ),
    (
        "knowledge_gaps.detect",
        "needs ticket clusters and search history to find a gap",
    ),
    (
        "location.address_pins",
        "needs LOCATION_ENABLED and address packs; tests/address_pins.rs runs it",
    ),
    (
        "exchange_rates.refresh",
        "fetches over the network where wanted, and nothing here wants it; tests/it/exchange_rates.rs covers the fetch with a fixture",
    ),
    (
        "approvals.timeouts",
        "needs a workspace approval period and a pending approval; tests/it covers the approval flow",
    ),
];

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<String>>>);

struct Render<'a>(&'a mut String);
impl Visit for Render<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0.push_str(&format!(" {}={value:?}", field.name()));
    }
}

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Capture {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        if *event.metadata().level() <= Level::WARN {
            let mut line = format!(
                "{} {}:",
                event.metadata().level(),
                event.metadata().target()
            );
            event.record(&mut Render(&mut line));
            self.0.lock().expect("capture").push(line);
        }
    }
}

fn pinned<T>(conn: &mut Conn, ws: i32, f: impl FnOnce(&mut Conn) -> QueryResult<T>) -> T {
    let actor = ActorContext::system("test:job_pool_seed").with_workspace(ws);
    with_actor_context::<_, diesel::result::Error>(conn, &actor, f).expect("seed")
}

fn exec(conn: &mut Conn, sql: &str) {
    diesel::sql_query(sql)
        .execute(conn)
        .unwrap_or_else(|e| panic!("{sql}: {e}"));
}

fn count(conn: &mut Conn, sql: &str) -> i64 {
    #[derive(QueryableByName)]
    struct N {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        n: i64,
    }
    diesel::sql_query(sql)
        .get_result::<N>(conn)
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
        .n
}

#[derive(QueryableByName)]
struct Id {
    #[diesel(sql_type = Integer)]
    id: i32,
}

/// What the seed made, for checking the jobs did their work.
struct Seeded {
    guest: Uuid,
    guest_request: i32,
    soft_deleted: Uuid,
    old_delivery: i32,
    archived_workspace: i32,
    overdue_ticket: i32,
    clock_ticket: i32,
    loan: i32,
    old_import: Uuid,
    failed_import: Uuid,
    old_workspace_import: Uuid,
    stalled_workspace_import: Uuid,
}

fn seed(conn: &mut Conn) -> Seeded {
    let ws = common::seed_two_workspaces(conn);
    let (a, b) = (ws.a.workspace_id, ws.b.workspace_id);
    // The SLA sweep has a breach to stamp only where SLA runs.
    common::sla_on(conn, a);

    // Sessions, refresh tokens, idempotency keys and security events past
    // their windows.
    exec(
        conn,
        &format!(
            "INSERT INTO active_sessions (user_uuid, created_at, expires_at, proven_by) \
             VALUES ('{}', now() - interval '2 days', now() - interval '1 day', 'account')",
            ws.a.admin_uuid
        ),
    );
    exec(
        conn,
        &format!(
            "INSERT INTO refresh_tokens (token_hash, user_uuid, expires_at) \
             VALUES ('expired-token-hash', '{}', now() - interval '1 day')",
            ws.a.admin_uuid
        ),
    );
    exec(
        conn,
        "INSERT INTO idempotency_keys (key, response_body, response_status, created_at) \
         VALUES ('old-key', '{}'::jsonb, 200, now() - interval '3 days')",
    );
    // An erasure whose keys have been kept their 90 days, and whose files
    // and search documents were never recorded gone.
    exec(
        conn,
        &format!(
            "INSERT INTO erasure_ledger (workspace_id, person_uuid, scope, basis, engine_version, \
                                         address_hashes, key_id, certificate, keys_expire_at, \
                                         erased_at, cleanup) \
             VALUES ({a}, NULL, 'workspace', 'workspace_action', 1, ARRAY['hash'], 'v1', \
                     '{{}}'::jsonb, now() - interval '1 day', now() - interval '91 days', \
                     jsonb_build_object('person', gen_random_uuid(), 'photo_keys', '[]'::jsonb, \
                                        'ticket_files', '[]'::jsonb, 'tickets', '[]'::jsonb, \
                                        'comments', '[]'::jsonb))"
        ),
    );
    exec(
        conn,
        "INSERT INTO security_events (event_type, created_at) \
         VALUES ('login', now() - interval '400 days')",
    );

    // A rules budget row from a chain of events past the budget's retention.
    pinned(conn, a, |c| {
        diesel::sql_query(
            "INSERT INTO ticket_rule_runs (root_id, ticket_id, rule_id, sync_id, fired_at) \
             VALUES (gen_random_uuid(), 1, 1, 1, now() - interval '3 days')",
        )
        .execute(c)
    });

    // Workspace A: a stale export, an old CSP report, an expired send lease,
    // an old read notification, a digest-due notification, an old webhook
    // delivery, an overdue SLA ticket and an overdue loan.
    pinned(conn, a, |c| {
        diesel::sql_query(
            "INSERT INTO workspace_export_jobs (workspace_id, status, created_at) \
             VALUES ($1, 'processing', now() - interval '2 hours')",
        )
        .bind::<Integer, _>(a)
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO csp_reports (dedup_hash, effective_directive, document_uri, disposition, \
                                      first_seen_at, last_seen_at) \
             VALUES (repeat('a', 64), 'script-src', 'https://desk.test/', 'enforce', \
                     now() - interval '60 days', now() - interval '60 days')",
        )
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO outbound_emails (recipient, subject, body_text, message_id, status, \
                                          lease_token, lease_expires_at) \
             VALUES ('someone@example.test', 'Hi', 'Hi', '<lease@desk.test>', 'sending', \
                     gen_random_uuid(), now() - interval '1 hour')",
        )
        .execute(c)
    });
    let type_id: i32 = {
        use backend::schema::notification_types;
        notification_types::table
            .select(notification_types::id)
            .order(notification_types::id)
            .first(conn)
            .expect("a notification type")
    };
    let notification = |title: &str| NewNotification {
        uuid: Uuid::now_v7(),
        user_uuid: ws.a.member_uuid,
        notification_type_id: type_id,
        entity_type: "ticket".to_string(),
        entity_id: 1,
        title: title.to_string(),
        body: None,
        metadata: None,
        channels_delivered: serde_json::json!([]),
        interrupts: true,
        source_sync_id: None,
        actor_uuid: None,
    };
    {
        use backend::schema::{notification_preferences, notifications, user_emails};
        diesel::insert_into(user_emails::table)
            .values((
                user_emails::user_uuid.eq(ws.a.member_uuid),
                user_emails::email.eq("member.a@example.test"),
                user_emails::email_type.eq("personal"),
                user_emails::is_primary.eq(true),
                user_emails::is_verified.eq(true),
            ))
            .execute(conn)
            .expect("member email");
        diesel::insert_into(notification_preferences::table)
            .values((
                notification_preferences::user_uuid.eq(ws.a.member_uuid),
                notification_preferences::notification_type_id.eq(type_id),
                notification_preferences::channel.eq("email"),
                notification_preferences::enabled.eq(true),
                notification_preferences::frequency.eq(Some("digest")),
                notification_preferences::workspace_id.eq(a),
            ))
            .execute(conn)
            .expect("digest preference");
        let old = notification("Old and read");
        let due = notification("Waiting for the digest");
        let long_archived = notification("Archived long ago");
        pinned(conn, a, |c| {
            let old_id: i32 = diesel::insert_into(notifications::table)
                .values(old)
                .returning(notifications::id)
                .get_result(c)?;
            diesel::sql_query(
                "UPDATE notifications SET is_read = true, created_at = now() - interval '60 days' \
                 WHERE id = $1",
            )
            .bind::<Integer, _>(old_id)
            .execute(c)?;
            diesel::insert_into(notifications::table)
                .values(due)
                .execute(c)?;
            let archived_id: i32 = diesel::insert_into(notifications::table)
                .values(long_archived)
                .returning(notifications::id)
                .get_result(c)?;
            diesel::sql_query(
                "UPDATE notifications SET is_read = true, archived_at = now() - interval '200 days', \
                                          created_at = now() - interval '300 days' WHERE id = $1",
            )
            .bind::<Integer, _>(archived_id)
            .execute(c)
        });
    }
    let old_delivery = pinned(conn, a, |c| {
        let d = backend::repository::webhooks::create_delivery(
            c,
            NewWebhookDelivery {
                webhook_id: ws.a.webhook_id,
                event_type: common::FIXTURE_WEBHOOK_EVENT.to_string(),
                payload: serde_json::json!({ "id": 1 }),
                request_headers: None,
                attempt_number: 1,
                next_retry_at: None,
            },
        )?;
        diesel::sql_query(
            "UPDATE webhook_deliveries SET created_at = now() - interval '45 days' WHERE id = $1",
        )
        .bind::<Integer, _>(d.id)
        .execute(c)?;
        Ok(d.id)
    });
    // Being worked on and a month old: late by the policy, which the sweep
    // checks before it stamps, as well as by its stored target.
    let overdue_ticket = pinned(conn, a, |c| {
        use backend::schema::tickets;
        let state = backend::repository::workflow_states::first_in_category(
            c,
            backend::models::WorkflowStateCategory::Active,
        )?;
        let id: i32 = diesel::insert_into(tickets::table)
            .values(&NewTicket {
                title: "Printer on fire".into(),
                workflow_state_id: state.id,
                assignee_uuid: Some(ws.a.admin_uuid),
                ..Default::default()
            })
            .returning(tickets::id)
            .get_result(c)?;
        diesel::update(tickets::table.find(id))
            .set((
                tickets::created_at.eq(chrono::Utc::now().naive_utc() - chrono::Duration::days(30)),
                tickets::sla_response_target_at.eq(Some(
                    chrono::Utc::now().naive_utc() - chrono::Duration::hours(1),
                )),
            ))
            .execute(c)?;
        Ok(id)
    });
    // A live time-elapsed rule and a ticket whose clock came due an hour ago.
    let clock_ticket = pinned(conn, a, |c| {
        use backend::schema::tickets;
        let state = backend::repository::workflow_states::default_state(c)?;
        let rule = diesel::sql_query(
            "INSERT INTO rules (workspace_id, name, trigger_kind, trigger_config, conditions, actions, state) \
             VALUES (current_setting('app.workspace_id')::integer, \
                     'Escalate waiting clocks', 'time_elapsed', \
                     '{\"clock_name\": \"since_created\", \"minutes\": 60}', \
                     '{\"kind\": \"leaf\", \"field\": \"ticket.title\", \"op\": \"contains\", \"value\": \"clock\"}', \
                     '[{\"kind\": \"set_priority\", \"config\": {\"priority\": \"high\"}}]', \
                     'live') RETURNING id",
        )
        .get_result::<Id>(c)?
        .id;
        let id: i32 = diesel::insert_into(tickets::table)
            .values(&NewTicket {
                title: "Waiting on a clock".into(),
                workflow_state_id: state.id,
                ..Default::default()
            })
            .returning(tickets::id)
            .get_result(c)?;
        diesel::sql_query(
            "UPDATE tickets SET created_at = now() - interval '2 hours' WHERE id = $1",
        )
        .bind::<Integer, _>(id)
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO ticket_elapsed_queue (ticket_id, rule_id, clock_name, clock_started_at, due_at) \
             SELECT id, $2, 'since_created', created_at, created_at + interval '1 hour' \
               FROM tickets WHERE id = $1",
        )
        .bind::<Integer, _>(id)
        .bind::<Integer, _>(rule)
        .execute(c)?;
        Ok(id)
    });
    let loan = pinned(conn, a, |c| {
        let asset = diesel::sql_query(
            "INSERT INTO assets (name, kind) VALUES ('Loaner laptop', 'generic') RETURNING id",
        )
        .get_result::<Id>(c)?
        .id;
        Ok(diesel::sql_query(
            "INSERT INTO asset_loans (asset_id, borrower_user_uuid, due_back, status_before) \
             VALUES ($1, $2, current_date - 1, 'available') RETURNING id",
        )
        .bind::<Integer, _>(asset)
        .bind::<SqlUuid, _>(ws.a.member_uuid)
        .get_result::<Id>(c)?
        .id)
    });

    // Copies past their schedules: a sent email's body, an inbound message's
    // headers, a dead letter, a notification archived long ago, a search,
    // and the stored original of an inbound reply.
    exec(
        conn,
        "INSERT INTO inbound_dead_letters (envelope_recipient, from_address, s3_key, reason, received_at) \
         VALUES ('nobody@inbound.test', 'old@example.test', 'inbound/old', 'no_route', \
                 now() - interval '40 days')",
    );
    pinned(conn, a, |c| {
        diesel::sql_query(
            "INSERT INTO outbound_emails (recipient, subject, body_text, message_id, status, \
                                          headers_json, created_at) \
             VALUES ('old@example.test', 'Old', 'Hi Old', '<old-body@desk.test>', 'sent', \
                     '{\"To\": \"old@example.test\"}', now() - interval '100 days')",
        )
        .execute(c)?;
        // Queued all this time: it won't be sent now.
        diesel::sql_query(
            "INSERT INTO outbound_emails (recipient, subject, body_text, message_id, status, created_at) \
             VALUES ('old@example.test', 'Old', 'Hi again', '<old-pending@desk.test>', 'pending', \
                     now() - interval '100 days')",
        )
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO channels (provider, name, config) VALUES ('email_imap', 'Old mail', '{}'::jsonb)",
        )
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO channel_messages (channel_id, external_id, direction, from_address, \
                                           raw_metadata, received_at) \
             SELECT max(id), '<old-headers@example.test>', 'inbound', 'old@example.test', \
                    '{\"headers\": [[\"From\", \"Old <old@example.test>\"], [\"List-Id\", \"news\"]]}', \
                    now() - interval '100 days' FROM channels",
        )
        .execute(c)?;
        // Held for review and never processed: it goes whole.
        diesel::sql_query(
            "INSERT INTO channel_messages (channel_id, external_id, direction, from_address, \
                                           raw_metadata, received_at) \
             SELECT max(id), '<old-held@example.test>', 'inbound', 'old@example.test', \
                    '{\"headers\": [], \"held\": {\"reason\": \"own_address\"}}', \
                    now() - interval '100 days' FROM channels",
        )
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO search_query_log (user_uuid, query_raw, query_norm, result_count, searched_at) \
             VALUES ($1, 'Old search', 'old search', 0, now() - interval '100 days')",
        )
        .bind::<SqlUuid, _>(ws.a.admin_uuid)
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO comments (content, ticket_id, user_uuid, raw_source_uri, created_at) \
             SELECT 'Old mail', id, $1, 'email_raw/old.eml', now() - interval '100 days' \
               FROM tickets ORDER BY id LIMIT 1",
        )
        .bind::<SqlUuid, _>(ws.a.admin_uuid)
        .execute(c)
    });

    // A reply upload nobody attached, past the claim window.
    pinned(conn, a, |c| {
        diesel::sql_query(
            "INSERT INTO attachments (url, name, uploaded_by, created_at) \
             VALUES ('/uploads/temp/unattached.png', 'unattached.png', $1, \
                     now() - interval '2 days')",
        )
        .bind::<SqlUuid, _>(ws.a.admin_uuid)
        .execute(c)
    });

    // An import committed past its 30 days, and a refused upload as old.
    #[derive(QueryableByName)]
    struct JobId {
        #[diesel(sql_type = SqlUuid)]
        id: Uuid,
    }
    let (old_import, failed_import) = pinned(conn, a, |c| {
        let old = diesel::sql_query(
            "INSERT INTO import_jobs (job_type, status, filename, file_path, completed_at, \
                                      source, row_results) \
             VALUES ('assets', 'done', 'old.csv', '', now() - interval '45 days', \
                     '{\"format\": \"csv\", \"header_row\": 1, \"headers\": [], \"row_count\": 0}', \
                     '{\"phase\": \"committed\", \"rows\": []}') RETURNING id",
        )
        .get_result::<JobId>(c)?
        .id;
        let failed = diesel::sql_query(
            "INSERT INTO import_jobs (job_type, status, filename, file_path, updated_at) \
             VALUES ('assets', 'failed', 'refused.csv', '', now() - interval '45 days') RETURNING id",
        )
        .get_result::<JobId>(c)?
        .id;
        Ok((old, failed))
    });

    // A workspace import finished past its 30 days, and one whose check went
    // silent.
    let (old_workspace_import, stalled_workspace_import) = pinned(conn, a, |c| {
        let old = diesel::sql_query(
            "INSERT INTO workspace_import_jobs (runner, state, applied_at, updated_at, report) \
             VALUES ('owner', 'imported', now() - interval '45 days', now() - interval '45 days', \
                     '{\"plan\": {\"people\": [{\"name\": \"Ada\"}]}}') RETURNING id",
        )
        .get_result::<JobId>(c)?
        .id;
        let stalled = diesel::sql_query(
            "INSERT INTO workspace_import_jobs (runner, state, updated_at) \
             VALUES ('owner', 'checking', now() - interval '1 hour') RETURNING id",
        )
        .get_result::<JobId>(c)?
        .id;
        Ok((old, stalled))
    });

    // Workspace B: an unconfirmed request, its unused guest account and an
    // abandoned upload, all past their windows; and a member soft-deleted
    // long ago.
    let guest = pinned(conn, b, |c| {
        match find_or_create_guest_user(c, b, "abandoned@jobpool.test", "Guest", None)? {
            GuestUserResult::Created(u) => Ok(u.uuid),
            _ => panic!("expected a new guest"),
        }
    });
    let guest_request = pinned(conn, b, |c| {
        use backend::schema::tickets;
        let state = backend::repository::workflow_states::default_state(c)?;
        let id: i32 = diesel::insert_into(tickets::table)
            .values(&NewTicket {
                title: "Printer".into(),
                workflow_state_id: state.id,
                requester_uuid: Some(guest),
                verification_state: Some("pending".to_string()),
                ..Default::default()
            })
            .returning(tickets::id)
            .get_result(c)?;
        diesel::sql_query(
            "UPDATE tickets SET created_at = now() - interval '15 days' WHERE id = $1",
        )
        .bind::<Integer, _>(id)
        .execute(c)?;
        diesel::sql_query(
            "UPDATE users SET created_at = now() - interval '15 days' WHERE uuid = $1",
        )
        .bind::<SqlUuid, _>(guest)
        .execute(c)?;
        diesel::sql_query(
            "INSERT INTO attachments (url, name, created_at) \
             VALUES ('/uploads/tickets/abandoned.png', 'abandoned.png', now() - interval '2 days')",
        )
        .execute(c)?;
        Ok(id)
    });
    let soft_deleted = ws.b.member_uuid;
    diesel::sql_query("UPDATE users SET deleted_at = now() - interval '400 days' WHERE uuid = $1")
        .bind::<SqlUuid, _>(soft_deleted)
        .execute(conn)
        .expect("soft-delete");

    // A workspace archived past its grace window, and an audit_log month
    // long past retention.
    let archived_workspace = common::mint_workspace(conn, "archived-long-ago", "Archived");
    exec(
        conn,
        &format!(
            "UPDATE workspaces SET archived_at = now() - interval '60 days' WHERE id = {archived_workspace}"
        ),
    );
    exec(
        conn,
        "CREATE TABLE audit_log_2020_01 PARTITION OF audit_log \
         FOR VALUES FROM ('2020-01-01') TO ('2020-02-01')",
    );

    Seeded {
        guest,
        guest_request,
        soft_deleted,
        old_delivery,
        archived_workspace,
        overdue_ticket,
        clock_ticket,
        loan,
        old_import,
        failed_import,
        old_workspace_import,
        stalled_workspace_import,
    }
}

#[actix_web::test]
async fn every_scheduled_job_runs_cleanly_on_the_job_pool() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    // Boot provisions the current months' partitions before anything writes,
    // so rows never land in the default partition; do the same here.
    backend::sync::partitions::ensure_partitions(&mut conn, 60).expect("partitions");
    let seeded = seed(&mut conn);
    drop(conn);
    // Production runs partition DDL over the schema-owning migration role.
    std::env::set_var("MIGRATION_DATABASE_URL", db.url());
    // A helpdesk import copy whose job no longer exists, in a root of the
    // test's own.
    let copies = tempfile::tempdir().expect("copies root");
    std::env::set_var(
        backend::services::imports::helpdesk::workdir::WORK_DIR_ENV,
        copies.path(),
    );
    let orphan = copies
        .path()
        .join("1")
        .join(uuid::Uuid::now_v7().to_string());
    std::fs::create_dir_all(&orphan).expect("orphan copy");

    let job_pool = db.job_pool();
    let tmp = tempfile::tempdir().expect("temp search dir");
    let search =
        Arc::new(backend::services::search::SearchService::new(tmp.path(), &pool).expect("search"));
    let notifications = Arc::new(NotificationService::new(
        job_pool.clone(),
        Arc::new(RwLock::new(HashMap::new())),
    ));
    let jobs = backend::workers::scheduled_jobs(
        job_pool,
        search,
        notifications,
        Arc::new(backend::services::location::LocationService::disabled()),
        "http://desk.test".to_string(),
    );

    let names: Vec<&str> = jobs.iter().map(|j| j.name).collect();
    let unlisted: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| !SEEDED.contains(n) && !NOT_EXERCISED.iter().any(|(m, _)| m == n))
        .collect();
    assert!(
        unlisted.is_empty(),
        "new scheduled jobs: seed work for them here, or list why not: {unlisted:?}"
    );
    let stale: Vec<&str> = SEEDED
        .iter()
        .copied()
        .chain(NOT_EXERCISED.iter().map(|(n, _)| *n))
        .filter(|n| !names.contains(n))
        .collect();
    assert!(
        stale.is_empty(),
        "listed jobs no longer registered: {stale:?}"
    );

    let capture = Capture::default();
    let logged = capture.0.clone();
    common::tracing_capture_ready();
    let _guard = tracing::subscriber::set_default(tracing_subscriber::registry().with(capture));
    let mut failures = Vec::new();
    for mut job in jobs {
        logged.lock().expect("capture").clear();
        let result = (job.run)().await;
        let lines = std::mem::take(&mut *logged.lock().expect("capture"));
        if let Err(e) = result {
            failures.push(format!("{}: returned {e:#}", job.name));
        }
        for line in lines {
            failures.push(format!("{}: logged {line}", job.name));
        }
    }
    drop(_guard);
    assert!(
        failures.is_empty(),
        "jobs failed on the job pool:\n{}",
        failures.join("\n")
    );

    // And they did the work they were given.
    assert!(!orphan.exists(), "an orphaned helpdesk import copy swept");
    let mut conn = pool.get().expect("conn");
    let gone = |conn: &mut Conn, what: &str, sql: String| {
        assert_eq!(count(conn, &sql), 0, "{what}");
    };
    gone(
        &mut conn,
        "expired session pruned",
        "SELECT count(*) AS n FROM active_sessions WHERE expires_at < now()".into(),
    );
    gone(
        &mut conn,
        "expired refresh token pruned",
        "SELECT count(*) AS n FROM refresh_tokens WHERE expires_at < now()".into(),
    );
    gone(
        &mut conn,
        "expired erasure ledger keys cleared",
        "SELECT count(*) AS n FROM erasure_ledger WHERE address_hashes IS NOT NULL".into(),
    );
    gone(
        &mut conn,
        "unfinished erasure cleanup retried",
        "SELECT count(*) AS n FROM erasure_ledger WHERE cleaned_at IS NULL".into(),
    );
    gone(
        &mut conn,
        "old idempotency key pruned",
        "SELECT count(*) AS n FROM idempotency_keys WHERE key = 'old-key'".into(),
    );
    gone(
        &mut conn,
        "old rules budget row swept",
        "SELECT count(*) AS n FROM ticket_rule_runs".into(),
    );
    gone(
        &mut conn,
        "old security event pruned",
        "SELECT count(*) AS n FROM security_events WHERE created_at < now() - interval '365 days'"
            .into(),
    );
    gone(
        &mut conn,
        "stale export failed",
        "SELECT count(*) AS n FROM workspace_export_jobs WHERE status = 'processing'".into(),
    );
    gone(
        &mut conn,
        "old CSP report pruned",
        "SELECT count(*) AS n FROM csp_reports".into(),
    );
    gone(
        &mut conn,
        "expired send lease swept",
        "SELECT count(*) AS n FROM outbound_emails WHERE status = 'sending'".into(),
    );
    gone(
        &mut conn,
        "old read notification archived",
        "SELECT count(*) AS n FROM notifications WHERE is_read AND archived_at IS NULL".into(),
    );
    gone(&mut conn, "digest sent", "SELECT count(*) AS n FROM notifications WHERE title = 'Waiting for the digest' AND NOT (channels_delivered @> '[\"email\"]'::jsonb)".into());
    gone(
        &mut conn,
        "old webhook delivery pruned",
        format!(
            "SELECT count(*) AS n FROM webhook_deliveries WHERE id = {}",
            seeded.old_delivery
        ),
    );
    gone(
        &mut conn,
        "expired audit_log month dropped",
        "SELECT count(*) AS n FROM pg_class WHERE relname = 'audit_log_2020_01'".into(),
    );
    gone(
        &mut conn,
        "soft-deleted user purged",
        format!(
            "SELECT count(*) AS n FROM users WHERE uuid = '{}'",
            seeded.soft_deleted
        ),
    );
    gone(
        &mut conn,
        "archived workspace purged",
        format!(
            "SELECT count(*) AS n FROM workspaces WHERE id = {}",
            seeded.archived_workspace
        ),
    );
    gone(
        &mut conn,
        "deleted workspace's files purged",
        "SELECT count(*) AS n FROM workspace_file_purges WHERE completed_at IS NULL".into(),
    );
    gone(
        &mut conn,
        "SLA breach stamped",
        format!(
            "SELECT count(*) AS n FROM tickets WHERE id = {} AND sla_response_breached_at IS NULL",
            seeded.overdue_ticket
        ),
    );
    gone(
        &mut conn,
        "due time-elapsed rule fired once, and the reconcile queued nothing more",
        format!(
            "SELECT count(*) AS n FROM tickets WHERE id = {0} AND (priority <> 'high' \
             OR (SELECT count(*) FROM rule_applications WHERE ticket_id = {0} AND status = 'succeeded') <> 1 \
             OR EXISTS (SELECT 1 FROM ticket_elapsed_queue WHERE ticket_id = {0}))",
            seeded.clock_ticket
        ),
    );
    gone(
        &mut conn,
        "overdue loan reminded",
        format!(
            "SELECT count(*) AS n FROM asset_loans WHERE id = {} AND overdue_notified_at IS NULL",
            seeded.loan
        ),
    );
    gone(
        &mut conn,
        "unconfirmed request removed",
        format!(
            "SELECT count(*) AS n FROM tickets WHERE id = {}",
            seeded.guest_request
        ),
    );
    gone(
        &mut conn,
        "abandoned upload removed",
        "SELECT count(*) AS n FROM attachments WHERE name = 'abandoned.png'".into(),
    );
    gone(
        &mut conn,
        "unattached reply upload removed",
        "SELECT count(*) AS n FROM attachments WHERE name = 'unattached.png'".into(),
    );
    gone(
        &mut conn,
        "old import pruned",
        format!(
            "SELECT count(*) AS n FROM import_jobs WHERE id = '{}' \
             AND (pruned_at IS NULL OR row_results IS NOT NULL)",
            seeded.old_import
        ),
    );
    gone(
        &mut conn,
        "refused upload deleted",
        format!(
            "SELECT count(*) AS n FROM import_jobs WHERE id = '{}'",
            seeded.failed_import
        ),
    );
    gone(
        &mut conn,
        "old workspace import pruned",
        format!(
            "SELECT count(*) AS n FROM workspace_import_jobs WHERE id = '{}' \
             AND (pruned_at IS NULL OR report->'plan' ? 'people')",
            seeded.old_workspace_import
        ),
    );
    gone(
        &mut conn,
        "stalled workspace import put back",
        format!(
            "SELECT count(*) AS n FROM workspace_import_jobs WHERE id = '{}' \
             AND state <> 'uploaded'",
            seeded.stalled_workspace_import
        ),
    );
    gone(
        &mut conn,
        "an old sent email's body and headers let go",
        "SELECT count(*) AS n FROM outbound_emails WHERE message_id = '<old-body@desk.test>' \
         AND (body_pruned_at IS NULL OR body_text <> '' OR headers_json <> '{}'::jsonb)"
            .into(),
    );
    gone(
        &mut conn,
        "an old inbound message's headers let go, its automated mark kept",
        "SELECT count(*) AS n FROM channel_messages WHERE external_id = '<old-headers@example.test>' \
         AND (raw_metadata ? 'headers' OR NOT raw_metadata @> '{\"automated\": true}'::jsonb)"
            .into(),
    );
    gone(
        &mut conn,
        "mail queued 90 days lets go of its body and is never sent",
        "SELECT count(*) AS n FROM outbound_emails WHERE message_id = '<old-pending@desk.test>' \
         AND (body_pruned_at IS NULL OR body_text <> '' OR status <> 'dead')"
            .into(),
    );
    gone(
        &mut conn,
        "old unprocessed held message removed",
        "SELECT count(*) AS n FROM channel_messages WHERE external_id = '<old-held@example.test>'"
            .into(),
    );
    gone(
        &mut conn,
        "old dead letter pruned",
        "SELECT count(*) AS n FROM inbound_dead_letters WHERE s3_key = 'inbound/old'".into(),
    );
    gone(
        &mut conn,
        "notification archived long ago pruned",
        "SELECT count(*) AS n FROM notifications WHERE title = 'Archived long ago'".into(),
    );
    gone(
        &mut conn,
        "old search pruned",
        "SELECT count(*) AS n FROM search_query_log WHERE query_norm = 'old search'".into(),
    );
    gone(
        &mut conn,
        "old original message let go",
        "SELECT count(*) AS n FROM comments WHERE raw_source_uri = 'email_raw/old.eml'".into(),
    );
    gone(
        &mut conn,
        "unused guest account removed",
        format!(
            "SELECT count(*) AS n FROM users WHERE uuid = '{}'",
            seeded.guest
        ),
    );
}
