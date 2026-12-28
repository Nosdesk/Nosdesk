//! CRUD for the unified rules engine. Phase 1 surface only: list,
//! find, create, update, archive, hard-delete, plus the version /
//! application read paths and the application insert path. The
//! atomic apply lifecycle lives in `repository::rules::apply` (Wave
//! 5); this module is the data access layer the lifecycle and the
//! HTTP handlers call into.
//!
//! Workspace isolation is enforced by Postgres RLS (the
//! `rules_workspace_isolation` and sibling policies in the
//! migration), so the queries below don't add explicit
//! `workspace_id = ?` filters — the session's `app.workspace_id`
//! GUC scopes every read and the `WITH CHECK` clause rejects any
//! write to another workspace. Callers in handler code already
//! resolve the GUC via the request actor context; the helpers here
//! just need the workspace_id to populate `NewRule.workspace_id`
//! on insert.
//!
//! The `reads_set` / `writes_set` derivation tables in plan §11.2
//! live in this module so the self-referential save linter (Wave
//! 4) reads them off a single source of truth.

use diesel::prelude::*;
use diesel::sql_types::BigInt;
use diesel::QueryResult;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{ConditionField, SyncAggregate, SyncOp};
use crate::models::{
    NewComment, NewRule, NewRuleApplication, Rule, RuleApplication, RuleApplicationStatus,
    RuleState, RuleTriggerKind, RuleUpdate, RuleVersion, TicketPriority, TicketUpdate,
};
use crate::repository::comments;
use crate::services::rules::conditions::{ConditionRefs, Predicate, TicketFacts};
use crate::sync::actor::ActorContext;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;
use crate::sync::session::with_actor_context;

// =====================================================================
// reads_set / writes_set derivation (plan §11.2). Pure helpers; the
// repository calls them on every save so the columns stay in sync
// with the conditions and actions trees.
// =====================================================================

/// Walk `conditions` and return the sorted, deduplicated list of
/// `ConditionField` strings the rule reads. Manual rules pass `[]`
/// and get an empty `reads_set` back. Nested-field expansion
/// (`ticket.requester.email` adding both itself and
/// `ticket.requester_uuid`) is applied per the plan's derivation
/// table.
///
/// The return type is `Vec<Option<String>>` because Postgres TEXT[]
/// columns reach Rust through Diesel with nullable elements. The
/// derivation only ever produces real strings; the inner Option is
/// the schema boundary, not a semantic null.
pub fn derive_reads_set(conditions: &Value) -> Vec<Option<String>> {
    let mut out = std::collections::BTreeSet::new();
    collect_condition_fields(conditions, &mut out);
    out.into_iter().map(Some).collect()
}

fn collect_condition_fields(node: &Value, out: &mut std::collections::BTreeSet<String>) {
    // Manual rules: conditions is `[]`. Nothing to walk.
    if node.is_array() && node.as_array().is_some_and(|a| a.is_empty()) {
        return;
    }
    let Some(obj) = node.as_object() else { return };
    let kind = obj.get("kind").and_then(|k| k.as_str()).unwrap_or("");
    match kind {
        "leaf" => {
            if let Some(field) = obj.get("field").and_then(|f| f.as_str()) {
                for expanded in expand_condition_field(field) {
                    out.insert(expanded);
                }
            }
        }
        "and" | "or" => {
            if let Some(children) = obj.get("children").and_then(|c| c.as_array()) {
                for child in children {
                    collect_condition_fields(child, out);
                }
            }
        }
        "not" => {
            if let Some(child) = obj.get("child") {
                collect_condition_fields(child, out);
            }
        }
        _ => {}
    }
}

/// The `reads_set` fields `conditions` reads other than through an
/// is-empty guard: an `is_null` leaf reached from the root through `and`
/// groups only. A rule whose only read of a field it writes is such a guard
/// (assignee is empty, then assign) doesn't meet its conditions again by its
/// own write, so the self-write check and the conflicts inspector leave that
/// field out.
pub fn reads_beyond_guards(conditions: &Value) -> Vec<Option<String>> {
    fn walk(node: &Value, in_and: bool, out: &mut std::collections::BTreeSet<String>) {
        let Some(obj) = node.as_object() else { return };
        match obj.get("kind").and_then(Value::as_str).unwrap_or("") {
            "leaf" if in_and && obj.get("op").and_then(Value::as_str) == Some("is_null") => {}
            "and" => {
                for child in obj
                    .get("children")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    walk(child, in_and, out);
                }
            }
            _ => collect_condition_fields(node, out),
        }
    }
    let mut out = std::collections::BTreeSet::new();
    walk(conditions, true, &mut out);
    out.into_iter().map(Some).collect()
}

/// Plan §11.2 reads_set derivation table, from
/// [`ConditionField::reads`](crate::models::ConditionField::reads). A
/// field name the model doesn't know maps to itself.
fn expand_condition_field(field: &str) -> Vec<String> {
    match ConditionField::parse(field) {
        Some(known) => known.reads().iter().map(|r| r.to_string()).collect(),
        None => vec![field.to_string()],
    }
}

/// Walk `actions` and return the sorted, deduplicated list of
/// ticket-state fields the rule writes. Plan §11.2 derivation
/// table; the synthetic `ticket.comments` key flags reply-style
/// actions so Phase 2's `ticket_replied` trigger can detect
/// rule-replies-to-its-own-reply self-loops.
///
/// Same `Vec<Option<String>>` schema-boundary shape as
/// [`derive_reads_set`].
pub fn derive_writes_set(actions: &Value) -> Vec<Option<String>> {
    let mut out = std::collections::BTreeSet::new();
    let Some(arr) = actions.as_array() else {
        return Vec::new();
    };
    for action in arr {
        let Some(obj) = action.as_object() else {
            continue;
        };
        let Some(kind) = obj.get("kind").and_then(|k| k.as_str()) else {
            continue;
        };
        for w in writes_for_action_kind(kind) {
            out.insert(w.to_string());
        }
    }
    out.into_iter().map(Some).collect()
}

fn writes_for_action_kind(kind: &str) -> &'static [&'static str] {
    match kind {
        "reply" => &[
            "ticket.first_response_at",
            "ticket.updated_at",
            "ticket.comments",
        ],
        "set_status" => &[
            "ticket.workflow_state_id",
            "ticket.workflow_state.category",
            "ticket.resolved_at",
            "ticket.updated_at",
        ],
        "assign" => &["ticket.assignee_uuid", "ticket.updated_at"],
        "unassign" => &["ticket.assignee_uuid", "ticket.updated_at"],
        "add_tags" => &["ticket.tag_ids", "ticket.updated_at"],
        "remove_tags" => &["ticket.tag_ids", "ticket.updated_at"],
        "set_priority" => &["ticket.priority", "ticket.updated_at"],
        // The asset steps write assets and loans, never the ticket, so no
        // condition on a ticket field reads what they change.
        "assign_assets_to_requester" => &["asset.custody"],
        "lend_assets" => &["asset.loan"],
        "return_requester_assets" => &["asset.custody", "asset.loan"],
        "open_asset_record" | "complete_asset_records" => &["asset.record"],
        "apply_macro_template" => &[
            "ticket.first_response_at",
            "ticket.updated_at",
            "ticket.comments",
        ],
        // notify, webhook, stop_processing have no ticket-state
        // writes (outbound side-effects only or engine control).
        _ => &[],
    }
}

// =====================================================================
// List / find. Workspace scoping is via RLS — the queries below
// rely on the session's app.workspace_id GUC and don't repeat it
// in WHERE clauses (matching the existing tenant-table pattern).
// =====================================================================

/// Filter shape for [`list`]. The handler unpacks query params into
/// this; the picker call site uses [`list_pickable_manual`] which
/// hardcodes its own filter.
#[derive(Debug, Default, Clone)]
pub struct ListFilter {
    pub trigger_kind: Option<RuleTriggerKind>,
    pub state: Option<RuleState>,
    pub include_archived: bool,
    pub name_query: Option<String>,
}

/// List rules visible in the current workspace, ordered by priority
/// then name. `archived_at IS NULL` unless `include_archived` is
/// explicitly set (the admin "show archived" toggle).
pub fn list(conn: &mut DbConnection, filter: ListFilter) -> QueryResult<Vec<Rule>> {
    use crate::schema::rules::dsl;
    let mut query = dsl::rules.into_boxed();
    if !filter.include_archived {
        query = query.filter(dsl::archived_at.is_null());
    }
    if let Some(kind) = filter.trigger_kind {
        query = query.filter(dsl::trigger_kind.eq(kind));
    }
    if let Some(state) = filter.state {
        query = query.filter(dsl::state.eq(state));
    }
    if let Some(q) = filter.name_query {
        // `ILIKE %q%` style match for the admin search box. The
        // bound % wrappers go through Diesel's escape path so a
        // literal `%` in the query is treated as literal.
        let pattern = format!("%{}%", q.replace('%', "\\%").replace('_', "\\_"));
        query = query.filter(dsl::name.ilike(pattern));
    }
    query
        .order((dsl::priority.asc(), dsl::name.asc()))
        .load(conn)
}

/// Live, non-archived, manual-trigger rules for the agent toolbar
/// picker (plan §13.4). Phase 1 has no per-ticket condition
/// evaluation since manual rules carry `conditions = []` by the
/// `rules_manual_no_conditions` CHECK.
pub fn list_pickable_manual(conn: &mut DbConnection) -> QueryResult<Vec<Rule>> {
    use crate::schema::rules::dsl;
    dsl::rules
        .filter(dsl::archived_at.is_null())
        .filter(dsl::state.eq(RuleState::Live))
        .filter(dsl::trigger_kind.eq(RuleTriggerKind::Manual))
        .order((dsl::priority.asc(), dsl::name.asc()))
        .load(conn)
}

pub fn find(conn: &mut DbConnection, id: i32) -> QueryResult<Option<Rule>> {
    use crate::schema::rules::dsl;
    dsl::rules.find(id).first(conn).optional()
}

// =====================================================================
// Create / update / archive / hard-delete.
// =====================================================================

/// Result type for write paths that need to distinguish "row not
/// found" and "row not in the right state for this op" from a
/// transient DB error.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error("rule {0} not found")]
    NotFound(i32),
    #[error("rule {0} must be archived before hard delete")]
    NotArchived(i32),
    #[error("database error: {0}")]
    Db(#[from] diesel::result::Error),
}

// sync-pending-wire: needs sync aggregate wiring (rules.created on Insert)
/// Insert a new rule. `reads_set` and `writes_set` are computed
/// from `conditions` / `actions` before insert so the columns stay
/// in sync with the JSONB trees they derive from. Manual rules
/// pass `conditions = []` and get an empty `reads_set` populated.
pub fn create(conn: &mut DbConnection, mut new: NewRule) -> QueryResult<Rule> {
    use crate::schema::rules::dsl;
    new.reads_set = derive_reads_set(&new.conditions);
    new.writes_set = derive_writes_set(&new.actions);
    diesel::insert_into(dsl::rules)
        .values(&new)
        .get_result(conn)
}

// sync-pending-wire: needs sync aggregate wiring (rules.updated on Update)
/// Apply a partial update. If `conditions` or `actions` move,
/// `reads_set` / `writes_set` are recomputed and overwritten on
/// the change set; any explicit set the caller passed is ignored.
/// The migration's BEFORE UPDATE trigger writes a `rule_versions`
/// snapshot and bumps `updated_at`.
pub fn update(
    conn: &mut DbConnection,
    id: i32,
    mut change: RuleUpdate,
) -> Result<Rule, WriteError> {
    use crate::schema::rules::dsl;
    if let Some(ref conditions) = change.conditions {
        change.reads_set = Some(derive_reads_set(conditions));
    }
    if let Some(ref actions) = change.actions {
        change.writes_set = Some(derive_writes_set(actions));
    }
    diesel::update(dsl::rules.find(id))
        .set(&change)
        .get_result::<Rule>(conn)
        .map_err(|e| match e {
            diesel::result::Error::NotFound => WriteError::NotFound(id),
            other => WriteError::Db(other),
        })
}

// sync-pending-wire: needs sync aggregate wiring (rules.archived on Update)
/// Soft-archive. Sets `archived_at = NOW()` and is the only path
/// the admin "Delete" button drives; hard delete requires
/// archived_at to already be set per decision 32 in the plan.
pub fn archive(
    conn: &mut DbConnection,
    id: i32,
    when: chrono::DateTime<chrono::Utc>,
) -> Result<Rule, WriteError> {
    use crate::schema::rules::dsl;
    diesel::update(dsl::rules.find(id))
        .set(dsl::archived_at.eq(Some(when)))
        .get_result::<Rule>(conn)
        .map_err(|e| match e {
            diesel::result::Error::NotFound => WriteError::NotFound(id),
            other => WriteError::Db(other),
        })
}

// sync-pending-wire: needs sync aggregate wiring (rules.restored on Update)
/// Bring an archived rule back as a draft: clears `archived_at` and sets the
/// state to draft, so it can be edited and has to go live again before
/// agents see it. A rule that isn't archived comes back unchanged.
pub fn restore(conn: &mut DbConnection, id: i32) -> Result<Rule, WriteError> {
    use crate::schema::rules::dsl;
    let existing: Rule = dsl::rules.find(id).first(conn).map_err(|e| match e {
        diesel::result::Error::NotFound => WriteError::NotFound(id),
        other => WriteError::Db(other),
    })?;
    if !existing.is_archived() {
        return Ok(existing);
    }
    diesel::update(dsl::rules.find(id))
        .set((
            dsl::archived_at.eq(None::<chrono::DateTime<chrono::Utc>>),
            dsl::state.eq(RuleState::Draft),
        ))
        .get_result::<Rule>(conn)
        .map_err(WriteError::Db)
}

// sync-pending-wire: needs sync aggregate wiring (rules.deleted on Delete)
/// Permanently delete a rule. The caller must have already
/// archived it; we return `NotArchived` rather than implicitly
/// soft-archiving so the admin can't bypass the "review recent
/// activity before destroying it" UX gate by hitting the API
/// directly. Cascades into `rule_versions` and `rule_applications`
/// via the FK.
pub fn hard_delete(conn: &mut DbConnection, id: i32) -> Result<(), WriteError> {
    use crate::schema::rules::dsl;
    let existing: Rule = dsl::rules.find(id).first(conn).map_err(|e| match e {
        diesel::result::Error::NotFound => WriteError::NotFound(id),
        other => WriteError::Db(other),
    })?;
    if existing.archived_at.is_none() {
        return Err(WriteError::NotArchived(id));
    }
    diesel::delete(dsl::rules.find(id)).execute(conn)?;
    Ok(())
}

// =====================================================================
// Versions (read-only; the migration's INSERT/UPDATE triggers do
// the writes).
// =====================================================================

pub fn list_versions(conn: &mut DbConnection, rule_id: i32) -> QueryResult<Vec<RuleVersion>> {
    use crate::schema::rule_versions::dsl;
    dsl::rule_versions
        .filter(dsl::rule_id.eq(rule_id))
        .order(dsl::version.desc())
        .load(conn)
}

pub fn find_version(
    conn: &mut DbConnection,
    rule_id: i32,
    version: i32,
) -> QueryResult<Option<RuleVersion>> {
    use crate::schema::rule_versions::dsl;
    dsl::rule_versions
        .filter(dsl::rule_id.eq(rule_id))
        .filter(dsl::version.eq(version))
        .first(conn)
        .optional()
}

// =====================================================================
// Applications (the audit / recent-activity log).
// =====================================================================

/// Filter shape for [`list_applications`]. The recent-activity
/// admin endpoint unpacks query params into this.
#[derive(Debug, Default, Clone)]
pub struct ApplicationFilter {
    pub rule_id: Option<i32>,
    pub ticket_id: Option<i32>,
    pub status: Option<RuleApplicationStatus>,
    pub actor_uuid: Option<Uuid>,
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    pub to: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: i64,
}

pub fn list_applications(
    conn: &mut DbConnection,
    filter: ApplicationFilter,
) -> QueryResult<Vec<RuleApplication>> {
    use crate::schema::rule_applications::dsl;
    let mut query = dsl::rule_applications.into_boxed();
    if let Some(rid) = filter.rule_id {
        query = query.filter(dsl::rule_id.eq(rid));
    }
    if let Some(tid) = filter.ticket_id {
        query = query.filter(dsl::ticket_id.eq(tid));
    }
    if let Some(status) = filter.status {
        query = query.filter(dsl::status.eq(status));
    }
    if let Some(actor) = filter.actor_uuid {
        query = query.filter(dsl::actor_uuid.eq(actor));
    }
    if let Some(from) = filter.from {
        query = query.filter(dsl::applied_at.ge(from));
    }
    if let Some(to) = filter.to {
        query = query.filter(dsl::applied_at.le(to));
    }
    let limit = filter.limit.clamp(1, 500);
    query.order(dsl::applied_at.desc()).limit(limit).load(conn)
}

pub fn find_application(conn: &mut DbConnection, id: i64) -> QueryResult<Option<RuleApplication>> {
    use crate::schema::rule_applications::dsl;
    dsl::rule_applications.find(id).first(conn).optional()
}

