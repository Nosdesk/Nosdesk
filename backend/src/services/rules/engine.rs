//! The rules engine's event consumer: runs the rules with an event trigger
//! when a ticket is created, updated or replied to.
//!
//! `tr_sync_actions_rule_event_outbox` queues the `sync_actions` rows a rule
//! trigger reads, in a workspace with a live or dry-run event rule. This loop
//! claims them the way the notification outbox's dispatcher does (`FOR UPDATE
//! SKIP LOCKED`, a lease, backoff, a dead letter) and, for each event, runs the
//! rules of its trigger in priority order. Each rule runs in a transaction of
//! its own as the system actor `rules_engine:<rule_id>` (see
//! [`repository::rules::run_rule_on_ticket`]).
//!
//! An event maps to one trigger: `ticket.created` to `ticket_created`, a
//! ticket field write to `ticket_updated` (which runs only the rules whose
//! `trigger_config.changed_fields_include` names a changed field, or is
//! empty), and a public `comment.created` to `ticket_replied` (by
//! `trigger_config.reply_kind`: customer, agent or any). The message a
//! ticket was opened with is not a reply. An imported ticket's creation runs
//! nothing.
//!
//! A plugin's event (aggregate `plugin`, emitted by the plugin through a
//! member's session) maps to `plugin_event` when its payload names a ticket
//! (`data.event.ticket_id`), and runs the rules whose `trigger_config` names
//! that plugin and event type. It runs only if the plugin may read the
//! ticket: the plugin is still active and declares the event, it was granted
//! `ticket:read`, and the member it emitted for is staff (an agent or above)
//! and can see the ticket. Otherwise nothing runs and nothing is counted. A
//! run's `condition_evaluation` names that member in `emitted_by`.
//!
//! A ticket held for approval or merged is turned away before any rule runs;
//! that leaves no application row, only a count on each rule it would have
//! run. So does a live rule whose conditions aren't met. A held request's
//! creation rules never run from its `ticket.created` (`rules_held_at`); the
//! approval that lets it go ahead releases them (`rules_released_at`) and
//! queues its `ticket.approval_decided` to run them, once. A dry-run rule runs
//! in shadow: it records what it would do (a skip too) and changes nothing,
//! and its `stop_processing` stops nothing.
//!
//! Once an event's rules have had their turn, the time-elapsed clocks of
//! its ticket are read again (`elapsed::maintain_ticket`): a reply, a change
//! of state, assignee or due date, or a close moves or removes the ticket's
//! rows in `ticket_elapsed_queue`.
//!
//! A chain of events (rule A's write is rule B's event) keeps the root
//! event's id as its correlation id, and each rule runs at most once per
//! chain on a ticket (decision D4, `ticket_rule_runs`).
//!
//! Delivery is at least once. A transient database error (a lost connection,
//! a serialization failure, a deadlock, a lock or statement timeout, an
//! exhausted pool) stops the event where it is and retries it with backoff,
//! leaving no row; the rules that already ran hold their budget slots for the
//! event and are skipped on the retry. On the last attempt the error is
//! recorded as a `failed` row like any other and the event is dead-lettered.
//! A deterministic error (a refused step, an assignee who can't work tickets)
//! writes a `failed` row at once, and the next rule runs.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::sql_types::{
    Array, BigInt, Bool, Integer, Jsonb, Nullable, SmallInt, Text, Timestamptz,
};
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio_postgres::AsyncMessage;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::db::{DbConnection, Pool};
use crate::models::{NewRuleApplication, Rule, RuleApplicationStatus, RuleState, RuleTriggerKind};
use crate::repository::rules::{
    self as repo, ApplyContext, ApplyError, ApplySource, OriginatingEvent, RunBudget, SkipCount,
};
use crate::services::rules::conditions::{self, EventFacts, TicketFacts};
use crate::services::search::SearchService;
use crate::sync::actor::ActorContext;
use crate::sync::session::with_actor_context;

const POLL_SECS: u64 = 2;
const BATCH: i64 = 100;
pub const MAX_ATTEMPTS: i16 = 8;
const STALE_CLAIM_SECS: i64 = 300;
/// An event recorded this long before it was queued was backdated (seed-demo
/// rewrites `occurred_at`, and moving a row across a month re-fires the
/// trigger), so it is acknowledged without running. A rerun is exempt.
const BACKDATED_SECS: i64 = 600;
/// An event queued longer ago than this is acknowledged without running:
/// rules act on the ticket as it is now, and a day-late run surprises more
/// than it helps.
const MAX_AGE_SECS: i64 = 24 * 60 * 60;
/// How long the budget remembers a rule's run in a chain of events: past an
/// event's whole retry span and [`MAX_AGE_SECS`], so a retried or late event
/// still finds what its chain already ran.
pub const BUDGET_RETENTION_HOURS: i64 = 48;
/// How long a rule run waits for the ticket's lock before giving up with a
/// transient error.
const LOCK_TIMEOUT: Duration = Duration::from_secs(10);

/// Backoff after the `attempts`-th failure.
pub(crate) fn backoff_secs(attempts: i16) -> i64 {
    match attempts {
        ..=1 => 1,
        2 => 10,
        3 => 60,
        4 => 600,
        _ => 3600,
    }
}

