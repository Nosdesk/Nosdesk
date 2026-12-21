use diesel::prelude::*;
use diesel::result::Error;
use serde_json::json;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::*;
use crate::schema::*;
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// Default grace window between soft-delete and permanent purge.
/// Salesforce never hard-deletes; Google releases after 20 days;
/// Atlassian steers admins to "deactivate". Thirty days is a
/// middle ground that gives an admin a forgiving recovery window
/// without keeping personal data around indefinitely (GDPR-style
/// concerns when a user has explicitly asked for erasure are
/// handled by the "Permanently delete" admin action that bypasses
/// the window).
const DEFAULT_PURGE_GRACE_DAYS: i64 = 30;

/// Configurable grace window via `NOSDESK_USER_PURGE_GRACE_DAYS`.
/// Returns the [`Duration`](chrono::Duration) the retention worker
/// uses to decide which soft-deleted users to purge. Out-of-range
/// values (zero, negative, over a year) fall back to the default
/// rather than masking a config typo.
pub fn purge_grace_window() -> chrono::Duration {
    let days = std::env::var("NOSDESK_USER_PURGE_GRACE_DAYS")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .filter(|n| *n > 0 && *n <= 365)
        .unwrap_or(DEFAULT_PURGE_GRACE_DAYS);
    chrono::Duration::days(days)
}

/// Emit a `user.*` sync_action. History holds keys, never identity: the
/// payload names the person by uuid alone, and every reader that sends it on
/// (the delta, the live stream, webhooks) puts the person's current row in
/// its place first ([`crate::sync::user_rows`]). Called from inside the same
/// transaction as the SQL write so the event row appears atomically with the
/// changed row.
fn emit_user_event(
    conn: &mut DbConnection,
    user: &User,
    op: SyncOp,
    event_type: &'static str,
) -> QueryResult<()> {
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::User,
            aggregate_id: user.uuid.to_string(),
            op,
            event_type,
            data: json!({ "uuid": user.uuid }),
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;
    Ok(())
}

/// The `user` sync row of each of `people` in the pinned workspace, as the
/// person is now: what bootstrap sends and what a stored `user.*` event is
/// hydrated to. The email is the person's mail address in that workspace and
/// the role their role there (none once they have left). A person with no row
/// is absent from the map.
pub fn sync_rows(
    conn: &mut DbConnection,
    people: &[Uuid],
) -> QueryResult<std::collections::HashMap<Uuid, serde_json::Value>> {
    use std::collections::HashMap;
    if people.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<User> = get_users_by_uuids(people, conn)?;
    let emails = crate::repository::addresses::mail_addresses_here(conn, people)?;
    let roles: HashMap<Uuid, String> = workspace_members::table
        .filter(
            workspace_members::workspace_id
                .nullable()
                .eq(crate::repository::pinned_workspace().nullable()),
        )
        .filter(workspace_members::user_uuid.eq_any(people))
        .filter(workspace_members::removed_at.is_null())
        .select((workspace_members::user_uuid, workspace_members::role))
        .load::<(Uuid, String)>(conn)?
        .into_iter()
        .map(|(u, r)| (u, WorkspaceRole::from_db(&r).as_str().to_string()))
        .collect();
    let layouts: HashMap<Uuid, serde_json::Value> =
        crate::repository::user_preferences::get_many(conn, people)?
            .into_iter()
            .filter_map(|p| p.dashboard_layout.map(|dl| (p.user_uuid, dl)))
            .collect();
    // Their client and where they work in the pinned workspace. The projection
    // keeps both for staff and the person themselves.
    let reader = crate::repository::places::PlaceReader::System;
    let clients = crate::repository::places::clients::clients_of_people(conn, &reader, people)?;
    let work = crate::repository::places::work_sites::of_people(conn, &reader, people)?;
    Ok(rows
        .into_iter()
        .map(|user| {
            let row = json!({
                "uuid": user.uuid,
                "name": user.name,
                "email": emails.get(&user.uuid).cloned().unwrap_or_default(),
                "platform_role": user.platform_role,
                "workspace_role": roles.get(&user.uuid),
                "pronouns": user.pronouns,
                "avatar_url": user.avatar_url,
                "avatar_thumb": user.avatar_thumb,
                "deleted_at": user.deleted_at,
                "erased_at": user.erased_at,
                "dashboard_layout": layouts.get(&user.uuid),
                "client_id": clients.get(&user.uuid),
                "work_site_id": work.get(&user.uuid).and_then(|w| w.site_id),
                "work_location_id": work.get(&user.uuid).and_then(|w| w.location_id),
            });
            (user.uuid, row)
        })
        .collect())
}