pub fn list_applications_for_ticket(
    conn: &mut DbConnection,
    ticket_id: i32,
) -> QueryResult<Vec<RuleApplication>> {
    use crate::schema::rule_applications::dsl;
    dsl::rule_applications
        .filter(dsl::ticket_id.eq(ticket_id))
        .order(dsl::applied_at.desc())
        .load(conn)
}

// sync-audit-only: rule-application audit row, no entity sync
/// Insert one application row. Called from inside the apply
/// lifecycle's transaction so the row's `correlation_id` matches
/// the audit_log + sync_actions rows the same apply produced.
pub fn record_application(
    conn: &mut DbConnection,
    new: NewRuleApplication,
) -> QueryResult<RuleApplication> {
    use crate::schema::rule_applications::dsl;
    diesel::insert_into(dsl::rule_applications)
        .values(&new)
        .get_result(conn)
}

// =====================================================================
// Apply lifecycle. Mirrors execute_merge's shape: one
// `with_actor_context` transaction per rule and ticket, advisory lock on
// the ticket, preflight under the lock, then the action executors in
// order. Any preflight failure or executor error rolls the whole run
// back; the rule_applications row records what happened.
//
// An agent applies a manual rule ([`apply_manual`]); the rules engine
// runs an automated one as a system actor once its conditions match
// ([`run_rule_on_ticket`]). A rule in dry run runs in shadow: it records
// what it would do and writes nothing else. An automated run that fails
// past its preflight leaves a `failed` row, written after the rollback.
// =====================================================================

/// Pack `(workspace_id, ticket_id)` into a collision-free int64
/// advisory-lock key. Same formula as
/// `repository::ticket_merge::advisory_key`; the helper there is
/// private. We redefine locally rather than expose another crate's
/// private helper through a pub(crate) escape hatch — single
/// expression, no behavioural drift risk.
fn advisory_key(workspace_id: i32, ticket_id: i32) -> i64 {
    ((workspace_id as i64) << 32) | (ticket_id as i64 & 0xffff_ffff)
}

/// One-indexed action position the agent dialog ticks off to skip.
/// `Vec<usize>` of positions, validated against the rule's action
/// list length at the API boundary.
#[derive(Debug, Clone, Default)]
pub struct ApplyOverrides {
    /// Replaces the first `reply` action's body if Some. It is the
    /// template the agent edited in the dialog, so its variable tokens
    /// are filled in like the rule's own body.
    pub body: Option<String>,
    /// Action positions to skip (1-indexed per decision 33).
    pub suppress_actions: Vec<usize>,
}

/// Input to [`apply_manual`]. Built by the handler from the
/// request body + the resolved actor.
#[derive(Debug, Clone)]
pub struct ApplyInput {
    pub rule_id: i32,
    pub ticket_id: i32,
    pub overrides: ApplyOverrides,
}

/// What started a rule run. Each source runs only the trigger kinds it
/// serves: an agent applies manual rules, ticket and plugin events run the
/// event triggers, and the clock runs time-elapsed rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplySource {
    Manual,
    Event,
    Time,
}

impl ApplySource {
    /// Whether a rule with this trigger runs from this source.
    pub fn runs(self, kind: RuleTriggerKind) -> bool {
        match self {
            Self::Manual => kind == RuleTriggerKind::Manual,
            Self::Event => matches!(
                kind,
                RuleTriggerKind::TicketCreated
                    | RuleTriggerKind::TicketUpdated
                    | RuleTriggerKind::TicketReplied
                    | RuleTriggerKind::PluginEvent
            ),
            Self::Time => kind == RuleTriggerKind::TimeElapsed,
        }
    }
}

/// The event an automated run reacts to, recorded on its application row.
#[derive(Debug, Clone)]
pub struct OriginatingEvent {
    pub id: Uuid,
    pub kind: String,
}

/// One rule run on one ticket: an agent's apply ([`apply_manual`]) or an
/// automated fire. Start from [`ApplyContext::new`] and set what the run
/// needs.
pub struct ApplyContext<'a> {
    /// Who the writes are credited to: the agent applying the rule, or the
    /// engine's system actor. Its correlation id goes on every row the run
    /// writes.
    pub actor: &'a ActorContext,
    pub rule_id: i32,
    pub ticket_id: i32,
    pub source: ApplySource,
    /// Record what the rule would do without doing it. A rule in dry run
    /// runs only in shadow, and only a rule in dry run does.
    pub shadow: bool,
    /// The agent's edits in the apply dialog.
    pub overrides: ApplyOverrides,
    /// Recorded on the application row.
    pub originating_event: Option<OriginatingEvent>,
    /// How the rule's conditions evaluated, recorded on the application row.
    pub condition_evaluation: Option<Value>,
    /// Causation of the `ticket.rule_applied` sync action.
    pub causation_id: Option<Uuid>,
    /// Indexes the ticket and, when a step closes a recurring one, its
    /// next occurrence.
    pub observer: Option<&'a dyn crate::repository::tickets::TicketUpdatedObserver>,
    /// The engine's recursion budget (decision D4): before any step runs, the
    /// run takes the rule's slot on the ticket for its chain of events.
    pub budget: Option<RunBudget>,
    /// How long the run waits for the ticket's lock, or for any lock its
    /// statements need; not its commit (see [`LockBound`]). A run that gives
    /// up fails with a transient error, which the engine retries.
    pub lock_timeout: Option<std::time::Duration>,
    /// The caller runs the event again after a transient database error, so
    /// that failure leaves no `failed` row. The engine clears it on an
    /// event's last attempt.
    pub retries: bool,
    /// The event came from an automated email (an auto-reply, a mailing
    /// list), so a rule that would email the requester is suppressed rather
    /// than answer it (plan 11.3).
    pub automated_source: bool,
    /// Checked under the ticket's lock, after the preflight and before any
    /// step: whether the run still goes ahead. A time-elapsed fire re-reads
    /// its clock here, so two fires of one due clock run it once. `false`
    /// ends the run with [`ApplyError::NoLongerDue`], which leaves no row.
    pub recheck: Option<&'a dyn Fn(&mut DbConnection) -> QueryResult<bool>>,
    /// The run is a time rule's warning before a rule that closes the
    /// ticket (`elapsed`): its tags after its email to the requester say the
    /// requester was warned, so they go on only when that email is sent.
    pub warning: bool,
}

/// A run's place in a chain of events: the event the chain started from
/// (`root_id`, carried as the correlation id of every write in the chain)
/// and the event the run reacts to. A rule runs at most once per chain on a
/// ticket, and a chain runs at most [`CHAIN_RULE_CAP`] rules on one ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunBudget {
    pub root_id: Uuid,
    pub sync_id: i64,
}

/// The most rule runs one chain of events makes on one ticket (plan 11.1).
/// Counted per ticket so a bulk edit of many tickets in one request, which
/// shares a correlation id, is not one chain.
pub const CHAIN_RULE_CAP: i64 = 50;

impl<'a> ApplyContext<'a> {
    /// A run that writes, with nothing else recorded.
    pub fn new(actor: &'a ActorContext, rule_id: i32, ticket_id: i32, source: ApplySource) -> Self {
        Self {
            actor,
            rule_id,
            ticket_id,
            source,
            shadow: false,
            overrides: ApplyOverrides::default(),
            originating_event: None,
            condition_evaluation: None,
            causation_id: None,
            observer: None,
            budget: None,
            lock_timeout: None,
            retries: false,
            automated_source: false,
            recheck: None,
            warning: false,
        }
    }
}

/// Counts the apply endpoint returns to the agent dialog.
#[derive(Debug, Clone)]
pub struct ApplyOutcome {
    /// Updated rule row (with the bumped `fire_count`; unchanged after a
    /// shadow run).
    pub rule: Rule,
    /// The application audit row inserted at the end of the txn.
    pub application: RuleApplication,
    /// The `comments.id` of the reply action's row, when the rule
    /// had a reply action and it wasn't suppressed. `None`
    /// otherwise.
    pub comment_id: Option<i32>,
    /// How many actions ran (skip / failure subtracts). None run in
    /// shadow; `application.actions_taken` lists what would have.
    pub actions_executed: usize,
    /// How many actions were skipped via `overrides.suppress_actions`.
    pub actions_suppressed: usize,
    /// The rule has a `stop_processing` step that wasn't suppressed, so
    /// no lower-priority rule runs for the same event.
    pub stop_processing: bool,
    /// The assets whose records the run wrote (opened, completed or
    /// created), once each: their search entries carry the records' text.
    pub record_assets: Vec<i32>,
}

/// Why a run didn't apply.
#[derive(Debug)]
pub struct RunFailed {
    pub error: ApplyError,
    /// The `failed` or `suppressed_*` application row. Only an automated run
    /// that passed its preflight leaves one: an agent sees the error instead,
    /// and a rule or ticket the preflight turned away (gone, no longer live,
    /// merged) has nothing to record. Neither does a run the caller will
    /// retry (a transient error with `retries` set) or one that already ran
    /// for the event. `None` too if writing the row failed (logged).
    pub recorded: Option<Box<RuleApplication>>,
}

/// Why a team assign step failed, as its recorded reason ends. Setup reads
/// it back to say why a routing rule couldn't assign.
pub const NO_ASSIGNABLE_TEAM_MEMBER: &str = "the team has no one who can work tickets";

/// Errors specific to the apply lifecycle. Distinct from
/// [`WriteError`] because handler callers map these to user-facing
/// 400/404/409 codes.
#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    #[error("rule {0} not found")]
    NotFound(i32),
    #[error("rule {0} is not live (current state: {1})")]
    NotLive(i32, &'static str),
    #[error("rule {0} is not a manual-trigger rule")]
    NotManual(i32),
    /// An automated run of a rule whose trigger its source doesn't serve.
    #[error("rule {0} has the {1} trigger, which this run doesn't serve")]
    WrongTrigger(i32, &'static str),
    #[error("ticket {0} not found")]
    TicketNotFound(i32),
    /// Carries the ticket's number.
    #[error("ticket #{0} is merged into another ticket and cannot be modified")]
    TicketMerged(i32),
    #[error("override index {0} is out of range (rule has {1} actions)")]
    InvalidOverrideIndex(usize, usize),
    #[error("rule action [{index}] is not valid for Phase 1: {message}")]
    UnsupportedActionPhase1 { index: usize, message: String },
    #[error("rule action [{index}] failed: {message}")]
    ActionFailed { index: usize, message: String },
    /// The actor's user row was not found or is soft-deleted. Distinct
    /// from a transient DB error so the handler can return 401/410
    /// instead of 500 when an agent's account is revoked between the
    /// JWT validation and the apply transaction.
    #[error("actor user {0} not found or revoked")]
    AgentRevoked(Uuid),
    #[error("actor has no workspace context")]
    MissingWorkspace,
    /// A direct assign step names someone who can't work tickets.
    #[error("{}", crate::repository::tickets::INELIGIBLE_ASSIGNEE)]
    IneligibleAssignee(Uuid),
    /// A team assign step's team has no one who can work tickets.
    #[error("Step {index}: {NO_ASSIGNABLE_TEAM_MEMBER}")]
    NoAssignableTeamMember { index: usize },
    /// An asset step needs the ticket's requester and the ticket has none.
    #[error("Step {index}: the ticket has no requester to give assets to or take them back from")]
    NoRequester { index: usize },
    /// An asset step met an asset in a state the step can't move it from.
    #[error("Step {index}: {message}")]
    AssetRefused { index: usize, message: String },
    /// The rule already ran for this event, on an earlier attempt at it.
    /// `stopped` when that run stopped the rules after it.
    #[error("rule {rule} already ran for this event")]
    AlreadyRan { rule: i32, stopped: bool },
    /// The rule already ran on the ticket earlier in this chain of events.
    #[error("the rule already ran on this ticket in this chain of events")]
    RanInChain,
    /// The chain of events already ran [`CHAIN_RULE_CAP`] rules on the ticket.
    #[error(
        "this chain of events already ran {CHAIN_RULE_CAP} rules on the ticket, the most it may"
    )]
    ChainCap,
    /// A time-elapsed rule's clock, read again under the ticket's lock, is
    /// no longer due: it restarted, stopped, or the rule already fired for it.
    #[error("the rule is no longer due on this ticket")]
    NoLongerDue,
    /// The rule would email the requester in answer to an automated email.
    #[error("the event came from an automated email (an auto-reply or a mailing list), and answering it could start a mail loop")]
    AutomatedSource,
    #[error("database error: {0}")]
    Db(#[from] diesel::result::Error),
}

impl ApplyError {
    /// A database failure that may pass when the run is tried again (see
    /// [`crate::db::is_transient_error`]).
    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Db(e) if crate::db::is_transient_error(e))
    }

    /// The application row an automated run that failed this way leaves,
    /// if any.
    fn recorded_status(&self) -> Option<RuleApplicationStatus> {
        match self {
            Self::AlreadyRan { .. } | Self::NoLongerDue => None,
            Self::RanInChain => Some(RuleApplicationStatus::SuppressedRecursionBudget),
            Self::ChainCap | Self::AutomatedSource => {
                Some(RuleApplicationStatus::SuppressedLoopGuard)
            }
            _ => Some(RuleApplicationStatus::Failed),
        }
    }

    /// Whether the message already names the step it failed at.
    fn names_step(&self) -> bool {
        matches!(
            self,
            Self::ActionFailed { .. }
                | Self::UnsupportedActionPhase1 { .. }
                | Self::NoAssignableTeamMember { .. }
                | Self::NoRequester { .. }
                | Self::AssetRefused { .. }
        )
    }
}

/// Apply one manual rule to one ticket. Atomic: every action runs
/// inside one `with_actor_context` transaction. Pre-flight checks
/// the rule + ticket under the advisory lock so a racing archive
/// or merge can't slip past. On any executor error the whole apply
/// rolls back and the `rule_applications` row is never written
/// (which is the audit-correct behaviour: the failed apply didn't
/// happen). Only a live rule applies: a draft, a paused or an archived
/// one is refused before anything runs, whoever calls.
pub fn apply_manual(
    conn: &mut DbConnection,
    input: ApplyInput,
    actor: &ActorContext,
    observer: Option<&dyn crate::repository::tickets::TicketUpdatedObserver>,
) -> Result<ApplyOutcome, ApplyError> {
    let ctx = ApplyContext {
        overrides: input.overrides,
        observer,
        ..ApplyContext::new(actor, input.rule_id, input.ticket_id, ApplySource::Manual)
    };
    run_rule_on_ticket(conn, ctx).map_err(|failed| failed.error)
}

/// How far a run got before it failed.
#[derive(Default)]
struct RunProgress {
    /// The rule's version, once the preflight passed.
    rule_version: Option<i32>,
    /// The step running, one-indexed.
    step: Option<usize>,
}

/// Run one rule on one ticket, the way [`apply_manual`] does for an agent.
/// The rule must be live, or in dry run for a shadow run, and have a
/// trigger `ctx.source` serves. A shadow run checks each step as the real
/// run would and writes only its `dry_run` application row: no ticket
/// change, no fire count, no sync action. A failed automated run is rolled
/// back, then recorded as a `failed` row in a transaction of its own,
/// unless the error is transient and the caller retries. With a budget, the
/// run first takes its slot for the chain of events, and a run the budget
/// refuses is recorded as suppressed.
pub fn run_rule_on_ticket(
    conn: &mut DbConnection,
    ctx: ApplyContext,
) -> Result<ApplyOutcome, RunFailed> {
    let Some(workspace_id) = ctx.actor.workspace_id else {
        return Err(RunFailed {
            error: ApplyError::MissingWorkspace,
            recorded: None,
        });
    };
    let mut progress = RunProgress::default();
    let error = match with_actor_context(conn, ctx.actor, |conn| {
        under_lock_bound(conn, ctx.lock_timeout, |conn| {
            run_locked(conn, &ctx, workspace_id, &mut progress)
        })
    }) {
        Ok(outcome) => return Ok(outcome),
        Err(error) => error,
    };
    let status = match error.recorded_status() {
        Some(RuleApplicationStatus::Failed) if ctx.retries && error.is_transient() => None,
        status => status,
    };
    let recorded = match (progress.rule_version, status) {
        (Some(rule_version), Some(status)) if ctx.source != ApplySource::Manual => record_failure(
            conn,
            &ctx,
            workspace_id,
            rule_version,
            status,
            &error,
            progress.step,
        ),
        _ => None,
    };
    Err(RunFailed { error, recorded })
}

/// `rule_applications.actor_kind` for `actor`: a person, or the system
/// (the engine, a plugin).
fn application_actor_kind(actor: &ActorContext) -> String {
    match actor.kind {
        crate::sync::actor::ActorKind::User => "user",
        _ => "system",
    }
    .to_string()
}