#[derive(QueryableByName, Debug)]
pub struct Claimed {
    #[diesel(sql_type = BigInt)]
    pub sync_id: i64,
    #[diesel(sql_type = SmallInt)]
    pub attempts: i16,
    #[diesel(sql_type = Bool)]
    pub rerun: bool,
    #[diesel(sql_type = Timestamptz)]
    pub enqueued_at: DateTime<Utc>,
    #[diesel(sql_type = Nullable<Integer>)]
    pub workspace_id: Option<i32>,
    #[diesel(sql_type = Nullable<diesel::sql_types::Uuid>)]
    pub event_uuid: Option<Uuid>,
    #[diesel(sql_type = Nullable<Text>)]
    pub event_type: Option<String>,
    #[diesel(sql_type = Nullable<Text>)]
    pub aggregate_id: Option<String>,
    #[diesel(sql_type = Nullable<Jsonb>)]
    pub data: Option<Value>,
    #[diesel(sql_type = Nullable<diesel::sql_types::Uuid>)]
    pub correlation_id: Option<Uuid>,
    #[diesel(sql_type = Nullable<Timestamptz>)]
    pub occurred_at: Option<DateTime<Utc>>,
    #[diesel(sql_type = Nullable<Array<Nullable<Text>>>)]
    pub groups: Option<Vec<Option<String>>>,
    #[diesel(sql_type = Nullable<BigInt>)]
    pub xid8: Option<i64>,
    #[diesel(sql_type = Nullable<Text>)]
    pub aggregate: Option<String>,
    #[diesel(sql_type = Nullable<Text>)]
    pub actor_kind: Option<String>,
    #[diesel(sql_type = Nullable<Text>)]
    pub actor_ref: Option<String>,
}

/// Claim due rows and load their source events in one short transaction. A
/// row whose `sync_actions` source is gone comes back with null columns and
/// is acknowledged.
pub fn claim_batch(conn: &mut DbConnection) -> QueryResult<Vec<Claimed>> {
    diesel::sql_query(
        r#"
        WITH due AS (
            SELECT sync_id FROM rule_event_outbox
            WHERE dead_at IS NULL
              AND next_attempt_at <= now()
              AND (claimed_at IS NULL OR claimed_at < now() - make_interval(secs => $1))
            ORDER BY sync_id
            LIMIT $2
            FOR UPDATE SKIP LOCKED
        ),
        claimed AS (
            UPDATE rule_event_outbox o
               SET claimed_at = now(), attempts = o.attempts + 1
              FROM due
             WHERE o.sync_id = due.sync_id
         RETURNING o.sync_id, o.attempts, o.rerun, o.enqueued_at, o.workspace_id
        )
        SELECT c.sync_id, c.attempts, c.rerun, c.enqueued_at,
               s.workspace_id, s.event_uuid, s.event_type, s.aggregate_id, s.data,
               s.correlation_id, s.occurred_at, s.groups, s.xid8,
               s.aggregate::text AS aggregate, s.actor_kind::text AS actor_kind, s.actor_ref
          FROM claimed c
          LEFT JOIN sync_actions s
                 ON s.sync_id = c.sync_id AND s.workspace_id = c.workspace_id
         ORDER BY c.sync_id
        "#,
    )
    .bind::<diesel::sql_types::Double, _>(STALE_CLAIM_SECS as f64)
    .bind::<BigInt, _>(BATCH)
    .load(conn)
}

/// Delete handled rows.
pub fn ack(conn: &mut DbConnection, sync_ids: &[i64]) -> QueryResult<usize> {
    use crate::schema::rule_event_outbox::dsl::*;
    if sync_ids.is_empty() {
        return Ok(0);
    }
    diesel::delete(rule_event_outbox.filter(sync_id.eq_any(sync_ids))).execute(conn)
}

/// Reschedule a row after its `attempt`-th failure, or dead-letter it.
pub fn fail(
    conn: &mut DbConnection,
    id: i64,
    attempt: i16,
    error_kind: &str,
) -> QueryResult<usize> {
    use crate::schema::rule_event_outbox::dsl::*;
    let dead = attempt >= MAX_ATTEMPTS;
    diesel::update(rule_event_outbox.filter(sync_id.eq(id)))
        .set((
            claimed_at.eq(None::<DateTime<Utc>>),
            next_attempt_at.eq(Utc::now() + chrono::Duration::seconds(backoff_secs(attempt))),
            last_error.eq(Some(error_kind.to_string())),
            dead_at.eq(if dead { Some(Utc::now()) } else { None }),
        ))
        .execute(conn)
}