/// The workspaces a change to `user_uuid`'s row must reach: every one whose
/// sync pool holds it ([`directory::workspaces_of_person`]), plus the pinned
/// one, which may not name the person yet (a projection writes the row before
/// it grants the membership).
///
/// [`directory::workspaces_of_person`]: crate::repository::directory::workspaces_of_person
fn workspaces_holding_user(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Vec<i32>> {
    let mut workspaces = crate::repository::directory::workspaces_of_person(conn, user_uuid)?;
    if let Some(pinned) = crate::sync::session::current_workspace_id(conn)? {
        if !workspaces.contains(&pinned) {
            workspaces.push(pinned);
        }
    }
    Ok(workspaces)
}

/// [`emit_user_event`] once in each of `workspaces`, pinning each in turn so
/// the event lands in that workspace's group with the person's role there,
/// then putting the caller's pin back. Runs inside the caller's transaction:
/// the pin is transaction-local.
fn emit_user_event_in_each(
    conn: &mut DbConnection,
    workspaces: &[i32],
    user: &User,
    op: SyncOp,
    event_type: &'static str,
) -> QueryResult<()> {
    let previous = crate::sync::session::current_workspace_id(conn)?;
    for &workspace_id in workspaces {
        crate::sync::session::pin_workspace(conn, workspace_id)?;
        emit_user_event(conn, user, op, event_type)?;
    }
    crate::sync::session::restore_workspace_pin(conn, previous)
}

/// Send `user.updated` for `user_uuid` in `workspace_id` alone, for a change
/// that holds only there: a membership granted, given a new role or removed.
/// The event carries the person's role in that workspace, or none once they
/// have left. Pins `workspace_id` inside a savepoint and puts the caller's pin
/// back, so it works from an unpinned admin or internal route too.
pub fn emit_user_updated_in(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<()> {
    conn.transaction(|conn| {
        let user: User = users::table.find(user_uuid).first(conn)?;
        emit_user_event_in_each(conn, &[workspace_id], &user, SyncOp::Update, "user.updated")
    })
}

/// Send `user.updated` for `user_uuid` to every workspace holding the
/// person's row ([`workspaces_holding_user`]), for a change that holds
/// everywhere, such as their primary email. Restores the caller's pin.
pub fn emit_user_updated_everywhere(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<()> {
    conn.transaction(|conn| {
        let user: User = users::table.find(user_uuid).first(conn)?;
        let workspaces = workspaces_holding_user(conn, user_uuid)?;
        emit_user_event_in_each(conn, &workspaces, &user, SyncOp::Update, "user.updated")
    })
}

/// Send `user.erased` in `workspace_id` alone, carrying the tombstone row: the
/// person was erased in place there (`repository::person_erasure`), and every
/// pool replaces their row with it, so what names them shows an erased person.
pub fn emit_user_erased(
    conn: &mut DbConnection,
    workspace_id: i32,
    tombstone: &User,
) -> QueryResult<()> {
    emit_user_event_in_each(
        conn,
        &[workspace_id],
        tombstone,
        SyncOp::Update,
        "user.erased",
    )
}

/// Observer fired after a user's row is updated. Mirrors
/// `UserCreatedObserver` so the search service can keep its index
/// in sync with name / email / role changes regardless of which
/// handler made the edit.
pub trait UserUpdatedObserver: Send + Sync {
    fn user_updated(&self, user: &User, primary_email: Option<&str>);
}

/// Observer fired after a user is deleted. Implementor removes the
/// user from the search index so the row doesn't haunt search
/// results after removal.
pub trait UserDeletedObserver: Send + Sync {
    fn user_deleted(&self, user_uuid: &Uuid);
}

// User repository functions

/// Every user in the deployment, across workspaces (instance maintenance
/// only). A workspace's people are `directory::list_people`.
pub fn get_users(conn: &mut DbConnection) -> Result<Vec<User>, Error> {
    users::table.order_by(users::name.asc()).load::<User>(conn)
}

// Get paginated users with filtering and sorting
/// Filter on the soft-delete state when paginating users. Default
/// is `Active` so every existing call site naturally hides
/// soft-deleted rows from active surfaces (mention search,
/// assignee pickers, the default admin list). The admin "Deleted
/// users" view passes [`DeletedFilter::Only`] to flip the
/// condition; debugging surfaces can pass [`DeletedFilter::All`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeletedFilter {
    Active,
    Only,
    All,
}

impl DeletedFilter {
    /// Parse the `deleted=` query string value. Unrecognised input
    /// falls back to `Active` so a typo doesn't accidentally
    /// expose soft-deleted rows.
    pub fn from_query(value: Option<&str>) -> Self {
        match value.map(str::trim).map(str::to_lowercase).as_deref() {
            Some("deleted") | Some("only") => DeletedFilter::Only,
            Some("all") => DeletedFilter::All,
            _ => DeletedFilter::Active,
        }
    }
}

/// Which People population the caller wants: the staff Team or the end-user
/// Requesters. Absent = the combined directory (no population filter).
#[derive(Clone, Copy)]
pub enum Population {
    Team,
    Requesters,
}

impl Population {
    /// Parse the `population=` query value; unknown/absent = None (no filter).
    pub fn from_query(value: Option<&str>) -> Option<Self> {
        match value.map(str::trim).map(str::to_lowercase).as_deref() {
            Some("team") => Some(Population::Team),
            Some("requesters") | Some("requester") => Some(Population::Requesters),
            _ => None,
        }
    }
}

/// The single definition of "this row is a requester (end-user)": platform role
/// `user` and a workspace membership of `member` (or none). Team is its
/// negation, so the split lives in one place. `workspace_id` is an i32, so the
/// interpolation is injection-safe (same idiom as the role filter).
fn requester_sql(workspace_id: i32) -> String {
    format!(
        "(users.platform_role = 'user' \
         AND COALESCE((SELECT role FROM workspace_members \
                       WHERE workspace_id = {workspace_id} AND user_uuid = users.uuid \
                       AND removed_at IS NULL), \
                      'member') = 'member')"
    )
}

/// What a people search matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchBy {
    /// The name or any of the person's addresses (staff).
    NameOrEmail,
    /// The name only: for a caller who isn't shown others' addresses.
    Name,
}

/// One page of the workspace's people (`directory::people`), filtered and
/// sorted. `users` has no row security, so the workspace scope is this
/// filter, not the connection's pin.
#[allow(clippy::too_many_arguments)]
pub fn get_paginated_users(
    conn: &mut DbConnection,
    page: i64,
    page_size: i64,
    sort_field: Option<String>,
    sort_direction: Option<String>,
    search: Option<String>,
    search_by: SearchBy,
    role: Option<String>,
    population: Option<Population>,
    assignable: bool,
    deleted: DeletedFilter,
    workspace_id: i32,
    roster: &crate::repository::directory::Roster,
) -> Result<(Vec<User>, i64), Error> {
    // Of the workspace's people, those the caller may know of
    // (`directory::roster`): a restriction on both the page and its total.
    let seen: Option<Vec<Uuid>> = match roster {
        crate::repository::directory::Roster::Everyone => None,
        crate::repository::directory::Roster::Only(seen) => Some(seen.iter().copied().collect()),
    };
    // Resolve search UUIDs once (if search is active). An address matches
    // only as this workspace records it (design P1).
    let search_uuids: Option<Vec<Uuid>> = match search.as_deref() {
        Some(term) if !term.is_empty() => {
            let pattern = format!("%{}%", term.to_lowercase());
            Some(match search_by {
                SearchBy::NameOrEmail => {
                    let mut found: Vec<Uuid> = users::table
                        .select(users::uuid)
                        .filter(users::name.ilike(pattern.clone()))
                        .load::<Uuid>(conn)?;
                    found.extend(crate::repository::addresses::people_with_address_like(
                        conn,
                        workspace_id,
                        &pattern,
                    )?);
                    found.sort();
                    found.dedup();
                    found
                }
                SearchBy::Name => users::table
                    .select(users::uuid)
                    .filter(users::name.ilike(pattern))
                    .load::<Uuid>(conn)?,
            })
        }
        _ => None,
    };

    // Parse role filter: a single role ("admin") or a comma-separated set
    // ("technician,audit_reviewer"), as the people list's multi-select sends.
    // "agent" is the plugin API's word for "technician"; unknown pieces are
    // dropped. "all" stays the no-filter sentinel.
    let parsed_roles: Vec<String> = match role.as_deref() {
        None => Vec::new(),
        Some("all") => Vec::new(),
        Some(s) => s
            .split(',')
            .map(|piece| piece.trim().to_lowercase())
            .map(|piece| {
                if piece == "agent" {
                    "technician".to_string()
                } else {
                    piece
                }
            })
            .filter(|piece| !piece.is_empty())
            .filter(|piece| crate::utils::parse_roles(piece).is_ok())
            .collect(),
    };

    // Build the post-W2 role filter as raw SQL. The legacy
    // `users.role` column is gone; "effective role" derives from
    // `users.platform_role` + the caller's `workspace_members.role` in
    // the request's workspace. One OR-clause per requested legacy role;
    // an empty result keeps the filter off entirely. `workspace_id` is an
    // i32, so interpolating it into the subquery is injection-safe.
    let role_sql_filter: Option<String> = if parsed_roles.is_empty() {
        None
    } else {
        let mut parts: Vec<String> = Vec::new();
        let mut any = false;
        for r in &parsed_roles {
            match r.as_str() {
                "admin" => {
                    parts.push(format!(
                        "(users.platform_role = 'platform_admin' \
                         OR (SELECT role FROM workspace_members \
                             WHERE workspace_id = {workspace_id} AND user_uuid = users.uuid \
                       AND removed_at IS NULL) \
                            IN ('owner', 'admin'))"
                    ));
                    any = true;
                }
                "technician" => {
                    parts.push(format!(
                        "(users.platform_role <> 'platform_admin' \
                         AND (SELECT role FROM workspace_members \
                              WHERE workspace_id = {workspace_id} AND user_uuid = users.uuid \
                       AND removed_at IS NULL) \
                             = 'agent')"
                    ));
                    any = true;
                }
                "user" => {
                    parts.push(format!(
                        "(users.platform_role <> 'platform_admin' \
                         AND COALESCE((SELECT role FROM workspace_members \
                                       WHERE workspace_id = {workspace_id} AND user_uuid = users.uuid \
                       AND removed_at IS NULL), \
                                      'member') = 'member')"
                    ));
                    any = true;
                }
                // audit_reviewer lives on users.platform_role.
                "audit_reviewer" => {
                    parts.push("users.platform_role = 'audit_reviewer'".to_string());
                    any = true;
                }
                _ => {}
            }
        }
        if any {
            Some(parts.join(" OR "))
        } else {
            // Caller asked for only audit_reviewer (no matches) —
            // force an empty result.
            Some("false".to_string())
        }
    };

    // Coarse People split: Team = staff, Requesters = end-users. One predicate
    // defines a requester; Team is its negation.
    let population_sql: Option<String> = population.map(|p| match p {
        Population::Requesters => requester_sql(workspace_id),
        Population::Team => format!("NOT {}", requester_sql(workspace_id)),
    });

    // CASE-rank used by sort-by-role: same tier ordering as the
    // derived projection (admin < technician < user < other), scoped to
    // the request's workspace.
    let role_rank_sql: String = format!(
        "CASE \
        WHEN users.platform_role = 'platform_admin' THEN 0 \
        WHEN (SELECT role FROM workspace_members \
              WHERE workspace_id = {workspace_id} AND user_uuid = users.uuid \
                       AND removed_at IS NULL) \
             IN ('owner', 'admin') THEN 1 \
        WHEN (SELECT role FROM workspace_members \
              WHERE workspace_id = {workspace_id} AND user_uuid = users.uuid \
                       AND removed_at IS NULL) \
             = 'agent' THEN 2 \
        ELSE 3 END"
    );

    // Sort-only correlated subqueries for the three fields that aren't
    // `users` columns. The handler enriches each page with the primary
    // email and the ticket / asset counts *after* LIMIT, so without
    // these the list could only ever be ordered by name and role.
    //
    // Each fragment deliberately mirrors the predicates of its
    // counterpart in `handlers::users` (`get_open_ticket_counts_batch`
    // / `get_device_counts_batch` / `get_primary_emails_batch`) — same
    // joins, same filters, and likewise no explicit workspace
    // predicate, leaving that to RLS on the same connection. If the
    // ORDER BY counted a different set than the displayed number, the
    // column would sort into an order the numbers appear to contradict.
    //
    // Static SQL, and `workspace_id` is an i32, so there is nothing
    // interpolated that could be injected. Same idiom as
    // `role_rank_sql` above.
    const OPEN_TICKET_COUNT_SQL: &str = "(SELECT COUNT(*) FROM tickets t \
         JOIN workflow_states ws ON ws.id = t.workflow_state_id \
         WHERE t.assignee_uuid = users.uuid \
           AND ws.category IN ('triage', 'backlog', 'active', 'in_review'))";
    const DEVICE_COUNT_SQL: &str = "(SELECT COUNT(*) FROM assets a \
         WHERE a.primary_user_uuid = users.uuid)";
    let primary_email_sql = crate::repository::addresses::mail_address_sql(workspace_id);

    // Count query with filters
    // An erased person is a tombstone that keeps their work resolving, not
    // one of the people listed.
    let mut count_query = users::table
        .filter(crate::repository::directory::listed_people(workspace_id))
        .filter(users::erased_at.is_null())
        .into_boxed();
    if let Some(ref uuids) = search_uuids {
        count_query = count_query.filter(users::uuid.eq_any(uuids.clone()));
    }
    if let Some(ref seen) = seen {
        count_query = count_query.filter(users::uuid.eq_any(seen.clone()));
    }
    if let Some(ref filter) = role_sql_filter {
        count_query = count_query.filter(diesel::dsl::sql::<diesel::sql_types::Bool>(filter));
    }
    if let Some(ref filter) = population_sql {
        count_query = count_query.filter(diesel::dsl::sql::<diesel::sql_types::Bool>(filter));
    }
    if assignable {
        count_query = count_query.filter(crate::repository::assignees::assignable_in(workspace_id));
    }
    count_query = match deleted {
        DeletedFilter::Active => count_query.filter(users::deleted_at.is_null()),
        DeletedFilter::Only => count_query.filter(users::deleted_at.is_not_null()),
        DeletedFilter::All => count_query,
    };
    let total: i64 = count_query.count().get_result(conn)?;

    // Data query with same filters + sort + pagination
    let mut query = users::table
        .filter(crate::repository::directory::listed_people(workspace_id))
        .filter(users::erased_at.is_null())
        .into_boxed();
    if let Some(ref uuids) = search_uuids {
        query = query.filter(users::uuid.eq_any(uuids.clone()));
    }
    if let Some(seen) = seen {
        query = query.filter(users::uuid.eq_any(seen));
    }
    if let Some(ref filter) = population_sql {
        query = query.filter(diesel::dsl::sql::<diesel::sql_types::Bool>(filter));
    }
    if let Some(ref filter) = role_sql_filter {
        query = query.filter(diesel::dsl::sql::<diesel::sql_types::Bool>(filter));
    }
    if assignable {
        query = query.filter(crate::repository::assignees::assignable_in(workspace_id));
    }
    query = match deleted {
        DeletedFilter::Active => query.filter(users::deleted_at.is_null()),
        DeletedFilter::Only => query.filter(users::deleted_at.is_not_null()),
        DeletedFilter::All => query,
    };
    query = match (sort_field.as_deref(), sort_direction.as_deref()) {
        (Some("name"), Some("asc")) => query
            .order(users::name.asc())
            .then_order_by(users::uuid.asc()),
        (Some("name"), _) => query
            .order(users::name.desc())
            .then_order_by(users::uuid.asc()),
        (Some("role"), Some("asc")) => query
            .order(diesel::dsl::sql::<diesel::sql_types::Integer>(&role_rank_sql).asc())
            .then_order_by(users::uuid.asc()),
        (Some("role"), _) => query
            .order(diesel::dsl::sql::<diesel::sql_types::Integer>(&role_rank_sql).desc())
            .then_order_by(users::uuid.asc()),
        (Some("created_at"), Some("asc")) => query
            .order(users::created_at.asc())
            .then_order_by(users::uuid.asc()),
        (Some("created_at"), _) => query
            .order(users::created_at.desc())
            .then_order_by(users::uuid.asc()),
        // A user with no primary email row sorts last either way,
        // rather than leading an A-Z sort with a blank cell.
        (Some("email"), Some("asc")) => query
            .order(
                diesel::dsl::sql::<diesel::sql_types::Nullable<diesel::sql_types::Text>>(
                    &primary_email_sql,
                )
                .asc()
                .nulls_last(),
            )
            .then_order_by(users::uuid.asc()),
        (Some("email"), _) => query
            .order(
                diesel::dsl::sql::<diesel::sql_types::Nullable<diesel::sql_types::Text>>(
                    &primary_email_sql,
                )
                .desc()
                .nulls_last(),
            )
            .then_order_by(users::uuid.asc()),
        (Some("open_ticket_count"), Some("asc")) => query
            .order(diesel::dsl::sql::<diesel::sql_types::BigInt>(OPEN_TICKET_COUNT_SQL).asc())
            .then_order_by(users::uuid.asc()),
        (Some("open_ticket_count"), _) => query
            .order(diesel::dsl::sql::<diesel::sql_types::BigInt>(OPEN_TICKET_COUNT_SQL).desc())
            .then_order_by(users::uuid.asc()),
        (Some("device_count"), Some("asc")) => query
            .order(diesel::dsl::sql::<diesel::sql_types::BigInt>(DEVICE_COUNT_SQL).asc())
            .then_order_by(users::uuid.asc()),
        (Some("device_count"), _) => query
            .order(diesel::dsl::sql::<diesel::sql_types::BigInt>(DEVICE_COUNT_SQL).desc())
            .then_order_by(users::uuid.asc()),
        _ => query
            .order(users::name.asc())
            .then_order_by(users::uuid.asc()),
    };

    let offset = (page - 1) * page_size;
    let results = query.offset(offset).limit(page_size).load::<User>(conn)?;
    Ok((results, total))
}

// Note: get_user_by_id removed - users table now uses UUID as primary key
// Use get_user_by_uuid instead.
//
// **Active-vs-any semantics.** `get_user_by_uuid` returns the row
// regardless of `deleted_at`. Use it ONLY for non-auth-gated paths
// that need to render or reference soft-deleted users (audit log,
// comment history, ticket assignee/requester display, admin
// "view-deleted" surfaces).
//
// For any path where the user's row drives an *authentication
// decision* — login, MFA verify, JWT validation, API token auth,
// passkey ceremony, password reset, OAuth callback — call
// [`find_active_by_uuid`] below instead. Otherwise a user
// soft-deleted between credential enrolment and the next auth
// attempt can still authenticate (F2C.2 H4 finding from the
// cross-codebase audit).
pub fn get_user_by_uuid(uuid: &Uuid, conn: &mut DbConnection) -> Result<User, Error> {
    users::table.find(uuid).first::<User>(conn)
}

/// The raw `users.platform_role` of `uuid`, or `None` when no such row is
/// readable. Kept as the stored string so a caller can fail closed on a value
/// [`PlatformRole::from_db`] would read as `User`.
pub fn platform_role_of(conn: &mut DbConnection, uuid: &Uuid) -> Result<Option<String>, Error> {
    users::table
        .find(uuid)
        .select(users::platform_role)
        .first::<String>(conn)
        .optional()
}

/// Fetch a user row only if the account is active (i.e. `deleted_at
/// IS NULL`). The active-only variant of [`get_user_by_uuid`].
///
/// Returns `Error::NotFound` for both "row doesn't exist" and
/// "row exists but is soft-deleted" — callers in auth paths
/// should treat both as "this user can't authenticate" without
/// distinguishing (don't leak deletion state in error messages
/// or response timing). The fail-closed direction.
///
/// **Use this in every auth gate.** The sibling repo's F2C audit
/// flagged "soft-deleted user can still authenticate via passkey"
/// as HIGH because the passkey login path looked up the user
/// without filtering `deleted_at`. The whole class of bug —
/// password reset, MFA verify, OAuth callback completion — has
/// the same shape.
pub fn find_active_by_uuid(uuid: &Uuid, conn: &mut DbConnection) -> Result<User, Error> {
    users::table
        .find(uuid)
        .filter(users::deleted_at.is_null())
        .first::<User>(conn)
}

pub fn get_user_by_name(name: &str, conn: &mut DbConnection) -> Result<User, Error> {
    users::table
        .filter(users::name.eq(name))
        .first::<User>(conn)
}

// sync-audit-only: inserts the bare account with no membership, so no workspace pool holds it yet; the membership writers in `workspaces.rs` send the row when they grant one. `user_helpers::create_user_with_email` grants the membership and sends `user.created` in one step. Callers: first-run admin setup and the demo seeder, which both add a membership next
pub fn create_user(user: NewUser, conn: &mut DbConnection) -> Result<User, Error> {
    diesel::insert_into(users::table)
        .values(user)
        .get_result(conn)
}

/// Apply a profile edit (name, pronouns, avatar, banner) and send
/// `user.updated` to every workspace holding the person's row, since the row
/// is the same in each. Restores the caller's pin.
pub fn update_user(
    user_uuid: &Uuid,
    user: UserUpdate,
    conn: &mut DbConnection,
    observer: Option<&dyn UserUpdatedObserver>,
) -> Result<User, Error> {
    // Wrap the UPDATE + sync emit in a single transaction so a
    // crash between the two never leaves the row updated without
    // a corresponding sync_actions event (or vice versa).
    let result: User = conn.transaction::<User, Error, _>(|conn| {
        let updated: User = diesel::update(users::table.find(user_uuid))
            .set(user)
            .get_result(conn)?;
        // emit::record fires inside emit_user_event, once per workspace.
        let workspaces = workspaces_holding_user(conn, updated.uuid)?;
        emit_user_event_in_each(conn, &workspaces, &updated, SyncOp::Update, "user.updated")?;
        Ok(updated)
    })?;

    if let Some(observer) = observer {
        // Fetch the primary email for the index doc; best-effort,
        // don't fail the update if the lookup misses.
        let primary_email = crate::repository::addresses::mail_address_here(conn, *user_uuid)
            .ok()
            .flatten();
        observer.user_updated(&result, primary_email.as_deref());
    }

    Ok(result)
}

/// Soft-delete a user: stamp `deleted_at`, emit `user.updated`,
/// and return the updated row. The row stays in the table so
/// historical references (tickets, audit log, plugin installs)
/// keep resolving; the active-user query filter hides it from
/// login + mention search + assignee pickers.
///
/// Restorable via [`restore_user`] until the retention worker
/// invokes [`purge_user`] after the grace window.
pub fn soft_delete_user(user_uuid: &Uuid, conn: &mut DbConnection) -> Result<User, Error> {
    conn.transaction::<User, Error, _>(|conn| {
        let now = chrono::Utc::now().naive_utc();
        let updated: User = diesel::update(users::table.find(user_uuid))
            .set((users::deleted_at.eq(Some(now)), users::updated_at.eq(now)))
            .get_result(conn)?;
        // emit::record fires inside emit_user_event.
        emit_user_event(conn, &updated, SyncOp::Update, "user.soft_deleted")?;
        Ok(updated)
    })
}

/// Inverse of [`soft_delete_user`]: clears `deleted_at` and emits
/// `user.updated`. The user becomes visible to all active-user
/// surfaces again. Cached sessions stay revoked (the auth gate
/// invalidated them on soft-delete); the restored user must
/// re-authenticate.
pub fn restore_user(user_uuid: &Uuid, conn: &mut DbConnection) -> Result<User, Error> {
    conn.transaction::<User, Error, _>(|conn| {
        let now = chrono::Utc::now().naive_utc();
        let updated: User = diesel::update(users::table.find(user_uuid))
            .set((
                users::deleted_at.eq::<Option<chrono::NaiveDateTime>>(None),
                users::updated_at.eq(now),
            ))
            .get_result(conn)?;
        // emit::record fires inside emit_user_event.
        emit_user_event(conn, &updated, SyncOp::Update, "user.restored")?;
        Ok(updated)
    })
}

// sync-audit-only: read-only query for the retention worker
/// Load every soft-deleted user whose `deleted_at` is older than
/// `before`. The retention worker calls this once per cron tick
/// to find rows it should hand to [`purge_user`].
pub fn list_users_pending_purge(
    conn: &mut DbConnection,
    before: chrono::NaiveDateTime,
) -> Result<Vec<User>, Error> {
    users::table
        .filter(users::deleted_at.is_not_null())
        .filter(users::deleted_at.lt(before))
        .filter(users::erased_at.is_null())
        .order(users::deleted_at.asc())
        .load::<User>(conn)
}

// sync-audit-only: read-only lookup for the purge jobs
/// The workspace a background purge of this account is recorded in: its
/// lowest-id membership, removed or not (a soft-deleted user's memberships
/// may be removed). `None` when it belongs to no workspace. `users` has no
/// workspace of its own, and the audit trigger needs one.
// members-any-status: a soft-deleted user's memberships may all be removed; the purge still needs their workspace
pub fn home_workspace_id(conn: &mut DbConnection, user_uuid: &Uuid) -> Result<Option<i32>, Error> {
    workspace_members::table
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .select(diesel::dsl::min(workspace_members::workspace_id))
        .first::<Option<i32>>(conn)
}

/// A purge refused because a workspace has no one to take over the person's
/// documentation: no owner, admin or platform admin other than the person.
/// Pages and revisions keep their author, so the account can't go until
/// someone can take them. [`purge_user`] returns it inside
/// [`Error::QueryBuilderError`]; [`no_page_successor`] reads it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoPageSuccessor {
    pub workspace_id: i32,
}