/// The row for a run that rolled back: `failed`, or a suppression. Its own
/// transaction, as the run's actor, so it carries the run's correlation id.
/// A failed or loop-guarded run still takes its budget slot, so a retried
/// event doesn't record it twice.
fn record_failure(
    conn: &mut DbConnection,
    ctx: &ApplyContext,
    workspace_id: i32,
    rule_version: i32,
    status: RuleApplicationStatus,
    error: &ApplyError,
    step: Option<usize>,
) -> Option<Box<RuleApplication>> {
    let failure_reason = match step {
        Some(n) if !error.names_step() => format!("Step {n}: {error}"),
        _ => error.to_string(),
    };
    let new = NewRuleApplication {
        workspace_id,
        rule_id: ctx.rule_id,
        rule_version,
        ticket_id: ctx.ticket_id,
        status,
        correlation_id: ctx.actor.correlation_id,
        actor_uuid: ctx.actor.uuid,
        actor_kind: application_actor_kind(ctx.actor),
        originating_event_id: ctx.originating_event.as_ref().map(|e| e.id),
        originating_event_kind: ctx.originating_event.as_ref().map(|e| e.kind.clone()),
        condition_evaluation: ctx.condition_evaluation.clone(),
        actions_taken: None,
        actions_skipped: None,
        failure_reason: Some(failure_reason),
    };
    let holds_slot = matches!(error, ApplyError::AutomatedSource | ApplyError::ChainCap)
        || status == RuleApplicationStatus::Failed;
    match with_actor_context(conn, ctx.actor, |conn| {
        // Bounded only after a transient failure on the last attempt: a
        // holder that outlasted every attempt can't stall the dispatcher on
        // the row. Any other failure waits, so its row and slot are kept.
        let bound = ctx.lock_timeout.filter(|_| error.is_transient());
        under_lock_bound(conn, bound, |conn| {
            if let (Some(budget), true) = (ctx.budget, holds_slot) {
                hold_slot(conn, workspace_id, budget, ctx.ticket_id, ctx.rule_id)?;
            }
            record_application(conn, new)
        })
    }) {
        Ok(row) => Some(Box::new(row)),
        Err(e) => {
            tracing::warn!(
                error = %e,
                ticket_id = ctx.ticket_id,
                "rule {} failed and its failed row could not be written",
                ctx.rule_id
            );
            None
        }
    }
}

/// The rule's current version: the newest `rule_versions` row, which the
/// save triggers write (v1 at least).
pub fn current_version(conn: &mut DbConnection, rule_id: i32) -> QueryResult<i32> {
    use crate::schema::rule_versions::dsl;
    Ok(dsl::rule_versions
        .filter(dsl::rule_id.eq(rule_id))
        .select(diesel::dsl::max(dsl::version))
        .first::<Option<i32>>(conn)?
        .unwrap_or(1))
}

/// Whether a rule has a step that sends email: a public reply, which goes
/// to the requester, or a notify step. Either could answer an automated
/// email and start a mail loop.
fn sends_email(actions: &Value) -> bool {
    actions
        .as_array()
        .into_iter()
        .flatten()
        .any(step_sends_email)
}

/// Whether one step sends email: a public reply or a notify step.
fn step_sends_email(step: &Value) -> bool {
    let config = step.get("config");
    match step.get("kind").and_then(Value::as_str) {
        Some("reply") => {
            config
                .and_then(|c| c.get("visibility"))
                .and_then(Value::as_str)
                .unwrap_or("public")
                != "internal"
        }
        Some("notify") => true,
        _ => false,
    }
}

/// Whether one step emails the ticket's requester: a notify step to them.
pub fn step_emails_requester(step: &Value) -> bool {
    step.get("kind").and_then(Value::as_str) == Some("notify")
        && step
            .get("config")
            .and_then(|c| c.get("recipient"))
            .and_then(Value::as_str)
            .unwrap_or("requester")
            == "requester"
}

/// The reason on an automated run's row when it held its email steps on a
/// ticket flagged as likely spam.
pub const SPAM_HOLD_REASON: &str = "The ticket is flagged as likely spam, so the steps that send email were held: answering could confirm the address to whoever sent it";

/// What a run's claim on the recursion budget came to.
enum Slot {
    Taken,
    /// This rule's slot holds this very event: it ran on an earlier attempt,
    /// and `stopped` the rules after it when it was a live run that got to
    /// its `stop_processing` step. A failed or suppressed run stopped none.
    AlreadyRan {
        stopped: bool,
    },
    /// Another event in the chain already ran the rule on the ticket.
    RanInChain,
    /// The chain ran [`CHAIN_RULE_CAP`] rules on the ticket.
    ChainCap,
}

/// Take the rule's slot on the ticket for the budget's chain, under the
/// cap. In the run's transaction, so a run that rolls back gives it back.
fn take_slot(
    conn: &mut DbConnection,
    workspace_id: i32,
    budget: RunBudget,
    ticket_id: i32,
    rule_id: i32,
) -> QueryResult<Slot> {
    use crate::schema::ticket_rule_runs::dsl;
    use diesel::sql_types::{Integer, Uuid as SqlUuid};
    let taken = diesel::sql_query(
        "INSERT INTO ticket_rule_runs (root_id, ticket_id, rule_id, workspace_id, sync_id) \
         SELECT $1, $2, $3, $4, $5 \
         WHERE (SELECT count(*) FROM ticket_rule_runs WHERE root_id = $1 AND ticket_id = $2) < $6 \
         ON CONFLICT DO NOTHING",
    )
    .bind::<SqlUuid, _>(budget.root_id)
    .bind::<Integer, _>(ticket_id)
    .bind::<Integer, _>(rule_id)
    .bind::<Integer, _>(workspace_id)
    .bind::<BigInt, _>(budget.sync_id)
    .bind::<BigInt, _>(CHAIN_RULE_CAP)
    .execute(conn)?;
    if taken > 0 {
        return Ok(Slot::Taken);
    }
    let holder: Option<(i64, bool)> = dsl::ticket_rule_runs
        .filter(dsl::root_id.eq(budget.root_id))
        .filter(dsl::ticket_id.eq(ticket_id))
        .filter(dsl::rule_id.eq(rule_id))
        .select((dsl::sync_id, dsl::stopped))
        .first(conn)
        .optional()?;
    Ok(match holder {
        Some((sync_id, stopped)) if sync_id == budget.sync_id => Slot::AlreadyRan { stopped },
        Some(_) => Slot::RanInChain,
        None => Slot::ChainCap,
    })
}

/// Mark the rule's slot as a run that stopped the rules after it, in the
/// run's transaction.
fn mark_slot_stopped(
    conn: &mut DbConnection,
    budget: RunBudget,
    ticket_id: i32,
    rule_id: i32,
) -> QueryResult<usize> {
    use crate::schema::ticket_rule_runs::dsl;
    diesel::update(
        dsl::ticket_rule_runs
            .filter(dsl::root_id.eq(budget.root_id))
            .filter(dsl::ticket_id.eq(ticket_id))
            .filter(dsl::rule_id.eq(rule_id)),
    )
    .set(dsl::stopped.eq(true))
    .execute(conn)
}

/// Take the rule's slot whatever the cap, for a run that ended in a row of
/// its own (failed, loop-guarded), so a retry of the event skips it.
fn hold_slot(
    conn: &mut DbConnection,
    workspace_id: i32,
    budget: RunBudget,
    ticket_id: i32,
    rule_id: i32,
) -> QueryResult<usize> {
    use crate::schema::ticket_rule_runs::dsl;
    diesel::insert_into(dsl::ticket_rule_runs)
        .values((
            dsl::root_id.eq(budget.root_id),
            dsl::ticket_id.eq(ticket_id),
            dsl::rule_id.eq(rule_id),
            dsl::workspace_id.eq(workspace_id),
            dsl::sync_id.eq(budget.sync_id),
        ))
        .on_conflict_do_nothing()
        .execute(conn)
}

// sync-audit-only: recursion budget bookkeeping, no entity sync
/// Delete budget rows taken before `older_than`. Every workspace's, so the
/// caller runs it with row security bypassed.
pub fn sweep_budget(
    conn: &mut DbConnection,
    older_than: chrono::DateTime<chrono::Utc>,
) -> QueryResult<usize> {
    use crate::schema::ticket_rule_runs::dsl;
    diesel::delete(dsl::ticket_rule_runs.filter(dsl::fired_at.lt(older_than))).execute(conn)
}

/// The live and dry-run rules `kind` runs, in the order they run: priority,
/// then age.
pub fn event_candidates(conn: &mut DbConnection, kind: RuleTriggerKind) -> QueryResult<Vec<Rule>> {
    use crate::schema::rules::dsl;
    dsl::rules
        .filter(dsl::archived_at.is_null())
        .filter(dsl::trigger_kind.eq(kind))
        .filter(dsl::state.eq_any([RuleState::Live, RuleState::DryRun]))
        .order((dsl::priority.asc(), dsl::id.asc()))
        .load(conn)
}

/// The pinned workspace's time-elapsed rules in any state, archived ones
/// included: those that wait, and those (paused, a draft, deleted) whose
/// past runs still count, such as a warning deleted after it warned.
pub fn time_elapsed_rules(conn: &mut DbConnection) -> QueryResult<Vec<Rule>> {
    use crate::schema::rules::dsl;
    dsl::rules
        .filter(dsl::trigger_kind.eq(RuleTriggerKind::TimeElapsed))
        .order((dsl::priority.asc(), dsl::id.asc()))
        .load(conn)
}

/// The `sync_id` of the ticket's newest `ticket.created`: the one its
/// workspace saw (a guest ticket records another when it is confirmed).
pub fn created_event(conn: &mut DbConnection, ticket_id: i32) -> QueryResult<Option<i64>> {
    use crate::schema::sync_actions;
    sync_actions::table
        .filter(sync_actions::aggregate.eq(SyncAggregate::Ticket))
        .filter(sync_actions::aggregate_id.eq(ticket_id.to_string()))
        .filter(sync_actions::event_type.eq("ticket.created"))
        .order(sync_actions::sync_id.desc())
        .select(sync_actions::sync_id)
        .first(conn)
        .optional()
}

/// Whether the ticket's `ticket.created` was recorded in transaction
/// `xid8`: a comment written in it is the message that opened the ticket,
/// not a reply.
pub fn written_with_ticket(
    conn: &mut DbConnection,
    ticket_id: i32,
    xid8: i64,
) -> QueryResult<bool> {
    use crate::schema::sync_actions;
    diesel::select(diesel::dsl::exists(
        sync_actions::table
            .filter(sync_actions::aggregate.eq(SyncAggregate::Ticket))
            .filter(sync_actions::aggregate_id.eq(ticket_id.to_string()))
            .filter(sync_actions::event_type.eq("ticket.created"))
            .filter(sync_actions::xid8.eq(xid8)),
    ))
    .get_result(conn)
}

// sync-audit-only: queues an engine run of an event already recorded, no entity sync
/// Queue event `sync_id` for the rules engine again, marked as a rerun so
/// its age doesn't turn it away. An event still in the outbox, dead-lettered
/// included, is made due again with fresh attempts; a rule that already ran
/// for it is skipped by its budget slot. Wakes the dispatcher once the
/// caller commits.
pub fn queue_rerun(conn: &mut DbConnection, sync_id: i64, workspace_id: i32) -> QueryResult<usize> {
    use crate::schema::rule_event_outbox::dsl;
    let queued = diesel::insert_into(dsl::rule_event_outbox)
        .values((
            dsl::sync_id.eq(sync_id),
            dsl::workspace_id.eq(workspace_id),
            dsl::rerun.eq(true),
        ))
        .on_conflict(dsl::sync_id)
        .do_update()
        .set((
            dsl::rerun.eq(true),
            dsl::attempts.eq(0),
            dsl::claimed_at.eq(None::<chrono::DateTime<chrono::Utc>>),
            dsl::next_attempt_at.eq(diesel::dsl::now),
            dsl::last_error.eq(None::<String>),
            dsl::dead_at.eq(None::<chrono::DateTime<chrono::Utc>>),
        ))
        .execute(conn)?;
    if queued > 0 {
        diesel::sql_query("SELECT pg_notify('rule_event_outbox_new', '')").execute(conn)?;
    }
    Ok(queued)
}

/// Which of a rule's skip counters to bump.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipCount {
    /// The engine turned the event away before any rule ran.
    Preflight,
    /// A live rule's conditions weren't met.
    ConditionUnmet,
}

// sync-audit-only: skip counters are rule statistics outside the version trigger, no entity sync
/// Count one skipped event on each of `rule_ids`. Skips that leave no
/// application row are counted here instead (decision D11).
pub fn count_skips(
    conn: &mut DbConnection,
    rule_ids: &[i32],
    count: SkipCount,
) -> QueryResult<usize> {
    use crate::schema::rules::dsl;
    if rule_ids.is_empty() {
        return Ok(0);
    }
    let target = dsl::rules.filter(dsl::id.eq_any(rule_ids));
    match count {
        SkipCount::Preflight => diesel::update(target)
            .set(dsl::skipped_preflight_count.eq(dsl::skipped_preflight_count + 1))
            .execute(conn),
        SkipCount::ConditionUnmet => diesel::update(target)
            .set(dsl::skipped_condition_unmet_count.eq(dsl::skipped_condition_unmet_count + 1))
            .execute(conn),
    }
}

/// A run's bound on lock waits ([`ApplyContext::lock_timeout`]): the wait
/// for the ticket's lock and for any row or table the run's statements touch.
/// A run held up longer fails with a transient error, so the dispatcher logs
/// it and moves on instead of stalling behind the holder.
///
/// The bound is lifted for the COMMIT. The NOTIFYs the run's writes queue
/// wait there, in commit order, for a lock that every database on the server
/// shares, held through each committer's WAL flush: a queue that always
/// moves, but on a busy server a bounded wait failed runs whose steps had all
/// succeeded. Deferred constraint checks run before the bound is lifted.
struct LockBound {
    prior: String,
}

impl LockBound {
    fn set(conn: &mut DbConnection, timeout: std::time::Duration) -> QueryResult<Self> {
        let prior: String = diesel::select(diesel::dsl::sql::<diesel::sql_types::Text>(
            "current_setting('lock_timeout')",
        ))
        .get_result(conn)?;
        set_lock_timeout(conn, &format!("{}ms", timeout.as_millis().max(1)))?;
        Ok(Self { prior })
    }

    /// Run the deferred checks under the bound, then lift it for the commit.
    fn lift(self, conn: &mut DbConnection) -> QueryResult<()> {
        diesel::sql_query("SET CONSTRAINTS ALL IMMEDIATE").execute(conn)?;
        set_lock_timeout(conn, &self.prior)
    }
}

/// `lock_timeout` for the rest of the transaction.
fn set_lock_timeout(conn: &mut DbConnection, value: &str) -> QueryResult<()> {
    diesel::sql_query("SELECT set_config('lock_timeout', $1, true)")
        .bind::<diesel::sql_types::Text, _>(value)
        .execute(conn)
        .map(drop)
}

/// Run `f` in the current transaction under a run's lock bound, lifted for
/// the commit as [`LockBound`] is. A run's failed row is written this way,
/// so a holder that outlasts every attempt can't stall the dispatcher on it.
pub(crate) fn under_lock_bound<T, E: From<diesel::result::Error>>(
    conn: &mut DbConnection,
    timeout: Option<std::time::Duration>,
    f: impl FnOnce(&mut DbConnection) -> Result<T, E>,
) -> Result<T, E> {
    let bound = timeout.map(|t| LockBound::set(conn, t)).transpose()?;
    let out = f(conn)?;
    if let Some(bound) = bound {
        bound.lift(conn)?;
    }
    Ok(out)
}