/// Relay a rule's public reply to the requester's channel once the run has
/// committed: the enqueue a reply posted from the ticket gets. Loads the
/// ticket and comment fresh in the ticket's workspace. Internal notes and
/// replies the rule didn't mark public don't relay.
pub fn relay_reply(
    pool: &Pool,
    workspace_id: i32,
    ticket_id: i32,
    comment_id: i32,
) -> Result<(), String> {
    let (comment, ticket) =
        crate::sync::session::run_in_workspace(pool, "rules:reply_relay", workspace_id, |conn| {
            Ok((
                crate::repository::comments::get_comment_by_id(conn, comment_id)?,
                crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let public = comment
        .channel_metadata
        .as_ref()
        .and_then(|m| m.get("visibility"))
        .and_then(Value::as_str)
        == Some("public");
    if comment.is_internal || !public {
        return Ok(());
    }
    crate::services::channels::outbound::enqueue_for_comment(ticket, comment, pool.clone(), false);
    debug!(comment_id, "rule reply enqueued for channel relay");
    Ok(())
}

/// What a claimed event came to.
enum Handled {
    /// Every rule it runs had its turn; acknowledge it.
    Done,
    /// Try it again later, or dead-letter it on its last attempt.
    Again(&'static str),
}

/// The trigger an event serves and what its rules read from it.
struct Event {
    kind: RuleTriggerKind,
    ticket_id: i32,
    /// For a reply, the comment and its author.
    comment: Option<(i32, Uuid)>,
    changed_fields: Vec<String>,
    /// The approval that released a held request's creation rules, which
    /// runs them in place of its `ticket.created`.
    release: bool,
    /// For a plugin's event, the plugin and who it emitted for.
    plugin: Option<PluginSource>,
}

/// The plugin a `plugin_event` came from.
#[derive(Debug, Clone, PartialEq)]
struct PluginSource {
    plugin_uuid: Uuid,
    event_type: String,
    /// The member whose session the plugin emitted through.
    emitter: Option<Uuid>,
}

impl PluginSource {
    /// Whether a `plugin_event` rule's settings name this plugin and event.
    fn takes(&self, rule: &Rule) -> bool {
        let config = &rule.trigger_config;
        rule.trigger_kind == RuleTriggerKind::PluginEvent
            && config
                .get("plugin_uuid")
                .and_then(Value::as_str)
                .and_then(|u| Uuid::parse_str(u).ok())
                == Some(self.plugin_uuid)
            && config.get("event_type").and_then(Value::as_str) == Some(self.event_type.as_str())
    }
}

impl Event {
    /// `None` for an event no trigger runs on: an internal note, a ticket
    /// update that changed nothing, an event the outbox doesn't queue.
    fn read(event_type: &str, aggregate_id: Option<&str>, data: &Value) -> Option<Self> {
        let int = |v: Option<&Value>| {
            v.and_then(Value::as_i64)
                .and_then(|n| i32::try_from(n).ok())
        };
        let ticket_id = || aggregate_id.and_then(|id| id.parse::<i32>().ok());
        match event_type {
            // A held request's approval is queued only to release it: its
            // creation rules run now (`ticket_approvals::release_held_rules`).
            "ticket.created" | "ticket.approval_decided" => Some(Self {
                kind: RuleTriggerKind::TicketCreated,
                ticket_id: ticket_id()?,
                comment: None,
                changed_fields: Vec::new(),
                release: event_type == "ticket.approval_decided",
                plugin: None,
            }),
            "comment.created" => {
                if data.get("is_internal").and_then(Value::as_bool) != Some(false) {
                    return None;
                }
                // Old mail a newly connected mailbox brought in is history,
                // not a reply anyone is waiting on.
                if data["created_via"]["imported"].as_bool() == Some(true) {
                    return None;
                }
                let author = data
                    .get("user_uuid")
                    .and_then(Value::as_str)
                    .and_then(|u| Uuid::parse_str(u).ok())?;
                Some(Self {
                    kind: RuleTriggerKind::TicketReplied,
                    ticket_id: int(data.get("ticket_id"))?,
                    comment: Some((int(data.get("id"))?, author)),
                    changed_fields: Vec::new(),
                    release: false,
                    plugin: None,
                })
            }
            // Reordering a ticket within a day is no change a rule reacts
            // to (the outbox doesn't queue it either), nor is a reply moving
            // its last activity: the reply's own event runs the reply rules.
            crate::repository::tickets::RANK_CHANGED
            | crate::repository::tickets::LAST_ACTIVITY_MOVED => None,
            t if t.starts_with("ticket.") => {
                let changed_fields: Vec<String> = data
                    .get("changed_fields")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|f| f.as_str().map(str::to_string))
                    .collect();
                // An update that set fields to the values they had changed
                // nothing a rule could react to.
                if changed_fields.is_empty() {
                    return None;
                }
                Some(Self {
                    kind: RuleTriggerKind::TicketUpdated,
                    ticket_id: ticket_id()?,
                    comment: None,
                    changed_fields,
                    release: false,
                    plugin: None,
                })
            }
            _ => None,
        }
    }

    /// A plugin's event: `None` unless the plugin itself recorded it and its
    /// payload names a ticket.
    fn from_plugin(
        event_type: &str,
        aggregate_id: Option<&str>,
        actor_kind: Option<&str>,
        actor_ref: Option<&str>,
        data: &Value,
    ) -> Option<Self> {
        if actor_kind != Some("plugin") {
            return None;
        }
        let ticket_id = data
            .get("event")
            .and_then(|e| e.get("ticket_id"))
            .and_then(Value::as_i64)
            .and_then(|n| i32::try_from(n).ok())?;
        Some(Self {
            kind: RuleTriggerKind::PluginEvent,
            ticket_id,
            comment: None,
            changed_fields: Vec::new(),
            release: false,
            plugin: Some(PluginSource {
                plugin_uuid: Uuid::parse_str(aggregate_id?).ok()?,
                event_type: event_type.to_string(),
                emitter: actor_ref.and_then(crate::services::plugins::access::event_emitter),
            }),
        })
    }
}

/// The ticket whose time-elapsed clocks an event may move: a ticket's own
/// events (created, updated, approved) and its public replies. A plugin's
/// event changes no clock.
fn clock_ticket(
    aggregate: Option<&str>,
    event_type: &str,
    aggregate_id: Option<&str>,
    data: &Value,
) -> Option<i32> {
    if aggregate == Some("plugin") {
        return None;
    }
    if event_type == "comment.created" {
        return data
            .get("ticket_id")
            .and_then(Value::as_i64)
            .and_then(|n| i32::try_from(n).ok());
    }
    if event_type.starts_with("ticket.") {
        return aggregate_id.and_then(|id| id.parse().ok());
    }
    None
}

/// Whether `rule`'s trigger settings take an event with these changed
/// fields and reply kind. An update rule runs when the update changed a
/// field its trigger names. With none named it runs on any change to a
/// field its conditions read, since only such a change can bring a ticket
/// into its conditions (plan, "Lifecycle: event-triggered fire"); a rule
/// whose conditions read no ticket field runs on any change. A reply rule
/// with no reply kind takes the editor's default, a requester's reply.
fn trigger_takes(rule: &Rule, changed_fields: &[String], reply_kind: Option<&str>) -> bool {
    let changed = |field: &str| changed_fields.iter().any(|c| c == field);
    match rule.trigger_kind {
        RuleTriggerKind::TicketUpdated => {
            let named: Vec<&str> = rule
                .trigger_config
                .get("changed_fields_include")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            if !named.is_empty() {
                return named.into_iter().any(changed);
            }
            let reads: Vec<&str> = rule
                .reads_set
                .iter()
                .flatten()
                .map(String::as_str)
                .collect();
            reads.is_empty() || reads.into_iter().any(changed)
        }
        RuleTriggerKind::TicketReplied => {
            match rule
                .trigger_config
                .get("reply_kind")
                .and_then(Value::as_str)
                .unwrap_or("customer")
            {
                "any" => true,
                wanted => Some(wanted) == reply_kind,
            }
        }
        // Runs on its plugin's events only (`PluginSource::takes`).
        RuleTriggerKind::PluginEvent => false,
        _ => true,
    }
}

/// An event's ticket, ready for its rules.
struct Prepared {
    rules: Vec<Rule>,
    facts: TicketFacts,
    event: EventFacts,
    /// The event came from an automated email.
    automated_source: bool,
}

pub struct Dispatcher {
    pool: Pool,
    search: Option<Arc<SearchService>>,
    lock_timeout: Duration,
}

impl Dispatcher {
    pub fn new(pool: Pool, search: Option<Arc<SearchService>>) -> Self {
        Self {
            pool,
            search,
            lock_timeout: LOCK_TIMEOUT,
        }
    }

    /// Wait at most `timeout` for a ticket's lock before a rule run gives up
    /// with a transient error.
    pub fn with_lock_timeout(mut self, timeout: Duration) -> Self {
        self.lock_timeout = timeout;
        self
    }

    pub fn spawn(
        self,
        database_url: Option<String>,
        shutdown: tokio_util::sync::CancellationToken,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            info!("rules engine dispatcher started");
            tokio::select! {
                _ = shutdown.cancelled() => info!("rules engine dispatcher: shutting down"),
                _ = self.run(database_url) => {}
            }
        })
    }

    async fn run(&self, database_url: Option<String>) {
        let (wake_tx, mut wake_rx) = mpsc::channel::<()>(8);
        if let Some(url) = database_url {
            tokio::spawn(listen(url, wake_tx));
        }
        let mut interval = tokio::time::interval(Duration::from_secs(POLL_SECS));
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                w = wake_rx.recv() => { if w.is_none() { interval.tick().await; } }
            }
            // Drain until a batch comes back short.
            loop {
                match self.dispatch_batch().await {
                    Ok(n) if n as i64 >= BATCH => continue,
                    Ok(_) => break,
                    Err(e) => {
                        warn!(error = %e, "rules engine: batch failed");
                        break;
                    }
                }
            }
        }
    }

    /// Claim due events, run their rules, acknowledge or reschedule them.
    /// Returns how many were claimed, so the caller knows whether to go
    /// again.
    pub async fn dispatch_batch(&self) -> Result<usize, String> {
        // cross-tenant: the outbox is a queue across every workspace; each
        // event runs under its own workspace pin below.
        let claimed = crate::sync::session::background_run(
            &self.pool,
            "background:rule_event_outbox_claim",
            claim_batch,
        )
        .map_err(|e| e.to_string())?;
        if claimed.is_empty() {
            return Ok(0);
        }
        let count = claimed.len();
        let mut done: Vec<i64> = Vec::new();
        let mut again: Vec<(i64, i16, &'static str)> = Vec::new();
        for row in &claimed {
            match self.handle(row) {
                Handled::Done => done.push(row.sync_id),
                Handled::Again(kind) => again.push((row.sync_id, row.attempts, kind)),
            }
        }
        // cross-tenant: acknowledgements and reschedules are queue rows in
        // every workspace.
        crate::sync::session::background_run(
            &self.pool,
            "background:rule_event_outbox_ack",
            move |conn| {
                ack(conn, &done)?;
                for (sync_id, attempts, kind) in &again {
                    fail(conn, *sync_id, *attempts, kind)?;
                }
                Ok(())
            },
        )
        .map_err(|e| e.to_string())?;
        Ok(count)
    }

    /// One claimed event, start to end.
    fn handle(&self, row: &Claimed) -> Handled {
        let (Some(workspace_id), Some(event_uuid), Some(event_type), Some(data), Some(occurred_at)) = (
            row.workspace_id,
            row.event_uuid,
            row.event_type.as_deref(),
            row.data.as_ref(),
            row.occurred_at,
        ) else {
            // The source row is gone; there is nothing to run on.
            return Handled::Done;
        };
        // Not a workspace event yet (a guest ticket waiting for its submitter
        // to confirm): the workspace sees its events once it's confirmed.
        if !crate::sync::groups::has_workspace_audience(row.groups.as_deref().unwrap_or(&[])) {
            return Handled::Done;
        }
        let handled = self.run_event(row, workspace_id, event_uuid, event_type, data, occurred_at);
        // Once the event's rules have had their turn, the ticket's
        // time-elapsed clocks catch up with it, however old the event.
        if matches!(handled, Handled::Done) {
            if let Some(ticket_id) = clock_ticket(
                row.aggregate.as_deref(),
                event_type,
                row.aggregate_id.as_deref(),
                data,
            ) {
                self.maintain_clocks(workspace_id, ticket_id);
            }
        }
        handled
    }

    /// Run an event's rules.
    fn run_event(
        &self,
        row: &Claimed,
        workspace_id: i32,
        event_uuid: Uuid,
        event_type: &str,
        data: &Value,
        occurred_at: DateTime<Utc>,
    ) -> Handled {
        let now = Utc::now();
        if !row.rerun && (row.enqueued_at - occurred_at).num_seconds() > BACKDATED_SECS {
            debug!(
                sync_id = row.sync_id,
                "rules engine: backdated event; acknowledged"
            );
            return Handled::Done;
        }
        if (now - row.enqueued_at).num_seconds() > MAX_AGE_SECS {
            debug!(
                sync_id = row.sync_id,
                "rules engine: event too old; acknowledged"
            );
            return Handled::Done;
        }
        let event = if row.aggregate.as_deref() == Some("plugin") {
            Event::from_plugin(
                event_type,
                row.aggregate_id.as_deref(),
                row.actor_kind.as_deref(),
                row.actor_ref.as_deref(),
                data,
            )
        } else {
            Event::read(event_type, row.aggregate_id.as_deref(), data)
        };
        let Some(event) = event else {
            return Handled::Done;
        };
        let mut conn = match self.pool.get() {
            Ok(conn) => conn,
            Err(e) => {
                warn!(error = %e, "rules engine: no connection");
                return Handled::Again("pool");
            }
        };
        let reader = ActorContext::system("rules_engine").with_workspace(workspace_id);
        let prepared =
            match with_actor_context(&mut conn, &reader, |c| prepare(c, &event, row.xid8)) {
                Ok(Some(prepared)) => prepared,
                Ok(None) => return Handled::Done,
                Err(e) => {
                    warn!(sync_id = row.sync_id, error = %e, "rules engine: event not read");
                    return Handled::Again("prepare");
                }
            };
        let run = Run {
            workspace_id,
            sync_id: row.sync_id,
            event_uuid,
            event_type,
            // The chain's root: the event a cascade started from.
            root_id: row.correlation_id.unwrap_or(event_uuid),
            last_attempt: row.attempts >= MAX_ATTEMPTS,
        };
        self.run_rules(&mut conn, &run, &event, prepared)
    }

    /// Bring the ticket's time-elapsed rows in line with it. A failure is
    /// logged: the daily reconcile repairs the rows.
    fn maintain_clocks(&self, workspace_id: i32, ticket_id: i32) {
        if let Err(e) = crate::sync::session::run_in_workspace(
            &self.pool,
            "rules_engine:clocks",
            workspace_id,
            |c| super::elapsed::maintain_ticket(c, workspace_id, ticket_id),
        ) {
            warn!(ticket_id, error = %e, "rules engine: time-elapsed clocks not updated");
        }
    }

    /// Run the event's rules in order.
    fn run_rules(
        &self,
        conn: &mut DbConnection,
        run: &Run,
        event: &Event,
        prepared: Prepared,
    ) -> Handled {
        let Prepared {
            rules,
            mut facts,
            event: event_facts,
            automated_source,
        } = prepared;
        let reader = ActorContext::system("rules_engine").with_workspace(run.workspace_id);
        let observer = self
            .search
            .as_ref()
            .map(|s| s as &dyn crate::repository::tickets::TicketUpdatedObserver);
        let mut gave_up = false;
        for rule in &rules {
            let shadow = rule.state == RuleState::DryRun;
            let actor = run.actor(rule.id);
            let predicate = match conditions::compile(&rule.conditions, rule.trigger_kind) {
                Ok(p) => p,
                Err(e) => {
                    // Checked at save, so only a rule saved before the check.
                    let reason = format!("The conditions can't be evaluated: {e}");
                    if let Err(e) = record(
                        conn,
                        &actor,
                        run,
                        rule,
                        event.ticket_id,
                        RuleApplicationStatus::Failed,
                        None,
                        Some(reason),
                    ) {
                        return again(run, "record", &e);
                    }
                    continue;
                }
            };
            let matched = predicate.matches(&facts, Some(&event_facts));
            let mut evaluation = json!({
                "matched": matched,
                "trigger": rule.trigger_kind.as_str(),
                "event_type": run.event_type,
                "changed_fields": event_facts.changed_fields,
                "reply_kind": event_facts.reply_kind,
            });
            // A plugin's event: the staff member it was emitted for.
            if let Some(emitter) = event.plugin.as_ref().and_then(|p| p.emitter) {
                evaluation["emitted_by"] = json!(emitter);
            }
            if !matched {
                let recorded = if shadow {
                    record(
                        conn,
                        &actor,
                        run,
                        rule,
                        event.ticket_id,
                        RuleApplicationStatus::SkippedConditionUnmet,
                        Some(evaluation),
                        None,
                    )
                } else {
                    with_actor_context(conn, &reader, |c| {
                        repo::count_skips(c, &[rule.id], SkipCount::ConditionUnmet).map(|_| ())
                    })
                };
                if let Err(e) = recorded {
                    return again(run, "record", &e);
                }
                continue;
            }
            let ctx = ApplyContext {
                shadow,
                originating_event: Some(OriginatingEvent {
                    id: run.event_uuid,
                    kind: run.event_type.to_string(),
                }),
                condition_evaluation: Some(evaluation.clone()),
                causation_id: Some(run.event_uuid),
                observer,
                budget: Some(RunBudget {
                    root_id: run.root_id,
                    sync_id: run.sync_id,
                }),
                lock_timeout: Some(self.lock_timeout),
                retries: !run.last_attempt,
                automated_source,
                ..ApplyContext::new(&actor, rule.id, event.ticket_id, ApplySource::Event)
            };
            match repo::run_rule_on_ticket(conn, ctx) {
                Ok(outcome) => {
                    if shadow {
                        continue;
                    }
                    self.after_run(conn, run, event.ticket_id, &outcome);
                    if outcome.stop_processing {
                        break;
                    }
                    if outcome.actions_executed > 0 {
                        // The next rule reads the ticket as this one left it.
                        match with_actor_context(conn, &reader, |c| {
                            repo::load_ticket_facts(c, &[event.ticket_id])
                        }) {
                            Ok(mut reloaded) if !reloaded.is_empty() => facts = reloaded.remove(0),
                            Ok(_) => break,
                            Err(e) => return again(run, "prepare", &e),
                        }
                    }
                }
                Err(failed) => match failed.error {
                    // Ran on an earlier attempt at this event and stopped the
                    // rules after it then; otherwise the next rule runs.
                    ApplyError::AlreadyRan { stopped: true, .. } if !shadow => break,
                    ApplyError::TicketNotFound(_) | ApplyError::TicketMerged(_) => break,
                    e if e.is_transient() && !run.last_attempt => {
                        warn!(sync_id = run.sync_id, rule_id = rule.id, error = %e, "rules engine: rule run failed; retrying the event");
                        return Handled::Again("transient");
                    }
                    e if e.is_transient() => {
                        warn!(sync_id = run.sync_id, rule_id = rule.id, error = %e, "rules engine: rule run failed on the last attempt");
                        gave_up = true;
                        // Failed before its preflight (waiting for the
                        // ticket's lock), so the run left no row.
                        if failed.recorded.is_none() {
                            if let Err(e) = record(
                                conn,
                                &actor,
                                run,
                                rule,
                                event.ticket_id,
                                RuleApplicationStatus::Failed,
                                Some(evaluation),
                                Some(e.to_string()),
                            ) {
                                warn!(rule_id = rule.id, error = %e, "rules engine: failed row not written");
                            }
                        }
                    }
                    // Recorded (failed, suppressed) or turned away at the
                    // rule's preflight (no longer live): the next rule runs.
                    _ => {}
                },
            }
        }
        if gave_up {
            Handled::Again("transient")
        } else {
            Handled::Done
        }
    }

    /// After a live run commits: relay its public reply and reindex the
    /// ticket. Failures are logged; the run stands.
    fn after_run(
        &self,
        conn: &mut DbConnection,
        run: &Run,
        ticket_id: i32,
        outcome: &repo::ApplyOutcome,
    ) {
        after_live_run(
            &self.pool,
            self.search.as_ref(),
            conn,
            run.workspace_id,
            ticket_id,
            outcome,
        );
    }
}

/// After an automated live run commits: relay its public reply and reindex
/// the ticket, and the assets whose records it wrote. Failures are logged;
/// the run stands.
pub(crate) fn after_live_run(
    pool: &Pool,
    search: Option<&Arc<SearchService>>,
    conn: &mut DbConnection,
    workspace_id: i32,
    ticket_id: i32,
    outcome: &repo::ApplyOutcome,
) {
    if let Some(comment_id) = outcome.comment_id {
        if let Err(e) = relay_reply(pool, workspace_id, ticket_id, comment_id) {
            warn!(error = %e, comment_id, "rules engine: reply relay enqueue failed");
        }
    }
    let Some(search) = search else {
        return;
    };
    if outcome.actions_executed == 0 {
        return;
    }
    reindex_record_assets(search, &outcome.record_assets);
    let reader = ActorContext::system("rules_engine").with_workspace(workspace_id);
    match with_actor_context(conn, &reader, |c| {
        let ticket = crate::repository::tickets::get_ticket_by_id(c, ticket_id)?;
        let article =
            crate::repository::article_content::get_article_content_by_ticket_id(c, ticket_id)
                .optional()?;
        Ok::<_, diesel::result::Error>((ticket, article))
    }) {
        Ok((ticket, article)) => {
            use crate::repository::tickets::TicketUpdatedObserver;
            search.ticket_updated(&ticket, article.as_ref())
        }
        Err(e) => warn!(error = %e, ticket_id, "rules engine: post-run reload failed"),
    }
}

/// After a run commits: the search entries of the assets whose records it
/// wrote carry those records' text, so rewrite them.
pub(crate) fn reindex_record_assets(search: &Arc<SearchService>, assets: &[i32]) {
    for asset_id in assets {
        crate::services::search::indexing_tasks::spawn_reindex_device(
            Arc::clone(search),
            *asset_id,
        );
    }
}

/// One event's run through its rules.
struct Run<'a> {
    workspace_id: i32,
    sync_id: i64,
    event_uuid: Uuid,
    event_type: &'a str,
    root_id: Uuid,
    last_attempt: bool,
}

