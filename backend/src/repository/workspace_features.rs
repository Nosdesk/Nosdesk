//! Workspace shape: the stored choices and the one resolver every reader uses.
//!
//! [`resolve`] reads a workspace's rows and applies the registry defaults
//! (`models::workspace_features`). The sync meta, the REST routes, the SLA
//! engine and its breach sweep all read through it, so "is SLA on here?" has
//! one answer.
//!
//! Reads filter on the workspace explicitly, so they answer the same under
//! the app role (row security scopes them too) and under a bypass context.

use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{Feature, FeatureMap, FeatureState, NewWorkspaceFeature, WorkspaceFeatureRow};
use crate::schema::workspace_features;

/// The workspace's stored choices, by feature key.
pub fn rows(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<Vec<WorkspaceFeatureRow>> {
    workspace_features::table
        .filter(workspace_features::workspace_id.eq(workspace_id))
        .order(workspace_features::feature.asc())
        .select(WorkspaceFeatureRow::as_select())
        .load(conn)
}

/// The workspace's effective shape: every feature, chosen or default.
pub fn resolve(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<FeatureMap> {
    let rows: Vec<(String, String)> = workspace_features::table
        .filter(workspace_features::workspace_id.eq(workspace_id))
        .select((workspace_features::feature, workspace_features::state))
        .load(conn)?;
    Ok(FeatureMap::from_rows(
        rows.iter().map(|(f, s)| (f.as_str(), s.as_str())),
    ))
}

/// One feature's effective state in the workspace.
pub fn state(
    conn: &mut DbConnection,
    workspace_id: i32,
    feature: Feature,
) -> QueryResult<FeatureState> {
    let stored: Option<String> = workspace_features::table
        .filter(workspace_features::workspace_id.eq(workspace_id))
        .filter(workspace_features::feature.eq(feature.key()))
        .select(workspace_features::state)
        .first(conn)
        .optional()?;
    Ok(FeatureMap::from_rows(stored.as_deref().map(|s| (feature.key(), s))).state(feature))
}

/// Whether the workspace's SLA engine runs: timing tickets, stamping their
/// targets and sweeping for breaches.
pub fn sla_running(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<bool> {
    Ok(state(conn, workspace_id, Feature::Sla)? != FeatureState::Off)
}

/// Whether the workspace's map runs: geocoding and tile requests. Off
/// unless location is on for the server and an admin turned the map on.
pub fn maps_on(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<bool> {
    Ok(state(conn, workspace_id, Feature::Maps)? != FeatureState::Off)
}

/// The SLA's one clock: the database's, as UTC. `on_since` is stamped from
/// it, so a ticket timed from it (turned back on by hand, or released after
/// confirmation) is never earlier than the switch-on that made it untimed.
/// The host's clock can run behind the database's by a few milliseconds, and
/// a ticket timed from that would stay untimed. `now()` is the transaction's
/// start, so every stamp in one write reads the same moment.
pub fn sla_clock_now(conn: &mut DbConnection) -> QueryResult<chrono::NaiveDateTime> {
    diesel::select(diesel::dsl::sql::<diesel::sql_types::Timestamp>(
        "(now() AT TIME ZONE 'UTC')",
    ))
    .get_result(conn)
}

/// When SLA was last turned back on in `workspace_id` after being off: a
/// ticket created before then is untimed until someone turns its SLA on.
/// `None` when it never was.
pub fn sla_on_since(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> QueryResult<Option<chrono::NaiveDateTime>> {
    let since: Option<Option<chrono::DateTime<Utc>>> = workspace_features::table
        .filter(workspace_features::workspace_id.eq(workspace_id))
        .filter(workspace_features::feature.eq(Feature::Sla.key()))
        .select(workspace_features::on_since)
        .first(conn)
        .optional()?;
    Ok(since.flatten().map(|t| t.naive_utc()))
}

// sync-audit-only: puts a feature back on its default; the audit trigger records the delete, and the demo seed that calls it runs before any client
/// Put `feature` back on its default in `workspace_id`, as though no admin
/// had chosen: the demo seed uses it so its backdated tickets are timed.
pub fn reset_to_default(
    conn: &mut DbConnection,
    workspace_id: i32,
    feature: Feature,
) -> QueryResult<usize> {
    diesel::delete(
        workspace_features::table
            .filter(workspace_features::workspace_id.eq(workspace_id))
            .filter(workspace_features::feature.eq(feature.key())),
    )
    .execute(conn)
}

/// What a write changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateChange {
    pub feature: Feature,
    pub before: FeatureState,
    pub after: FeatureState,
}

impl StateChange {
    pub fn changed(&self) -> bool {
        self.before != self.after
    }
}

/// Why a state can't be set.
#[derive(Debug, thiserror::Error)]
pub enum SetStateError {
    #[error("{feature} can't be {state}")]
    NotAllowed {
        feature: &'static str,
        state: &'static str,
    },
    #[error(transparent)]
    Db(#[from] diesel::result::Error),
}

// sync-audit-only: workspace shape is configuration; the row's audit trigger records the choice, and clients read the new shape from the capability flags every delta carries
/// Record an admin's choice for one feature in `workspace_id`, the workspace
/// the connection is pinned to, and do what the change itself does, in one
/// transaction.
/// Choosing the state a feature is already in rewrites nothing.
///
/// SLA (decision 16) writes nothing to tickets either way, so switching it
/// costs the same in a workspace of any size:
/// - on to off: the engine and the breach sweep stop;
/// - off to on: the row records `on_since`, and SLA times tickets created
///   from then; an older ticket stays untimed until someone turns its SLA on
///   (`services::sla::timing`). No breach is stamped.
///
/// Either way every client's pills and flags change at once, so the
/// workspace's resync floor rises and clients take a fresh snapshot, keeping
/// their caches, unsent writes and documents (no new data epoch).
pub fn set_state(
    conn: &mut DbConnection,
    workspace_id: i32,
    feature: Feature,
    state: FeatureState,
    actor: Option<Uuid>,
) -> Result<StateChange, SetStateError> {
    if !feature.allows(state) {
        return Err(SetStateError::NotAllowed {
            feature: feature.key(),
            state: state.as_str(),
        });
    }
    conn.transaction(|conn| {
        // One writer per workspace at a time, so two admins switching the
        // same feature can't both see the old state and both run its effects.
        diesel::sql_query(
            "SELECT pg_advisory_xact_lock(hashtext('nosdesk:workspace_features'), $1)",
        )
        .bind::<diesel::sql_types::Integer, _>(workspace_id)
        .execute(conn)?;
        let stored: Option<WorkspaceFeatureRow> = workspace_features::table
            .filter(workspace_features::workspace_id.eq(workspace_id))
            .filter(workspace_features::feature.eq(feature.key()))
            .select(WorkspaceFeatureRow::as_select())
            .first(conn)
            .optional()?;
        let before = FeatureMap::from_rows(
            stored
                .as_ref()
                .map(|r| (r.feature.as_str(), r.state.as_str())),
        )
        .state(feature);
        let change = StateChange {
            feature,
            before,
            after: state,
        };
        if !change.changed() {
            return Ok(change);
        }
        let row = NewWorkspaceFeature {
            workspace_id,
            feature: feature.key(),
            state: state.as_str(),
            updated_at: Utc::now(),
            updated_by: actor,
        };
        diesel::insert_into(workspace_features::table)
            .values(&row)
            .on_conflict((
                workspace_features::workspace_id,
                workspace_features::feature,
            ))
            .do_update()
            .set(&row)
            .execute(conn)?;
        if feature == Feature::Sla {
            if before == FeatureState::Off {
                diesel::update(
                    workspace_features::table
                        .filter(workspace_features::workspace_id.eq(workspace_id))
                        .filter(workspace_features::feature.eq(feature.key())),
                )
                // The database clock, the one `tickets.created_at` reads, so a
                // ticket created just after SLA turns on is never older than it.
                .set(workspace_features::on_since.eq(diesel::dsl::sql::<
                    diesel::sql_types::Nullable<diesel::sql_types::Timestamptz>,
                >("now()")))
                .execute(conn)?;
            }
            // elevated-in-workspace: back on the owner role for this workspace's own `workspaces` row
            // (the resync floor), which nosdesk_app can only read.
            diesel::sql_query("SET LOCAL ROLE nosdesk_admin").execute(conn)?;
            crate::repository::workspaces::raise_resync_floor(conn, workspace_id)?;
            diesel::sql_query("SET LOCAL ROLE nosdesk_app").execute(conn)?;
        }
        Ok(change)
    })
}

// sync-audit-only: provisioning writes the new workspace's starting shape; the audit trigger records it and no client is connected yet
/// Record a feature's starting state for the workspace the connection is
/// pinned to, unless the workspace already has a choice for it. Provisioning
/// calls this; an admin's write is [`set_state`].
pub fn seed_state(
    conn: &mut DbConnection,
    feature: Feature,
    state: FeatureState,
) -> QueryResult<bool> {
    debug_assert!(feature.allows(state));
    let workspace_id = crate::sync::session::current_workspace_id(conn)?.ok_or_else(|| {
        diesel::result::Error::QueryBuilderError(
            "seeding a feature needs a pinned workspace".into(),
        )
    })?;
    let written = diesel::insert_into(workspace_features::table)
        .values(&NewWorkspaceFeature {
            workspace_id,
            feature: feature.key(),
            state: state.as_str(),
            updated_at: Utc::now(),
            updated_by: None,
        })
        .on_conflict_do_nothing()
        .execute(conn)?;
    Ok(written > 0)
}