/// The body of [`run_rule_on_ticket`], inside its transaction.
fn run_locked(
    conn: &mut DbConnection,
    ctx: &ApplyContext,
    workspace_id: i32,
    progress: &mut RunProgress,
) -> Result<ApplyOutcome, ApplyError> {
    use crate::schema::rules::dsl as r;
    use crate::schema::tickets::dsl as t;

    let shadow = ctx.shadow;
    diesel::sql_query("SELECT pg_advisory_xact_lock($1)")
        .bind::<BigInt, _>(advisory_key(workspace_id, ctx.ticket_id))
        .execute(conn)?;

    // Re-read rule + ticket under the lock so racing edits
    // (archive, state change, merge) are caught.
    let rule: Rule = r::rules
        .find(ctx.rule_id)
        .first(conn)
        .optional()?
        .ok_or(ApplyError::NotFound(ctx.rule_id))?;
    if rule.archived_at.is_some() {
        return Err(ApplyError::NotLive(rule.id, rule.state.as_str()));
    }
    let runnable_state = if shadow {
        RuleState::DryRun
    } else {
        RuleState::Live
    };
    if rule.state != runnable_state {
        return Err(ApplyError::NotLive(rule.id, rule.state.as_str()));
    }
    if !ctx.source.runs(rule.trigger_kind) {
        return Err(match ctx.source {
            ApplySource::Manual => ApplyError::NotManual(rule.id),
            _ => ApplyError::WrongTrigger(rule.id, rule.trigger_kind.as_str()),
        });
    }

    let ticket: crate::models::Ticket = t::tickets
        .find(ctx.ticket_id)
        .first(conn)
        .optional()?
        .ok_or(ApplyError::TicketNotFound(ctx.ticket_id))?;
    // Merge metadata now lives in the `ticket_merges` satellite; a row
    // there means the ticket is a merge source (terminal, read-only).
    let is_merged: bool = diesel::select(diesel::dsl::exists(
        crate::schema::ticket_merges::table.find(ticket.id),
    ))
    .get_result(conn)?;
    if is_merged {
        return Err(ApplyError::TicketMerged(ticket.number));
    }
    if let Some(recheck) = ctx.recheck {
        if !recheck(conn)? {
            return Err(ApplyError::NoLongerDue);
        }
    }

    let rule_version = current_version(conn, rule.id)?;
    progress.rule_version = Some(rule_version);

    if ctx.automated_source && sends_email(&rule.actions) {
        return Err(ApplyError::AutomatedSource);
    }
    if let Some(budget) = ctx.budget {
        match take_slot(conn, workspace_id, budget, ticket.id, rule.id)? {
            Slot::Taken => {}
            Slot::AlreadyRan { stopped } => {
                return Err(ApplyError::AlreadyRan {
                    rule: rule.id,
                    stopped,
                })
            }
            Slot::RanInChain => return Err(ApplyError::RanInChain),
            Slot::ChainCap => return Err(ApplyError::ChainCap),
        }
    }

    let Some(actions) = rule.actions.as_array() else {
        return Err(ApplyError::ActionFailed {
            index: 0,
            message: "rule.actions is not a JSON array (DB CHECK should have caught this)".into(),
        });
    };
    // Validate override indices up front so we don't run half
    // the action list before bailing.
    for idx in &ctx.overrides.suppress_actions {
        if *idx == 0 || *idx > actions.len() {
            return Err(ApplyError::InvalidOverrideIndex(*idx, actions.len()));
        }
    }
    let suppress: std::collections::HashSet<usize> =
        ctx.overrides.suppress_actions.iter().copied().collect();

    // A rule's own write to a ticket "New ticket" made, and nobody has
    // touched since, isn't its requester touching it: it stays blank, so the
    // next "New ticket" still opens it. Whether it is still blank is read
    // again under the row's lock, so an edit that committed since the read
    // above counts, and none can land before this run commits.
    let keep_blank = !shadow
        && ctx.source != ApplySource::Manual
        && ticket.blank_at == Some(ticket.updated_at)
        && {
            let (blank_at, updated_at): (Option<chrono::NaiveDateTime>, chrono::NaiveDateTime) =
                t::tickets
                    .find(ticket.id)
                    .select((t::blank_at, t::updated_at))
                    .for_no_key_update()
                    .first(conn)?;
            blank_at == Some(updated_at)
        };

    let mut comment_id: Option<i32> = None;
    let mut actions_executed = 0usize;
    let mut stop_processing = false;
    let mut record_assets: Vec<i32> = Vec::new();
    let mut actions_taken: Vec<Value> = Vec::with_capacity(actions.len());
    let mut actions_skipped: Vec<Value> = Vec::with_capacity(suppress.len());
    let mut applied_reply_body_override = false;
    // A rule that runs on its own sends no email about a ticket flagged as
    // likely spam, as the auto-acknowledgement sends none: a reply would
    // confirm the address to a forged sender. Its other steps run. An agent
    // applying a rule has looked at the ticket and decides for themselves.
    let hold_email = ctx.source != ApplySource::Manual && ticket.spam_suspected;
    let mut held_email = false;
    // A warning's tags after its email to the requester say the requester
    // was warned: when the email isn't sent, they aren't added.
    let mut warning_unsent = false;

    for (i, action) in actions.iter().enumerate() {
        // Executors receive `one_based` so any ActionFailed they
        // raise carries the index of the failing action rather
        // than a placeholder. The error envelope downstream
        // shows the admin which position in the rule's action
        // list to investigate.
        let one_based = i + 1;
        if suppress.contains(&one_based) {
            actions_skipped.push(json!({
                "index": one_based,
                "reason": "suppressed_by_override"
            }));
            continue;
        }
        if hold_email && step_sends_email(action) {
            actions_skipped.push(json!({
                "index": one_based,
                "reason": "spam_suspected"
            }));
            held_email = true;
            warning_unsent |= ctx.warning && step_emails_requester(action);
            continue;
        }
        if warning_unsent && action.get("kind").and_then(Value::as_str) == Some("add_tags") {
            actions_skipped.push(json!({
                "index": one_based,
                "reason": "warning_not_sent"
            }));
            continue;
        }
        progress.step = Some(one_based);
        let kind = action.get("kind").and_then(|k| k.as_str()).ok_or_else(|| {
            ApplyError::ActionFailed {
                index: one_based,
                message: "missing kind".to_string(),
            }
        })?;
        let config = action.get("config").cloned().unwrap_or(Value::Null);

        let outcome = match kind {
            "reply" => {
                let override_body = if !applied_reply_body_override {
                    let b = ctx.overrides.body.clone();
                    if b.is_some() {
                        applied_reply_body_override = true;
                    }
                    b
                } else {
                    None
                };
                execute_reply(conn, one_based, &ticket, ctx, &rule, &config, override_body)?
                    .map(|c| {
                        if comment_id.is_none() {
                            comment_id = Some(c);
                        }
                        json!({ "index": one_based, "kind": kind, "comment_id": c })
                    })
                    .unwrap_or_else(|| json!({ "index": one_based, "kind": kind }))
            }
            "set_status" => {
                execute_set_status(conn, one_based, ticket.id, &config, ctx.observer, shadow)
                    .map(|state_id| {
                        json!({ "index": one_based, "kind": kind, "workflow_state_id": state_id })
                    })?
            }
            "assign" => execute_assign(conn, one_based, ticket.id, &config, shadow).map(|uuid| {
                json!({ "index": one_based, "kind": kind, "assigned_to_uuid": uuid })
            })?,
            "unassign" => execute_unassign(conn, ticket.id, shadow)
                .map(|_| json!({ "index": one_based, "kind": kind }))?,
            "add_tags" => execute_add_tags(conn, ticket.id, &config, ctx.actor, shadow)
                .map(|added| json!({ "index": one_based, "kind": kind, "tag_ids_added": added }))?,
            "remove_tags" => execute_remove_tags(conn, ticket.id, &config, ctx.actor, shadow)
                .map(|removed| {
                    json!({ "index": one_based, "kind": kind, "tag_ids_removed": removed })
                })?,
            "set_priority" => execute_set_priority(conn, one_based, ticket.id, &config, shadow)
                .map(|p| json!({ "index": one_based, "kind": kind, "priority": p }))?,
            "assign_assets_to_requester" => {
                let mut done = execute_assign_assets(conn, one_based, &ticket, ctx, shadow)?;
                stamp_step(&mut done, one_based, kind);
                done
            }
            "lend_assets" => {
                let mut done =
                    execute_lend_assets(conn, one_based, &ticket, ctx, &config, shadow)?;
                stamp_step(&mut done, one_based, kind);
                done
            }
            "return_requester_assets" => {
                let mut done = execute_return_assets(conn, one_based, &ticket, ctx, shadow)?;
                stamp_step(&mut done, one_based, kind);
                done
            }
            "open_asset_record" => {
                let mut done = execute_open_record(
                    conn,
                    one_based,
                    &ticket,
                    ctx,
                    &config,
                    shadow,
                    &mut record_assets,
                )?;
                stamp_step(&mut done, one_based, kind);
                done
            }
            "complete_asset_records" => {
                let mut done = execute_complete_records(
                    conn,
                    one_based,
                    &ticket,
                    ctx,
                    &config,
                    shadow,
                    &mut record_assets,
                )?;
                stamp_step(&mut done, one_based, kind);
                done
            }
            "stop_processing" => {
                stop_processing = true;
                if ctx.source == ApplySource::Manual {
                    // No-op for manual apply; only meaningful inside
                    // an event-chain run loop.
                    json!({ "index": one_based, "kind": kind, "note": "no-op for manual apply" })
                } else if shadow {
                    // A dry run doesn't stop the rules after it; it records
                    // that it would have.
                    json!({ "index": one_based, "kind": kind, "would_stop_processing": true })
                } else {
                    json!({ "index": one_based, "kind": kind })
                }
            }
            "notify" => {
                let mut done = execute_notify(conn, one_based, &ticket, ctx, &rule, &config)?;
                warning_unsent |=
                    ctx.warning && step_emails_requester(action) && done.get("skipped").is_some();
                stamp_step(&mut done, one_based, kind);
                done
            }
            "apply_macro_template" | "webhook" => {
                return Err(ApplyError::UnsupportedActionPhase1 {
                    index: one_based,
                    message: format!(
                        "{kind} action is scheduled for a later phase; admin should archive this rule or remove the action"
                    ),
                });
            }
            other => {
                return Err(ApplyError::ActionFailed {
                    index: one_based,
                    message: format!("unknown action kind: {other}"),
                });
            }
        };
        actions_taken.push(outcome);
        if !shadow {
            actions_executed += 1;
        }
    }
    progress.step = None;

    if keep_blank && actions_executed > 0 {
        crate::repository::tickets::mark_blank(conn, ticket.id)?;
    }
    // A live run that got to its `stop_processing` step stopped the rules
    // after it; a retry of the event stops there too, and only then.
    if let (Some(budget), true) = (ctx.budget, stop_processing && !shadow) {
        mark_slot_stopped(conn, budget, ticket.id, rule.id)?;
    }

    // A shadow run changes nothing on the rule: it didn't fire.
    let updated_rule: Rule = if shadow {
        rule.clone()
    } else {
        // Bump fire_count + last_fired_at on the rule. Use sql::now
        // so the timestamp comes from the same transaction's clock
        // as the rule_applications.applied_at row below.
        diesel::update(r::rules.find(rule.id))
            .set((
                r::fire_count.eq(r::fire_count + 1),
                r::last_fired_at.eq(Some(chrono::Utc::now())),
            ))
            .get_result(conn)?
    };

    // A run that held its email steps is recorded as held by the loop
    // guard, with the steps it did run.
    let status = if shadow {
        RuleApplicationStatus::DryRun
    } else if held_email {
        RuleApplicationStatus::SuppressedLoopGuard
    } else {
        RuleApplicationStatus::Succeeded
    };

    let actions_taken_value = if actions_taken.is_empty() {
        None
    } else {
        Some(Value::Array(actions_taken))
    };
    let actions_skipped_value = if actions_skipped.is_empty() {
        None
    } else {
        Some(Value::Array(actions_skipped))
    };

    let application = record_application(
        conn,
        NewRuleApplication {
            workspace_id,
            rule_id: rule.id,
            rule_version,
            ticket_id: ticket.id,
            status,
            correlation_id: ctx.actor.correlation_id,
            actor_uuid: ctx.actor.uuid,
            actor_kind: application_actor_kind(ctx.actor),
            originating_event_id: ctx.originating_event.as_ref().map(|e| e.id),
            originating_event_kind: ctx.originating_event.as_ref().map(|e| e.kind.clone()),
            condition_evaluation: ctx.condition_evaluation.clone(),
            actions_taken: actions_taken_value.clone(),
            actions_skipped: actions_skipped_value,
            failure_reason: (held_email && !shadow).then(|| SPAM_HOLD_REASON.to_string()),
        },
    )?;

    // Emit ticket.rule_applied so the activity feed surfaces the
    // fire alongside ticket.merged + manual events. correlation_id
    // is set via the actor session GUC; the audit_log + sync_actions
    // rows for this transaction all share it. A shadow run did nothing
    // a client would show.
    if !shadow {
        let sync_groups = groups::for_ticket(conn, &ticket)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Ticket,
                aggregate_id: ticket.id.to_string(),
                op: SyncOp::Update,
                event_type: "ticket.rule_applied",
                data: json!({
                    "rule_id": rule.id,
                    "rule_version": rule_version,
                    "rule_name": updated_rule.name,
                    "actor_uuid": ctx.actor.uuid,
                    "comment_id": comment_id,
                    "actions_taken": actions_taken_value,
                    // Always false now; kept for readers of older events.
                    "was_dry_run": false,
                }),
                groups: sync_groups,
                causation_id: ctx.causation_id,
            },
        )?;
    }

    record_assets.sort_unstable();
    record_assets.dedup();
    Ok(ApplyOutcome {
        rule: updated_rule,
        application,
        comment_id,
        actions_executed,
        actions_suppressed: suppress.len(),
        stop_processing,
        record_assets,
    })
}

// =====================================================================
// Action executors (Wave 5 / unit-06). Each returns the relevant
// detail the caller folds into the actions_taken JSONB blob.
// =====================================================================

/// `reply` action. Renders the body via services::template_vars
/// (when the caller doesn't pass an override), inserts a comment,
/// and returns the new comment id. Internal vs public is the
/// action's `visibility` flag (see plan §5.3); the comment row
/// stamps `is_internal` accordingly. Outbound channel dispatch
/// (customer email relay) is the apply handler's
/// post-commit job; this executor only writes the comment row +
/// emits the comment.created sync event via
/// `comments::create_comment`.
///
/// Substituted template variable values are HTML-escaped before
/// the substitution so an untrusted value (e.g. a requester whose
/// IdP-synced display name carries HTML metacharacters) cannot
/// inject markup into the rendered HTML comment body. The body
/// template itself (admin-authored, vetted at save) is not
/// escaped — admins routinely write <br> / <b> deliberately.
///
/// An agent's apply replies as the agent. An automated run replies as
/// the step's `send_as_uuid`, else the rule's author, who must still
/// be able to work tickets here. A shadow run checks the body and the
/// author and posts nothing.
fn execute_reply(
    conn: &mut DbConnection,
    action_index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    rule: &Rule,
    config: &Value,
    override_body: Option<String>,
) -> Result<Option<i32>, ApplyError> {
    let visibility = config
        .get("visibility")
        .and_then(|v| v.as_str())
        .unwrap_or("public");
    let raw_body = override_body
        .or_else(|| {
            config
                .get("body")
                .and_then(|b| b.as_str())
                .map(|s| s.to_string())
        })
        .ok_or_else(|| ApplyError::ActionFailed {
            index: action_index,
            message: "reply action missing body".to_string(),
        })?;

    let agent = reply_author(conn, action_index, ticket, ctx, rule, config)?;
    if ctx.shadow {
        return Ok(None);
    }
    // Requester is optional — anonymous tickets and revoked
    // requesters both surface as None and the renderer falls back
    // to empty bindings. Same .ok() shape as the lazy OIDC path.
    let requester = if let Some(uuid) = ticket.requester_uuid {
        crate::repository::users::find_active_by_uuid(&uuid, conn).ok()
    } else {
        None
    };
    // Pull the workspace-scoped app_name from site_settings; this
    // mirrors how email signatures and password-reset notices
    // resolve the brand string. Falls back to "Nosdesk" only if
    // the row genuinely doesn't carry an app_name.
    // SiteSettings.app_name is String (not Option) and the row is
    // singleton-id=1; fall back to "Nosdesk" only if the row read
    // genuinely fails (extremely rare — get_site_settings returns
    // Err only on disconnected DB).
    let app_name = crate::repository::site_settings::get_site_settings(conn)
        .map(|s| s.app_name)
        .unwrap_or_else(|_| "Nosdesk".to_string());
    // A plain-text template keeps its line breaks in the HTML comment.
    let render =
        |ticket: &crate::models::Ticket, requester: Option<&crate::models::User>, body: &str| {
            crate::services::template_vars::render(
                &crate::utils::content::reply_template_html(body),
                &crate::services::template_vars::TemplateContext {
                    ticket,
                    requester,
                    agent: Some(&agent),
                    app_name: &app_name,
                    event: None,
                    reply: None,
                },
            )
        };
    let rendered = render(ticket, requester.as_ref(), &raw_body);
    // A reply the rule sends on its own goes out as a reply from the team with
    // nobody reading it first, to the requester and every participant. It
    // also carries a render naming the ticket by number and nobody by name,
    // which each copy that may not carry the ticket's text takes instead
    // (services::ticket_mail_redaction, decided per recipient by the relay).
    // An agent applying the rule writes the reply as their own.
    let redacted_html = (ctx.source != ApplySource::Manual).then(|| {
        render(
            &crate::services::ticket_mail_redaction::redacted_copy(ticket),
            None,
            &crate::utils::template_variables::without_variables(
                &raw_body,
                crate::utils::template_variables::NAME_VARIABLES,
            ),
        )
    });

    let is_internal = visibility == "internal";
    // A reply the rule sent on its own names the rule, so it reads as the
    // rule's and not the agent's (an agent applying a rule writes the reply
    // as their own).
    let mut channel_metadata = json!({
        "kind": "rule_reply",
        "visibility": visibility,
    });
    if ctx.source != ApplySource::Manual {
        channel_metadata["rule_id"] = json!(rule.id);
    }
    if let Some(html) = redacted_html {
        // Its mentions keep the key alone, as the comment's do; the relay
        // names them when it sends.
        channel_metadata["redacted_html"] =
            json!(crate::services::notifications::mentions::key_only(&html));
    }
    let new_comment = NewComment {
        content: rendered,
        ticket_id: ticket.id,
        user_uuid: agent.uuid,
        channel_metadata: Some(channel_metadata),
        is_internal,
        content_format: crate::models::ContentFormat::Html,
        ..NewComment::default()
    };
    let comment = comments::create_comment(conn, new_comment, None)?;
    Ok(Some(comment.id))
}