impl Run<'_> {
    /// The system actor a rule's writes are credited to, carrying the
    /// chain's root as its correlation id.
    fn actor(&self, rule_id: i32) -> ActorContext {
        let mut actor = ActorContext::system(format!("rules_engine:{rule_id}"))
            .with_workspace(self.workspace_id);
        actor.correlation_id = Some(self.root_id);
        actor
    }
}

/// Retry the event after a database error outside a rule's run.
fn again(run: &Run, kind: &'static str, error: &diesel::result::Error) -> Handled {
    warn!(sync_id = run.sync_id, error = %error, "rules engine: {kind} failed; retrying the event");
    Handled::Again(kind)
}

/// The event's ticket and the rules it runs, or `None` when none run: no
/// rule takes the event, the ticket is gone, the comment opened the ticket,
/// a plugin's event names a ticket the plugin may not read, or the ticket
/// is held for approval or merged (counted on each rule).
fn prepare(
    conn: &mut DbConnection,
    event: &Event,
    xid8: Option<i64>,
) -> QueryResult<Option<Prepared>> {
    let Some(ticket) =
        crate::repository::tickets::get_ticket_by_id(conn, event.ticket_id).optional()?
    else {
        return Ok(None);
    };
    if let Some(source) = &event.plugin {
        if !crate::repository::plugins::plugin_event_runs_rules(
            conn,
            source.plugin_uuid,
            &source.event_type,
            source.emitter,
            ticket.id,
        )? {
            return Ok(None);
        }
    }
    let mut reply_kind = None;
    let mut reply_author_role = None;
    if let Some((_, author)) = event.comment {
        if let Some(xid8) = xid8 {
            if repo::written_with_ticket(conn, ticket.id, xid8)? {
                return Ok(None);
            }
        }
        let staff =
            crate::repository::comments::is_workspace_staff(conn, author, ticket.workspace_id);
        reply_kind = Some(if staff { "agent" } else { "customer" }.to_string());
        reply_author_role =
            crate::repository::workspaces::get_membership_role(conn, ticket.workspace_id, author)?;
    }
    // An imported ticket is history, not a request: its creation runs no
    // rules.
    if event.kind == RuleTriggerKind::TicketCreated && ticket.is_imported() {
        return Ok(None);
    }
    let rules: Vec<Rule> = repo::event_candidates(conn, event.kind)?
        .into_iter()
        .filter(|rule| match &event.plugin {
            Some(source) => source.takes(rule),
            None => trigger_takes(rule, &event.changed_fields, reply_kind.as_deref()),
        })
        .collect();
    if rules.is_empty() {
        return Ok(None);
    }
    // A held request's creation rules run once, from the approval that
    // released them, never from its `ticket.created`, however the two events
    // are ordered. Other events wait while the workspace holds waiting
    // requests.
    if event.release && ticket.rules_released_at.is_none() {
        return Ok(None);
    }
    let held = match event.kind {
        RuleTriggerKind::TicketCreated => !event.release && ticket.rules_held_at.is_some(),
        _ => crate::repository::ticket_approvals::held_for_approval(conn, &ticket)?,
    };
    if held || crate::repository::ticket_merge::is_merge_source(conn, ticket.id)? {
        let ids: Vec<i32> = rules.iter().map(|r| r.id).collect();
        repo::count_skips(conn, &ids, SkipCount::Preflight)?;
        return Ok(None);
    }
    let Some(facts) = repo::load_ticket_facts(conn, &[ticket.id])?.pop() else {
        return Ok(None);
    };
    let automated_source = match event.kind {
        RuleTriggerKind::TicketCreated | RuleTriggerKind::TicketReplied => {
            crate::repository::channels::automated_inbound(
                conn,
                ticket.id,
                event.comment.map(|(id, _)| id),
            )?
        }
        _ => false,
    };
    Ok(Some(Prepared {
        rules,
        facts,
        event: EventFacts {
            changed_fields: event.changed_fields.clone(),
            reply_kind,
            reply_author_role,
            minutes_since: None,
        },
        automated_source,
    }))
}

