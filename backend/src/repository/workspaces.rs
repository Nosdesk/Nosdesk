//! Workspace lookup + membership + lifecycle repository.
//!
//! Reads, the M5 internal-provisioning write path, and the Phase 4
//! W1 admin lifecycle ops (archive / restore / rename / hard-delete).
//! `workspaces` is a global table — it doesn't carry a workspace_id
//! of its own. The membership row is the workspace-scope assertion for
//! a user; `workspace_members` has row-level security, so a read on the
//! runtime role sees only the pinned workspace's members.

use std::time::Duration;

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error as DieselError};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{NewWorkspace, Workspace, WorkspaceMember};
use crate::schema::{retired_slugs, site_settings, workspace_members, workspaces};

/// Staff roles that count toward a workspace's `seat_limit`. Mirrors
/// [`crate::models::WorkspaceRole::is_staff`]; kept as a literal array for the
/// SQL filter and the enforcement trigger.
const STAFF_ROLES: [&str; 3] = ["owner", "admin", "agent"];

/// Whether a staff seat (owner/admin/agent) is owned by the control plane in
/// this deployment, so the product must not create, re-role, or remove it
/// locally and should hand the caller off to the control plane instead.
/// Requesters (`member`) are always tenant-local, so this is false for them.
///
/// Reads `DeploymentMode::from_env()` (fresh, not cached) so it matches
/// [`crate::middleware::workspace_context::local_credentials_permitted`] and
/// unit tests can flip `NOSDESK_DEPLOYMENT_MODE` within one process.
pub fn staff_identity_externally_managed(role: &str) -> bool {
    use crate::middleware::workspace_context::DeploymentMode;
    DeploymentMode::from_env() == DeploymentMode::Hosted && STAFF_ROLES.contains(&role)
}

/// Whether a membership in `role` reaches the agent app (every authenticated
/// agent-surface request, the workspace switcher, central login): staff seats
/// only, hosted or self-hosted. A requester (`member`), including a revoked
/// staff seat demoted to one, uses the workspace's portal instead; signing in
/// at the app lands them there (`auth::portal_landing`).
pub fn admits_agent_surface(role: &str) -> bool {
    STAFF_ROLES.contains(&role)
}

/// Whether a role CHANGE touches a control-plane-owned staff seat in hosted:
/// true when the current OR the new role is a staff seat. The single check
/// shared by the tenant gated wrapper and the operator role-change gate, so the
/// two can't drift.
pub fn staff_change_externally_managed(current_role: &str, new_role: &str) -> bool {
    staff_identity_externally_managed(current_role) || staff_identity_externally_managed(new_role)
}

/// Whether the user holds a staff seat (owner/admin/agent) in ANY workspace.
/// `workspace_members` is RLS-scoped, so the CALLER must run this under a
/// BYPASSRLS context (`with_actor_bypass_context`) to see every workspace;
/// otherwise it only sees the pinned one. Used to gate GLOBAL lifecycle ops
/// (delete/purge/restore), where a per-workspace check would miss a seat held
/// in another workspace.
pub fn user_is_staff_anywhere(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<bool> {
    use diesel::dsl::count_star;
    let n: i64 = workspace_members::table
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::role.eq_any(STAFF_ROLES))
        .filter(workspace_members::removed_at.is_null())
        .select(count_star())
        .get_result(conn)?;
    Ok(n > 0)
}

// sync-audit-only: read-only (calls the staff_seat_holders SQL function)
/// Which of `user_uuids` hold a staff seat in any workspace, via the
/// `staff_seat_holders` SECURITY DEFINER function: callable on a tenant
/// connection, where `workspace_members` only shows the pinned workspace.
pub fn staff_seat_holders(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> QueryResult<std::collections::HashSet<Uuid>> {
    #[derive(diesel::QueryableByName)]
    struct Row {
        #[diesel(sql_type = diesel::sql_types::Uuid)]
        staff_seat_holders: Uuid,
    }
    if user_uuids.is_empty() {
        return Ok(std::collections::HashSet::new());
    }
    let rows: Vec<Row> = diesel::sql_query("SELECT staff_seat_holders FROM staff_seat_holders($1)")
        .bind::<diesel::sql_types::Array<diesel::sql_types::Uuid>, _>(user_uuids)
        .load(conn)?;
    Ok(rows.into_iter().map(|r| r.staff_seat_holders).collect())
}

/// Of `user_uuids`, those whose identity (name, avatar, email addresses,
/// sign-in, seat) is owned by their Nosdesk account: staff anywhere, in hosted
/// mode. Fails closed: if the lookup errors, everyone is treated as managed.
pub fn nosdesk_account_managed(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> std::collections::HashSet<Uuid> {
    if !crate::middleware::workspace_context::is_hosted() {
        return std::collections::HashSet::new();
    }
    staff_seat_holders(conn, user_uuids).unwrap_or_else(|e| {
        tracing::warn!(error = %e, "staff seat lookup failed; treating users as managed");
        user_uuids.iter().copied().collect()
    })
}

/// Who is performing a staff-membership write. In hosted, only the control
/// plane may create, re-role, or remove a staff seat (owner/admin/agent); a
/// product-initiated write is refused and handed off. Passing this makes the
/// gate the DEFAULT: a caller must explicitly assert control-plane authority to
/// bypass it, so a new or forgetful caller fails closed. Requesters (`member`)
/// and self-hosted are never gated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatWriteAuthority {
    /// A product-initiated write someone is waiting on (a tenant admin, the
    /// operator console, bulk set-role). A staff seat on an address another
    /// account holds is refused as "address in use".
    Product,
    /// A product-initiated write with nobody to answer (an import, a
    /// directory's role mapping). Gated in hosted like `Product`; a staff
    /// seat on an address another account holds is still granted, the
    /// address left unverified and the refusal kept in the claim log.
    Unattended,
    /// The control plane's own authoritative projection (internal endpoints,
    /// first-run bootstrap, OAuth login-time provisioning, dev seed). Its
    /// staff seats claim like `Unattended`: the projection claims the
    /// address as the control plane's right after.
    ControlPlane,
}

impl SeatWriteAuthority {
    /// Whether a write assigning/granting `role` must be refused (a
    /// product-initiated staff grant in hosted).
    pub fn refuses_role(self, role: &str) -> bool {
        self != SeatWriteAuthority::ControlPlane && staff_identity_externally_managed(role)
    }
    /// Whether a role CHANGE from `current` to `new` must be refused (either
    /// side is a staff seat, product-initiated, in hosted).
    pub fn refuses_change(self, current: &str, new: &str) -> bool {
        self != SeatWriteAuthority::ControlPlane && staff_change_externally_managed(current, new)
    }

    fn seat_claim(self) -> crate::repository::addresses::SeatClaim {
        match self {
            Self::Product => crate::repository::addresses::SeatClaim::Refuse,
            Self::Unattended | Self::ControlPlane => {
                crate::repository::addresses::SeatClaim::LogAndGrant
            }
        }
    }
}

/// The staff seat `user_uuid` now holds in `workspace_id`, written by the
/// caller: claim the person's address (`addresses::claim_staff_seat`). Every
/// seat writer here ends with it, so no path grants owner, admin or agent
/// without the claim a staff seat is (design 3.4).
fn claim_seat_written(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    authority: SeatWriteAuthority,
) -> QueryResult<()> {
    match get_membership_role(conn, workspace_id, user_uuid)? {
        Some(role) => crate::repository::addresses::claim_staff_seat(
            conn,
            user_uuid,
            &role,
            authority.seat_claim(),
        ),
        None => Ok(()),
    }
}

/// Returned by [`create_workspace`] so the caller can distinguish a
/// slug-collision from other DB failures without parsing error
/// strings.
#[derive(Debug)]
pub enum CreateWorkspaceError {
    /// The requested slug is unavailable: either an active workspace
    /// holds it (UNIQUE on `workspaces.slug`) or it was retired by a
    /// prior hard delete (`retired_slugs`). We surface it as a typed
    /// outcome so the handler can return a 409 with non-enumerable
    /// wording instead of a 500.
    SlugTaken,
    Db(DieselError),
}

impl From<DieselError> for CreateWorkspaceError {
    fn from(e: DieselError) -> Self {
        match e {
            DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _) => Self::SlugTaken,
            other => Self::Db(other),
        }
    }
}

impl std::fmt::Display for CreateWorkspaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SlugTaken => write!(f, "slug already taken"),
            Self::Db(e) => write!(f, "db error: {e}"),
        }
    }
}

impl std::error::Error for CreateWorkspaceError {}

// sync-audit-only: workspaces row creation is operator-side / control-plane provisioning; never propagated through the per-workspace sync stream (the workspace doesn't exist there yet to receive it)
/// Insert a workspace row. Caller supplies a product-generated UUID
/// per the locked decision (the
/// product owns workspace identity; the control plane mirrors).
/// `plan` is omitted so the DB default (`'free'`) applies.
///
/// Rejects a slug retired by a prior hard delete (P1.2 never-reuse):
/// the `retired_slugs` check and the `workspaces.slug` UNIQUE
/// constraint together guarantee a slug maps to one identity for all
/// time. Both an active collision and a retired slug surface as the
/// same `SlugTaken`, so the caller's 409 stays non-enumerable.
pub fn create_workspace(
    conn: &mut DbConnection,
    record: &NewWorkspace,
) -> Result<Workspace, CreateWorkspaceError> {
    let retired: bool = diesel::select(diesel::dsl::exists(
        retired_slugs::table.filter(retired_slugs::slug.eq(&record.slug)),
    ))
    .get_result(conn)
    .map_err(CreateWorkspaceError::Db)?;
    if retired {
        return Err(CreateWorkspaceError::SlugTaken);
    }

    diesel::insert_into(workspaces::table)
        .values(record)
        .get_result::<Workspace>(conn)
        .map_err(CreateWorkspaceError::from)
}

/// Load a workspace by id. Returns `None` if the workspace
/// doesn't exist or is soft-archived.
pub fn find_by_id(conn: &mut DbConnection, id: i32) -> QueryResult<Option<Workspace>> {
    workspaces::table
        .filter(workspaces::id.eq(id))
        .filter(workspaces::archived_at.is_null())
        .first(conn)
        .optional()
}

/// The workspace uuid for an id, **regardless of archive state**.
///
/// `api_tokens.workspace_id` is an FK, so the row always exists, and the
/// binding is a fact about the token even when the workspace is archived.
/// [`find_by_id`] filters archived workspaces, which would turn an archived
/// binding into a failed token lookup and a 401: that strands every token
/// minted in a workspace the moment it is archived, including the platform
/// admin's token needed to restore it. Refusing belongs at the membership
/// gate, not at the credential check.
pub fn uuid_for_id(conn: &mut DbConnection, id: i32) -> QueryResult<Option<Uuid>> {
    workspaces::table
        .filter(workspaces::id.eq(id))
        .select(workspaces::uuid)
        .first(conn)
        .optional()
}