/// Who a `reply` step posts as (decision D5): the agent applying a
/// manual rule, or for an automated run the step's `send_as_uuid`, else
/// the rule's author.
fn reply_author(
    conn: &mut DbConnection,
    action_index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    rule: &Rule,
    config: &Value,
) -> Result<crate::models::User, ApplyError> {
    if ctx.source == ApplySource::Manual {
        let actor_uuid = ctx.actor.uuid.ok_or_else(|| ApplyError::ActionFailed {
            index: action_index,
            message: "manual reply requires an authenticated actor".to_string(),
        })?;
        // The agent's row is required (we need their display name for
        // template rendering); NotFound (revoked / soft-deleted)
        // surfaces as AgentRevoked → 401 rather than Db → 500.
        return crate::repository::users::find_active_by_uuid(&actor_uuid, conn).map_err(
            |e| match e {
                diesel::result::Error::NotFound => ApplyError::AgentRevoked(actor_uuid),
                other => ApplyError::Db(other),
            },
        );
    }
    let failed = |message: &str| ApplyError::ActionFailed {
        index: action_index,
        message: message.to_string(),
    };
    let send_as = config
        .get("send_as_uuid")
        .and_then(Value::as_str)
        .and_then(|s| Uuid::parse_str(s).ok())
        .or(rule.created_by)
        .ok_or_else(|| failed("the reply has no agent to send as"))?;
    let agent = crate::repository::users::find_active_by_uuid(&send_as, conn).optional()?;
    match agent {
        Some(agent)
            if crate::repository::assignees::is_assignable(conn, ticket.workspace_id, send_as)? =>
        {
            Ok(agent)
        }
        _ => Err(failed(
            "the agent the reply sends as can no longer work tickets here",
        )),
    }
}

/// Who a step names, checked when a rule is saved or goes live so that it
/// doesn't fail when it runs: the agent an automated reply sends as, and
/// the person a notify step emails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepPersonProblem {
    /// A reply step (one-indexed) on a rule that runs on its own sends as
    /// someone who can't work tickets here, or as no one.
    SendAs(usize),
    /// A notify step (one-indexed) emails someone who isn't an active
    /// member of the workspace with an email address.
    NotifyRecipient(usize),
}

/// The first step of `actions` that names someone it can't act as or
/// email, for a rule with `trigger` written by `created_by` in
/// `workspace_id`. A reply on a manual rule sends as the agent applying
/// it, so only a reply on another trigger is checked: as its
/// `send_as_uuid`, else the rule's author.
pub fn step_person_problem(
    conn: &mut DbConnection,
    workspace_id: i32,
    trigger: RuleTriggerKind,
    actions: &Value,
    created_by: Option<Uuid>,
) -> QueryResult<Option<StepPersonProblem>> {
    let uuid_at = |config: Option<&Value>, key: &str| {
        config
            .and_then(|c| c.get(key))
            .and_then(Value::as_str)
            .and_then(|s| Uuid::parse_str(s).ok())
    };
    for (i, step) in actions.as_array().into_iter().flatten().enumerate() {
        let config = step.get("config");
        match step.get("kind").and_then(Value::as_str) {
            Some("reply") if trigger != RuleTriggerKind::Manual => {
                let send_as = uuid_at(config, "send_as_uuid").or(created_by);
                let eligible = match send_as {
                    Some(agent) => {
                        crate::repository::assignees::is_assignable(conn, workspace_id, agent)?
                    }
                    None => false,
                };
                if !eligible {
                    return Ok(Some(StepPersonProblem::SendAs(i + 1)));
                }
            }
            Some("notify")
                if config
                    .and_then(|c| c.get("recipient"))
                    .and_then(Value::as_str)
                    == Some("user") =>
            {
                let reachable = match uuid_at(config, "user_uuid") {
                    Some(user) => notify_address(conn, workspace_id, user)?.is_some(),
                    None => false,
                };
                if !reachable {
                    return Ok(Some(StepPersonProblem::NotifyRecipient(i + 1)));
                }
            }
            _ => {}
        }
    }
    Ok(None)
}

/// The address a notify step emails `user` at: their primary email, when
/// they are an active, current member of `workspace_id`. Someone outside
/// the workspace never gets its tickets by email.
fn notify_address(
    conn: &mut DbConnection,
    workspace_id: i32,
    user: Uuid,
) -> QueryResult<Option<String>> {
    if crate::repository::users::find_active_by_uuid(&user, conn)
        .optional()?
        .is_none()
        || crate::repository::workspaces::get_membership_role(conn, workspace_id, user)?.is_none()
    {
        return Ok(None);
    }
    crate::repository::addresses::mail_address(conn, workspace_id, user)
}

/// `notify` action: an email about the ticket to its requester
/// (`recipient: "requester"`) or to a member of the workspace
/// (`recipient: "user"`, `user_uuid`), not a comment. The subject and body
/// are templates like a reply's, filled in for the ticket; the agent
/// tokens name the rule's author. The email goes on the outbound queue in
/// the run's transaction, so a run that rolls back sends nothing, marked
/// `Auto-Submitted: auto-generated` so an auto-responder doesn't answer it.
/// Its subject carries the ticket's number and it follows the recipient's
/// earlier mail about the ticket. The requester's copy goes through the
/// ticket's mailbox, or with that turned off the workspace's, with its
/// Reply-To, so their answer threads back onto the ticket
/// ([`relay::requester_mail_route`]).
///
/// A ticket with no requester, a requester with no email address, or one
/// whose mailbox is off with no other to take the answer, has no one to
/// tell: the step sends nothing and says why (`skipped`), and the rest of
/// the rule runs. So does an address on the suppression list, whose email
/// is recorded as suppressed. A named person who can no longer be emailed
/// fails the step. A shadow run checks the recipient and the route and
/// sends nothing.
///
/// [`relay::requester_mail_route`]: crate::services::channels::relay::requester_mail_route
fn execute_notify(
    conn: &mut DbConnection,
    action_index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    rule: &Rule,
    config: &Value,
) -> Result<Value, ApplyError> {
    let failed = |message: &str| ApplyError::ActionFailed {
        index: action_index,
        message: message.to_string(),
    };
    let text = |key: &str| {
        config
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
    };
    let subject = text("subject").ok_or_else(|| failed("notify action missing subject"))?;
    let body = text("body").ok_or_else(|| failed("notify action missing body"))?;
    let recipient_kind = config
        .get("recipient")
        .and_then(Value::as_str)
        .unwrap_or("requester");
    let (to_uuid, to_email) = match recipient_kind {
        "requester" => {
            let requester = match ticket.requester_uuid {
                Some(uuid) => crate::repository::users::find_active_by_uuid(&uuid, conn)
                    .optional()?
                    .map(|u| u.uuid),
                None => None,
            };
            let Some(requester) = requester else {
                return Ok(json!({ "recipient": "requester", "skipped": "no_requester" }));
            };
            let Some(email) =
                crate::repository::addresses::mail_address(conn, ticket.workspace_id, requester)?
            else {
                return Ok(json!({ "recipient": "requester", "skipped": "no_email" }));
            };
            (requester, email)
        }
        "user" => {
            let user = config
                .get("user_uuid")
                .and_then(Value::as_str)
                .and_then(|s| Uuid::parse_str(s).ok())
                .ok_or_else(|| failed("notify action missing user_uuid"))?;
            let email = notify_address(conn, ticket.workspace_id, user)?.ok_or_else(|| {
                failed("the person to email is no longer an active member of this workspace with an email address")
            })?;
            (user, email)
        }
        other => return Err(failed(&format!("unknown notify recipient: {other}"))),
    };
    // Who it went to: the requester, or the person by id.
    let sent_to = if recipient_kind == "user" {
        json!({ "recipient": "user", "user_uuid": to_uuid })
    } else {
        json!({ "recipient": "requester" })
    };
    let unsent = |reason: &str| {
        let mut out = sent_to.clone();
        out["skipped"] = json!(reason);
        out
    };
    // The requester's copy goes out the way an agent's reply to them would:
    // through the ticket's channel, with its Reply-To, so their answer
    // threads back onto the ticket and restarts its clocks. Anyone else's
    // is plain mail from the default sender.
    use crate::services::channels::relay::{self, RequesterMailRoute};
    let route = if recipient_kind == "requester" {
        relay::requester_mail_route(conn, ticket)?
    } else {
        RequesterMailRoute::Direct
    };
    if matches!(route, RequesterMailRoute::NoChannel) {
        return Ok(unsent("no_channel"));
    }
    if ctx.shadow {
        let suppressed = crate::repository::email_suppressions::is_suppressed(
            conn,
            ticket.workspace_id,
            &to_email,
        )?;
        return Ok(if suppressed {
            unsent("suppressed")
        } else {
            sent_to
        });
    }

    let requester = match ticket.requester_uuid {
        Some(uuid) => crate::repository::users::find_active_by_uuid(&uuid, conn).ok(),
        None => None,
    };
    let author = match rule.created_by {
        Some(uuid) => crate::repository::users::find_active_by_uuid(&uuid, conn).ok(),
        None => None,
    };
    let app_name = crate::repository::site_settings::get_site_settings(conn)
        .map(|s| s.app_name)
        .unwrap_or_else(|_| "Nosdesk".to_string());
    // Mail to someone outside the team may not carry the ticket's text
    // (services::ticket_mail_redaction): the title becomes "#N" and the
    // requester's name is left out of the step's wording.
    use crate::services::ticket_mail_redaction::{self as redaction, Recipient};
    let redacted =
        redaction::ticket_mail_redaction(conn, ticket, Recipient::Address(&to_email)).is_redacted();
    let redacted_ticket = redacted.then(|| redaction::redacted_copy(ticket));
    let (subject, body) = if redacted {
        use crate::utils::template_variables::{without_variables, NAME_VARIABLES};
        (
            without_variables(&subject, NAME_VARIABLES),
            without_variables(&body, NAME_VARIABLES),
        )
    } else {
        (subject, body)
    };
    let template = crate::services::template_vars::TemplateContext {
        ticket: redacted_ticket.as_ref().unwrap_or(ticket),
        requester: if redacted { None } else { requester.as_ref() },
        agent: author.as_ref(),
        app_name: &app_name,
        event: None,
        reply: None,
    };
    let subject = crate::services::channels::threading::format_outbound_subject(
        ticket.number,
        &crate::services::template_vars::render_text(&subject, &template),
    );
    let html = crate::services::template_vars::render(
        &crate::utils::content::reply_template_html(&body),
        &template,
    );
    // A mention in the template names the person as they are now.
    let html = crate::services::notifications::mentions::named(conn, &html);
    let body = crate::services::channels::reply_body::ReplyBody {
        text: crate::utils::content::html_to_plaintext(&html),
        html,
    };
    use crate::services::channels::outbound;
    // The requester gets the way back to their request; anyone else is
    // staff or a member who reaches the ticket in the app.
    let body = if recipient_kind == "requester" {
        outbound::with_request_link(conn, ticket, Some(to_uuid), body, false)
    } else {
        body
    };
    let note = outbound::reply_security_note(conn);
    let body = outbound::with_security_note(body, note.as_deref());
    let (in_reply_to, references) = outbound::thread_headers_for(conn, ticket.id, &to_email)?;
    let mut headers = json!({ "Auto-Submitted": "auto-generated" });
    let (channel_id, domain) = match route {
        RequesterMailRoute::Channel {
            channel,
            domain,
            reply_to,
        } => {
            if let Some(reply_to) = reply_to {
                headers["Reply-To"] = json!(reply_to);
            }
            (Some(channel.id), domain)
        }
        RequesterMailRoute::Direct | RequesterMailRoute::NoChannel => (
            None,
            crate::utils::email_branding::outbound_email_domain()
                .unwrap_or_else(|| "nosdesk.local".to_string()),
        ),
    };
    // Unguessable: a reply naming it shows its sender received our mail.
    let random: u128 = rand::random();
    let queued = crate::repository::outbound_emails::enqueue_or_suppress(
        conn,
        crate::models::NewOutboundEmail {
            channel_id,
            ticket_id: Some(ticket.id),
            comment_id: None,
            recipient: to_email,
            subject,
            body_text: body.text,
            body_html: Some(body.html),
            message_id: format!(
                "ticket-{}.rule-{}.{random:032x}@{domain}",
                ticket.id, rule.id
            ),
            in_reply_to,
            references_list: references.into_iter().map(Some).collect(),
            headers_json: headers,
            correlation_id: ctx.actor.correlation_id,
            idempotency_key: None,
            sender_identity: crate::models::outbound_email_sender_identity::WORKSPACE.to_string(),
            // Mail about the recipient's own ticket, like a reply: it is
            // sent whatever their notification settings.
            mail_class: crate::models::outbound_email_mail_class::TRANSACTIONAL.to_string(),
        },
    )?;
    if queued.status == crate::models::outbound_email_status::SUPPRESSED {
        return Ok(unsent("suppressed"));
    }
    Ok(sent_to)
}

/// The team member with the fewest open tickets assigned, among those who can
/// work tickets. Ties go to the earlier member in the team's order, so an idle
/// team fills up in turn. Counting is workspace-scoped through the caller's
/// tenant connection.
fn least_loaded_member(conn: &mut DbConnection, group_id: i32) -> QueryResult<Option<Uuid>> {
    use crate::models::WorkflowStateCategory;
    use crate::schema::{tickets, workflow_states};
    let members: Vec<Uuid> = crate::repository::assignees::eligible_members(conn, group_id)?;
    if members.is_empty() {
        return Ok(None);
    }
    let open: Vec<(Option<Uuid>, i64)> = tickets::table
        .inner_join(workflow_states::table.on(workflow_states::id.eq(tickets::workflow_state_id)))
        .filter(tickets::assignee_uuid.eq_any(&members))
        .filter(workflow_states::category.ne_all(vec![
            WorkflowStateCategory::Done,
            WorkflowStateCategory::Cancelled,
            WorkflowStateCategory::Merged,
        ]))
        .group_by(tickets::assignee_uuid)
        .select((tickets::assignee_uuid, diesel::dsl::count_star()))
        .load(conn)?;
    let count = |uuid: &Uuid| {
        open.iter()
            .find(|(assignee, _)| assignee.as_ref() == Some(uuid))
            .map_or(0, |(_, n)| *n)
    };
    Ok(members.iter().min_by_key(|u| count(u)).copied())
}

/// A rule step's change to the ticket row, made the way a manual edit makes
/// it: through `update_ticket_partial`, which records the previous assignee
/// and status, recomputes the SLA and emits the `ticket.*` sync action that
/// clients, notifications and webhooks read. In `shadow` nothing is written;
/// a new assignee is still refused if they can't work tickets, as the write
/// would refuse them.
fn update_ticket_fields(
    conn: &mut DbConnection,
    ticket_id: i32,
    update: TicketUpdate,
    observer: Option<&dyn crate::repository::tickets::TicketUpdatedObserver>,
    shadow: bool,
) -> Result<(), ApplyError> {
    use crate::repository::tickets::TicketWriteError;
    let written = if shadow {
        match update.assignee_uuid {
            Some(Some(user)) => crate::repository::assignees::ensure_assignable_here(conn, user),
            _ => Ok(()),
        }
    } else {
        crate::repository::tickets::update_ticket_partial(conn, ticket_id, update, observer)
            .map(|_| ())
    };
    match written {
        Ok(_) => Ok(()),
        Err(TicketWriteError::IneligibleAssignee(user)) => {
            Err(ApplyError::IneligibleAssignee(user))
        }
        Err(TicketWriteError::Merged) => Err(ApplyError::TicketMerged(
            crate::repository::tickets::get_ticket_by_id(conn, ticket_id)?.number,
        )),
        Err(TicketWriteError::Database(e)) => Err(ApplyError::Db(e)),
        // No step writes a plan field; one that breaks the plan's rules is
        // refused like a check the database makes.
        Err(e @ TicketWriteError::Plan(_)) => Err(ApplyError::Db(e.into())),
    }
}

/// `set_status` action. `closed_at` and `closed_by` follow the new state in
/// the database (`ticket_closed_follows_state`).
/// `observer` indexes the ticket and, when this closes a recurring one, its
/// next occurrence.
fn execute_set_status(
    conn: &mut DbConnection,
    action_index: usize,
    ticket_id: i32,
    config: &Value,
    observer: Option<&dyn crate::repository::tickets::TicketUpdatedObserver>,
    shadow: bool,
) -> Result<i32, ApplyError> {
    let state_id = config
        .get("workflow_state_id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| ApplyError::ActionFailed {
            index: action_index,
            message: "set_status missing workflow_state_id".to_string(),
        })? as i32;
    if crate::repository::ticket_approvals::blocks_resolution(conn, ticket_id, state_id)? {
        return Err(ApplyError::ActionFailed {
            index: action_index,
            message: crate::repository::ticket_approvals::WAITING_MESSAGE.to_string(),
        });
    }
    update_ticket_fields(
        conn,
        ticket_id,
        TicketUpdate {
            workflow_state_id: Some(state_id),
            ..Default::default()
        },
        observer,
        shadow,
    )?;
    Ok(state_id)
}