/// An application row the engine writes itself, outside a rule's run: a dry
/// run's condition skip, a rule whose conditions can't be evaluated.
#[allow(clippy::too_many_arguments)]
fn record(
    conn: &mut DbConnection,
    actor: &ActorContext,
    run: &Run,
    rule: &Rule,
    ticket_id: i32,
    status: RuleApplicationStatus,
    condition_evaluation: Option<Value>,
    failure_reason: Option<String>,
) -> QueryResult<()> {
    with_actor_context(conn, actor, |c| {
        let rule_version = repo::current_version(c, rule.id)?;
        repo::record_application(
            c,
            NewRuleApplication {
                workspace_id: run.workspace_id,
                rule_id: rule.id,
                rule_version,
                ticket_id,
                status,
                correlation_id: actor.correlation_id,
                actor_uuid: None,
                actor_kind: "system".to_string(),
                originating_event_id: Some(run.event_uuid),
                originating_event_kind: Some(run.event_type.to_string()),
                condition_evaluation,
                actions_taken: None,
                actions_skipped: None,
                failure_reason,
            },
        )
        .map(|_| ())
    })
}

/// Hold a LISTEN connection on `rule_event_outbox_new` and nudge the
/// dispatcher on every notification. Reconnects with backoff; the poll
/// covers the gaps.
async fn listen(database_url: String, wake: mpsc::Sender<()>) {
    let mut backoff = Duration::from_secs(1);
    loop {
        match listen_once(&database_url, &wake).await {
            Ok(()) => backoff = Duration::from_secs(1),
            Err(e) => {
                warn!(error = %e, "rules engine listener disconnected; reconnecting");
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(30));
            }
        }
    }
}