impl std::fmt::Display for NoPageSuccessor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "workspace {} has no owner, admin or platform admin to take over the purged person's documentation",
            self.workspace_id
        )
    }
}

impl std::error::Error for NoPageSuccessor {}

/// The [`NoPageSuccessor`] a [`purge_user`] error carries, if it is one.
pub fn no_page_successor(error: &Error) -> Option<NoPageSuccessor> {
    match error {
        Error::QueryBuilderError(inner) => inner.downcast_ref::<NoPageSuccessor>().copied(),
        _ => None,
    }
}

/// Who takes over `leaving`'s pages and revisions in `workspace_id`: the
/// workspace's owner, else one of its admins (the longest-standing first),
/// else a platform admin. Never `leaving`, nor a removed member or a deleted
/// account. `None` when there is no one.
fn page_successor(
    conn: &mut DbConnection,
    workspace_id: i32,
    leaving: &Uuid,
) -> QueryResult<Option<Uuid>> {
    for role in [WorkspaceRole::Owner, WorkspaceRole::Admin] {
        let found = workspace_members::table
            .inner_join(users::table)
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::role.eq(role.as_str()))
            .filter(workspace_members::removed_at.is_null())
            .filter(workspace_members::user_uuid.ne(leaving))
            .filter(users::deleted_at.is_null())
            .order((
                workspace_members::invited_at.asc(),
                workspace_members::user_uuid.asc(),
            ))
            .select(workspace_members::user_uuid)
            .first::<Uuid>(conn)
            .optional()?;
        if found.is_some() {
            return Ok(found);
        }
    }
    users::table
        .filter(users::platform_role.eq(PlatformRole::PlatformAdmin.as_str()))
        .filter(users::uuid.ne(leaving))
        .filter(users::deleted_at.is_null())
        .order(users::uuid.asc())
        .select(users::uuid)
        .first::<Uuid>(conn)
        .optional()
}