/// `assign` action: a named person (`direct`), or whoever on a team
/// (`group`) has the fewest open tickets.
fn execute_assign(
    conn: &mut DbConnection,
    action_index: usize,
    ticket_id: i32,
    config: &Value,
    shadow: bool,
) -> Result<Uuid, ApplyError> {
    let method = config
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or("direct");
    let assignee = match method {
        "direct" => config
            .get("user_uuid")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
            .ok_or_else(|| ApplyError::ActionFailed {
                index: action_index,
                message: "assign(method=direct) missing valid user_uuid".to_string(),
            })?,
        "group" => {
            let group_id = config
                .get("group_id")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| ApplyError::ActionFailed {
                    index: action_index,
                    message: "assign(method=group) missing group_id".to_string(),
                })? as i32;
            least_loaded_member(conn, group_id)?.ok_or(ApplyError::NoAssignableTeamMember {
                index: action_index,
            })?
        }
        other => {
            return Err(ApplyError::ActionFailed {
                index: action_index,
                message: format!(
                    "assign method '{other}' isn't one a rule takes; assign a person (direct) or a team (group)"
                ),
            });
        }
    };
    update_ticket_fields(
        conn,
        ticket_id,
        TicketUpdate {
            assignee_uuid: Some(Some(assignee)),
            ..Default::default()
        },
        None,
        shadow,
    )?;
    Ok(assignee)
}

fn execute_unassign(
    conn: &mut DbConnection,
    ticket_id: i32,
    shadow: bool,
) -> Result<(), ApplyError> {
    update_ticket_fields(
        conn,
        ticket_id,
        TicketUpdate {
            assignee_uuid: Some(None),
            ..Default::default()
        },
        None,
        shadow,
    )
}

fn tag_ids_in(config: &Value) -> Vec<i32> {
    config
        .get("tag_ids")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_i64())
                .map(|x| x as i32)
                .collect()
        })
        .unwrap_or_default()
}

/// `add_tags` action, through `set_tags_for_ticket` so the ticket's
/// `ticket.tags_changed` sync action goes out like a manual edit's.
/// Returns the tags it actually added (would add, in `shadow`).
fn execute_add_tags(
    conn: &mut DbConnection,
    ticket_id: i32,
    config: &Value,
    actor: &ActorContext,
    shadow: bool,
) -> Result<Vec<i32>, ApplyError> {
    let current = crate::repository::tags::tag_ids_for_ticket(conn, ticket_id)?;
    let added: Vec<i32> = tag_ids_in(config)
        .into_iter()
        .filter(|t| !current.contains(t))
        .collect();
    if !added.is_empty() && !shadow {
        let desired: Vec<i32> = current.iter().chain(&added).copied().collect();
        crate::repository::tags::set_tags_for_ticket(conn, ticket_id, &desired, actor.uuid)?;
    }
    Ok(added)
}

/// `remove_tags` action. Returns the tags it actually removed (would
/// remove, in `shadow`).
fn execute_remove_tags(
    conn: &mut DbConnection,
    ticket_id: i32,
    config: &Value,
    actor: &ActorContext,
    shadow: bool,
) -> Result<Vec<i32>, ApplyError> {
    let current = crate::repository::tags::tag_ids_for_ticket(conn, ticket_id)?;
    let to_remove = tag_ids_in(config);
    let removed: Vec<i32> = current
        .iter()
        .filter(|t| to_remove.contains(t))
        .copied()
        .collect();
    if !removed.is_empty() && !shadow {
        let desired: Vec<i32> = current
            .iter()
            .filter(|t| !removed.contains(t))
            .copied()
            .collect();
        crate::repository::tags::set_tags_for_ticket(conn, ticket_id, &desired, actor.uuid)?;
    }
    Ok(removed)
}

fn execute_set_priority(
    conn: &mut DbConnection,
    action_index: usize,
    ticket_id: i32,
    config: &Value,
    shadow: bool,
) -> Result<String, ApplyError> {
    let priority_str = config
        .get("priority")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApplyError::ActionFailed {
            index: action_index,
            message: "set_priority missing priority".to_string(),
        })?;
    // TicketPriority includes distinct `urgent` and `none` tiers
    // (migration 2025-06-08-120000_add_ticket_priority_urgent_none).
    // The save linter in the rule editor should validate against
    // this set; we error here as defence-in-depth so an editor
    // mismatch surfaces with a clear message
    // rather than a silent demotion.
    let priority = match TicketPriority::parse(priority_str) {
        Some(priority) => priority,
        None => {
            return Err(ApplyError::ActionFailed {
                index: action_index,
                message: format!("unknown priority: {priority_str}"),
            })
        }
    };
    update_ticket_fields(
        conn,
        ticket_id,
        TicketUpdate {
            priority: Some(priority),
            ..Default::default()
        },
        None,
        shadow,
    )?;
    Ok(priority.as_str().to_string())
}

// =====================================================================
// Asset steps: the ticket's linked assets go to its requester, for good
// or on loan, and an offboarding takes back what the requester has. They
// write through the asset, loan and lifecycle repositories, so every change
// sends its own `asset*` sync actions, none of which the rule event outbox
// takes. Custody here is the asset's user (`primary_user_uuid`); the
// "managed by" custodian is left alone. An asset synced from another system
// gets its user from that system, so these steps leave it alone too.
// =====================================================================

/// Lifecycle reason on an asset a rule puts in service for the requester.
pub const RULE_ASSIGNED_REASON: &str = "Assigned to the requester by a rule";
/// Lifecycle reason on a loan or asset a rule takes back from the requester.
pub const RULE_RETURNED_REASON: &str = "Taken back from the requester by a rule";

/// Whether an assign step hands out an asset in `status`: one whose
/// category is assignable
/// ([`status_rules::flags`](crate::services::assets::status_rules::flags)).
/// An asset in repair, on loan, retired, lost or disposed isn't one to hand
/// out.
fn assignable(status: &str) -> bool {
    crate::models::AssetStatus::from_str_opt(status)
        .is_some_and(|s| crate::services::assets::status_rules::flags(s).assignable)
}

/// Whether a lend step lends an asset in `status`.
fn loanable(status: &str) -> bool {
    crate::models::AssetStatus::from_str_opt(status)
        .is_some_and(|s| crate::services::assets::status_rules::flags(s).loanable)
}

/// Longest loan a lend step sets, in days.
pub const MAX_LOAN_DAYS: i64 = 3650;

fn stamp_step(done: &mut Value, index: usize, kind: &str) {
    if let Some(obj) = done.as_object_mut() {
        obj.insert("index".into(), json!(index));
        obj.insert("kind".into(), json!(kind));
    }
}

/// The ticket's linked assets, lowest id first. A link's key is workspace
/// scoped, so these are all the ticket's own workspace's.
fn linked_assets(
    conn: &mut DbConnection,
    ticket_id: i32,
) -> QueryResult<Vec<crate::models::Asset>> {
    let mut assets = crate::repository::tickets::get_devices_for_ticket(conn, ticket_id)?;
    assets.sort_by_key(|a| a.id);
    Ok(assets)
}

fn requester_of(ticket: &crate::models::Ticket, index: usize) -> Result<Uuid, ApplyError> {
    ticket
        .requester_uuid
        .ok_or(ApplyError::NoRequester { index })
}

fn asset_refused(index: usize, asset: &crate::models::Asset, why: &str) -> ApplyError {
    ApplyError::AssetRefused {
        index,
        message: format!("\"{}\" {why}", asset.name),
    }
}

/// `in_repair` as "in repair", for a refusal's message.
fn status_words(status: &str) -> String {
    status.replace('_', " ")
}

/// A status move the rules refused, in their words.
fn move_refused(
    index: usize,
    asset: &crate::models::Asset,
    r: crate::services::assets::status_rules::MoveRefused,
) -> ApplyError {
    ApplyError::AssetRefused {
        index,
        message: format!("\"{}\": {}", asset.name, r.message()),
    }
}

fn transition_failed(
    index: usize,
    asset: &crate::models::Asset,
    e: crate::repository::asset_lifecycle::TransitionError,
) -> ApplyError {
    use crate::repository::asset_lifecycle::TransitionError;
    match e {
        TransitionError::Db(e) => ApplyError::Db(e),
        TransitionError::Refused(r) => move_refused(index, asset, r),
        TransitionError::AssetNotFound => asset_refused(index, asset, "no longer exists"),
        TransitionError::UnknownStatus(status) => asset_refused(
            index,
            asset,
            &format!("can't change to the unknown status {status}"),
        ),
        TransitionError::UnknownNamedStatus(id) => asset_refused(
            index,
            asset,
            &format!("can't change to the unknown status #{id}"),
        ),
        // A rule's move carries no disposal, opens or completes no record
        // and moves the asset to no place.
        TransitionError::RecordOnRelabel
        | TransitionError::InvalidSanitizationMethod(_)
        | TransitionError::NoRecordType { .. }
        | TransitionError::NoOpenRecord
        | TransitionError::RecordChoiceRequired { .. }
        | TransitionError::RecordNotOpen(_)
        | TransitionError::Record(_)
        | TransitionError::Move(_)
        | TransitionError::PlaceConflict
        | TransitionError::Standin(_) => asset_refused(index, asset, "can't change status"),
    }
}

fn loan_failed(
    index: usize,
    asset: &crate::models::Asset,
    e: crate::repository::asset_loans::LoanError,
) -> ApplyError {
    use crate::repository::asset_loans::LoanError;
    match e {
        LoanError::Db(e) => ApplyError::Db(e),
        LoanError::AlreadyOnLoan => asset_refused(index, asset, "is already on loan"),
        LoanError::NotLoanable(status) => asset_refused(
            index,
            asset,
            &format!("is {}, so it can't be lent", status_words(&status)),
        ),
        LoanError::Refused(r) => move_refused(index, asset, r),
        LoanError::AssetNotFound => asset_refused(index, asset, "no longer exists"),
        LoanError::LoanNotFound => asset_refused(index, asset, "has no such loan"),
        LoanError::AlreadyReturned => asset_refused(index, asset, "was already returned"),
        LoanError::InvalidReference => {
            asset_refused(index, asset, "can't be lent to someone who isn't here")
        }
    }
}

/// Set (or clear) an asset's user, sending `asset.updated`.
fn set_asset_user(
    conn: &mut DbConnection,
    asset_id: i32,
    user: Option<Uuid>,
) -> Result<(), ApplyError> {
    crate::repository::assets::update_device(
        conn,
        asset_id,
        crate::models::AssetUpdate {
            primary_user_uuid: Some(user),
            ..Default::default()
        },
    )?;
    Ok(())
}

/// Move an asset to `to_status` through the lifecycle, linked to the ticket.
fn move_asset(
    conn: &mut DbConnection,
    index: usize,
    ctx: &ApplyContext,
    ticket_id: i32,
    asset: &crate::models::Asset,
    to_status: &str,
    reason: &str,
) -> Result<(), ApplyError> {
    crate::repository::asset_lifecycle::transition(
        conn,
        crate::repository::asset_lifecycle::TransitionInput {
            asset_id: asset.id,
            to_status: to_status.to_string(),
            to_status_id: None,
            reason: Some(reason.to_string()),
            ticket_id: Some(ticket_id),
            metadata: json!({ "rule_id": ctx.rule_id }),
            actor_uuid: ctx.actor.uuid,
            disposal: None,
            // A rule's move writes no record, whatever the status opens.
            record: None,
            complete_record: None,
            places: None,
        },
    )
    .map(|_| ())
    .or_else(|e| match e {
        // Already there: nothing to move.
        crate::repository::asset_lifecycle::TransitionError::Refused(r) if r.is_same_status() => {
            Ok(())
        }
        e => Err(transition_failed(index, asset, e)),
    })
}

/// `assign_assets_to_requester` action. Each linked asset gets the requester
/// as its user and, when it isn't in service yet, goes in service. The
/// assets are all checked before any changes, so one that can't be handed
/// out refuses the step by name. No linked assets is a no-op. Returns what
/// changed (would change, in `shadow`).
fn execute_assign_assets(
    conn: &mut DbConnection,
    index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    shadow: bool,
) -> Result<Value, ApplyError> {
    let assets = linked_assets(conn, ticket.id)?;
    if assets.is_empty() {
        return Ok(json!({ "asset_ids": [] }));
    }
    let requester = requester_of(ticket, index)?;
    for asset in &assets {
        if asset.external_sync_source.is_some() {
            continue;
        }
        if !assignable(&asset.status) {
            return Err(asset_refused(
                index,
                asset,
                &format!(
                    "is {}, so it can't be assigned",
                    status_words(&asset.status)
                ),
            ));
        }
        // The move in service, asked of the rules the write asks.
        let in_service = crate::models::AssetStatus::InService;
        match crate::repository::asset_lifecycle::check_from_stored(
            &asset.status,
            in_service,
            crate::services::assets::status_rules::MoveFacts::by_hand(false, false),
        ) {
            Err(r) if !r.is_same_status() => return Err(move_refused(index, asset, r)),
            _ => {}
        }
    }
    let mut assigned = Vec::new();
    let mut unchanged = Vec::new();
    let mut synced = Vec::new();
    for asset in &assets {
        if asset.external_sync_source.is_some() {
            synced.push(asset.id);
            continue;
        }
        let sets_user = asset.primary_user_uuid != Some(requester);
        let goes_in_service = asset.status != crate::models::AssetStatus::InService.as_str();
        if !sets_user && !goes_in_service {
            unchanged.push(asset.id);
            continue;
        }
        assigned.push(asset.id);
        if shadow {
            continue;
        }
        if sets_user {
            set_asset_user(conn, asset.id, Some(requester))?;
        }
        if goes_in_service {
            move_asset(
                conn,
                index,
                ctx,
                ticket.id,
                asset,
                crate::models::AssetStatus::InService.as_str(),
                RULE_ASSIGNED_REASON,
            )?;
        }
    }
    Ok(json!({
        "requester_uuid": requester,
        "asset_ids": assigned,
        "unchanged_asset_ids": unchanged,
        "synced_asset_ids": synced,
    }))
}

/// `lend_assets` action. Each linked asset goes out on loan to the
/// requester, the loan linked to the ticket and due back `due_in_days` from
/// today when the step sets it. An asset already lent to the requester stays
/// as it is, so applying the rule again lends nothing twice. The assets are
/// all checked first; one lent to someone else, or in a status loans don't
/// start from, refuses the step by name. No linked assets is a no-op.
fn execute_lend_assets(
    conn: &mut DbConnection,
    index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    config: &Value,
    shadow: bool,
) -> Result<Value, ApplyError> {
    use crate::repository::asset_loans;

    let assets = linked_assets(conn, ticket.id)?;
    if assets.is_empty() {
        return Ok(json!({ "asset_ids": [], "loan_ids": [] }));
    }
    let requester = requester_of(ticket, index)?;
    let due_back = config
        .get("due_in_days")
        .and_then(Value::as_i64)
        .filter(|days| (1..=MAX_LOAN_DAYS).contains(days))
        .and_then(|days| {
            chrono::Utc::now()
                .date_naive()
                .checked_add_signed(chrono::Duration::days(days))
        });

    let mut to_lend = Vec::new();
    let mut already_lent = Vec::new();
    for asset in &assets {
        if let Some(loan) = asset_loans::active_for_asset(conn, asset.id)? {
            if loan.borrower_user_uuid == Some(requester) {
                already_lent.push(asset.id);
                continue;
            }
            return Err(asset_refused(
                index,
                asset,
                "is on loan to someone else, so it can't be lent",
            ));
        }
        if !loanable(&asset.status) {
            return Err(asset_refused(
                index,
                asset,
                &format!("is {}, so it can't be lent", status_words(&asset.status)),
            ));
        }
        to_lend.push(asset);
    }

    let mut loan_ids = Vec::new();
    if !shadow {
        for asset in &to_lend {
            let loan = asset_loans::issue(
                conn,
                asset_loans::IssueLoan {
                    asset_id: asset.id,
                    borrower_user_uuid: requester,
                    loaned_at: None,
                    due_back,
                    ticket_id: Some(ticket.id),
                    notes: None,
                    actor_uuid: ctx.actor.uuid,
                },
            )
            .map_err(|e| loan_failed(index, asset, e))?;
            loan_ids.push(loan.id);
        }
    }
    Ok(json!({
        "requester_uuid": requester,
        "asset_ids": to_lend.iter().map(|a| a.id).collect::<Vec<_>>(),
        "loan_ids": loan_ids,
        "due_back": due_back,
        "already_lent_asset_ids": already_lent,
    }))
}