async fn listen_once(database_url: &str, wake: &mpsc::Sender<()>) -> Result<(), anyhow::Error> {
    let (client, mut messages) = crate::db::listen::connect(database_url).await?;
    let wake = wake.clone();
    let driver = tokio::spawn(async move {
        use futures::StreamExt;
        while let Some(msg) = messages.next().await {
            match msg {
                Ok(AsyncMessage::Notification(_)) => {
                    // A full channel means a wake is already pending.
                    let _ = wake.try_send(());
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
    });
    client.batch_execute("LISTEN rule_event_outbox_new").await?;
    debug!("rules engine listening on `rule_event_outbox_new`");
    let _ = driver.await;
    Err(anyhow::anyhow!("notification stream closed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(kind: RuleTriggerKind, trigger_config: Value) -> Rule {
        Rule {
            id: 1,
            workspace_id: 1,
            name: "r".into(),
            description: None,
            trigger_kind: kind,
            trigger_config,
            conditions: json!([]),
            actions: json!([{ "kind": "stop_processing" }]),
            reads_set: Vec::new(),
            writes_set: Vec::new(),
            state: RuleState::Live,
            priority: 100,
            last_fired_at: None,
            fire_count: 0,
            created_by: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            archived_at: None,
            skipped_preflight_count: 0,
            skipped_condition_unmet_count: 0,
        }
    }

    #[test]
    fn backoff_grows_and_caps() {
        assert_eq!(backoff_secs(1), 1);
        assert_eq!(backoff_secs(2), 10);
        assert_eq!(backoff_secs(5), 3600);
        assert_eq!(backoff_secs(50), 3600);
    }

    #[test]
    fn events_map_to_the_trigger_they_serve() {
        let created = Event::read("ticket.created", Some("7"), &json!({ "id": 7 })).unwrap();
        assert_eq!(
            (created.kind, created.ticket_id),
            (RuleTriggerKind::TicketCreated, 7)
        );

        let author = Uuid::now_v7();
        let reply = Event::read(
            "comment.created",
            Some("31"),
            &json!({ "id": 31, "ticket_id": 7, "user_uuid": author, "is_internal": false }),
        )
        .unwrap();
        assert_eq!(reply.kind, RuleTriggerKind::TicketReplied);
        assert_eq!((reply.ticket_id, reply.comment), (7, Some((31, author))));

        let note = json!({ "id": 32, "ticket_id": 7, "user_uuid": author, "is_internal": true });
        assert!(Event::read("comment.created", Some("32"), &note).is_none());
        // Old mail a newly connected mailbox brought in is no reply.
        let history = json!({
            "id": 33, "ticket_id": 7, "user_uuid": author, "is_internal": false,
            "created_via": { "source": "channel:email_imap", "imported": true },
        });
        assert!(Event::read("comment.created", Some("33"), &history).is_none());

        let update = Event::read(
            "ticket.priority_changed",
            Some("7"),
            &json!({ "changed_fields": ["ticket.priority"] }),
        )
        .unwrap();
        assert_eq!(update.kind, RuleTriggerKind::TicketUpdated);
        assert_eq!(update.changed_fields, vec!["ticket.priority".to_string()]);

        // Queued only to release a held request: its creation rules run.
        let released = Event::read(
            "ticket.approval_decided",
            Some("7"),
            &json!({ "approval_state": "approved" }),
        )
        .unwrap();
        assert_eq!(
            (released.kind, released.ticket_id),
            (RuleTriggerKind::TicketCreated, 7)
        );

        let unchanged = json!({ "changed_fields": [] });
        assert!(Event::read("ticket.updated", Some("7"), &unchanged).is_none());

        // A reorder runs no rule, whatever its data says.
        let reordered = json!({ "changed_fields": ["ticket.due_date"], "rank": "a1" });
        assert!(Event::read("ticket.rank_changed", Some("7"), &reordered).is_none());
        // Nor does a reply moving the ticket's last activity.
        let moved = json!({ "id": 7, "updated_at": "2026-11-28T09:00:00", "changed_fields": ["ticket.updated_at"] });
        assert!(Event::read("ticket.last_activity_moved", Some("7"), &moved).is_none());
    }

    #[test]
    fn an_update_rule_runs_on_the_fields_it_names_or_on_any_change() {
        let changed = vec!["ticket.priority".to_string()];
        let any = rule(RuleTriggerKind::TicketUpdated, json!({}));
        let empty = rule(
            RuleTriggerKind::TicketUpdated,
            json!({ "changed_fields_include": [] }),
        );
        let priority = rule(
            RuleTriggerKind::TicketUpdated,
            json!({ "changed_fields_include": ["ticket.title", "ticket.priority"] }),
        );
        let title = rule(
            RuleTriggerKind::TicketUpdated,
            json!({ "changed_fields_include": ["ticket.title"] }),
        );
        assert!(trigger_takes(&any, &changed, None));
        assert!(trigger_takes(&empty, &changed, None));
        assert!(trigger_takes(&priority, &changed, None));
        assert!(!trigger_takes(&title, &changed, None));
    }

    #[test]
    fn with_no_fields_named_an_update_rule_runs_on_a_change_its_conditions_read() {
        let reads = |fields: &[&str]| {
            let mut r = rule(RuleTriggerKind::TicketUpdated, json!({}));
            r.reads_set = fields.iter().map(|f| Some(f.to_string())).collect();
            r
        };
        let changed = vec!["ticket.assignee_uuid".to_string()];
        assert!(!trigger_takes(&reads(&["ticket.priority"]), &changed, None));
        assert!(trigger_takes(
            &reads(&["ticket.assignee_uuid"]),
            &changed,
            None
        ));
        // A field the trigger names runs it whatever the conditions read.
        let mut named = reads(&["ticket.priority"]);
        named.trigger_config = json!({ "changed_fields_include": ["ticket.assignee_uuid"] });
        assert!(trigger_takes(&named, &changed, None));
    }

    #[test]
    fn a_reply_rule_runs_on_the_reply_kind_it_names() {
        let kinds = |config: Value| {
            let r = rule(RuleTriggerKind::TicketReplied, config);
            (
                trigger_takes(&r, &[], Some("customer")),
                trigger_takes(&r, &[], Some("agent")),
            )
        };
        assert_eq!(kinds(json!({ "reply_kind": "customer" })), (true, false));
        assert_eq!(kinds(json!({ "reply_kind": "agent" })), (false, true));
        assert_eq!(kinds(json!({ "reply_kind": "any" })), (true, true));
        assert_eq!(kinds(json!({})), (true, false), "the editor's default");
    }

    #[test]
    fn a_plugin_event_naming_a_ticket_serves_the_plugin_trigger() {
        let plugin = Uuid::now_v7();
        let member = Uuid::now_v7();
        let recorded =
            crate::services::plugins::access::event_emitter_ref("github", &member.to_string());
        let read = |actor_kind: &str, data: Value| {
            Event::from_plugin(
                "github:issue_linked",
                Some(&plugin.to_string()),
                Some(actor_kind),
                Some(&recorded),
                &data,
            )
        };
        let event = read("plugin", json!({ "event": { "ticket_id": 7 } })).unwrap();
        assert_eq!(
            (event.kind, event.ticket_id),
            (RuleTriggerKind::PluginEvent, 7)
        );
        assert_eq!(
            event.plugin,
            Some(PluginSource {
                plugin_uuid: plugin,
                event_type: "github:issue_linked".into(),
                emitter: Some(member),
            })
        );
        // No ticket named, or not by number: nothing runs.
        assert!(read("plugin", json!({ "event": { "issue": 7 } })).is_none());
        assert!(read("plugin", json!({ "event": { "ticket_id": "7" } })).is_none());
        assert!(read("plugin", json!({ "ticket_id": 7 })).is_none());
        // A plugin's lifecycle row, written by a person, is not its event.
        assert!(read("user", json!({ "event": { "ticket_id": 7 } })).is_none());
    }

    #[test]
    fn a_plugin_rule_runs_on_its_own_plugin_and_event_only() {
        let plugin = Uuid::now_v7();
        let source = PluginSource {
            plugin_uuid: plugin,
            event_type: "github:issue_linked".into(),
            emitter: None,
        };
        let config = |uuid: String, event: &str| {
            rule(
                RuleTriggerKind::PluginEvent,
                json!({ "plugin_uuid": uuid, "event_type": event }),
            )
        };
        assert!(source.takes(&config(plugin.to_string(), "github:issue_linked")));
        assert!(source.takes(&config(
            plugin.to_string().to_uppercase(),
            "github:issue_linked"
        )));
        assert!(!source.takes(&config(plugin.to_string(), "github:pr_merged")));
        assert!(!source.takes(&config(Uuid::now_v7().to_string(), "github:issue_linked")));
        assert!(!source.takes(&rule(RuleTriggerKind::PluginEvent, json!({}))));
        // A ticket trigger never takes a plugin's event, nor a plugin
        // trigger a ticket's.
        let mut created = config(plugin.to_string(), "github:issue_linked");
        created.trigger_kind = RuleTriggerKind::TicketCreated;
        assert!(!source.takes(&created));
        assert!(!trigger_takes(
            &config(plugin.to_string(), "github:issue_linked"),
            &["ticket.priority".to_string()],
            None
        ));
    }
}