/// Hard-delete a user and every row that FK-references them. Only
/// the retention worker (after the grace window), an admin's permanent
/// delete and a workspace import's reset call this. Admin "Delete"
/// buttons route through [`soft_delete_user`] instead.
///
/// Every workspace whose sync pool holds the person hears of it: the
/// replies deleted, the tickets, assets and pages that named them, and
/// `user.deleted`, each in its own workspace. Run it on a bypass
/// connection, which sees every workspace's rows; the caller's pin is
/// put back.
///
/// Renamed from `delete_user` in the soft-delete rollout so it's
/// obvious at call sites which semantics are being requested.
pub fn purge_user(
    user_uuid: &Uuid,
    conn: &mut DbConnection,
    observer: Option<&dyn UserDeletedObserver>,
) -> Result<usize, Error> {
    purge_user_with_mail(user_uuid, conn, observer).map(|(count, _)| count)
}

/// [`purge_user`], returning the stored originals of the person's messages
/// as well, for the caller to delete once it commits
/// (`services::person_erasure::delete_raw_mail`). Their copies go first
/// (`repository::person_copies`), in every workspace the connection reads.
pub fn purge_user_with_mail(
    user_uuid: &Uuid,
    conn: &mut DbConnection,
    observer: Option<&dyn UserDeletedObserver>,
) -> Result<(usize, Vec<crate::repository::person_copies::RawMail>), Error> {
    use crate::schema::{
        article_contents, attachments, projects, sync_history, user_auth_identities,
    };

    // Start a transaction to ensure all-or-nothing deletion
    conn.transaction::<_, Error, _>(|conn| {
        // Read before anything below clears the records that make the
        // person one of a workspace's people.
        let workspaces = workspaces_holding_user(conn, *user_uuid)?;

        // === Phase 0: Their home ===
        // Residential places tied to the person keep only the suburb and
        // postcode (decision A15). First: the ticket's requester and the
        // places' `origin_person_uuid` are the only handles, and the steps
        // below clear the one and the user delete clears the other.
        crate::repository::places::erasure::purge_person(
            conn,
            &crate::repository::places::PlaceReader::System,
            *user_uuid,
        )
        .map_err(|e| match e {
            crate::repository::places::PlaceError::Db(e) => e,
            other => Error::QueryBuilderError(
                format!("erasing the purged person's places: {other:?}").into(),
            ),
        })?;
        // Their copies (mail, notifications, searches, originals), found by
        // their addresses before those go.
        let addresses = crate::repository::addresses::every_address_of(conn, *user_uuid)?;
        let copies = crate::repository::person_copies::forget(conn, *user_uuid, &addresses)?;

        // === Phase 1: Handle RESTRICT constraints ===
        // Tables with ON DELETE RESTRICT require explicit deletion/reassignment first

        // 1a. Delete all comments by this user, with their files.
        crate::repository::comments::delete_all_by_purged_author(conn, user_uuid)?;

        // 1b. Tickets: requester (RESTRICT), assignee, creator, closer, and
        // the asset links the person made.
        crate::repository::tickets::clear_purged_person_from_tickets(conn, user_uuid)?;

        // 1c. Documentation pages' and revisions' authors (RESTRICT) go to
        // someone who stays in each page's workspace; a verification is
        // cleared.
        let mut successors = std::collections::BTreeMap::new();
        for workspace_id in
            crate::repository::documentation::workspaces_authored_by(conn, user_uuid)?
        {
            let Some(successor) = page_successor(conn, workspace_id, user_uuid)? else {
                tracing::warn!(
                    %user_uuid,
                    workspace_id,
                    "purge refused: no owner, admin or platform admin to take over the person's documentation"
                );
                return Err(Error::QueryBuilderError(Box::new(NoPageSuccessor {
                    workspace_id,
                })));
            };
            successors.insert(workspace_id, successor);
        }
        crate::repository::documentation::clear_purged_person_from_pages(
            conn,
            user_uuid,
            &successors,
        )?;

        // === Phase 2: Handle SET NULL constraints ===
        // These tables have ON DELETE SET NULL but handled explicitly for clarity

        // 2a. Devices: user, manager and creator.
        crate::repository::assets::clear_purged_person_from_assets(conn, user_uuid)?;

        // 2c. Projects
        diesel::update(projects::table.filter(projects::created_by.eq(user_uuid)))
            .set(projects::created_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;
        diesel::update(projects::table.filter(projects::owner_uuid.eq(user_uuid)))
            .set(projects::owner_uuid.eq::<Option<Uuid>>(None))
            .execute(conn)?;

        // 2d. Attachments
        diesel::update(attachments::table.filter(attachments::uploaded_by.eq(user_uuid)))
            .set(attachments::uploaded_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;

        // 2e. Linked tickets
        crate::repository::linked_tickets::clear_purged_person_from_links(conn, user_uuid)?;

        // 2f. Project tickets
        crate::repository::projects::clear_purged_person_from_project_tickets(conn, user_uuid)?;

        // 2h. Article contents
        diesel::update(article_contents::table.filter(article_contents::created_by.eq(user_uuid)))
            .set(article_contents::created_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;
        diesel::update(article_contents::table.filter(article_contents::updated_by.eq(user_uuid)))
            .set(article_contents::updated_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;

        // 2i. Sync history
        diesel::update(sync_history::table.filter(sync_history::initiated_by.eq(user_uuid)))
            .set(sync_history::initiated_by.eq::<Option<Uuid>>(None))
            .execute(conn)?;

        // 2j. User auth identities created_by
        diesel::update(
            user_auth_identities::table.filter(user_auth_identities::created_by.eq(user_uuid)),
        )
        .set(user_auth_identities::created_by.eq::<Option<Uuid>>(None))
        .execute(conn)?;


        // 2l. Saved import matches keep the answer, not who gave it, and
        // forget any that name the person: their email as the value in the
        // file, or the person as the answer.
        let addresses = crate::repository::addresses::every_address_of(conn, *user_uuid)?;
        crate::repository::imports::forget_person_answers(conn, *user_uuid, &addresses)?;

        // 2n. A helpdesk import's mappings to the account go, so a rerun
        // brings the person across again instead of finding nothing.
        crate::repository::import_source_ids::forget_account(conn, *user_uuid)?;

        // 2m. Device loans: return any active loan, restoring the asset's
        // status. The user delete below then sets the borrower NULL (ON DELETE
        // SET NULL), so the ledger outlives the account.
        crate::repository::asset_loans::return_loans_of_purged_borrower(conn, user_uuid).map_err(
            |e| match e {
                crate::repository::asset_loans::LoanError::Db(e) => e,
                other => Error::QueryBuilderError(
                    format!("releasing the purged borrower's loans: {other:?}").into(),
                ),
            },
        )?;

        // === Phase 3: Delete CASCADE tables explicitly (for clarity) ===
        // These would be deleted automatically by CASCADE, but explicit is clearer

        // 3a. Delete user auth identities
        diesel::delete(
            user_auth_identities::table.filter(user_auth_identities::user_uuid.eq(user_uuid)),
        )
        .execute(conn)?;

        // 3b. Forget their addresses: their own, and every workspace's
        // records of them (2k: rows naming them as who added one let go).
        crate::repository::addresses::forget_person(conn, *user_uuid)?;

        // === Phase 4: Delete the user ===
        // The emit below names only the uuid (see `emit_user_event`):
        // every session drops the row, and nothing about the person
        // outlives the purge in a client's cache.
        let user_row: User = users::table.find(user_uuid).first(conn)?;
        let deleted_count = diesel::delete(users::table.find(user_uuid)).execute(conn)?;

        if deleted_count > 0 {
            // emit::record fires inside emit_user_event, once per workspace.
            emit_user_event_in_each(conn, &workspaces, &user_row, SyncOp::Delete, "user.deleted")?;
        }

        Ok((deleted_count, copies.raw_mail))
    })
    .inspect(|(count, _)| {
        if *count > 0 {
            if let Some(observer) = observer {
                observer.user_deleted(user_uuid);
            }
        }
    })
}

// Batch get users by UUIDs
pub fn get_users_by_uuids(uuids: &[Uuid], conn: &mut DbConnection) -> Result<Vec<User>, Error> {
    users::table
        .filter(users::uuid.eq_any(uuids))
        .order_by(users::name.asc())
        .load::<User>(conn)
}

/// Batch-fetch users into a `uuid -> User` map, the batched counterpart to
/// per-row `get_user_by_uuid` in list/DTO assembly. Duplicate or missing
/// input uuids are harmless (the DB returns each user once; absent uuids
/// simply aren't in the map).
pub fn get_user_map_by_uuids(
    uuids: &[Uuid],
    conn: &mut DbConnection,
) -> Result<std::collections::HashMap<Uuid, User>, Error> {
    Ok(get_users_by_uuids(uuids, conn)?
        .into_iter()
        .map(|u| (u.uuid, u))
        .collect())
}

/// Like [`get_user_map_by_uuids`] but overlays each user's PER-WORKSPACE persona
/// override (O7) onto `User.name` AND `User.avatar_url`, so callers that render
/// users in the active workspace show the persona name and avatar (e.g.
/// "Warehouse Labourer at Foodcare") rather than the global control-plane
/// record. RLS scopes the override to the active workspace; users without a
/// persona keep their global values. Use this for display surfaces (assignee /
/// author / roster); use the plain map when you need the canonical global
/// record (audit, notifications).
pub fn get_user_map_by_uuids_with_persona(
    uuids: &[Uuid],
    conn: &mut DbConnection,
) -> Result<std::collections::HashMap<Uuid, User>, Error> {
    let mut map = get_user_map_by_uuids(uuids, conn)?;
    let overrides = crate::repository::user_contact::persona_overrides(conn, uuids)?;
    for (uuid, persona) in overrides {
        if let Some(user) = map.get_mut(&uuid) {
            if let Some(name) = persona.display_name {
                user.name = name;
            }
            if let Some(avatar) = persona.avatar_url {
                user.avatar_url = Some(avatar);
                // No per-workspace thumbnail; clear the global one so the UI
                // uses the full override image.
                user.avatar_thumb = None;
            }
        }
    }
    Ok(map)
}

/// How each of `people` is named to someone reading about them now: their
/// name in the pinned workspace (its persona, when they have one), and
/// "Erased person" for a tombstone, someone with no row left, or anyone who
/// isn't one of the pinned workspace's people (`users` has no row security,
/// and a key in written content is whatever its writer typed, so a name
/// reaches a workspace only for its own people). With no workspace pinned no
/// one is named. Every uuid given is in the map, so a caller never shows a
/// bare key or an empty name.
///
/// For staff and for what the workspace keeps (its audit, its exports). A
/// reader who may not know of everyone reads [`display_names_for`].
pub fn display_names(
    conn: &mut DbConnection,
    people: &[Uuid],
) -> Result<std::collections::HashMap<Uuid, String>, Error> {
    Ok(people_as_seen(conn, people, None)?
        .into_iter()
        .map(|(person, shown)| (person, shown.name))
        .collect())
}

/// [`display_names`] as `viewer` reads them: someone they may not know of
/// (`directory::roster`), such as another requester a reply mentions, reads
/// "Someone", and no name of theirs leaves the server.
pub fn display_names_for(
    conn: &mut DbConnection,
    viewer: &crate::repository::ticket_visibility::VisibilityContext,
    people: &[Uuid],
) -> Result<std::collections::HashMap<Uuid, String>, Error> {
    Ok(people_as_seen(conn, people, Some(viewer))?
        .into_iter()
        .map(|(person, shown)| (person, shown.name))
        .collect())
}

/// How a person is shown to someone reading about them now: a name, and a
/// photo when they have one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub name: String,
    pub avatar_thumb: Option<String>,
}

/// [`display_names`], with each named person's photo (their thumbnail, or
/// their workspace persona's image). An erased person or anyone not of the
/// pinned workspace has none.
pub fn display_people(
    conn: &mut DbConnection,
    people: &[Uuid],
) -> Result<std::collections::HashMap<Uuid, Shown>, Error> {
    people_as_seen(conn, people, None)
}

/// [`display_people`] as `viewer` reads them, as [`display_names_for`]
/// does: someone they may not know of is "Someone", with no photo.
pub fn display_people_for(
    conn: &mut DbConnection,
    viewer: &crate::repository::ticket_visibility::VisibilityContext,
    people: &[Uuid],
) -> Result<std::collections::HashMap<Uuid, Shown>, Error> {
    people_as_seen(conn, people, Some(viewer))
}

/// `person` as a reader in the pinned workspace, for naming people to them
/// ([`display_people_for`]): staff there read everyone; anyone else, their
/// roster. With no workspace pinned, or no row, a reader who knows no one.
pub fn reader_in_pinned(
    conn: &mut DbConnection,
    person: Uuid,
) -> Result<crate::repository::ticket_visibility::VisibilityContext, Error> {
    use crate::repository::ticket_visibility::VisibilityContext;
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Ok(VisibilityContext::requester_only(person));
    };
    let platform_role: Option<String> = users::table
        .filter(users::uuid.eq(person))
        .select(users::platform_role)
        .first::<String>(conn)
        .optional()?;
    Ok(VisibilityContext::new(
        person,
        crate::models::PlatformRole::from_db(platform_role.as_deref().unwrap_or("")),
        crate::repository::user_helpers::workspace_role_in(conn, workspace_id, person),
    ))
}

/// The one reading behind the four above. "Erased person" with no photo
/// for a tombstone or anyone not of the pinned workspace; "Someone" with no
/// photo for one of its people `viewer` may not know of.
fn people_as_seen(
    conn: &mut DbConnection,
    people: &[Uuid],
    viewer: Option<&crate::repository::ticket_visibility::VisibilityContext>,
) -> Result<std::collections::HashMap<Uuid, Shown>, Error> {
    if people.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let locale =
        crate::utils::locale::parse_bcp47(crate::utils::locale::DEFAULT_LOCALE).unwrap_or_default();
    let erased = crate::utils::i18n::tr(&locale, "person-erased");
    let workspace = crate::sync::session::current_workspace_id(conn)?;
    let ours: Vec<Uuid> = match workspace {
        Some(workspace_id) => {
            crate::repository::directory::people_among(conn, workspace_id, people)?
                .into_iter()
                .collect()
        }
        None => Vec::new(),
    };
    // Of the workspace's people, those this reader may not know of.
    let unseen: std::collections::HashSet<Uuid> = match (viewer, workspace) {
        (Some(viewer), Some(workspace_id)) if !viewer.sees_all() => {
            let seen = crate::repository::directory::visible_people_among(
                conn,
                workspace_id,
                viewer,
                &ours,
            )?;
            ours.iter().filter(|u| !seen.contains(u)).copied().collect()
        }
        _ => std::collections::HashSet::new(),
    };
    let someone = crate::utils::i18n::tr(&locale, "person-unseen");
    let named: Vec<Uuid> = ours.into_iter().filter(|u| !unseen.contains(u)).collect();
    let found = get_user_map_by_uuids_with_persona(&named, conn)?;
    Ok(people
        .iter()
        .map(|person| {
            if unseen.contains(person) {
                return (
                    *person,
                    Shown {
                        name: someone.clone(),
                        avatar_thumb: None,
                    },
                );
            }
            let shown = found
                .get(person)
                .filter(|u| u.erased_at.is_none() && !u.name.trim().is_empty())
                .map(|u| Shown {
                    name: u.name.clone(),
                    avatar_thumb: u.avatar_thumb.clone().or_else(|| u.avatar_url.clone()),
                })
                .unwrap_or_else(|| Shown {
                    name: erased.clone(),
                    avatar_thumb: None,
                });
            (*person, shown)
        })
        .collect())
}

// Count total users in the database (for onboarding check)
pub fn count_users(conn: &mut DbConnection) -> Result<i64, Error> {
    users::table.count().get_result(conn)
}

// sync-audit-only: User MFA mutations — sensitive fields, not in the sync user projection. Coverage lives in security_events / audit_log
/// Update user MFA fields by UUID
pub fn update_user_mfa(
    uuid: &Uuid,
    mfa_update: UserMfaUpdate,
    conn: &mut DbConnection,
) -> Result<User, Error> {
    diesel::update(users::table.filter(users::uuid.eq(uuid)))
        .set(mfa_update)
        .get_result(conn)
}

// sync-audit-only: User MFA mutations — sensitive fields, not in the sync user projection. Coverage lives in security_events / audit_log
/// Wipe MFA enrolment for a user: clear the TOTP secret and backup
/// codes, flip `mfa_enabled` off, and bump `updated_at`. Used by
/// the CLI admin lockout-recovery path — the user re-enrols on
/// their next login. `UserMfaUpdate` uses `Option<T>`, which for a
/// nullable column would be ambiguous between "leave alone" and
/// "set NULL"; we write the clearing SQL directly to avoid the
/// ambiguity.
pub fn clear_user_mfa(conn: &mut DbConnection, user_uuid: &Uuid) -> Result<usize, Error> {
    // Recovery codes have moved to `user_recovery_codes`; caller
    // wipes them via `repository::user_recovery_codes::delete_all_for_user`
    // alongside (or before) this call. The two writes don't need a
    // shared transaction — losing recovery codes after MFA is
    // already off is benign.
    // The CHECK constraint
    // `(mfa_secret IS NULL) = (mfa_secret_kek_id IS NULL)` requires we
    // clear both columns together.
    diesel::update(users::table.filter(users::uuid.eq(user_uuid)))
        .set((
            users::mfa_secret.eq::<Option<Vec<u8>>>(None),
            users::mfa_secret_kek_id.eq::<Option<i16>>(None),
            users::mfa_enabled.eq(false),
            users::updated_at.eq(chrono::Utc::now().naive_utc()),
        ))
        .execute(conn)
}

// sync-audit-only: password_changed_at is a security timestamp on the audited users row (covered by tr_audit_users); no sync aggregate subscribes
/// Stamp `password_changed_at` on the audited `users` row after a
/// password change. Must run inside actor + workspace context (the
/// audit trigger reads `app.workspace_id`); the caller supplies the
/// transaction. Centralizes the identical write in the local, admin,
/// invitation-accept, and password-reset flows.
pub fn set_password_changed_at(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
    at: chrono::NaiveDateTime,
) -> Result<usize, Error> {
    diesel::update(users::table.find(user_uuid))
        .set(users::password_changed_at.eq(at))
        .execute(conn)
}

/// Set `avatar_thumb` and send `user.updated` to every workspace holding the
/// person's row. Runs in the caller's actor and workspace context (the audit
/// trigger on `users` reads `app.workspace_id`).
pub fn set_avatar_thumb(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
    avatar_thumb: Option<&str>,
) -> Result<User, Error> {
    conn.transaction(|conn| {
        let updated: User = diesel::update(users::table.find(user_uuid))
            .set(users::avatar_thumb.eq(avatar_thumb))
            .get_result(conn)?;
        // emit::record fires inside emit_user_event, once per workspace.
        let workspaces = workspaces_holding_user(conn, updated.uuid)?;
        emit_user_event_in_each(conn, &workspaces, &updated, SyncOp::Update, "user.updated")?;
        Ok(updated)
    })
}

/// Set `avatar_url` and send `user.updated` to every workspace holding the
/// person's row. Runs in the caller's actor and workspace context (the audit
/// trigger on `users` reads `app.workspace_id`).
pub fn set_avatar_url(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
    avatar_url: Option<&str>,
) -> Result<User, Error> {
    conn.transaction(|conn| {
        let updated: User = diesel::update(users::table.find(user_uuid))
            .set(users::avatar_url.eq(avatar_url))
            .get_result(conn)?;
        // emit::record fires inside emit_user_event, once per workspace.
        let workspaces = workspaces_holding_user(conn, updated.uuid)?;
        emit_user_event_in_each(conn, &workspaces, &updated, SyncOp::Update, "user.updated")?;
        Ok(updated)
    })
}

// sync-audit-only: `username` is not in the synced user row (see `emit_user_event`), so no pool holds it
/// Set `username`, the handle the control plane owns, from its projection.
/// Runs in the caller's actor and workspace context (the audit trigger on
/// `users` reads `app.workspace_id`).
pub fn set_username(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
    username: &str,
) -> Result<usize, Error> {
    diesel::update(users::table.find(user_uuid))
        .set(users::username.eq(username))
        .execute(conn)
}

/// Outcome of [`set_user_roles`].
#[derive(Debug, PartialEq, Eq)]
pub enum SetUserRolesOutcome {
    /// Both the platform role and the workspace membership role were written.
    Applied,
    /// A product-initiated change touching a control-plane-owned staff seat in
    /// hosted; refused, nothing written. Hand off to the control plane.
    ExternallyManaged,
}

/// Rewrite a user's two-axis W2 role: `platform_role` on the audited
/// `users` row and their `workspace_members.role` for `workspace_id`.
/// Both writes must run inside actor + workspace context (the audit
/// trigger reads `app.workspace_id`); the caller supplies the
/// transaction. Replaces the duplicated inline single/bulk set-role
/// SQL in `handlers::users`, same two updates, but scoped by an
/// explicit `workspace_id` argument instead of the `app.workspace_id`
/// GUC read.
///
/// Ends with `user.updated`: in `workspace_id` when only the workspace role
/// changed, and in every workspace holding the person when the platform role,
/// which holds in all of them, changed too.
pub fn set_user_roles(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    platform_role: &str,
    workspace_role: &str,
    authority: crate::repository::workspaces::SeatWriteAuthority,
) -> Result<SetUserRolesOutcome, Error> {
    // Gate BEFORE any write: a product-initiated change touching a
    // control-plane-owned staff seat (current OR new role is staff) in hosted
    // is refused, matching update_membership_role.
    let current =
        crate::repository::workspaces::get_membership_role(conn, workspace_id, user_uuid)?
            .unwrap_or_default();
    if authority.refuses_change(&current, workspace_role) {
        return Ok(SetUserRolesOutcome::ExternallyManaged);
    }
    // The platform role holds in every workspace they belong to; the
    // workspace role in this one.
    let access = crate::repository::documentation::doc_access_everywhere(conn, user_uuid)?;
    let previous_platform_role: String = users::table
        .find(user_uuid)
        .select(users::platform_role)
        .first(conn)?;
    let updated: User = diesel::update(users::table.find(user_uuid))
        .set((
            users::platform_role.eq(platform_role),
            users::updated_at.eq(chrono::Utc::now().naive_utc()),
        ))
        .get_result(conn)?;
    // The workspace role, with the staff seat's address claim.
    crate::repository::workspaces::set_role_beside_platform_role(
        conn,
        workspace_id,
        user_uuid,
        workspace_role,
        authority,
    )?;
    // What this person may open can change with either role.
    crate::repository::documentation::emit_if_access_changed_everywhere(conn, user_uuid, &access)?;
    // Both roles ride on the user row the pools hold. emit::record fires
    // inside emit_user_event, once per workspace.
    let workspaces = if previous_platform_role != platform_role {
        let mut workspaces = workspaces_holding_user(conn, user_uuid)?;
        if !workspaces.contains(&workspace_id) {
            workspaces.push(workspace_id);
        }
        workspaces
    } else if current != workspace_role {
        vec![workspace_id]
    } else {
        Vec::new()
    };
    if !workspaces.is_empty() {
        conn.transaction(|conn| {
            emit_user_event_in_each(conn, &workspaces, &updated, SyncOp::Update, "user.updated")
        })?;
    }
    Ok(SetUserRolesOutcome::Applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    #[test]
    fn create_and_get_user_by_uuid() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Alice Test", "technician");

        let fetched = get_user_by_uuid(&user.uuid, &mut conn).unwrap();
        assert_eq!(fetched.name, "Alice Test");
        assert_eq!(
            crate::repository::user_helpers::workspace_role(&mut conn, fetched.uuid),
            Some(crate::models::WorkspaceRole::Agent)
        );
    }

    #[test]
    fn get_user_by_name_test() {
        let mut conn = setup_test_connection();
        TestFixtures::create_user(&mut conn, "Bob Unique", "user");

        let fetched = get_user_by_name("Bob Unique", &mut conn).unwrap();
        assert_eq!(fetched.name, "Bob Unique");
    }

    #[test]
    fn get_users_returns_all() {
        let mut conn = setup_test_connection();
        let u1 = TestFixtures::create_user(&mut conn, "User A", "user");
        let u2 = TestFixtures::create_user(&mut conn, "User B", "admin");

        let all = get_users(&mut conn).unwrap();
        let uuids: Vec<Uuid> = all.iter().map(|u| u.uuid).collect();
        assert!(uuids.contains(&u1.uuid));
        assert!(uuids.contains(&u2.uuid));
    }

    #[test]
    fn count_users_test() {
        let mut conn = setup_test_connection();
        let before = count_users(&mut conn).unwrap();
        TestFixtures::create_user(&mut conn, "Count1", "user");
        TestFixtures::create_user(&mut conn, "Count2", "user");
        let after = count_users(&mut conn).unwrap();
        assert_eq!(after, before + 2);
    }

    #[test]
    fn update_user_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "Before", "user");

        let update = UserUpdate {
            name: Some("After".to_string()),
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            updated_at: None,
        };

        let updated = update_user(&user.uuid, update, &mut conn, None).unwrap();
        assert_eq!(updated.name, "After");
    }

    #[test]
    fn delete_user_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "ToDelete", "admin");
        // Create a second admin so delete_user can reassign docs
        TestFixtures::create_user(&mut conn, "OtherAdmin", "admin");
        let _ticket = TestFixtures::create_ticket(&mut conn, "ticket", Some(user.uuid), None);

        let deleted = purge_user(&user.uuid, &mut conn, None).unwrap();
        assert_eq!(deleted, 1);

        let result = get_user_by_uuid(&user.uuid, &mut conn);
        assert!(result.is_err());
    }

    #[test]
    fn get_users_by_uuids_test() {
        let mut conn = setup_test_connection();
        let u1 = TestFixtures::create_user(&mut conn, "Batch1", "user");
        let u2 = TestFixtures::create_user(&mut conn, "Batch2", "user");

        let results = get_users_by_uuids(&[u1.uuid, u2.uuid], &mut conn).unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn soft_delete_then_restore_round_trip() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "SoftRoundTrip", "user");
        assert!(user.deleted_at.is_none());

        let deleted = soft_delete_user(&user.uuid, &mut conn).unwrap();
        assert!(deleted.deleted_at.is_some());
        // Row stays in the table.
        let fetched = get_user_by_uuid(&user.uuid, &mut conn).unwrap();
        assert!(fetched.deleted_at.is_some());

        let restored = restore_user(&user.uuid, &mut conn).unwrap();
        assert!(restored.deleted_at.is_none());
        let fetched_after = get_user_by_uuid(&user.uuid, &mut conn).unwrap();
        assert!(fetched_after.deleted_at.is_none());
    }

    #[test]
    fn deleted_filter_active_excludes_soft_deleted() {
        let mut conn = setup_test_connection();
        let active = TestFixtures::create_user(&mut conn, "FilterActive", "user");
        let removed = TestFixtures::create_user(&mut conn, "FilterRemoved", "user");
        soft_delete_user(&removed.uuid, &mut conn).unwrap();

        let (rows, _total) = get_paginated_users(
            &mut conn,
            1,
            100,
            None,
            None,
            None,
            SearchBy::NameOrEmail,
            None,
            None,
            false,
            DeletedFilter::Active,
            crate::sync::actor::BOOTSTRAP_WORKSPACE_ID,
            &crate::repository::directory::Roster::Everyone,
        )
        .unwrap();
        let uuids: Vec<Uuid> = rows.iter().map(|u| u.uuid).collect();
        assert!(uuids.contains(&active.uuid));
        assert!(!uuids.contains(&removed.uuid));
    }

    #[test]
    fn deleted_filter_only_returns_soft_deleted() {
        let mut conn = setup_test_connection();
        let active = TestFixtures::create_user(&mut conn, "OnlyActive", "user");
        let removed = TestFixtures::create_user(&mut conn, "OnlyRemoved", "user");
        soft_delete_user(&removed.uuid, &mut conn).unwrap();

        let (rows, _total) = get_paginated_users(
            &mut conn,
            1,
            100,
            None,
            None,
            None,
            SearchBy::NameOrEmail,
            None,
            None,
            false,
            DeletedFilter::Only,
            crate::sync::actor::BOOTSTRAP_WORKSPACE_ID,
            &crate::repository::directory::Roster::Everyone,
        )
        .unwrap();
        let uuids: Vec<Uuid> = rows.iter().map(|u| u.uuid).collect();
        assert!(!uuids.contains(&active.uuid));
        assert!(uuids.contains(&removed.uuid));
    }

    // The People split: Team = staff (here an agent), Requesters = end-users
    // (a member). Both have platform_role `user`, so this exercises the
    // membership half of requester_sql, the core of the split.
    #[test]
    fn population_filter_splits_team_from_requesters() {
        let mut conn = setup_test_connection();
        let ws = crate::sync::actor::BOOTSTRAP_WORKSPACE_ID;
        let staff = TestFixtures::create_user(&mut conn, "PopStaff", "technician");
        let requester = TestFixtures::create_user(&mut conn, "PopRequester", "user");

        let mut ids = |pop| -> Vec<Uuid> {
            get_paginated_users(
                &mut conn,
                1,
                100,
                None,
                None,
                None,
                SearchBy::NameOrEmail,
                None,
                Some(pop),
                false,
                DeletedFilter::Active,
                ws,
                &crate::repository::directory::Roster::Everyone,
            )
            .unwrap()
            .0
            .iter()
            .map(|u| u.uuid)
            .collect()
        };

        let team = ids(Population::Team);
        assert!(team.contains(&staff.uuid), "Team includes staff");
        assert!(!team.contains(&requester.uuid), "Team excludes requesters");

        let requesters = ids(Population::Requesters);
        assert!(
            requesters.contains(&requester.uuid),
            "Requesters includes end-users"
        );
        assert!(
            !requesters.contains(&staff.uuid),
            "Requesters excludes staff"
        );
    }

    #[test]
    fn list_users_pending_purge_respects_cutoff() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "PurgeCandidate", "user");
        soft_delete_user(&user.uuid, &mut conn).unwrap();

        // Cutoff in the past: nothing eligible yet.
        let cutoff_before = chrono::Utc::now().naive_utc() - chrono::Duration::days(1);
        let none = list_users_pending_purge(&mut conn, cutoff_before).unwrap();
        assert!(!none.iter().any(|u| u.uuid == user.uuid));

        // Cutoff in the future: the row qualifies (deleted_at < cutoff).
        let cutoff_after = chrono::Utc::now().naive_utc() + chrono::Duration::days(1);
        let pending = list_users_pending_purge(&mut conn, cutoff_after).unwrap();
        assert!(pending.iter().any(|u| u.uuid == user.uuid));
    }

    #[test]
    fn purge_after_soft_delete_removes_row() {
        let mut conn = setup_test_connection();
        // Second admin so purge_user can reassign docs if the test
        // fixture ever adds any. Mirrors the existing delete test.
        TestFixtures::create_user(&mut conn, "PurgeWitness", "admin");
        let user = TestFixtures::create_user(&mut conn, "PurgeMe", "user");

        soft_delete_user(&user.uuid, &mut conn).unwrap();
        let removed = purge_user(&user.uuid, &mut conn, None).unwrap();
        assert_eq!(removed, 1);
        assert!(get_user_by_uuid(&user.uuid, &mut conn).is_err());
    }

    #[test]
    fn purge_grace_window_defaults_to_thirty_days() {
        // The default is sticky: tests run with no NOSDESK_USER_PURGE_GRACE_DAYS
        // set, so the worker uses 30 days. If this drifts, the
        // helpdesk-industry-default story we wrote into the plan breaks.
        // Set explicitly in case some other test polluted the env.
        std::env::remove_var("NOSDESK_USER_PURGE_GRACE_DAYS");
        assert_eq!(purge_grace_window().num_days(), 30);
    }
}