/// `return_requester_assets` action, for offboarding. Every loan the
/// requester has out in this workspace comes back, whichever ticket it was
/// lent from, and every asset they're the user of loses them as its user and,
/// if it was in service, goes back in stock, linked to this ticket. A
/// requester with nothing out is a no-op.
fn execute_return_assets(
    conn: &mut DbConnection,
    index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    shadow: bool,
) -> Result<Value, ApplyError> {
    use crate::repository::asset_loans;

    let requester = requester_of(ticket, index)?;
    let mut returned_loans = Vec::new();
    let mut returned_assets = Vec::new();
    // Loans whose asset wasn't on loan any more: closed, the status kept.
    let mut kept_status = Vec::new();
    for (loan, asset) in asset_loans::active_for_borrower(conn, &requester)? {
        returned_loans.push(loan.id);
        let moves = if shadow {
            // What the return would do, asked of the same rules.
            crate::models::AssetStatus::from_str_opt(&loan.status_before).is_some_and(|to| {
                crate::repository::asset_lifecycle::check_for_loan(
                    &asset,
                    &crate::repository::asset_lifecycle::LoanMove::Return {
                        to,
                        to_id: loan.status_id_before,
                    },
                )
                .is_ok()
            })
        } else {
            asset_loans::return_loan_logged(
                conn,
                asset.id,
                loan.id,
                chrono::Utc::now(),
                ctx.actor.uuid,
                None,
                Some(RULE_RETURNED_REASON),
            )
            .map_err(|e| loan_failed(index, &asset, e))?
            .1
        };
        if moves {
            returned_assets.push(asset.id);
        } else {
            kept_status.push(asset.id);
        }
    }

    // Read after the returns, so each asset's status is the one it went back to.
    let mut held = crate::repository::assets::get_devices_for_user(conn, &requester)?;
    held.sort_by_key(|a| a.id);
    let mut cleared = Vec::new();
    let mut synced = Vec::new();
    for asset in &held {
        if asset.external_sync_source.is_some() {
            synced.push(asset.id);
            continue;
        }
        cleared.push(asset.id);
        if shadow {
            continue;
        }
        set_asset_user(conn, asset.id, None)?;
        if asset.status == crate::models::AssetStatus::InService.as_str() {
            move_asset(
                conn,
                index,
                ctx,
                ticket.id,
                asset,
                crate::models::AssetStatus::InStock.as_str(),
                RULE_RETURNED_REASON,
            )?;
        }
    }
    Ok(json!({
        "requester_uuid": requester,
        "loan_ids": returned_loans,
        "returned_asset_ids": returned_assets,
        "kept_status_asset_ids": kept_status,
        "cleared_asset_ids": cleared,
        "synced_asset_ids": synced,
    }))
}

// =====================================================================
// Record steps: work records on the ticket's linked assets, opened when the
// work starts and completed when it ends. They write through the records
// repository, so each record is checked as a record entered by hand is and
// sends its own `asset_record.*` sync action (and webhook). A record never
// moves an asset's status. A step names its record type by slug.
// =====================================================================

/// The step's record type by `slug`. A step that writes a new record needs
/// a live type; one that only completes records may name a type archived
/// since, as an edit may complete a record of one. The rule was saved with
/// a usable type; one removed or archived since fails the step.
fn step_record_type(
    conn: &mut DbConnection,
    index: usize,
    slug: &str,
    writes_new: bool,
) -> Result<crate::models::AssetRecordType, ApplyError> {
    match crate::repository::asset_record_types::get_by_slug(conn, slug)? {
        Some(t) if t.archived_at.is_none() || !writes_new => Ok(t),
        Some(_) => Err(ApplyError::ActionFailed {
            index,
            message: format!("the record type \"{slug}\" is archived"),
        }),
        None => Err(ApplyError::ActionFailed {
            index,
            message: format!("the record type \"{slug}\" isn't in this workspace"),
        }),
    }
}

fn record_failed(
    index: usize,
    asset: &crate::models::Asset,
    e: crate::repository::asset_records::RecordError,
) -> ApplyError {
    use crate::repository::asset_records::RecordError;
    match e {
        RecordError::Db(e) => ApplyError::Db(e),
        other => asset_refused(index, asset, &format!("can't take the record: {other}")),
    }
}

/// A text setting of a step, trimmed; `None` when absent or blank.
fn config_text(config: &Value, key: &str) -> Option<String> {
    config
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

/// The ticket's linked assets, lowest id first, each locked `FOR NO KEY
/// UPDATE` as a status change locks it, so a move into a status that opens
/// a record can't open one beside the step's.
fn lock_linked_assets(
    conn: &mut DbConnection,
    ticket_id: i32,
) -> QueryResult<Vec<crate::models::Asset>> {
    use crate::schema::assets;
    let ids: Vec<i32> = linked_assets(conn, ticket_id)?
        .iter()
        .map(|a| a.id)
        .collect();
    assets::table
        .filter(assets::id.eq_any(&ids))
        .order(assets::id.asc())
        .for_no_key_update()
        .load(conn)
}

/// The assets a record linked to the ticket names as its replacement. A
/// carry-over links the ticket to the replacement too, but the work on the
/// ticket was done on the asset it replaced, so no step writes a record on
/// one.
fn replacements_on_ticket(
    records: &[crate::models::AssetRecord],
) -> std::collections::HashSet<i32> {
    records
        .iter()
        .filter_map(|r| r.replacement_asset_id)
        .collect()
}

/// A record a step writes on `asset`, linked to the ticket and credited to
/// the rule.
fn rule_record(
    asset: &crate::models::Asset,
    rtype: &crate::models::AssetRecordType,
    ticket_id: i32,
    ctx: &ApplyContext,
    summary: Option<String>,
    occurred: crate::repository::asset_records::WorkDate,
    completion: Option<(crate::repository::asset_records::WorkDate, String)>,
) -> crate::repository::asset_records::NewRecord {
    let (completed, outcome) = match completion {
        Some((at, outcome)) => (Some(at), Some(outcome)),
        None => (None, None),
    };
    crate::repository::asset_records::NewRecord {
        asset_id: asset.id,
        record_type_id: rtype.id,
        summary,
        notes: None,
        occurred,
        completed,
        outcome,
        vendor: None,
        performed_by_uuid: None,
        reference: None,
        cost: None,
        ticket_id: Some(ticket_id),
        replacement_asset_id: None,
        snapshot: None,
        attributes: json!({}),
        source: crate::models::RecordSource::Rule,
        source_ref: None,
        import_job_id: None,
        rule_id: Some(ctx.rule_id),
        lifecycle_event_id: None,
        recorded_by: ctx.actor.uuid,
    }
}

/// `open_asset_record` action. Each linked asset gets an open record of the
/// step's type, started now (its day in the workspace's timezone), linked to
/// the ticket and credited to the rule. An asset that already has an open
/// record of the type on this ticket is left alone, so applying the rule
/// again opens nothing twice; so is one whose kind the type isn't offered
/// for, and one a record on the ticket names as a replacement. The records
/// are all checked before any is written, so one the type refuses refuses
/// the step by the asset's name. No linked assets is a no-op.
fn execute_open_record(
    conn: &mut DbConnection,
    index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    config: &Value,
    shadow: bool,
    record_assets: &mut Vec<i32>,
) -> Result<Value, ApplyError> {
    use crate::repository::asset_records::{self as records, WorkDate};

    let slug = config_text(config, "record_type").unwrap_or_default();
    let rtype = step_record_type(conn, index, &slug, true)?;
    let summary = config_text(config, "summary");
    let assets = lock_linked_assets(conn, ticket.id)?;
    let on_ticket = records::for_ticket(conn, ticket.id, false)?;
    let replacements = replacements_on_ticket(&on_ticket);
    let open_on: std::collections::HashSet<i32> = on_ticket
        .iter()
        .filter(|r| r.record_type_id == rtype.id && r.completed_on.is_none())
        .map(|r| r.asset_id)
        .collect();
    let tz = records::workspace_timezone(conn)?;
    let now = WorkDate::At(chrono::Utc::now());

    let mut to_open = Vec::new();
    let mut already_open = Vec::new();
    let mut not_for_kind = Vec::new();
    let mut replacement = Vec::new();
    for asset in &assets {
        if open_on.contains(&asset.id) {
            already_open.push(asset.id);
            continue;
        }
        if replacements.contains(&asset.id) {
            replacement.push(asset.id);
            continue;
        }
        if !rtype.applies_to(&asset.kind) {
            not_for_kind.push(asset.id);
            continue;
        }
        let input = rule_record(asset, &rtype, ticket.id, ctx, summary.clone(), now, None);
        records::check_new(conn, &input, asset, &rtype, tz)
            .map_err(|e| record_failed(index, asset, e))?;
        to_open.push((asset, input));
    }

    let mut record_ids = Vec::new();
    if !shadow {
        for (asset, input) in to_open.iter().cloned() {
            let written =
                records::create(conn, input).map_err(|e| record_failed(index, asset, e))?;
            record_ids.push(written.record.id);
            record_assets.push(asset.id);
        }
    }
    Ok(json!({
        "record_type": rtype.slug,
        "asset_ids": to_open.iter().map(|(a, _)| a.id).collect::<Vec<_>>(),
        "record_ids": record_ids,
        "already_open_asset_ids": already_open,
        "not_for_kind_asset_ids": not_for_kind,
        "replacement_asset_ids": replacement,
    }))
}

/// `complete_asset_records` action. The open records linked to the ticket,
/// of the step's type when it names one, complete now with the step's
/// outcome; a type that no longer has the outcome fails the step. With no
/// type, a record whose type has no such outcome stays open and is listed.
/// With `create_if_none`, each linked asset with no record of the type on
/// this ticket at all gets one already complete, started when the ticket
/// was created; one that has a record of it, open or complete, gets none, so
/// applying the rule again writes nothing, and nor does one a record on the
/// ticket names as a replacement. Everything is checked before anything is
/// written.
fn execute_complete_records(
    conn: &mut DbConnection,
    index: usize,
    ticket: &crate::models::Ticket,
    ctx: &ApplyContext,
    config: &Value,
    shadow: bool,
    record_assets: &mut Vec<i32>,
) -> Result<Value, ApplyError> {
    use crate::repository::asset_records::{self as records, RecordChanges, WorkDate};
    use crate::repository::{asset_record_types as types, assets as assets_repo};

    let outcome = config_text(config, "outcome").unwrap_or_default();
    let create_if_none = config
        .get("create_if_none")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let rtype = match config_text(config, "record_type") {
        Some(slug) => Some(step_record_type(conn, index, &slug, create_if_none)?),
        None => None,
    };
    if let Some(t) = &rtype {
        if t.outcome(&outcome).is_none() {
            return Err(ApplyError::ActionFailed {
                index,
                message: format!(
                    "the record type \"{}\" has no outcome \"{outcome}\"",
                    t.slug
                ),
            });
        }
    }
    // Locked, so an edit can't change one between the check and the write.
    let on_ticket = records::for_ticket(conn, ticket.id, true)?;
    let replacements = replacements_on_ticket(&on_ticket);
    let of_type: Vec<&crate::models::AssetRecord> = on_ticket
        .iter()
        .filter(|r| rtype.as_ref().is_none_or(|t| r.record_type_id == t.id))
        .collect();
    let tz = records::workspace_timezone(conn)?;
    let now = WorkDate::At(chrono::Utc::now());

    let mut to_complete = Vec::new();
    let mut left_open = Vec::new();
    for record in of_type.iter().filter(|r| r.completed_on.is_none()) {
        let asset = assets_repo::get_device_by_id(conn, record.asset_id)?;
        let record_type = match &rtype {
            Some(t) => t.clone(),
            None => types::get(conn, record.record_type_id)?
                .ok_or(ApplyError::Db(diesel::result::Error::NotFound))?,
        };
        if record_type.outcome(&outcome).is_none() {
            left_open.push(record.id);
            continue;
        }
        let changes = RecordChanges {
            completed: Some(Some(now)),
            outcome: Some(Some(outcome.clone())),
            ..Default::default()
        };
        records::check_update(
            conn,
            record,
            changes.clone(),
            &asset,
            &record_type,
            tz,
            ctx.actor.uuid,
        )
        .map_err(|e| record_failed(index, &asset, e))?;
        to_complete.push((*record, asset, changes));
    }

    let mut to_create = Vec::new();
    let mut not_for_kind = Vec::new();
    let mut replacement = Vec::new();
    if let (true, Some(rtype)) = (create_if_none, &rtype) {
        let started = WorkDate::At(ticket.created_at.and_utc());
        for asset in linked_assets(conn, ticket.id)? {
            if of_type.iter().any(|r| r.asset_id == asset.id) {
                continue;
            }
            if replacements.contains(&asset.id) {
                replacement.push(asset.id);
                continue;
            }
            if !rtype.applies_to(&asset.kind) {
                not_for_kind.push(asset.id);
                continue;
            }
            let input = rule_record(
                &asset,
                rtype,
                ticket.id,
                ctx,
                None,
                started,
                Some((now, outcome.clone())),
            );
            records::check_new(conn, &input, &asset, rtype, tz)
                .map_err(|e| record_failed(index, &asset, e))?;
            to_create.push((asset, input));
        }
    }

    let mut created_ids = Vec::new();
    if !shadow {
        for (record, asset, changes) in &to_complete {
            records::update(
                conn,
                record.id,
                record.version,
                changes.clone(),
                ctx.actor.uuid,
            )
            .map_err(|e| record_failed(index, asset, e))?;
            record_assets.push(asset.id);
        }
        for (asset, input) in &to_create {
            let written =
                records::create(conn, input.clone()).map_err(|e| record_failed(index, asset, e))?;
            created_ids.push(written.record.id);
            record_assets.push(asset.id);
        }
    }
    Ok(json!({
        "record_type": rtype.as_ref().map(|t| t.slug.clone()),
        "outcome": outcome,
        "completed_record_ids": to_complete.iter().map(|(r, _, _)| r.id).collect::<Vec<_>>(),
        "left_open_record_ids": left_open,
        "created_asset_ids": to_create.iter().map(|(a, _)| a.id).collect::<Vec<_>>(),
        "created_record_ids": created_ids,
        "not_for_kind_asset_ids": not_for_kind,
        "replacement_asset_ids": replacement,
    }))
}

/// A record step whose type can't be written by a rule, checked when the
/// rule is saved or goes live so that the step doesn't fail when it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepRecordTypeProblem {
    /// The step (one-indexed) names no live record type of the workspace's.
    Missing { step: usize, slug: String },
    /// The type is archived.
    Archived { step: usize, slug: String },
    /// The type requires a field a rule can't fill: `vendor`, `reference`,
    /// `cost`, `summary` (on a step without one) or one of its own fields;
    /// and for a record dated from the ticket's creation, `holder` or
    /// `location`, which are rarely known for a past day.
    Requires { step: usize, field: String },
    /// The outcome isn't one of the type's or, for a step that names no
    /// type, of any live type's.
    UnknownOutcome { step: usize, outcome: String },
}

impl StepRecordTypeProblem {
    pub fn message(&self) -> String {
        match self {
            Self::Missing { step, slug } => format!(
                "Step {step}: the record type \"{slug}\" isn't in this workspace, so pick another"
            ),
            Self::Archived { step, slug } => format!(
                "Step {step}: the record type \"{slug}\" is archived, so restore it or pick another"
            ),
            Self::Requires { step, field } => format!(
                "Step {step}: the record type requires {field}, which a rule can't fill in, so make it optional or pick another type"
            ),
            Self::UnknownOutcome { step, outcome } => format!(
                "Step {step}: \"{outcome}\" isn't an outcome of the record type, so pick another"
            ),
        }
    }
}

/// The first record step of `actions` whose type a rule can't write: one
/// gone, one archived that the step would write a new record of, one
/// requiring a field the step can't fill, or an outcome the type doesn't
/// have. A completion only writes a new record with `create_if_none`;
/// otherwise it fills in only the outcome, which an archived type's records
/// still take.
pub fn step_record_type_problem(
    conn: &mut DbConnection,
    actions: &Value,
) -> QueryResult<Option<StepRecordTypeProblem>> {
    use crate::models::CoreFieldMode;
    use crate::repository::asset_record_types as types;

    for (i, step) in actions.as_array().into_iter().flatten().enumerate() {
        let step_no = i + 1;
        let config = step.get("config").cloned().unwrap_or(Value::Null);
        let kind = step.get("kind").and_then(Value::as_str);
        // Whether the step writes new records, whether it gives them a
        // summary, and whether they are dated in the past.
        let (writes_new, summary, backdated) = match kind {
            Some("open_asset_record") => (true, config_text(&config, "summary").is_some(), false),
            Some("complete_asset_records") => {
                let creates = config
                    .get("create_if_none")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                (creates, false, creates)
            }
            _ => continue,
        };
        let outcome = config_text(&config, "outcome");
        let Some(slug) = config_text(&config, "record_type") else {
            // Only a completion may leave the type out: then its outcome
            // must be one some live type has.
            if let Some(outcome) = outcome {
                let known = types::list(conn, false)?
                    .iter()
                    .any(|t| t.outcome(&outcome).is_some());
                if !known {
                    return Ok(Some(StepRecordTypeProblem::UnknownOutcome {
                        step: step_no,
                        outcome,
                    }));
                }
            }
            continue;
        };
        let Some(rtype) = types::get_by_slug(conn, &slug)? else {
            return Ok(Some(StepRecordTypeProblem::Missing {
                step: step_no,
                slug,
            }));
        };
        if writes_new && rtype.archived_at.is_some() {
            return Ok(Some(StepRecordTypeProblem::Archived {
                step: step_no,
                slug,
            }));
        }
        if let Some(outcome) = outcome {
            if rtype.outcome(&outcome).is_none() {
                return Ok(Some(StepRecordTypeProblem::UnknownOutcome {
                    step: step_no,
                    outcome,
                }));
            }
        }
        if !writes_new {
            continue;
        }
        let mut required: Vec<String> = ["vendor", "reference", "cost"]
            .into_iter()
            .chain((!summary).then_some("summary"))
            .chain(
                backdated
                    .then_some(["holder", "location"])
                    .into_iter()
                    .flatten(),
            )
            .filter(|f| rtype.core_field(f) == CoreFieldMode::Required)
            .map(str::to_string)
            .collect();
        required.extend(
            rtype
                .field_schema
                .get("required")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_string),
        );
        if let Some(field) = required.into_iter().next() {
            return Ok(Some(StepRecordTypeProblem::Requires {
                step: step_no,
                field,
            }));
        }
    }
    Ok(None)
}

