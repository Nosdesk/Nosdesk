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

/// [`sla_running`] for the workspace the connection is pinned to. A
/// connection pinned to none has no workspace whose SLA could run.
pub fn sla_running_here(conn: &mut DbConnection) -> QueryResult<bool> {
    match crate::sync::session::current_workspace_id(conn)? {
        Some(workspace_id) => sla_running(conn, workspace_id),
        None => Ok(false),
    }
}

/// Every workspace with `feature` off, across tenants: the breach sweep's
/// skip list. The caller runs it under a bypass context. Off is never a
/// default (no engine defaults to off), so the rows are the whole answer.
pub fn workspaces_with_off(conn: &mut DbConnection, feature: Feature) -> QueryResult<Vec<i32>> {
    debug_assert_ne!(feature.default_state(), FeatureState::Off);
    workspace_features::table
        .filter(workspace_features::feature.eq(feature.key()))
        .filter(workspace_features::state.eq(FeatureState::Off.as_str()))
        .select(workspace_features::workspace_id)
        .load(conn)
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