/// [`uuid_for_id`] for several ids in one read, regardless of archive state:
/// the queue worker stamps each row's mail with its workspace's uuid.
pub fn uuids_for_ids(
    conn: &mut DbConnection,
    ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, Uuid>> {
    Ok(workspaces::table
        .filter(workspaces::id.eq_any(ids))
        .select((workspaces::id, workspaces::uuid))
        .load::<(i32, Uuid)>(conn)?
        .into_iter()
        .collect())
}

/// Load a workspace by its public uuid. Used by selection-based
/// resolution (Model C): the agent app sends the chosen workspace
/// uuid in the `X-Nosdesk-Workspace` header and the auth gate
/// resolves it here before membership-gating. The uuid is the
/// stable, opaque identifier (slug is mutable). Returns `None` for
/// an unknown or soft-archived workspace.
pub fn find_by_uuid(conn: &mut DbConnection, uuid: Uuid) -> QueryResult<Option<Workspace>> {
    workspaces::table
        .filter(workspaces::uuid.eq(uuid))
        .filter(workspaces::archived_at.is_null())
        .first(conn)
        .optional()
}

/// Load a workspace by URL slug. Used by the hosted-mode
/// middleware to resolve `acme.nosdesk.com` -> the Acme
/// workspace row. Returns `None` if the slug doesn't match an
/// active workspace.
pub fn find_by_slug(conn: &mut DbConnection, slug: &str) -> QueryResult<Option<Workspace>> {
    workspaces::table
        .filter(workspaces::slug.eq(slug))
        .filter(workspaces::archived_at.is_null())
        .first(conn)
        .optional()
}

/// Batched `(id, slug, name)` read for active workspaces, for the outbound
/// email resolver's managed-identity path (`support@<slug>.<tenant_domain>`):
/// one indexed read per queue drain instead of a lookup per workspace.
/// `workspaces` is a global table, so this works on the worker's bypass
/// connection and on workspace-pinned connections alike. Archived workspaces
/// are omitted — their mail defers rather than sending from a dead address.
pub fn identity_for_ids(
    conn: &mut DbConnection,
    ids: &[i32],
) -> QueryResult<Vec<(i32, String, String)>> {
    workspaces::table
        .filter(workspaces::id.eq_any(ids))
        .filter(workspaces::archived_at.is_null())
        .select((workspaces::id, workspaces::slug, workspaces::name))
        .load(conn)
}

/// Load a workspace by slug regardless of archive state. The
/// deprovision/restore lifecycle endpoints need this to tell "already
/// archived" (idempotent no-op) apart from "never existed" (404);
/// `find_by_slug` filters archived rows and so can't make that call.
pub fn find_by_slug_any_state(
    conn: &mut DbConnection,
    slug: &str,
) -> QueryResult<Option<Workspace>> {
    workspaces::table
        .filter(workspaces::slug.eq(slug))
        .first(conn)
        .optional()
}

/// Load a workspace by its custom domain hostname (e.g.
/// `support.acme.com`). Used by the hosted-mode middleware to
/// route requests on customer-owned domains to their workspace
/// (M5 Task 5). Returns `None` for hostnames not mapped to any
/// active workspace; the middleware falls back to the subdomain
/// lookup on miss.
pub fn find_by_custom_domain(
    conn: &mut DbConnection,
    hostname: &str,
) -> QueryResult<Option<Workspace>> {
    workspaces::table
        .filter(workspaces::custom_domain.eq(hostname))
        .filter(workspaces::archived_at.is_null())
        .first(conn)
        .optional()
}

/// Count active (non-archived) workspaces. Drives the self-hosted
/// single-workspace license gate (see `admin_workspaces::create_workspace`):
/// Community is capped at one active workspace.
pub fn count_active_workspaces(conn: &mut DbConnection) -> QueryResult<i64> {
    workspaces::table
        .filter(workspaces::archived_at.is_null())
        .count()
        .get_result(conn)
}

// sync-audit-only: control-plane provisioning callback; never propagated through the per-workspace sync stream
/// Set or clear the custom-domain hostname for the workspace
/// matching `slug`. `None` clears the field; `Some(host)` sets it
/// (UNIQUE constraint enforces no two workspaces share the same
/// hostname). Returns the updated workspace row.
pub fn update_custom_domain(
    conn: &mut DbConnection,
    slug: &str,
    hostname: Option<&str>,
) -> QueryResult<Option<Workspace>> {
    diesel::update(workspaces::table.filter(workspaces::slug.eq(slug)))
        .set(workspaces::custom_domain.eq(hostname))
        .get_result::<Workspace>(conn)
        .optional()
}

/// Check whether a user is a member of a given workspace.
/// Returns the membership row when present, `None` otherwise.
/// Wired into the cookie auth middleware as a 403 short-circuit
/// (Item U) — a logged-in user hitting a subdomain they don't
/// belong to gets 403 instead of the app shell with empty RLS-
/// filtered queries.
pub fn membership(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<Option<WorkspaceMember>> {
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .first(conn)
        .optional()
}

/// The workspaces `user_uuid` is an active member of, whatever workspace the
/// connection is pinned to (row security would show only that one). For a
/// write that changes something global about them, such as their platform
/// role.
///
/// Reads through the bypass role inside a savepoint that is then rolled
/// back, so the elevation, and the system actor it sets, end with the read and
/// the caller's transaction carries on as it was.
pub fn workspace_ids_of_user(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Vec<i32>> {
    let mut ids = None;
    let outcome = conn.transaction::<(), DieselError, _>(|conn| {
        let actor = crate::sync::actor::ActorContext::system("repository:workspace_ids_of_user");
        // cross-tenant: a person's memberships across every workspace, for a change to their platform role, which holds in all of them; ids only, and rolled back with the savepoint.
        let read = crate::sync::session::with_actor_bypass_context(conn, &actor, |conn| {
            workspace_members::table
                .filter(workspace_members::user_uuid.eq(user_uuid))
                .filter(workspace_members::removed_at.is_null())
                .select(workspace_members::workspace_id)
                .order(workspace_members::workspace_id.asc())
                .load::<i32>(conn)
        })?;
        ids = Some(read);
        Err(DieselError::RollbackTransaction)
    });
    match (ids, outcome) {
        (Some(ids), _) => Ok(ids),
        (None, Err(e)) => Err(e),
        (None, Ok(())) => Err(DieselError::NotFound),
    }
}

/// Every membership row for `user_uuid`, active or removed, as (workspace,
/// role), whatever workspace the connection is pinned to. A removed seat still
/// means that workspace knows the person: for a write that would change
/// something global about them, it counts. An archived workspace doesn't (it
/// is on its way out, as the workspace switcher treats it).
///
/// Reads through the bypass role inside a savepoint that is then rolled back,
/// like [`workspace_ids_of_user`].
pub fn seat_rows_of_user(
    conn: &mut DbConnection,
    user_uuid: Uuid,
) -> QueryResult<Vec<(i32, String)>> {
    let mut rows = None;
    let outcome = conn.transaction::<(), DieselError, _>(|conn| {
        let actor = crate::sync::actor::ActorContext::system("repository:seat_rows_of_user");
        // cross-tenant: which workspaces hold a seat row for a person, and in what role, for a directory sync or requester sign-in deciding whether it may vouch for their global account; ids and roles only, and rolled back with the savepoint.
        let read = crate::sync::session::with_actor_bypass_context(conn, &actor, |conn| {
            // members-any-status: a removed seat elsewhere still means another workspace knew the person, which is what the directory rules ask
            workspace_members::table
                .inner_join(
                    workspaces::table.on(workspaces::id.eq(workspace_members::workspace_id)),
                )
                .filter(workspace_members::user_uuid.eq(user_uuid))
                .filter(workspaces::archived_at.is_null())
                .select((workspace_members::workspace_id, workspace_members::role))
                .order(workspace_members::workspace_id.asc())
                .load::<(i32, String)>(conn)
        })?;
        rows = Some(read);
        Err(DieselError::RollbackTransaction)
    });
    match (rows, outcome) {
        (Some(rows), _) => Ok(rows),
        (None, Err(e)) => Err(e),
        (None, Ok(())) => Err(DieselError::NotFound),
    }
}

/// The workspaces of [`seat_rows_of_user`].
pub fn workspace_ids_with_any_seat(
    conn: &mut DbConnection,
    user_uuid: Uuid,
) -> QueryResult<Vec<i32>> {
    let mut ids: Vec<i32> = seat_rows_of_user(conn, user_uuid)?
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    ids.dedup();
    Ok(ids)
}

/// Whether `user_uuid` holds or held a staff seat (owner, admin, agent) in a
/// live workspace other than `workspace_id`.
pub fn staff_seat_elsewhere(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<bool> {
    Ok(seat_rows_of_user(conn, user_uuid)?
        .iter()
        .any(|(id, role)| *id != workspace_id && STAFF_ROLES.contains(&role.as_str())))
}

/// Where an existing account stands for a directory sync running in one
/// workspace. The account is global: its name, addresses, photo and sign-in
/// identities reach every workspace that holds it, so one workspace's
/// directory may speak for them only when no other workspace has ever held a
/// seat for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryReach {
    /// No active seat here and no seat row in any other workspace: an account
    /// an earlier run created without a membership, or someone removed from
    /// this workspace who was never anywhere else.
    Unseated,
    /// A seat row (active or removed) in another workspace and no active seat
    /// here. The sync leaves it alone.
    Foreign,
    /// An active seat here and a seat row elsewhere, or owned by a Nosdesk
    /// account (hosted staff). The sync may keep this workspace's own profile
    /// fields, never the account or a sign-in identity.
    Shared,
    /// An active seat here and no seat row anywhere else.
    Own,
}

impl DirectoryReach {
    /// The account holds an active seat in the syncing workspace.
    pub fn seated_here(self) -> bool {
        matches!(self, Self::Shared | Self::Own)
    }

    /// The account is this workspace's alone, so its directory may link a
    /// sign-in identity to it and write its name, addresses and photo.
    pub fn owns_account(self) -> bool {
        self == Self::Own
    }
}

/// [`DirectoryReach`] of `user_uuid` for a directory sync in `workspace_id`.
/// Works on a pinned runtime connection and on an elevated one: the seat here
/// is read by workspace id, the seats elsewhere through
/// [`workspace_ids_with_any_seat`].
pub fn directory_reach(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<DirectoryReach> {
    let here = membership(conn, workspace_id, user_uuid)?.is_some();
    let elsewhere = workspace_ids_with_any_seat(conn, user_uuid)?
        .into_iter()
        .any(|id| id != workspace_id);
    Ok(match (here, elsewhere) {
        (false, false) => DirectoryReach::Unseated,
        (false, true) => DirectoryReach::Foreign,
        (true, true) => DirectoryReach::Shared,
        (true, false) if nosdesk_account_managed(conn, &[user_uuid]).contains(&user_uuid) => {
            DirectoryReach::Shared
        }
        (true, false) => DirectoryReach::Own,
    })
}

/// Outcome of [`add_membership`].
#[derive(Debug, PartialEq, Eq)]
pub enum AddMembershipOutcome {
    /// The grant ran: `1` row inserted, or `0` when the membership already
    /// existed (`ON CONFLICT DO NOTHING`).
    Added(usize),
    /// A product-initiated attempt to grant a control-plane-owned staff seat in
    /// hosted; refused. Hand off to the control plane.
    ExternallyManaged,
}

/// Add a user to the given workspace. Called from every user-
/// creation flow (admin invite, guest portal, channels ingest,
/// OAuth provisioning, setup_initial_admin bootstrap) so newly-
/// created users get the `workspace_members` row that the
/// Item U 403 gate requires.
///
/// `role` is the workspace-membership role
/// (`owner` / `admin` / `member`), not the global user role.
/// Callers usually map `"admin" -> "admin"`, everything
/// else -> "member" (same shape as the 2026-05-23 migration
/// backfill). Idempotent via `ON CONFLICT DO NOTHING` so re-
/// invocation during testing or restore doesn't blow up on the
/// composite PK.
///
/// `workspace_id` is passed explicitly rather than read from the
/// GUC because some callers (bootstrap admin setup) run before
/// any workspace context has been threaded through.
///
/// A grant that wrote a row ends with `user.updated` in `workspace_id`, so
/// open clients there gain the person (an existing account joining has no
/// `user.created` to carry them).
pub fn add_membership(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    role: &str,
    authority: SeatWriteAuthority,
) -> QueryResult<AddMembershipOutcome> {
    if authority.refuses_role(role) {
        return Ok(AddMembershipOutcome::ExternallyManaged);
    }
    // accepted_at is stamped at insert: every caller of this helper
    // grants an immediately-active membership (bootstrap admin, admin
    // direct-add of an existing user, OAuth provisioning), none of
    // which has a pending-invite step. The email-invite path creates
    // its membership via create_user_with_email and leaves accepted_at
    // NULL until accept_invitation stamps it.
    //
    // `DO NOTHING` was right when removal deleted the row: a conflict could
    // only mean "already an active member". Under soft-remove the row survives,
    // so a conflict is ambiguous and DO NOTHING would silently leave a removed
    // person removed while reporting nothing added. Re-activate instead, and
    // keep the old behaviour for the still-active case with the WHERE clause.
    // The re-activation is an UPDATE, so it goes through the seat-limit
    // trigger, which is why that trigger had to learn about `removed_at` too.
    let access = crate::repository::documentation::doc_access(conn, workspace_id, user_uuid)?;
    let rows = diesel::sql_query(
        "INSERT INTO workspace_members (workspace_id, user_uuid, role, accepted_at) \
         VALUES ($1, $2, $3, now()) \
         ON CONFLICT (workspace_id, user_uuid) DO UPDATE \
           SET removed_at = NULL, role = EXCLUDED.role, accepted_at = now() \
         WHERE workspace_members.removed_at IS NOT NULL",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(user_uuid)
    .bind::<diesel::sql_types::Text, _>(role)
    .execute(conn)?;
    crate::repository::documentation::emit_if_access_changed(
        conn,
        workspace_id,
        user_uuid,
        &access,
    )?;
    if rows > 0 {
        // emit::record fires inside the user writer's emit_user_event.
        crate::repository::users::emit_user_updated_in(conn, workspace_id, user_uuid)?;
    }
    claim_seat_written(conn, workspace_id, user_uuid, authority)?;
    Ok(AddMembershipOutcome::Added(rows))
}

/// One `role` value read back from a membership upsert's `RETURNING`.
#[derive(QueryableByName, Debug)]
struct MembershipRoleRow {
    #[diesel(sql_type = diesel::sql_types::Text)]
    role: String,
}

/// SELF-VERIFYING membership upsert. Inserts the row with an EXPLICIT
/// `workspace_id`; on conflict, applies `conflict_role` (a SQL fragment:
/// `EXCLUDED.role` to set the new role, or `workspace_members.role` to
/// keep the existing one for first-write-wins provisioning). The
/// `RETURNING role` is the point: a successful upsert ALWAYS yields
/// exactly one row, so `get_result` returns the persisted role — and
/// ERRORS (`NotFound`) if the write produced nothing (a `BEFORE` trigger
/// that returned NULL, a swallowed cancel, etc.). Callers propagate that
/// error rather than logging "applied" over a row that isn't there.
///
/// This is the guard against the "logged success, wrote nothing" class
/// of bug: the membership write can no longer silently no-op.
fn upsert_membership_returning(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    role: &str,
    conflict_role: &str,
) -> QueryResult<String> {
    diesel::sql_query(format!(
        "INSERT INTO workspace_members (workspace_id, user_uuid, role, accepted_at) \
         VALUES ($1, $2, $3, now()) \
         ON CONFLICT (workspace_id, user_uuid) DO UPDATE SET role = {conflict_role} \
         RETURNING role"
    ))
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(user_uuid)
    .bind::<diesel::sql_types::Text, _>(role)
    .get_result::<MembershipRoleRow>(conn)
    .map(|r| r.role)
}

/// Grant membership if absent, KEEPING the existing role on conflict
/// (first-write-wins — re-projection never escalates/downgrades). Returns
/// the persisted role; errors if the row isn't present after the write.
/// Ends with `user.updated` in `workspace_id` when the person's active role
/// there changed (see [`emit_if_role_changed`]).
pub fn ensure_membership(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    role: &str,
) -> QueryResult<String> {
    let access = crate::repository::documentation::doc_access(conn, workspace_id, user_uuid)?;
    let before = get_membership_role(conn, workspace_id, user_uuid)?;
    let role = upsert_membership_returning(
        conn,
        workspace_id,
        user_uuid,
        role,
        "workspace_members.role",
    )?;
    crate::repository::documentation::emit_if_access_changed(
        conn,
        workspace_id,
        user_uuid,
        &access,
    )?;
    // emit::record fires inside the user writer's emit_user_event.
    emit_if_role_changed(conn, workspace_id, user_uuid, before)?;
    // The control plane's projection: it claims the address its own way.
    claim_seat_written(
        conn,
        workspace_id,
        user_uuid,
        SeatWriteAuthority::ControlPlane,
    )?;
    Ok(role)
}

/// Whether [`join_as_requester`] would seat `user_uuid` in `workspace_id`: a
/// live account with no row here, active or removed, and an active seat in
/// another workspace. Run pinned to `workspace_id`.
pub fn may_join_as_requester(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<bool> {
    use crate::schema::users;
    let deleted_at: Option<Option<DateTime<Utc>>> = users::table
        .find(user_uuid)
        .select(users::deleted_at)
        .first(conn)
        .optional()?;
    if !matches!(deleted_at, Some(None)) {
        return Ok(false);
    }
    // members-any-status: a removed seat must stay removed, so it counts as held
    let held = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .select(workspace_members::user_uuid)
        .first::<Uuid>(conn)
        .optional()?
        .is_some();
    Ok(!held && member_elsewhere(conn, workspace_id, user_uuid)?)
}

/// Give a requester a `member` seat in `workspace_id` when they hold one in
/// another workspace and have no row here; returns whether it granted one.
/// Accounts are shared across workspaces, so an address a guest form or mailbox
/// reuses may belong to someone who only ever wrote to another workspace, and
/// without a seat here their portal links and sign-in refuse them.
///
/// Nothing else is seated. Any row here is left as it is: an active one keeps
/// its role, and one an admin removed stays removed (their mail still opens a
/// ticket, but nothing signs them back in). "No row" alone is not "never a
/// member": before memberships were soft-removed, removal deleted the row, so
/// an account with no active seat anywhere else may be someone removed here
/// back then. A deleted account is left alone too.
///
/// The insert is `ON CONFLICT DO NOTHING`, so a racing grant or removal wins
/// and an existing row is never rewritten (or re-audited); `user.updated` goes
/// out only when a row was written.
pub fn join_as_requester(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<bool> {
    if !may_join_as_requester(conn, workspace_id, user_uuid)? {
        return Ok(false);
    }
    let access = crate::repository::documentation::doc_access(conn, workspace_id, user_uuid)?;
    let rows = diesel::sql_query(
        "INSERT INTO workspace_members (workspace_id, user_uuid, role, accepted_at) \
         VALUES ($1, $2, 'member', now()) \
         ON CONFLICT (workspace_id, user_uuid) DO NOTHING",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(user_uuid)
    .execute(conn)?;
    if rows == 0 {
        return Ok(false);
    }
    crate::repository::documentation::emit_if_access_changed(
        conn,
        workspace_id,
        user_uuid,
        &access,
    )?;
    // emit::record fires inside the user writer's emit_user_event.
    crate::repository::users::emit_user_updated_in(conn, workspace_id, user_uuid)?;
    Ok(true)
}

/// Whether `user_uuid` holds an active seat in a live workspace other than
/// `workspace_id`. Row security would show only the pinned workspace, so this
/// reads through the bypass role inside a savepoint that is then rolled back,
/// as [`workspace_ids_of_user`] does.
fn member_elsewhere(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<bool> {
    let mut found = None;
    let outcome = conn.transaction::<(), DieselError, _>(|conn| {
        let actor = crate::sync::actor::ActorContext::system("repository:member_elsewhere");
        // cross-tenant: whether a requester holds a seat in another workspace, to decide if a reused account may join this one; a yes or no only, rolled back with the savepoint.
        let read = crate::sync::session::with_actor_bypass_context(conn, &actor, |conn| {
            diesel::select(diesel::dsl::exists(
                workspace_members::table
                    .inner_join(
                        workspaces::table.on(workspaces::id.eq(workspace_members::workspace_id)),
                    )
                    .filter(workspace_members::user_uuid.eq(user_uuid))
                    .filter(workspace_members::workspace_id.ne(workspace_id))
                    .filter(workspace_members::removed_at.is_null())
                    .filter(workspaces::archived_at.is_null()),
            ))
            .get_result::<bool>(conn)
        })?;
        found = Some(read);
        Err(DieselError::RollbackTransaction)
    });
    match (found, outcome) {
        (Some(found), _) => Ok(found),
        (None, Err(e)) => Err(e),
        (None, Ok(())) => Err(DieselError::NotFound),
    }
}

/// Send `user.updated` in `workspace_id` when the person's active role there
/// is no longer `before`. The upserts always return a row, so a no-op can't be
/// told from a grant by the write alone; `ensure_membership` runs on every
/// hosted sign-in and must not send an event each time.
fn emit_if_role_changed(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    before: Option<String>,
) -> QueryResult<()> {
    if get_membership_role(conn, workspace_id, user_uuid)? != before {
        crate::repository::users::emit_user_updated_in(conn, workspace_id, user_uuid)?;
    }
    Ok(())
}

/// Create-or-set a membership's role (the control-plane role-change path).
/// On conflict SETS the new role. Returns the persisted role; errors if
/// the row isn't present after the write. The last-owner-demotion guard is
/// the caller's responsibility (see `set_member_role`). Ends with
/// `user.updated` in `workspace_id` when the active role changed.
pub fn upsert_membership_role(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    role: &str,
) -> QueryResult<String> {
    let access = crate::repository::documentation::doc_access(conn, workspace_id, user_uuid)?;
    let before = get_membership_role(conn, workspace_id, user_uuid)?;
    let role = upsert_membership_returning(conn, workspace_id, user_uuid, role, "EXCLUDED.role")?;
    crate::repository::documentation::emit_if_access_changed(
        conn,
        workspace_id,
        user_uuid,
        &access,
    )?;
    // emit::record fires inside the user writer's emit_user_event.
    emit_if_role_changed(conn, workspace_id, user_uuid, before)?;
    claim_seat_written(
        conn,
        workspace_id,
        user_uuid,
        SeatWriteAuthority::ControlPlane,
    )?;
    Ok(role)
}

/// Count the workspace's staff members (role IN owner/admin/agent) — the seats
/// that count against `seat_limit`. End-user `member` rows are excluded.
///
/// The cap itself is enforced by the `tr_enforce_workspace_seat_limit` DB
/// trigger (added in the `workspace_seat_limit` migration) so it holds across
/// every membership-insert path, not just this repo. This helper backs reads +
/// tests; [`is_seat_limit_violation`] maps the trigger's error to a 403.
pub fn count_staff_members(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<i64> {
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::role.eq_any(STAFF_ROLES))
        .filter(workspace_members::removed_at.is_null())
        .count()
        .get_result(conn)
}

/// True when a Diesel error is the seat-limit trigger firing (a
/// `check_violation` carrying the `workspace_seat_limit` constraint name).
/// Handlers that grant staff memberships use this to return 403 instead of 500.
pub fn is_seat_limit_violation(err: &DieselError) -> bool {
    matches!(
        err,
        DieselError::DatabaseError(DatabaseErrorKind::CheckViolation, info)
            if info.constraint_name() == Some("workspace_seat_limit")
    )
}

// sync-audit-only: control-plane-driven staff-seat cap update; `workspaces` is a global meta-table, not on any tenant's live-sync stream
/// Set (or clear) a workspace's staff `seat_limit` by slug. The control plane
/// calls this to lift the trial cap (`None` = unlimited) when the subscription
/// activates. Returns the number of rows updated (0 if the slug is unknown).
pub fn set_seat_limit(
    conn: &mut DbConnection,
    slug: &str,
    seat_limit: Option<i32>,
) -> QueryResult<usize> {
    diesel::update(workspaces::table.filter(workspaces::slug.eq(slug)))
        .set(workspaces::seat_limit.eq(seat_limit))
        .execute(conn)
}

/// A hosted workspace's subscription state as the control plane read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillingState {
    /// Stripe's subscription status, stored verbatim; `None` with no
    /// subscription.
    pub status: Option<String>,
    pub trial_end: Option<DateTime<Utc>>,
    pub cancel_at: Option<DateTime<Utc>>,
    /// When the control plane read the subscription.
    pub as_of: DateTime<Utc>,
}

/// What [`set_billing_state`] did with a push.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BillingWrite {
    Applied,
    /// The stored state is as new or newer; nothing changed.
    Stale,
    UnknownWorkspace,
}

// sync-audit-only: control-plane billing projection; `workspaces` is a global meta-table, not on any tenant's live-sync stream
/// Store the control plane's billing state for the workspace `slug`, only
/// when `state.as_of` is newer than the stored one, so a late or repeated
/// push never overwrites newer state. Like [`set_seat_limit`], it reaches
/// archived workspaces too.
pub fn set_billing_state(
    conn: &mut DbConnection,
    slug: &str,
    state: &BillingState,
) -> QueryResult<BillingWrite> {
    let updated = diesel::update(
        workspaces::table.filter(workspaces::slug.eq(slug)).filter(
            workspaces::billing_as_of
                .is_null()
                .or(workspaces::billing_as_of.lt(state.as_of)),
        ),
    )
    .set((
        workspaces::billing_status.eq(state.status.as_deref()),
        workspaces::billing_trial_end.eq(state.trial_end),
        workspaces::billing_cancel_at.eq(state.cancel_at),
        workspaces::billing_as_of.eq(state.as_of),
    ))
    .execute(conn)?;
    if updated > 0 {
        return Ok(BillingWrite::Applied);
    }
    let exists: bool = diesel::select(diesel::dsl::exists(
        workspaces::table.filter(workspaces::slug.eq(slug)),
    ))
    .get_result(conn)?;
    Ok(if exists {
        BillingWrite::Stale
    } else {
        BillingWrite::UnknownWorkspace
    })
}

/// A workspace's client cache fence: the data epoch clients cache under, and
/// the lowest sync_id a client cursor may hold. Both `None` until the
/// workspace's data is first replaced.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DataFence {
    pub epoch: Option<Uuid>,
    pub resync_floor: Option<i64>,
}

impl DataFence {
    /// Whether a delta from cursor `from` must resync: the cursor was issued
    /// before the workspace's data was replaced. `from == 0` is a client with
    /// no cursor, which bootstraps anyway.
    pub fn cursor_predates(&self, from: i64) -> bool {
        self.resync_floor
            .is_some_and(|floor| from > 0 && from < floor)
    }

    /// The bootstrap cursor to hand out: never below the floor, or a
    /// workspace with no events since the replacement would report its own
    /// fresh cursor as stale on every delta.
    pub fn clamp_cursor(&self, last_sync_id: i64) -> i64 {
        self.resync_floor
            .map_or(last_sync_id, |floor| last_sync_id.max(floor))
    }
}

/// Read a workspace's [`DataFence`]. An unknown workspace has no fence.
/// `workspaces` has no RLS and `nosdesk_app` can read it, so a tenant
/// connection works.
pub fn data_fence(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<DataFence> {
    let row: Option<(Option<Uuid>, Option<i64>)> = workspaces::table
        .filter(workspaces::id.eq(workspace_id))
        .select((workspaces::data_epoch, workspaces::resync_floor))
        .first(conn)
        .optional()?;
    Ok(row
        .map(|(epoch, resync_floor)| DataFence {
            epoch,
            resync_floor,
        })
        .unwrap_or_default())
}

// sync-audit-only: the fence itself is how clients learn of the replacement (`/api/sync/schema` and every delta carry the epoch); `workspaces` is a global meta-table, not on any tenant's live-sync stream
/// Tell every client that this workspace's cached data is gone: set a new
/// `data_epoch` and a new `resync_floor`. Call it once the workspace's data
/// has been replaced (an archive import clears the workspace and loads rows
/// with new ids), as the last write of that transaction, so it commits with
/// the data.
///
/// Clients that see a new epoch (on `/api/sync/schema` at launch, or on any
/// delta) wipe their sync pool, cursors and collaborative-document caches and
/// bootstrap again. Clients that only know the cursor (an older bundle) get
/// `resync_required` from delta, because the floor sits above every cursor
/// issued before.
///
/// The floor is drawn from `sync_actions_sync_id_seq`, not read as
/// `MAX(sync_id)`: a client that was fully caught up holds a cursor equal to
/// the old maximum and would pass a `from < MAX` check. A fresh sequence value
/// is above every id handed out before it, so every older cursor is below it.
/// Bootstrap clamps the cursor it hands out to the floor (see
/// [`DataFence::clamp_cursor`]), so a client that bootstraps after the bump is
/// never below it.
///
/// `nosdesk_app` can only read `workspaces`: the caller runs this on an
/// elevated connection (the owner role, as the import transaction does).
pub fn bump_data_epoch(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<DataFence> {
    use diesel::dsl::sql;
    use diesel::sql_types::{BigInt, Nullable};
    let (epoch, resync_floor) =
        diesel::update(workspaces::table.filter(workspaces::id.eq(workspace_id)))
            .set((
                workspaces::data_epoch.eq(Some(Uuid::new_v4())),
                workspaces::resync_floor.eq(sql::<Nullable<BigInt>>(
                    "nextval('public.sync_actions_sync_id_seq')",
                )),
            ))
            .returning((workspaces::data_epoch, workspaces::resync_floor))
            .get_result::<(Option<Uuid>, Option<i64>)>(conn)?;
    Ok(DataFence {
        epoch,
        resync_floor,
    })
}

// sync-audit-only: the floor is how clients learn of it (every delta compares its cursor with it); `workspaces` is a global meta-table, not on any tenant's live-sync stream
/// Make every client take a fresh snapshot of this workspace, keeping what it
/// holds meanwhile: raise `resync_floor` above every cursor handed out so far
/// and leave `data_epoch` alone. A delta from an older cursor answers
/// `resync_required`, and the client snapshots its groups again without
/// wiping its pool, its unsent writes or its documents. For a change that
/// alters how many rows read (SLA switched on or off) without replacing any;
/// a replacement of the data is [`bump_data_epoch`].
///
/// `nosdesk_app` can only read `workspaces`: the caller runs this on an
/// elevated connection.
pub fn raise_resync_floor(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<DataFence> {
    use diesel::dsl::sql;
    use diesel::sql_types::{BigInt, Nullable};
    let (epoch, resync_floor) =
        diesel::update(workspaces::table.filter(workspaces::id.eq(workspace_id)))
            .set(workspaces::resync_floor.eq(sql::<Nullable<BigInt>>(
                "nextval('public.sync_actions_sync_id_seq')",
            )))
            .returning((workspaces::data_epoch, workspaces::resync_floor))
            .get_result::<(Option<Uuid>, Option<i64>)>(conn)?;
    Ok(DataFence {
        epoch,
        resync_floor,
    })
}

/// Advisory-lock space for workspace imports and resets ("WSIM"), apart from
/// the CSV import locks in `repository::imports`.
const WORKSPACE_IMPORT_LOCK_SPACE: i32 = 0x5753_494D;

// sync-audit-only: takes an advisory lock, writes nothing
/// Take, for the rest of the transaction, the lock on importing into (or
/// resetting) the workspace, without waiting; `false` while another import or
/// reset of it runs.
pub fn try_lock_import(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<bool> {
    #[derive(QueryableByName)]
    struct Flag {
        #[diesel(sql_type = diesel::sql_types::Bool)]
        flag: bool,
    }
    use diesel::sql_types::Integer;
    diesel::sql_query("SELECT pg_try_advisory_xact_lock($1, $2) AS flag")
        .bind::<Integer, _>(WORKSPACE_IMPORT_LOCK_SPACE)
        .bind::<Integer, _>(workspace_id)
        .get_result::<Flag>(conn)
        .map(|f| f.flag)
}

/// Lock the workspace row for the rest of the transaction (`FOR UPDATE`), so
/// writes that reference the workspace (every tenant insert takes `FOR KEY
/// SHARE` on it through the foreign key) wait until the import commits.
/// `None` for an unknown or archived workspace. Needs the elevated role:
/// `nosdesk_app` can only read `workspaces`.
pub fn lock_for_import(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> QueryResult<Option<Workspace>> {
    workspaces::table
        .filter(workspaces::id.eq(workspace_id))
        .filter(workspaces::archived_at.is_null())
        .for_update()
        .first::<Workspace>(conn)
        .optional()
}

// sync-audit-only: workspace settings on the global `workspaces` meta-table, written by an import whose data epoch bump tells every client to start over
/// Merge `settings` over the workspace's own (`settings || $1`): an import
/// brings the archive's settings and keeps every other column of the row.
/// Needs the elevated role.
pub fn merge_settings(
    conn: &mut DbConnection,
    workspace_id: i32,
    settings: &serde_json::Value,
) -> QueryResult<usize> {
    diesel::sql_query(
        "UPDATE public.workspaces SET settings = settings || $2::jsonb \
         WHERE id = $1 AND jsonb_typeof($2::jsonb) = 'object'",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Text, _>(settings.to_string())
    .execute(conn)
}

/// Whether the workspace's push notifications carry rich context (`detailed`,
/// the default) or only the generic type label (`private`, "tap to view").
/// Read from `settings.notification_push_detail`; absent/unknown → detailed.
pub fn get_notification_push_detail(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> QueryResult<bool> {
    let settings: Option<serde_json::Value> = workspaces::table
        .filter(workspaces::id.eq(workspace_id))
        .select(workspaces::settings)
        .first(conn)
        .optional()?;
    Ok(settings
        .as_ref()
        .and_then(|s| s.get("notification_push_detail"))
        .and_then(|v| v.as_str())
        != Some("private"))
}

// sync-audit-only: server-side workspace notification preference on the global `workspaces` meta-table; not on any tenant's live-sync stream
/// Set the workspace's push content level (admin): `true` = detailed (rich
/// context), `false` = private ("tap to view"). Merges into the `settings`
/// JSONB via `jsonb_set` so other keys are preserved.
pub fn set_notification_push_detail(
    conn: &mut DbConnection,
    workspace_id: i32,
    detailed: bool,
) -> QueryResult<usize> {
    let value = if detailed { "detailed" } else { "private" };
    diesel::sql_query(
        "UPDATE workspaces SET settings = jsonb_set(COALESCE(settings, '{}'::jsonb), \
         '{notification_push_detail}', to_jsonb($1::text)) WHERE id = $2",
    )
    .bind::<diesel::sql_types::Text, _>(value)
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .execute(conn)
}

/// Resolve the workspace that should be the audit-context root for a
/// credential-verified-but-pre-session action on this user (MFA
/// enable at login, password-reset confirm, invitation accept). In
/// self-hosted there is one membership; in hosted it picks the
/// lowest-id membership as a deterministic "primary" (a primary-
/// membership flag can refine this later).
///
/// Returns `DieselError::NotFound` when the user has no memberships.
/// An earlier revision silently fell back to
/// [`BOOTSTRAP_WORKSPACE_ID`](crate::sync::actor::BOOTSTRAP_WORKSPACE_ID),
/// which under hosted multi-tenancy mis-attributed the audit row
/// (and the actor context pin) to the control-plane tenant — a quiet
/// tenancy violation. Callers now surface the failure as a 500 with
/// the operator-readable cause, which is correct: a credential-
/// verified user with zero memberships is a data-corruption state
/// the user can't recover from on their own, so a silent
/// workspace-1 attribution would only deepen the inconsistency.
pub fn primary_workspace_for_user(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<i32> {
    workspace_members::table
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .order(workspace_members::workspace_id.asc())
        .select(workspace_members::workspace_id)
        .first::<i32>(conn)
}

// =====================================================================
// Phase 4 W1: workspace lifecycle ops
// =====================================================================

/// List every workspace. `include_archived = false` filters out
/// soft-archived rows (the admin UI default); `true` returns all
/// rows so the admin can see the tombstoned set before hard delete.
pub fn list_workspaces(
    conn: &mut DbConnection,
    include_archived: bool,
) -> QueryResult<Vec<Workspace>> {
    let mut query = workspaces::table.into_boxed();
    if !include_archived {
        query = query.filter(workspaces::archived_at.is_null());
    }
    query.order(workspaces::id.asc()).load(conn)
}

// sync-audit-only: workspace lifecycle is operator-side; the workspace itself disappearing isn't an event the tenant's sync stream can carry
/// Soft-archive a workspace. Sets `archived_at = NOW()` and returns
/// the updated row. The workspace stops appearing in routing
/// lookups (`find_by_slug` / `find_by_custom_domain` / `find_by_id`
/// all filter `archived_at IS NULL`) but rows persist so an
/// accidental archive is reversible until the grace window elapses
/// and the scheduler hard-deletes. Returns `Ok(None)` if no row
/// matches `id` (already gone, or never existed).
pub fn archive_workspace(conn: &mut DbConnection, id: i32) -> QueryResult<Option<Workspace>> {
    diesel::update(workspaces::table.filter(workspaces::id.eq(id)))
        .set(workspaces::archived_at.eq(Some(Utc::now())))
        .get_result::<Workspace>(conn)
        .optional()
}

// sync-audit-only: workspace lifecycle is operator-side
/// Clear `archived_at` so the workspace is routable again. Used by
/// the admin restore path when an archive was accidental. Safe to
/// call on an already-active workspace (idempotent — the column is
/// already NULL so this is a no-op write).
pub fn restore_workspace(conn: &mut DbConnection, id: i32) -> QueryResult<Option<Workspace>> {
    diesel::update(workspaces::table.filter(workspaces::id.eq(id)))
        .set(workspaces::archived_at.eq::<Option<DateTime<Utc>>>(None))
        .get_result::<Workspace>(conn)
        .optional()
}

// sync-audit-only: workspace lifecycle is operator-side
/// Rename a workspace. Only the display `name` changes — the slug
/// is intentionally not editable here (it has DNS implications +
/// drives link rot). Returns the updated row, or `Ok(None)` if no
/// workspace matched `id`.
pub fn rename_workspace(
    conn: &mut DbConnection,
    id: i32,
    new_name: &str,
) -> QueryResult<Option<Workspace>> {
    diesel::update(workspaces::table.filter(workspaces::id.eq(id)))
        .set(workspaces::name.eq(new_name))
        .get_result::<Workspace>(conn)
        .optional()
}

/// Default grace window between archive and hard delete.
const DEFAULT_HARD_DELETE_GRACE_DAYS: u64 = 30;

/// Grace window between `archived_at` and irreversible delete.
/// Reads `WORKSPACE_HARD_DELETE_GRACE_DAYS` from the environment,
/// falling back to 30 days. The scheduler reads this on every tick
/// so operators can change it without a restart.
pub fn purge_grace_window() -> Duration {
    let days = std::env::var("WORKSPACE_HARD_DELETE_GRACE_DAYS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(DEFAULT_HARD_DELETE_GRACE_DAYS);
    Duration::from_secs(days * 24 * 60 * 60)
}

/// List archived workspaces whose grace window has elapsed and are
/// therefore eligible for hard delete. `cutoff` is the latest
/// `archived_at` value that still qualifies (i.e. the function
/// returns rows with `archived_at <= cutoff`). The scheduler
/// computes `cutoff = NOW() - purge_grace_window()` and passes it
/// in so the value is testable.
pub fn list_workspaces_pending_purge(
    conn: &mut DbConnection,
    cutoff: DateTime<Utc>,
) -> QueryResult<Vec<Workspace>> {
    workspaces::table
        .filter(workspaces::archived_at.is_not_null())
        .filter(workspaces::archived_at.le(Some(cutoff)))
        .order(workspaces::archived_at.asc())
        .load(conn)
}

// sync-audit-only: workspace lifecycle is operator-side
/// Hard-delete a workspace. Refuses unless the row is archived AND
/// its `archived_at` is older than `cutoff` — the cutoff guard is
/// part of the WHERE clause so a race against a restore can't
/// purge a freshly-active workspace. Cascades via the existing
/// `ON DELETE CASCADE` FKs on every tenant table; no manual
/// cascade logic here. Returns the number of rows deleted (0 if
/// the workspace was never archived, never existed, or the
/// archived_at predates the cutoff).
///
/// Before the cascade frees the slug, the slug is recorded in
/// `retired_slugs` so it can never be reused (P1.2). Both callers run
/// this inside a BYPASSRLS transaction, so the tombstone and the
/// delete commit atomically: a purged workspace's slug is always
/// reserved, never half-freed.
pub fn hard_delete_workspace(
    conn: &mut DbConnection,
    id: i32,
    cutoff: DateTime<Utc>,
) -> QueryResult<usize> {
    // Resolve the eligible row first, under the same archived+cutoff
    // guard the DELETE uses, so a race against restore can't tombstone
    // a workspace that's about to be active again. No eligible row =>
    // nothing to purge (preserves the 0-rows contract).
    let eligible: Option<(String, Uuid)> = workspaces::table
        .filter(workspaces::id.eq(id))
        .filter(workspaces::archived_at.is_not_null())
        .filter(workspaces::archived_at.le(Some(cutoff)))
        .select((workspaces::slug, workspaces::uuid))
        .first(conn)
        .optional()?;
    let Some((slug, workspace_uuid)) = eligible else {
        return Ok(0);
    };

    // Reserve the slug. ON CONFLICT keeps it idempotent (a retried
    // purge, or the unreachable case of a slug already retired).
    diesel::insert_into(retired_slugs::table)
        .values((
            retired_slugs::slug.eq(&slug),
            retired_slugs::workspace_uuid.eq(workspace_uuid),
        ))
        .on_conflict(retired_slugs::slug)
        .do_nothing()
        .execute(conn)?;

    // Purge the workspace: every workspace FK cascades (see the
    // cascade_workspace_deletes migration), so removing the row deletes the
    // workspace's tenant data in one statement. Suppress audit (and sync)
    // capture for the cascade via the same GUC the audit-read path uses: the
    // cascade would otherwise fire a per-row audit trigger with no workspace
    // GUC to attribute to, and any audit row it wrote would dangle against the
    // workspace being removed in the same statement. Runs inside the caller's
    // transaction (PlatformConn::run / with_actor_bypass_context), so SET LOCAL
    // is scoped to the purge.
    diesel::sql_query("SET LOCAL nosdesk.in_audit_read = 'true'").execute(conn)?;

    let deleted = diesel::delete(
        workspaces::table
            .filter(workspaces::id.eq(id))
            .filter(workspaces::archived_at.is_not_null())
            .filter(workspaces::archived_at.le(Some(cutoff))),
    )
    .execute(conn)?;

    // The cascade can't reach the workspace's stored files (under ws/{id}/), so
    // queue them for the purge job in this same transaction: a committed delete
    // always has its purge queued.
    if deleted > 0 {
        crate::repository::workspace_file_purges::queue(conn, id)?;
    }
    Ok(deleted)
}

// =====================================================================
// Phase 4 W3: membership management
// =====================================================================

/// List every workspace the user is a member of, joined to the
/// workspace row itself for the frontend switcher. Filters
/// archived workspaces (the switcher shouldn't surface a workspace
/// that's queued for hard delete). Returns rows in stable order
/// (workspace.id asc) so the switcher's display order is
/// deterministic across renders.
pub fn list_memberships_for_user(
    conn: &mut DbConnection,
    user_uuid: Uuid,
) -> QueryResult<Vec<(WorkspaceMember, Workspace)>> {
    workspace_members::table
        .inner_join(workspaces::table.on(workspaces::id.eq(workspace_members::workspace_id)))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .filter(workspaces::archived_at.is_null())
        .order(workspaces::id.asc())
        .select((WorkspaceMember::as_select(), Workspace::as_select()))
        .load::<(WorkspaceMember, Workspace)>(conn)
}

/// Branding logo for each of `workspace_ids`, as `(workspace_id, logo_url)`.
///
/// Kept separate from [`list_memberships_for_user`] rather than folded into its
/// join: three other callers depend on that function's shape, and only the
/// workspace switcher needs branding.
///
/// `site_settings` holds one row per workspace (`site_settings_workspace_id_key`),
/// so this is a single indexed read over the caller's handful of memberships,
/// not a per-workspace fetch. Rows are absent for a workspace with no settings
/// row yet, so callers treat a missing entry as "no logo".
///
/// Reads across workspaces, so it needs a connection that bypasses RLS. The
/// caller must have already narrowed `workspace_ids` to the user's own
/// memberships; this function does no authorization of its own.
pub fn logo_urls_for_workspaces(
    conn: &mut DbConnection,
    workspace_ids: &[i32],
) -> QueryResult<Vec<(i32, Option<String>)>> {
    site_settings::table
        .filter(site_settings::workspace_id.eq_any(workspace_ids))
        .select((site_settings::workspace_id, site_settings::logo_url))
        .load(conn)
}

/// List every membership row for a workspace. Used by the admin
/// member-management UI.
pub fn list_workspace_members(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> QueryResult<Vec<WorkspaceMember>> {
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::removed_at.is_null())
        .order(workspace_members::user_uuid.asc())
        .load(conn)
}

/// The pinned workspace's current members, each with their primary email,
/// for matching a person by email (an import's primary user). Deleted
/// accounts are left out.
pub fn member_primary_emails(conn: &mut DbConnection) -> QueryResult<Vec<(Uuid, String)>> {
    use crate::schema::{user_emails, users};
    workspace_members::table
        .inner_join(users::table)
        .inner_join(user_emails::table.on(user_emails::user_uuid.eq(workspace_members::user_uuid)))
        .filter(workspace_members::workspace_id.eq(super::pinned_workspace()))
        .filter(workspace_members::removed_at.is_null())
        .filter(users::deleted_at.is_null())
        .filter(user_emails::is_primary.eq(true))
        .select((workspace_members::user_uuid, user_emails::email))
        .load(conn)
}

/// The pinned workspace's active members, for checking the people an
/// import names.
pub fn active_member_uuids(
    conn: &mut DbConnection,
) -> QueryResult<std::collections::HashSet<Uuid>> {
    use crate::schema::users;
    Ok(workspace_members::table
        .inner_join(users::table)
        .filter(workspace_members::workspace_id.eq(super::pinned_workspace()))
        .filter(workspace_members::removed_at.is_null())
        .filter(users::deleted_at.is_null())
        .select(workspace_members::user_uuid)
        .load::<Uuid>(conn)?
        .into_iter()
        .collect())
}

/// Which of `user_uuids` are active members of the pinned workspace, for
/// checking a reference to a person.
pub fn active_members_among(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> QueryResult<std::collections::HashSet<Uuid>> {
    use crate::schema::users;
    Ok(workspace_members::table
        .inner_join(users::table)
        .filter(workspace_members::workspace_id.eq(super::pinned_workspace()))
        .filter(workspace_members::removed_at.is_null())
        .filter(users::deleted_at.is_null())
        .filter(workspace_members::user_uuid.eq_any(user_uuids))
        .select(workspace_members::user_uuid)
        .load::<Uuid>(conn)?
        .into_iter()
        .collect())
}

/// Each active member of the pinned workspace with their name and primary
/// email, by name: the people an import can assign assets to.
pub fn member_directory(conn: &mut DbConnection) -> QueryResult<Vec<(Uuid, String, String)>> {
    use crate::schema::{user_emails, users};
    workspace_members::table
        .inner_join(users::table)
        .inner_join(user_emails::table.on(user_emails::user_uuid.eq(workspace_members::user_uuid)))
        .filter(workspace_members::workspace_id.eq(super::pinned_workspace()))
        .filter(workspace_members::removed_at.is_null())
        .filter(users::deleted_at.is_null())
        .filter(user_emails::is_primary.eq(true))
        .select((
            workspace_members::user_uuid,
            users::name,
            user_emails::email,
        ))
        .order((users::name.asc(), user_emails::email.asc()))
        .load(conn)
}

/// Count owner-role memberships in a workspace. Used by
/// [`remove_membership`] and [`update_membership_role`] to enforce
/// the "at least one owner" invariant — a workspace with zero
/// owners has no one who can manage it.
pub fn count_workspace_owners(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<i64> {
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::role.eq("owner"))
        .filter(workspace_members::removed_at.is_null())
        .count()
        .get_result(conn)
}

/// The workspace's current owners and admins, leaving out deleted accounts.
/// Who is told about something no one else in the workspace is watching.
pub fn admin_uuids(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<Vec<Uuid>> {
    use crate::schema::users;
    workspace_members::table
        .inner_join(users::table)
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::role.eq_any(["owner", "admin"]))
        .filter(workspace_members::removed_at.is_null())
        .filter(users::deleted_at.is_null())
        .select(workspace_members::user_uuid)
        .order(workspace_members::user_uuid.asc())
        .load(conn)
}

/// Outcome of [`remove_membership`], so callers map each case to the right HTTP
/// shape.
#[derive(Debug, PartialEq, Eq)]
pub enum RemoveMembershipOutcome {
    /// The membership was removed.
    Removed,
    /// Nothing removed: the user wasn't a member, or removal would orphan the
    /// last owner. Callers that need to tell these apart re-probe.
    NotRemoved,
    /// A product-initiated attempt to remove a control-plane-owned staff seat in
    /// hosted; refused. Hand off to the control plane.
    ExternallyManaged,
}

/// Remove a user's membership in a workspace. Refuses to remove the last `owner`
/// row (returns `NotRemoved`, no delete), and refuses a product-initiated
/// removal of a control-plane-owned staff seat in hosted (`ExternallyManaged`).
/// Ends with `user.updated` in `workspace_id`, carrying no workspace role.
pub fn remove_membership(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    authority: SeatWriteAuthority,
) -> QueryResult<RemoveMembershipOutcome> {
    // Need the row first so we can check the staff gate and whether removing it
    // would leave the workspace owner-less.
    let existing = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .first::<WorkspaceMember>(conn)
        .optional()?;
    let row = match existing {
        Some(r) => r,
        None => return Ok(RemoveMembershipOutcome::NotRemoved),
    };

    if authority.refuses_role(&row.role) {
        return Ok(RemoveMembershipOutcome::ExternallyManaged);
    }

    if row.role == "owner" {
        let owners = count_workspace_owners(conn, workspace_id)?;
        if owners <= 1 {
            return Ok(RemoveMembershipOutcome::NotRemoved);
        }
    }

    // Stamp rather than delete. The row is what lets a former member's name
    // still render on the tickets, comments and audit entries they left behind;
    // deleting it turned every one of those into an unknown user.
    let access = crate::repository::documentation::doc_access(conn, workspace_id, user_uuid)?;
    diesel::update(
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::user_uuid.eq(user_uuid))
            .filter(workspace_members::removed_at.is_null()),
    )
    .set(workspace_members::removed_at.eq(chrono::Utc::now()))
    .execute(conn)?;
    crate::repository::documentation::emit_if_access_changed(
        conn,
        workspace_id,
        user_uuid,
        &access,
    )?;
    // An update, not a delete, for the same reason: the pools keep the row
    // for those bylines, and a role of none takes the person out of the
    // member lists. emit::record fires inside the user writer's
    // emit_user_event.
    crate::repository::users::emit_user_updated_in(conn, workspace_id, user_uuid)?;
    Ok(RemoveMembershipOutcome::Removed)
}

/// Outcome of [`update_membership_role`] so the handler can map
/// each failure mode to the right HTTP shape without parsing
/// errors.
#[derive(Debug)]
pub enum UpdateMembershipRoleResult {
    Updated(WorkspaceMember),
    /// No row matched `(workspace_id, user_uuid)`.
    NotFound,
    /// Demoting this row would leave the workspace owner-less.
    LastOwner,
    /// A product-initiated change touching a control-plane-owned staff seat in
    /// hosted; refused. Hand off to the control plane.
    ExternallyManaged,
}

/// The persisted workspace role for a member, or `None` if the user isn't a
/// member. A read; used by the group->role mapper to skip no-op role writes.
pub fn get_membership_role(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<Option<String>> {
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .select(workspace_members::role)
        .first::<String>(conn)
        .optional()
}

// sync-audit-only: accepted_at is a display-only membership timestamp on the audited workspace_members table (tr_audit_workspace_members); the 403 gate checks row existence, not this column, and no sync aggregate subscribes
/// Stamp `accepted_at = now()` on any still-pending memberships for a
/// user (they proved ownership by accepting an invitation). Best-effort:
/// the caller ignores the row count. Must run inside actor + workspace
/// context so the audit trigger has its workspace pin.
pub fn mark_memberships_accepted(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<usize> {
    diesel::update(
        workspace_members::table
            .filter(workspace_members::user_uuid.eq(user_uuid))
            .filter(workspace_members::accepted_at.is_null())
            .filter(workspace_members::removed_at.is_null()),
    )
    .set(workspace_members::accepted_at.eq(chrono::Utc::now()))
    .execute(conn)
}

/// Change a member's role. Refuses to demote the last `owner` for
/// the same reason [`remove_membership`] refuses to delete it.
/// `new_role` is the validated string form
/// (`"owner"` / `"admin"` / `"agent"` / `"member"`) — callers
/// should round-trip through [`WorkspaceRole::as_str`] to avoid
/// typo classes of bugs.
///
/// This is the sanctioned path to CORRECT a wrong role (projection grants
/// are first-write-wins / immutable, see oauth_provisioning::add_membership).
/// A change ends with `user.updated` in `workspace_id`.
pub fn update_membership_role(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    new_role: &str,
    authority: SeatWriteAuthority,
) -> QueryResult<UpdateMembershipRoleResult> {
    let existing = workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .first::<WorkspaceMember>(conn)
        .optional()?;
    let row = match existing {
        Some(r) => r,
        None => return Ok(UpdateMembershipRoleResult::NotFound),
    };

    if authority.refuses_change(&row.role, new_role) {
        return Ok(UpdateMembershipRoleResult::ExternallyManaged);
    }

    // Demoting an owner whose owner-count is exactly 1 would leave
    // the workspace orphaned.
    if row.role == "owner" && new_role != "owner" {
        let owners = count_workspace_owners(conn, workspace_id)?;
        if owners <= 1 {
            return Ok(UpdateMembershipRoleResult::LastOwner);
        }
    }

    let access = crate::repository::documentation::doc_access(conn, workspace_id, user_uuid)?;
    let updated = diesel::update(
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::user_uuid.eq(user_uuid))
            .filter(workspace_members::removed_at.is_null()),
    )
    .set(workspace_members::role.eq(new_role))
    .get_result::<WorkspaceMember>(conn)?;
    crate::repository::documentation::emit_if_access_changed(
        conn,
        workspace_id,
        user_uuid,
        &access,
    )?;
    if row.role != new_role {
        // emit::record fires inside the user writer's emit_user_event.
        crate::repository::users::emit_user_updated_in(conn, workspace_id, user_uuid)?;
    }
    claim_seat_written(conn, workspace_id, user_uuid, authority)?;
    Ok(UpdateMembershipRoleResult::Updated(updated))
}

// sync-audit-only: a workspace import's reset, in its own transaction, which bumps the workspace's data epoch so every client starts over
/// Delete `people`'s membership rows in `workspace_id`, whatever their status:
/// a workspace import's reset removing the accounts it created. Run it on the
/// owner role.
pub fn delete_memberships_of(
    conn: &mut DbConnection,
    workspace_id: i32,
    people: &[Uuid],
) -> QueryResult<usize> {
    // members-any-status: the import's people leave this workspace whatever their membership's status
    diesel::delete(
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::user_uuid.eq_any(people)),
    )
    .execute(conn)
}

// sync-audit-only: the caller (create_user_with_email) sends user.created carrying the role
/// A new account's first membership in the pinned workspace (the column
/// default), as `create_user_with_email` grants it: first-write-wins on a
/// re-entrant create, then the staff seat's claim.
pub fn grant_first_membership(
    conn: &mut DbConnection,
    user_uuid: Uuid,
    role: &str,
    authority: SeatWriteAuthority,
) -> QueryResult<()> {
    diesel::sql_query(
        "INSERT INTO workspace_members (user_uuid, role) \
         VALUES ($1, $2) \
         ON CONFLICT (workspace_id, user_uuid) DO NOTHING",
    )
    .bind::<diesel::sql_types::Uuid, _>(user_uuid)
    .bind::<diesel::sql_types::Text, _>(role)
    .execute(conn)?;
    let workspace_id: Option<i32> = diesel::select(diesel::dsl::sql::<
        diesel::sql_types::Nullable<diesel::sql_types::Integer>,
    >(
        "NULLIF(current_setting('app.workspace_id', true), '')::int",
    ))
    .get_result(conn)?;
    match workspace_id {
        Some(ws) => claim_seat_written(conn, ws, user_uuid, authority),
        None => Ok(()),
    }
}

// sync-audit-only: the caller (users::set_user_roles) sends user.updated with both roles
/// Set `user_uuid`'s active role in `workspace_id`, as `set_user_roles` does
/// beside the platform role, then the staff seat's claim.
pub fn set_role_beside_platform_role(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
    role: &str,
    authority: SeatWriteAuthority,
) -> QueryResult<()> {
    diesel::update(
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::user_uuid.eq(user_uuid))
            .filter(workspace_members::removed_at.is_null()),
    )
    .set(workspace_members::role.eq(role))
    .execute(conn)?;
    claim_seat_written(conn, workspace_id, user_uuid, authority)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::actor::ActorContext;
    use crate::sync::session::with_actor_bypass_context;
    use crate::test_helpers::{setup_test_pool, TestFixtures};

    /// Workspaces lifecycle writes require the `nosdesk_admin`
    /// BYPASSRLS role; `nosdesk_app` only has SELECT on the
    /// workspaces table (see migration `2026-05-24-140000_tighten_app_grants`).
    /// Production handlers go through `PlatformConn::run` which
    /// wraps every closure in `with_actor_bypass_context`; the
    /// unit tests do the same so they exercise the realistic shape.
    fn as_admin<T, E>(
        conn: &mut DbConnection,
        f: impl FnOnce(&mut DbConnection) -> Result<T, E>,
    ) -> Result<T, E>
    where
        E: From<diesel::result::Error>,
    {
        let actor = ActorContext::system("test:repo:workspaces");
        with_actor_bypass_context(conn, &actor, f)
    }

    fn fresh_workspace(conn: &mut DbConnection, slug: &str) -> Workspace {
        let record = NewWorkspace {
            uuid: Uuid::now_v7(),
            slug: slug.to_string(),
            name: format!("Workspace {slug}"),
            seat_limit: None,
        };
        as_admin(conn, |c| create_workspace(c, &record)).expect("create workspace")
    }

    #[test]
    fn data_fence_boundaries() {
        let none = DataFence::default();
        assert!(!none.cursor_predates(1));
        assert_eq!(none.clamp_cursor(7), 7);

        let fence = DataFence {
            epoch: Some(Uuid::new_v4()),
            resync_floor: Some(100),
        };
        // A client with no cursor bootstraps anyway.
        assert!(!fence.cursor_predates(0));
        assert!(fence.cursor_predates(1));
        assert!(fence.cursor_predates(99));
        assert!(!fence.cursor_predates(100));
        assert!(!fence.cursor_predates(101));
        assert_eq!(fence.clamp_cursor(40), 100);
        assert_eq!(fence.clamp_cursor(140), 140);
    }

    #[test]
    fn bump_data_epoch_fences_only_its_workspace() {
        let mut conn = crate::test_helpers::setup_test_connection();
        let a = fresh_workspace(&mut conn, "fence-a");
        let b = fresh_workspace(&mut conn, "fence-b");
        assert_eq!(data_fence(&mut conn, a.id).unwrap(), DataFence::default());

        let first = as_admin(&mut conn, |c| bump_data_epoch(c, a.id)).expect("bump");
        assert!(first.epoch.is_some());
        let floor = first.resync_floor.expect("a floor");
        // The floor is above every sync_id handed out before it.
        let newest: Option<i64> = as_admin(&mut conn, |c| {
            crate::schema::sync_actions::table
                .select(diesel::dsl::max(crate::schema::sync_actions::sync_id))
                .first(c)
        })
        .unwrap();
        assert!(newest.is_none_or(|n| n < floor));
        assert_eq!(data_fence(&mut conn, a.id).unwrap(), first);

        let second = as_admin(&mut conn, |c| bump_data_epoch(c, a.id)).expect("bump");
        assert_ne!(second.epoch, first.epoch);
        assert!(second.resync_floor.unwrap() > floor);

        assert_eq!(data_fence(&mut conn, b.id).unwrap(), DataFence::default());
        assert_eq!(data_fence(&mut conn, -1).unwrap(), DataFence::default());
    }

    #[test]
    fn staff_identity_externally_managed_gates_on_hosted_and_role() {
        // Pure predicate: in hosted, a staff role (owner/admin/agent) is
        // control-plane-owned, so the product must hand off; requesters
        // (member) and everything self-hosted stay locally writable. Mirrors
        // the env-flip pattern used for the local-credential gate.
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _env = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev = std::env::var("NOSDESK_DEPLOYMENT_MODE").ok();

        std::env::set_var("NOSDESK_DEPLOYMENT_MODE", "hosted");
        for role in STAFF_ROLES {
            assert!(
                staff_identity_externally_managed(role),
                "{role} should be externally managed in hosted"
            );
        }
        assert!(
            !staff_identity_externally_managed("member"),
            "requesters are tenant-local even in hosted"
        );
        // The agent app is for seat-holders; requesters use the portal.
        assert!(STAFF_ROLES.iter().all(|role| admits_agent_surface(role)));
        assert!(!admits_agent_surface("member"));

        std::env::remove_var("NOSDESK_DEPLOYMENT_MODE");
        assert!(
            !admits_agent_surface("member"),
            "self-hosted: requesters use the portal too"
        );
        assert!(STAFF_ROLES.iter().all(|role| admits_agent_surface(role)));
        for role in ["owner", "admin", "agent", "member"] {
            assert!(
                !staff_identity_externally_managed(role),
                "self-hosted owns all identity locally"
            );
        }

        match prev {
            Some(v) => std::env::set_var("NOSDESK_DEPLOYMENT_MODE", v),
            None => std::env::remove_var("NOSDESK_DEPLOYMENT_MODE"),
        }
    }

    #[test]
    fn membership_writes_gate_product_staff_in_hosted() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _env = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev = std::env::var("NOSDESK_DEPLOYMENT_MODE").ok();

        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "gatews");
        let staff = TestFixtures::create_user(&mut conn, "gate-staff", "user");
        let requester = TestFixtures::create_user(&mut conn, "gate-req", "user");
        as_admin(&mut conn, |c| {
            add_membership(
                c,
                ws.id,
                staff.uuid,
                "agent",
                SeatWriteAuthority::ControlPlane,
            )?;
            add_membership(
                c,
                ws.id,
                requester.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )?;
            Ok::<(), diesel::result::Error>(())
        })
        .expect("seed memberships");

        std::env::set_var("NOSDESK_DEPLOYMENT_MODE", "hosted");
        as_admin(&mut conn, |c| {
            // Product: re-roling a staff seat, promoting a requester INTO one,
            // and removing a staff seat are all refused.
            assert!(matches!(
                update_membership_role(
                    c,
                    ws.id,
                    staff.uuid,
                    "member",
                    SeatWriteAuthority::Product
                )?,
                UpdateMembershipRoleResult::ExternallyManaged
            ));
            assert!(matches!(
                update_membership_role(
                    c,
                    ws.id,
                    requester.uuid,
                    "agent",
                    SeatWriteAuthority::Product
                )?,
                UpdateMembershipRoleResult::ExternallyManaged
            ));
            assert!(matches!(
                remove_membership(c, ws.id, staff.uuid, SeatWriteAuthority::Product)?,
                RemoveMembershipOutcome::ExternallyManaged
            ));
            // Product: a requester stays locally writable (member -> member).
            assert!(matches!(
                update_membership_role(
                    c,
                    ws.id,
                    requester.uuid,
                    "member",
                    SeatWriteAuthority::Product
                )?,
                UpdateMembershipRoleResult::Updated(_)
            ));
            // ControlPlane bypasses the gate: the same staff re-role applies.
            assert!(matches!(
                update_membership_role(
                    c,
                    ws.id,
                    staff.uuid,
                    "admin",
                    SeatWriteAuthority::ControlPlane
                )?,
                UpdateMembershipRoleResult::Updated(_)
            ));
            Ok::<(), diesel::result::Error>(())
        })
        .expect("hosted gate assertions");

        // Self-hosted: Product may mutate a staff seat locally.
        std::env::remove_var("NOSDESK_DEPLOYMENT_MODE");
        as_admin(&mut conn, |c| {
            assert!(matches!(
                update_membership_role(c, ws.id, staff.uuid, "agent", SeatWriteAuthority::Product)?,
                UpdateMembershipRoleResult::Updated(_)
            ));
            Ok::<(), diesel::result::Error>(())
        })
        .expect("self-hosted assertions");

        match prev {
            Some(v) => std::env::set_var("NOSDESK_DEPLOYMENT_MODE", v),
            None => std::env::remove_var("NOSDESK_DEPLOYMENT_MODE"),
        }
    }

    #[test]
    fn identity_for_ids_returns_active_only() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let live = fresh_workspace(&mut conn, "identlive");
        let gone = fresh_workspace(&mut conn, "identgone");
        as_admin(&mut conn, |c| archive_workspace(c, gone.id)).expect("archive");

        let rows = identity_for_ids(&mut conn, &[live.id, gone.id, -1]).expect("read");
        assert_eq!(
            rows,
            vec![(
                live.id,
                "identlive".to_string(),
                "Workspace identlive".to_string()
            )],
            "archived and unknown ids must be omitted"
        );
    }

    #[test]
    fn archive_sets_archived_at_and_hides_from_find() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "archtest");
        assert!(ws.archived_at.is_none());

        let archived = as_admin(&mut conn, |c| archive_workspace(c, ws.id))
            .expect("archive")
            .expect("row updated");
        assert!(archived.archived_at.is_some());

        // find_by_slug filters archived rows out.
        let lookup = find_by_slug(&mut conn, "archtest").expect("find");
        assert!(
            lookup.is_none(),
            "archived workspace should not resolve by slug"
        );
    }

    #[test]
    fn restore_clears_archived_at() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "restoretest");
        as_admin(&mut conn, |c| archive_workspace(c, ws.id)).expect("archive");

        let restored = as_admin(&mut conn, |c| restore_workspace(c, ws.id))
            .expect("restore")
            .expect("row updated");
        assert!(restored.archived_at.is_none());
        assert!(find_by_slug(&mut conn, "restoretest")
            .expect("find")
            .is_some());
    }

    #[test]
    fn rename_changes_name_only() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "renametest");
        let renamed = as_admin(&mut conn, |c| {
            rename_workspace(c, ws.id, "New Display Name")
        })
        .expect("rename")
        .expect("row updated");
        assert_eq!(renamed.name, "New Display Name");
        assert_eq!(renamed.slug, ws.slug, "slug must not change");
    }

    #[test]
    fn hard_delete_refuses_unarchived_row() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "noarchive");
        let n = as_admin(&mut conn, |c| hard_delete_workspace(c, ws.id, Utc::now()))
            .expect("hard-delete query");
        assert_eq!(n, 0, "active workspace must not be hard-deleted");
        assert!(find_by_id(&mut conn, ws.id).expect("find").is_some());
        let queued = as_admin(&mut conn, crate::repository::workspace_file_purges::pending)
            .expect("pending purges");
        assert!(!queued.contains(&ws.id), "nothing deleted, no purge queued");
    }

    #[test]
    fn hard_delete_refuses_inside_grace_window() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "gracewindow");
        as_admin(&mut conn, |c| archive_workspace(c, ws.id)).expect("archive");

        // Cutoff is 1 hour ago; the workspace was just archived, so
        // its archived_at is newer than the cutoff. Delete refuses.
        let cutoff = Utc::now() - chrono::Duration::hours(1);
        let n = as_admin(&mut conn, |c| hard_delete_workspace(c, ws.id, cutoff))
            .expect("hard-delete query");
        assert_eq!(n, 0, "freshly-archived workspace must survive cutoff");
    }

    #[test]
    fn hard_delete_succeeds_past_grace_window() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "purgable");
        as_admin(&mut conn, |c| archive_workspace(c, ws.id)).expect("archive");

        // Cutoff is in the future, so every archived row qualifies.
        let cutoff = Utc::now() + chrono::Duration::hours(1);
        let n = as_admin(&mut conn, |c| hard_delete_workspace(c, ws.id, cutoff))
            .expect("hard-delete query");
        assert_eq!(n, 1);
        assert!(find_by_id(&mut conn, ws.id).expect("find").is_none());
        let queued = as_admin(&mut conn, crate::repository::workspace_file_purges::pending)
            .expect("pending purges");
        assert!(
            queued.contains(&ws.id),
            "the hard delete queues the workspace's stored files for removal"
        );
    }

    #[test]
    fn hard_delete_tombstones_slug_so_it_cannot_be_reused() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let ws = fresh_workspace(&mut conn, "reuseme");
        as_admin(&mut conn, |c| archive_workspace(c, ws.id)).expect("archive");
        let cutoff = Utc::now() + chrono::Duration::hours(1);
        let n = as_admin(&mut conn, |c| hard_delete_workspace(c, ws.id, cutoff))
            .expect("hard-delete query");
        assert_eq!(n, 1);

        // The cascade freed the slug from `workspaces`, but the tombstone
        // reserves it: recreating must fail as SlugTaken (P1.2), the same
        // outcome as an active collision, never a fresh resurrection.
        let record = NewWorkspace {
            uuid: Uuid::now_v7(),
            slug: "reuseme".to_string(),
            name: "Reuse Attempt".to_string(),
            seat_limit: None,
        };
        let err = as_admin(&mut conn, |c| create_workspace(c, &record))
            .expect_err("retired slug must not be reusable");
        assert!(
            matches!(err, CreateWorkspaceError::SlugTaken),
            "expected SlugTaken, got {err:?}"
        );
    }

    #[test]
    fn refused_hard_delete_does_not_tombstone_the_slug() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        // Archived but inside the grace window: the delete refuses, so
        // the slug must NOT be tombstoned (a later restore keeps it live).
        let ws = fresh_workspace(&mut conn, "stillmine");
        as_admin(&mut conn, |c| archive_workspace(c, ws.id)).expect("archive");
        let cutoff = Utc::now() - chrono::Duration::hours(1);
        let n = as_admin(&mut conn, |c| hard_delete_workspace(c, ws.id, cutoff))
            .expect("hard-delete query");
        assert_eq!(n, 0, "in-grace delete must refuse");

        let retired: i64 = retired_slugs::table
            .filter(retired_slugs::slug.eq("stillmine"))
            .count()
            .get_result(&mut conn)
            .expect("count retired");
        assert_eq!(retired, 0, "a refused delete must not reserve the slug");
    }

    #[test]
    fn list_pending_purge_filters_by_cutoff() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let _active = fresh_workspace(&mut conn, "stayactive");
        let archived = fresh_workspace(&mut conn, "willpurge");
        as_admin(&mut conn, |c| archive_workspace(c, archived.id)).expect("archive");

        let pending = as_admin(&mut conn, |c| {
            list_workspaces_pending_purge(c, Utc::now() + chrono::Duration::hours(1))
        })
        .expect("list pending");
        assert!(pending.iter().any(|w| w.id == archived.id));
        assert!(
            !pending.iter().any(|w| w.slug == "stayactive"),
            "active workspaces must not appear in pending-purge list"
        );
    }

    #[test]
    fn list_workspaces_excludes_archived_by_default() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let active = fresh_workspace(&mut conn, "listactive");
        let archived = fresh_workspace(&mut conn, "listarchived");
        as_admin(&mut conn, |c| archive_workspace(c, archived.id)).expect("archive");

        let visible = list_workspaces(&mut conn, false).expect("list");
        assert!(visible.iter().any(|w| w.id == active.id));
        assert!(!visible.iter().any(|w| w.id == archived.id));

        let all = list_workspaces(&mut conn, true).expect("list all");
        assert!(all.iter().any(|w| w.id == active.id));
        assert!(all.iter().any(|w| w.id == archived.id));
    }

    #[test]
    fn purge_grace_window_reads_env_var() {
        // Default when unset.
        std::env::remove_var("WORKSPACE_HARD_DELETE_GRACE_DAYS");
        assert_eq!(
            purge_grace_window(),
            Duration::from_secs(DEFAULT_HARD_DELETE_GRACE_DAYS * 86_400)
        );

        // Honors the override.
        std::env::set_var("WORKSPACE_HARD_DELETE_GRACE_DAYS", "7");
        assert_eq!(purge_grace_window(), Duration::from_secs(7 * 86_400));
        std::env::remove_var("WORKSPACE_HARD_DELETE_GRACE_DAYS");
    }

    // -----------------------------------------------------------------
    // Phase 4 W3: membership management tests
    // -----------------------------------------------------------------

    fn fresh_user(conn: &mut DbConnection, name: &str) -> Uuid {
        use crate::models::NewUser;
        use crate::schema::users;
        let new = NewUser {
            uuid: Uuid::new_v4(),
            name: name.to_string(),
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: None,
        };
        let user_uuid = new.uuid;
        as_admin(conn, |c| {
            diesel::insert_into(users::table).values(&new).execute(c)
        })
        .expect("insert user");
        user_uuid
    }

    #[test]
    fn list_memberships_for_user_returns_workspace_join() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let user = fresh_user(&mut conn, "membership-test");
        let ws_a = fresh_workspace(&mut conn, "memship-a");
        let ws_b = fresh_workspace(&mut conn, "memship-b");
        let archived = fresh_workspace(&mut conn, "memship-archived");

        as_admin(&mut conn, |c| {
            add_membership(c, ws_a.id, user, "admin", SeatWriteAuthority::ControlPlane)
        })
        .expect("add a");
        as_admin(&mut conn, |c| {
            add_membership(c, ws_b.id, user, "agent", SeatWriteAuthority::ControlPlane)
        })
        .expect("add b");
        as_admin(&mut conn, |c| {
            add_membership(
                c,
                archived.id,
                user,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        })
        .expect("add archived");
        as_admin(&mut conn, |c| archive_workspace(c, archived.id)).expect("archive");

        let rows =
            as_admin(&mut conn, |c| list_memberships_for_user(c, user)).expect("list memberships");
        let slugs: Vec<&str> = rows.iter().map(|(_, w)| w.slug.as_str()).collect();
        assert!(slugs.contains(&"memship-a"));
        assert!(slugs.contains(&"memship-b"));
        assert!(
            !slugs.contains(&"memship-archived"),
            "archived workspace must not appear in /me/workspaces switcher list"
        );
    }

    #[test]
    fn logo_urls_returns_only_requested_workspaces() {
        use crate::schema::site_settings;

        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");

        let branded = fresh_workspace(&mut conn, "logo-branded");
        let plain = fresh_workspace(&mut conn, "logo-plain");
        let other = fresh_workspace(&mut conn, "logo-other");

        let url = format!("/uploads/branding/{}/logo.png?v=1", branded.uuid);
        for (ws, logo) in [
            (&branded, Some(url.clone())),
            (&other, Some("/other.png".into())),
        ] {
            as_admin(&mut conn, |c| {
                diesel::insert_into(site_settings::table)
                    .values((
                        site_settings::workspace_id.eq(ws.id),
                        site_settings::logo_url.eq(logo.clone()),
                    ))
                    .on_conflict(site_settings::workspace_id)
                    .do_update()
                    .set(site_settings::logo_url.eq(logo.clone()))
                    .execute(c)
            })
            .expect("seed branding");
        }

        let rows = as_admin(&mut conn, |c| {
            logo_urls_for_workspaces(c, &[branded.id, plain.id])
        })
        .expect("logo urls");

        let found: std::collections::HashMap<i32, Option<String>> = rows.into_iter().collect();
        assert_eq!(found.get(&branded.id), Some(&Some(url)));
        // Present but unset reads as no logo, and the client draws a monogram.
        assert!(matches!(found.get(&plain.id), None | Some(None)));
        // A workspace the caller did not ask for is never returned, which is
        // what keeps this from widening past the caller's memberships.
        assert!(!found.contains_key(&other.id));
    }

    #[test]
    fn count_workspace_owners_reflects_promotion() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "ownercount");
        let u1 = fresh_user(&mut conn, "owner1");
        let u2 = fresh_user(&mut conn, "owner2");

        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, u1, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add owner");
        assert_eq!(
            as_admin(&mut conn, |c| count_workspace_owners(c, ws.id)).expect("count"),
            1
        );
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, u2, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add 2nd owner");
        assert_eq!(
            as_admin(&mut conn, |c| count_workspace_owners(c, ws.id)).expect("count"),
            2
        );
    }

    #[test]
    fn remove_membership_refuses_last_owner() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "lastowner");
        let owner = fresh_user(&mut conn, "soleowner");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, owner, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add owner");

        let outcome = as_admin(&mut conn, |c| {
            remove_membership(c, ws.id, owner, SeatWriteAuthority::ControlPlane)
        })
        .expect("remove");
        assert!(
            matches!(outcome, RemoveMembershipOutcome::NotRemoved),
            "must refuse to remove last owner"
        );
        assert!(membership(&mut conn, ws.id, owner)
            .expect("probe")
            .is_some());
    }

    #[test]
    fn remove_membership_allows_owner_when_another_exists() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "twoowners");
        let owner_a = fresh_user(&mut conn, "ownera");
        let owner_b = fresh_user(&mut conn, "ownerb");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, owner_a, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add a");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, owner_b, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add b");

        let outcome = as_admin(&mut conn, |c| {
            remove_membership(c, ws.id, owner_a, SeatWriteAuthority::ControlPlane)
        })
        .expect("remove");
        assert!(matches!(outcome, RemoveMembershipOutcome::Removed));
        assert!(membership(&mut conn, ws.id, owner_a)
            .expect("probe")
            .is_none());
    }

    #[test]
    fn remove_membership_returns_zero_for_unknown_user() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "noop-remove");
        let ghost = Uuid::new_v4();

        let outcome = as_admin(&mut conn, |c| {
            remove_membership(c, ws.id, ghost, SeatWriteAuthority::ControlPlane)
        })
        .expect("remove ghost");
        assert!(matches!(outcome, RemoveMembershipOutcome::NotRemoved));
    }

    #[test]
    fn update_membership_role_refuses_demoting_last_owner() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "demote-lastowner");
        let owner = fresh_user(&mut conn, "soledemote");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, owner, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add");

        let outcome = as_admin(&mut conn, |c| {
            update_membership_role(c, ws.id, owner, "admin", SeatWriteAuthority::ControlPlane)
        })
        .expect("update");
        assert!(matches!(outcome, UpdateMembershipRoleResult::LastOwner));
    }

    #[test]
    fn update_membership_role_allows_role_change_with_multiple_owners() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "demote-ok");
        let a = fresh_user(&mut conn, "co-owner-a");
        let b = fresh_user(&mut conn, "co-owner-b");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, a, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add a");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, b, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("add b");

        let outcome = as_admin(&mut conn, |c| {
            update_membership_role(c, ws.id, a, "admin", SeatWriteAuthority::ControlPlane)
        })
        .expect("update");
        match outcome {
            UpdateMembershipRoleResult::Updated(m) => assert_eq!(m.role, "admin"),
            other => panic!("expected Updated, got {other:?}"),
        }
    }

    #[test]
    fn update_membership_role_returns_not_found_for_missing_row() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "update-missing");
        let ghost = Uuid::new_v4();

        let outcome = as_admin(&mut conn, |c| {
            update_membership_role(c, ws.id, ghost, "member", SeatWriteAuthority::ControlPlane)
        })
        .expect("update ghost");
        assert!(matches!(outcome, UpdateMembershipRoleResult::NotFound));
    }

    #[test]
    fn membership_changes_are_audit_logged() {
        use diesel::sql_types::{Integer, Nullable, Text, Uuid as SqlUuid};

        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "auditws").id;
        let target = fresh_user(&mut conn, "AuditTarget");
        let actor = Uuid::new_v4();

        // Run add / role-change / remove attributed to `actor` in `ws`,
        // the way the W3 handlers do (a user actor pinned to the
        // workspace). The tr_audit_workspace_members trigger should
        // capture one audit_log row per mutation.
        let act = ActorContext::user_at_workspace(actor, ws);
        with_actor_bypass_context::<_, diesel::result::Error>(&mut conn, &act, |c| {
            add_membership(c, ws, target, "member", SeatWriteAuthority::ControlPlane)?;
            update_membership_role(c, ws, target, "admin", SeatWriteAuthority::ControlPlane)?;
            remove_membership(c, ws, target, SeatWriteAuthority::ControlPlane)?;
            Ok(())
        })
        .expect("membership mutations");

        #[derive(QueryableByName, Debug)]
        struct AuditRow {
            #[diesel(sql_type = Text)]
            op: String,
            #[diesel(sql_type = Text)]
            pk_text: String,
            #[diesel(sql_type = Integer)]
            workspace_id: i32,
            #[diesel(sql_type = Nullable<SqlUuid>)]
            actor_uuid: Option<Uuid>,
            #[diesel(sql_type = Nullable<Text>)]
            changed: Option<String>,
        }

        let rows: Vec<AuditRow> = as_admin(&mut conn, |c| {
            diesel::sql_query(
                "SELECT op::text AS op, pk_text, workspace_id, actor_uuid, \
                 array_to_string(changed_cols, ',') AS changed \
                 FROM audit_log WHERE table_name = 'workspace_members' AND pk_text = $1 \
                 ORDER BY id",
            )
            .bind::<Text, _>(target.to_string())
            .load(c)
        })
        .expect("load audit rows");

        let ops: Vec<&str> = rows.iter().map(|r| r.op.as_str()).collect();
        assert_eq!(
            ops,
            vec!["I", "U", "U"],
            "one audit row per mutation, in order"
        );
        for r in &rows {
            assert_eq!(r.pk_text, target.to_string(), "pk is the member uuid");
            assert_eq!(r.workspace_id, ws, "audit row carries the row's workspace");
            assert_eq!(r.actor_uuid, Some(actor), "attributed to the acting admin");
        }
        // The update names the column that changed.
        assert!(
            rows[1].changed.as_deref().unwrap_or("").contains("role"),
            "role-change row should list role in changed_cols: {:?}",
            rows[1].changed
        );
        // Removal is the third 'U', not a 'D': memberships are soft-removed so
        // a former member's name still resolves on what they left behind. The
        // audit trail is strictly better for it, since a delete destroyed the
        // evidence that the person was ever a member.
        assert!(
            rows[2]
                .changed
                .as_deref()
                .unwrap_or("")
                .contains("removed_at"),
            "removal row should list removed_at in changed_cols: {:?}",
            rows[2].changed
        );
    }

    // ── Staff seat cap (workspace_seat_limit migration + trigger) ──────────

    #[test]
    fn seat_limit_caps_staff_but_not_members() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "seatcap");
        as_admin(&mut conn, |c| set_seat_limit(c, &ws.slug, Some(2))).expect("set cap");

        let (s1, s2, s3) = (
            fresh_user(&mut conn, "seat-s1"),
            fresh_user(&mut conn, "seat-s2"),
            fresh_user(&mut conn, "seat-s3"),
        );
        let m1 = fresh_user(&mut conn, "seat-m1");

        // Two staff fit the cap of 2.
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, s1, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("owner");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, s2, "agent", SeatWriteAuthority::ControlPlane)
        })
        .expect("agent");
        assert_eq!(
            as_admin(&mut conn, |c| count_staff_members(c, ws.id)).unwrap(),
            2
        );

        // End-user members don't count against the cap.
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, m1, "member", SeatWriteAuthority::ControlPlane)
        })
        .expect("member is uncapped");

        // The third staff member trips the trigger.
        let err = as_admin(&mut conn, |c| {
            add_membership(c, ws.id, s3, "agent", SeatWriteAuthority::ControlPlane)
        })
        .unwrap_err();
        assert!(
            is_seat_limit_violation(&err),
            "expected seat-limit, got {err:?}"
        );
    }

    #[test]
    fn null_seat_limit_is_uncapped() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "uncapped"); // seat_limit None
        for i in 0..6 {
            let u = fresh_user(&mut conn, &format!("unc-{i}"));
            as_admin(&mut conn, |c| {
                add_membership(c, ws.id, u, "agent", SeatWriteAuthority::ControlPlane)
            })
            .expect("uncapped add");
        }
        assert_eq!(
            as_admin(&mut conn, |c| count_staff_members(c, ws.id)).unwrap(),
            6
        );
    }

    #[test]
    fn promotion_to_staff_respects_seat_limit() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "promote");
        as_admin(&mut conn, |c| set_seat_limit(c, &ws.slug, Some(1))).expect("set cap");
        let owner = fresh_user(&mut conn, "promo-owner");
        let member = fresh_user(&mut conn, "promo-member");
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, owner, "owner", SeatWriteAuthority::ControlPlane)
        })
        .expect("owner"); // 1 staff
        as_admin(&mut conn, |c| {
            add_membership(c, ws.id, member, "member", SeatWriteAuthority::ControlPlane)
        })
        .expect("member");

        // Promoting the member to a staff role would exceed the cap of 1.
        let err = as_admin(&mut conn, |c| {
            update_membership_role(c, ws.id, member, "agent", SeatWriteAuthority::ControlPlane)
        })
        .unwrap_err();
        assert!(
            is_seat_limit_violation(&err),
            "expected seat-limit, got {err:?}"
        );
    }

    #[test]
    fn set_seat_limit_sets_and_clears() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "setcap");

        assert_eq!(
            as_admin(&mut conn, |c| set_seat_limit(c, &ws.slug, Some(5))).unwrap(),
            1
        );
        let lim: Option<i32> = as_admin(&mut conn, |c| {
            workspaces::table
                .find(ws.id)
                .select(workspaces::seat_limit)
                .first(c)
        })
        .unwrap();
        assert_eq!(lim, Some(5));

        as_admin(&mut conn, |c| set_seat_limit(c, &ws.slug, None)).unwrap();
        let lifted: Option<i32> = as_admin(&mut conn, |c| {
            workspaces::table
                .find(ws.id)
                .select(workspaces::seat_limit)
                .first(c)
        })
        .unwrap();
        assert_eq!(lifted, None, "lift clears the cap");

        // Unknown slug → no rows updated.
        assert_eq!(
            as_admin(&mut conn, |c| set_seat_limit(c, "no-such-slug", Some(1))).unwrap(),
            0
        );
    }

    #[test]
    fn set_billing_state_applies_only_newer_pushes() {
        let pool = setup_test_pool();
        let mut conn = pool.get().expect("conn");
        let ws = fresh_workspace(&mut conn, "billing-fence");
        let t0 = chrono::DateTime::parse_from_rfc3339("2026-10-22T03:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let trial_end = t0 + chrono::Duration::days(13);
        let stored = |conn: &mut DbConnection| {
            as_admin(conn, |c| {
                workspaces::table
                    .find(ws.id)
                    .select((
                        workspaces::billing_status,
                        workspaces::billing_trial_end,
                        workspaces::billing_cancel_at,
                        workspaces::billing_as_of,
                    ))
                    .first::<(
                        Option<String>,
                        Option<DateTime<Utc>>,
                        Option<DateTime<Utc>>,
                        Option<DateTime<Utc>>,
                    )>(c)
            })
            .unwrap()
        };
        let push = |conn: &mut DbConnection, slug: &str, state: BillingState| {
            as_admin(conn, |c| set_billing_state(c, slug, &state)).unwrap()
        };

        // First push lands on the NULL fence.
        let trialing = BillingState {
            status: Some("trialing".into()),
            trial_end: Some(trial_end),
            cancel_at: None,
            as_of: t0,
        };
        assert_eq!(
            push(&mut conn, &ws.slug, trialing.clone()),
            BillingWrite::Applied
        );
        assert_eq!(
            stored(&mut conn),
            (Some("trialing".into()), Some(trial_end), None, Some(t0))
        );

        // The same as_of again, and an older one, change nothing.
        let replay = BillingState {
            status: Some("active".into()),
            ..trialing.clone()
        };
        assert_eq!(push(&mut conn, &ws.slug, replay), BillingWrite::Stale);
        let older = BillingState {
            status: Some("canceled".into()),
            as_of: t0 - chrono::Duration::minutes(1),
            ..trialing.clone()
        };
        assert_eq!(push(&mut conn, &ws.slug, older), BillingWrite::Stale);
        assert_eq!(
            stored(&mut conn),
            (Some("trialing".into()), Some(trial_end), None, Some(t0))
        );

        // A newer push with no subscription clears the state.
        let t1 = t0 + chrono::Duration::hours(1);
        let cleared = BillingState {
            status: None,
            trial_end: None,
            cancel_at: None,
            as_of: t1,
        };
        assert_eq!(push(&mut conn, &ws.slug, cleared), BillingWrite::Applied);
        assert_eq!(stored(&mut conn), (None, None, None, Some(t1)));

        // An unknown slug is told apart from a stale push.
        assert_eq!(
            push(&mut conn, "no-such-slug", trialing),
            BillingWrite::UnknownWorkspace
        );
    }
}