// =====================================================================
// Save-time preview (plan, "Save-time mandatory check"): how many recent tickets a rule's
// conditions match, and the ids a condition tree names.
// =====================================================================

/// How many recent tickets a save previews a rule against.
pub const PREVIEW_SCAN: i64 = 200;

/// Result of a preview-match against recent tickets.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PreviewMatch {
    pub matched: i64,
    pub scanned: i64,
    /// Up to five matching tickets, newest first.
    pub sample_ticket_ids: Vec<i32>,
}

/// Run `predicate` against the workspace's `scan_limit` newest tickets
/// (at most 1000) and count the matches. Merged tickets and blank ones
/// nobody has touched since "New ticket" made them are left out: neither
/// is a request a rule would act on. Leaves on event fields count as met (see
/// [`Predicate::matches`]).
pub fn preview_match(
    conn: &mut DbConnection,
    predicate: &Predicate,
    scan_limit: i64,
) -> QueryResult<PreviewMatch> {
    use crate::models::WorkflowStateCategory;
    use crate::schema::tickets::dsl;
    use diesel::PgExpressionMethods;

    let categories = crate::repository::workflow_states::categories(conn)?;
    let merged: Vec<i32> = categories
        .iter()
        .filter(|(_, c)| **c == WorkflowStateCategory::Merged)
        .map(|(id, _)| *id)
        .collect();
    let ids: Vec<i32> = dsl::tickets
        .filter(dsl::workflow_state_id.ne_all(merged))
        .filter(dsl::blank_at.is_distinct_from(dsl::updated_at.nullable()))
        .order((dsl::created_at.desc(), dsl::id.desc()))
        .limit(scan_limit.clamp(1, 1000))
        .select(dsl::id)
        .load(conn)?;
    let facts = load_ticket_facts_with(conn, &ids, &categories)?;
    let matching: Vec<i32> = facts
        .iter()
        .filter(|t| predicate.matches(t, None))
        .map(|t| t.id)
        .collect();
    Ok(PreviewMatch {
        matched: matching.len() as i64,
        scanned: facts.len() as i64,
        sample_ticket_ids: matching.into_iter().take(5).collect(),
    })
}

/// What rule conditions read from each of `ticket_ids`, in the order
/// given. Ids the workspace can't see are skipped.
pub fn load_ticket_facts(
    conn: &mut DbConnection,
    ticket_ids: &[i32],
) -> QueryResult<Vec<TicketFacts>> {
    let categories = crate::repository::workflow_states::categories(conn)?;
    load_ticket_facts_with(conn, ticket_ids, &categories)
}

fn load_ticket_facts_with(
    conn: &mut DbConnection,
    ticket_ids: &[i32],
    categories: &std::collections::HashMap<i32, crate::models::WorkflowStateCategory>,
) -> QueryResult<Vec<TicketFacts>> {
    use crate::schema::{tickets, user_profiles};
    use chrono::{DateTime, Utc};

    type Row = (
        i32,
        String,
        TicketPriority,
        Option<i32>,
        Option<Uuid>,
        Option<Uuid>,
        i32,
        DateTime<Utc>,
        DateTime<Utc>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
        Option<chrono::NaiveTime>,
        Option<DateTime<Utc>>,
        Option<chrono::NaiveTime>,
        Option<i32>,
        Option<i32>,
    );
    let rows: Vec<Row> = tickets::table
        .filter(tickets::id.eq_any(ticket_ids))
        .select((
            tickets::id,
            tickets::title,
            tickets::priority,
            tickets::category_id,
            tickets::requester_uuid,
            tickets::assignee_uuid,
            tickets::workflow_state_id,
            tickets::created_at,
            tickets::updated_at,
            tickets::first_response_at,
            tickets::closed_at,
            tickets::due_date,
            tickets::due_time,
            tickets::start_date,
            tickets::start_time,
            tickets::estimate_minutes,
            tickets::client_id,
        ))
        .load(conn)?;
    // A due or start date and time resolve in the workspace's timezone.
    let tz = if rows.iter().any(|r| r.11.is_some() || r.13.is_some()) {
        crate::repository::site_settings::workspace_timezone(conn)?
    } else {
        chrono_tz::Tz::UTC
    };
    let mut tags = crate::repository::tags::tag_ids_for_tickets(conn, ticket_ids)?;
    let requesters: Vec<Uuid> = rows.iter().filter_map(|r| r.4).collect();
    let emails = crate::repository::addresses::mail_addresses_here(conn, &requesters)?;
    let organizations: std::collections::HashMap<Uuid, String> = user_profiles::table
        .filter(user_profiles::user_uuid.eq_any(&requesters))
        .filter(user_profiles::organization.is_not_null())
        .select((
            user_profiles::user_uuid,
            user_profiles::organization.assume_not_null(),
        ))
        .load::<(Uuid, String)>(conn)?
        .into_iter()
        .collect();
    // The requester's client, read as the system: rules read places and
    // clients with the system's reader (architecture 6.4).
    let requester_clients = crate::repository::places::clients::clients_of_people(
        conn,
        &crate::repository::places::PlaceReader::System,
        &requesters,
    )?;
    let present = |s: Option<&String>| {
        s.map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };

    let mut by_id: std::collections::HashMap<i32, TicketFacts> = rows
        .into_iter()
        .map(|r| {
            let facts = TicketFacts {
                id: r.0,
                title: r.1,
                priority: r.2,
                category_id: r.3,
                requester_uuid: r.4,
                assignee_uuid: r.5,
                workflow_state_id: r.6,
                workflow_category: categories.get(&r.6).copied(),
                tag_ids: tags.remove(&r.0).unwrap_or_default(),
                created_at: r.7,
                updated_at: r.8,
                first_response_at: r.9,
                resolved_at: r.10,
                requester_email: present(r.4.and_then(|u| emails.get(&u))),
                requester_organization: present(r.4.and_then(|u| organizations.get(&u))),
                client_id: r.16,
                requester_client_id: r.4.and_then(|u| requester_clients.get(&u).copied()),
                due_at: r
                    .11
                    .map(|d| crate::services::ticket_dates::due_instant(d, r.12, tz)),
                due_time: r.12,
                start_at: r
                    .13
                    .map(|d| crate::services::ticket_dates::start_instant(d, r.14, tz)),
                start_time: r.14,
                estimate_minutes: r.15,
            };
            (facts.id, facts)
        })
        .collect();
    Ok(ticket_ids
        .iter()
        .filter_map(|id| by_id.remove(id))
        .collect())
}

/// The first id `refs` names that isn't in the workspace, as the
/// condition field naming it and the id.
pub fn unknown_condition_reference(
    conn: &mut DbConnection,
    refs: &ConditionRefs,
) -> QueryResult<Option<(ConditionField, i32)>> {
    use crate::schema::{tags, ticket_categories, workflow_states};

    let missing = |wanted: &std::collections::BTreeSet<i32>, found: Vec<i32>| {
        wanted.iter().copied().find(|id| !found.contains(id))
    };
    if !refs.category_ids.is_empty() {
        let found = ticket_categories::table
            .filter(ticket_categories::id.eq_any(&refs.category_ids))
            .select(ticket_categories::id)
            .load(conn)?;
        if let Some(id) = missing(&refs.category_ids, found) {
            return Ok(Some((ConditionField::CategoryId, id)));
        }
    }
    if !refs.workflow_state_ids.is_empty() {
        let found = workflow_states::table
            .filter(workflow_states::id.eq_any(&refs.workflow_state_ids))
            .select(workflow_states::id)
            .load(conn)?;
        if let Some(id) = missing(&refs.workflow_state_ids, found) {
            return Ok(Some((ConditionField::WorkflowStateId, id)));
        }
    }
    if !refs.tag_ids.is_empty() {
        let found = tags::table
            .filter(tags::id.eq_any(&refs.tag_ids))
            .select(tags::id)
            .load(conn)?;
        if let Some(id) = missing(&refs.tag_ids, found) {
            return Ok(Some((ConditionField::TagIds, id)));
        }
    }
    if !refs.client_ids.is_empty() {
        let wanted: Vec<i32> = refs.client_ids.iter().copied().collect();
        let found = crate::repository::places::clients::existing(
            conn,
            &crate::repository::places::PlaceReader::System,
            &wanted,
        )?;
        if let Some(id) = missing(&refs.client_ids, found) {
            return Ok(Some((ConditionField::Client, id)));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Strip the Option wrapper so test assertions stay readable.
    /// Production code keeps the Option<String> shape because that's
    /// what Diesel hands back for Array<Nullable<Text>> columns.
    fn flat(v: Vec<Option<String>>) -> Vec<String> {
        v.into_iter().flatten().collect()
    }

    #[test]
    fn empty_conditions_derive_empty_reads_set() {
        let conditions = json!([]);
        assert!(derive_reads_set(&conditions).is_empty());
    }

    #[test]
    fn single_leaf_condition_picks_one_field() {
        let conditions = json!({
            "kind": "leaf",
            "field": "ticket.priority",
            "op": "eq",
            "value": "high"
        });
        assert_eq!(flat(derive_reads_set(&conditions)), vec!["ticket.priority"]);
    }

    #[test]
    fn and_tree_collects_every_leaf() {
        let conditions = json!({
            "kind": "and",
            "children": [
                {"kind": "leaf", "field": "ticket.priority", "op": "eq", "value": "high"},
                {"kind": "leaf", "field": "ticket.category_id", "op": "eq", "value": 12}
            ]
        });
        let reads = flat(derive_reads_set(&conditions));
        assert_eq!(reads, vec!["ticket.category_id", "ticket.priority"]);
    }

    #[test]
    fn not_wraps_and_traversal_continues() {
        let conditions = json!({
            "kind": "not",
            "child": {
                "kind": "or",
                "children": [
                    {"kind": "leaf", "field": "ticket.title", "op": "contains", "value": "spam"},
                    {"kind": "leaf", "field": "ticket.tag_ids", "op": "has_any", "value": [1]}
                ]
            }
        });
        let reads = flat(derive_reads_set(&conditions));
        assert_eq!(reads, vec!["ticket.tag_ids", "ticket.title"]);
    }

    #[test]
    fn status_alias_expands_to_category() {
        let conditions = json!({
            "kind": "leaf",
            "field": "ticket.status",
            "op": "eq",
            "value": "open"
        });
        let reads = flat(derive_reads_set(&conditions));
        // ticket.status aliases the category column; conditioning
        // on either flags both for the linter so a rule that
        // mutates workflow_state_id while reading status is
        // caught as self-referential.
        assert_eq!(reads, vec!["ticket.workflow_state.category"]);
    }

    #[test]
    fn workflow_state_id_and_category_alias_each_other() {
        let conditions = json!({
            "kind": "leaf",
            "field": "ticket.workflow_state_id",
            "op": "eq",
            "value": 4
        });
        let reads = flat(derive_reads_set(&conditions));
        assert_eq!(
            reads,
            vec!["ticket.workflow_state.category", "ticket.workflow_state_id"]
        );
    }

    #[test]
    fn requester_email_expands_to_parent_uuid() {
        let conditions = json!({
            "kind": "leaf",
            "field": "ticket.requester.email",
            "op": "ends_with",
            "value": "@vip.example"
        });
        let reads = flat(derive_reads_set(&conditions));
        assert_eq!(
            reads,
            vec!["ticket.requester.email", "ticket.requester_uuid"]
        );
    }

    #[test]
    fn event_and_clock_fields_do_not_count_as_ticket_reads() {
        // These read event / engine metadata, not ticket state.
        // The self-referential linter only cares about state-vs-
        // state intersections.
        let conditions = json!({
            "kind": "and",
            "children": [
                {"kind": "leaf", "field": "event.changed_fields", "op": "has_any", "value": ["status"]},
                {"kind": "leaf", "field": "clock.minutes_since", "op": "gt", "value": 60}
            ]
        });
        assert!(derive_reads_set(&conditions).is_empty());
    }

    #[test]
    fn writes_set_from_set_status_action() {
        let actions = json!([
            { "kind": "set_status", "config": { "workflow_state_id": 7 } }
        ]);
        let writes = flat(derive_writes_set(&actions));
        assert_eq!(
            writes,
            vec![
                "ticket.resolved_at",
                "ticket.updated_at",
                "ticket.workflow_state.category",
                "ticket.workflow_state_id"
            ]
        );
    }

    #[test]
    fn writes_set_dedupes_across_actions() {
        let actions = json!([
            { "kind": "add_tags", "config": { "tag_ids": [1, 2] } },
            { "kind": "remove_tags", "config": { "tag_ids": [3] } }
        ]);
        let writes = flat(derive_writes_set(&actions));
        assert_eq!(writes, vec!["ticket.tag_ids", "ticket.updated_at"]);
    }

    #[test]
    fn reply_action_includes_synthetic_comments_key() {
        let actions = json!([
            { "kind": "reply", "config": { "visibility": "public", "body": "hi" } }
        ]);
        let writes = flat(derive_writes_set(&actions));
        assert!(writes.iter().any(|s| s == "ticket.comments"));
    }

    #[test]
    fn notify_action_has_no_ticket_state_writes() {
        let actions = json!([
            { "kind": "notify", "config": { "recipient": "requester", "subject": "x", "body": "y" } }
        ]);
        assert!(derive_writes_set(&actions).is_empty());
    }

    /// The asset steps write assets, loans and records and no ticket field,
    /// so a rule that reads the ticket never sees them as writes it reads.
    #[test]
    fn asset_actions_write_asset_keys_only() {
        let writes = |kind: &str| flat(derive_writes_set(&json!([{ "kind": kind }])));
        assert_eq!(writes("assign_assets_to_requester"), vec!["asset.custody"]);
        assert_eq!(writes("lend_assets"), vec!["asset.loan"]);
        assert_eq!(
            writes("return_requester_assets"),
            vec!["asset.custody", "asset.loan"]
        );
        assert_eq!(writes("open_asset_record"), vec!["asset.record"]);
        assert_eq!(writes("complete_asset_records"), vec!["asset.record"]);
    }

    #[test]
    fn an_is_empty_guard_is_not_a_read_beyond_guards() {
        let guard = json!({ "kind": "leaf", "field": "ticket.assignee_uuid", "op": "is_null" });
        let priority =
            json!({ "kind": "leaf", "field": "ticket.priority", "op": "eq", "value": "high" });
        let set = |v: &[&str]| v.iter().map(|f| Some(f.to_string())).collect::<Vec<_>>();
        // Under and groups from the root: a guard.
        assert_eq!(
            reads_beyond_guards(&json!({ "kind": "and", "children": [guard, priority] })),
            set(&["ticket.priority"])
        );
        assert_eq!(reads_beyond_guards(&guard), set(&[]));
        // Under or or not it decides what matches like any read.
        for wrapped in [
            json!({ "kind": "or", "children": [guard, priority] }),
            json!({ "kind": "not", "child": guard }),
        ] {
            assert!(
                reads_beyond_guards(&wrapped).contains(&Some("ticket.assignee_uuid".into())),
                "{wrapped}"
            );
        }
        // Any other read of the field counts.
        let named = json!({ "kind": "leaf", "field": "ticket.assignee_uuid", "op": "eq",
                            "value": "7b5f2c1e-3f0a-4c55-9f1d-0d1e2f3a4b5c" });
        assert_eq!(
            reads_beyond_guards(&json!({ "kind": "and", "children": [guard, named] })),
            set(&["ticket.assignee_uuid"])
        );
        assert_eq!(reads_beyond_guards(&json!([])), set(&[]));
    }

    #[test]
    fn stop_processing_action_contributes_nothing() {
        let actions = json!([
            { "kind": "stop_processing" }
        ]);
        assert!(derive_writes_set(&actions).is_empty());
    }

    fn lock_timeout(conn: &mut DbConnection) -> String {
        diesel::select(diesel::dsl::sql::<diesel::sql_types::Text>(
            "current_setting('lock_timeout')",
        ))
        .get_result(conn)
        .expect("read lock_timeout")
    }

    fn take(conn: &mut DbConnection, key: i64) -> QueryResult<usize> {
        diesel::sql_query("SELECT pg_advisory_xact_lock($1)")
            .bind::<BigInt, _>(key)
            .execute(conn)
    }

    /// A run's lock bound makes a held lock a transient error, and is lifted
    /// before the commit.
    #[test]
    fn the_lock_bound_covers_the_run_and_is_lifted_for_its_commit() {
        let key = 0x5eed_0000_0000_0000 | i64::from(rand::random::<u32>());
        let bound = std::time::Duration::from_millis(50);

        let mut holder = crate::test_helpers::setup_test_connection();
        take(&mut holder, key).expect("take the lock");
        let mut runner = crate::test_helpers::setup_test_connection();
        LockBound::set(&mut runner, bound).expect("bound");
        let err = take(&mut runner, key).expect_err("the lock is held elsewhere");
        assert!(crate::db::is_transient_error(&err), "{err}");

        let mut committer = crate::test_helpers::setup_test_connection();
        let before = lock_timeout(&mut committer);
        let lifted = LockBound::set(&mut committer, bound).expect("bound");
        assert_eq!(lock_timeout(&mut committer), "50ms");
        lifted.lift(&mut committer).expect("lift");
        assert_eq!(lock_timeout(&mut committer), before);
    }
}
