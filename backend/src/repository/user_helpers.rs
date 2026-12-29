use crate::db::DbConnection;
use crate::models::{PlatformRole, User, WorkspaceRole};
use diesel::prelude::*;
use uuid::Uuid;

/// The user's `WorkspaceRole` in the CURRENT workspace, the one
/// `app.workspace_id` is pinned to, or `None` if they have no active
/// membership there or nothing is pinned.
///
/// The pin is filtered on explicitly, not left to row security: a caller on
/// the bypass role (the inbound pipeline's elevated connection, a background
/// job) would otherwise read a role from whichever workspace's row came first.
/// On a tenant connection the filter is the RLS policy restated. Callers that
/// have the workspace in hand use [`workspace_role_in`].
///
/// This replaced a hardcoded `workspace_id = 1` read, which returned `None`
/// for every non-bootstrap workspace under hosted multi-tenancy. An
/// unscoped caller now reads nothing rather than the wrong workspace's role
/// — fail-safe (least privilege), not a leak.
pub fn workspace_role(conn: &mut DbConnection, user_uuid: Uuid) -> Option<WorkspaceRole> {
    use crate::schema::workspace_members;
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(super::pinned_workspace()))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .select(workspace_members::role)
        .first::<String>(conn)
        .ok()
        .map(|r| WorkspaceRole::from_db(&r))
}

/// The user's `WorkspaceRole` in `workspace_id`, or `None` without an active
/// membership there. Reads the same on a tenant and a bypass connection.
pub fn workspace_role_in(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> Option<WorkspaceRole> {
    use crate::schema::workspace_members;
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(workspace_id))
        .filter(workspace_members::user_uuid.eq(user_uuid))
        .filter(workspace_members::removed_at.is_null())
        .select(workspace_members::role)
        .first::<String>(conn)
        .ok()
        .map(|r| WorkspaceRole::from_db(&r))
}

/// Batched `workspace_role` for list/DTO assembly: one query for many users
/// instead of a per-row lookup. Scoped to the pinned workspace, matching the
/// singular `workspace_role`. Users with no membership row are simply absent
/// from the map.
pub fn workspace_roles_batch(
    user_uuids: &[Uuid],
    conn: &mut DbConnection,
) -> std::collections::HashMap<Uuid, WorkspaceRole> {
    use crate::schema::workspace_members;
    workspace_members::table
        .filter(workspace_members::workspace_id.eq(super::pinned_workspace()))
        .filter(workspace_members::user_uuid.eq_any(user_uuids))
        .filter(workspace_members::removed_at.is_null())
        .select((workspace_members::user_uuid, workspace_members::role))
        .load::<(Uuid, String)>(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(uuid, role)| (uuid, WorkspaceRole::from_db(&role)))
        .collect()
}

/// True when `user` may handle tickets (be assigned, see all
/// tickets): a platform admin, or a workspace agent/admin/owner in
/// the current (pinned) workspace. The DB-side mirror of
/// `AuthContext::can_handle_tickets` for when only a `User` row is on
/// hand (assignee validation, SSE fan-out).
pub fn user_can_handle_tickets(conn: &mut DbConnection, user: &User) -> bool {
    PlatformRole::from_db(&user.platform_role).is_platform_admin()
        || workspace_role(conn, user.uuid).is_some_and(|r| r.meets(WorkspaceRole::Agent))
}

/// [`user_can_handle_tickets`] in `workspace_id`, for a caller that has the
/// workspace in hand: the inbound pipeline, a background job.
pub fn user_can_handle_tickets_in(conn: &mut DbConnection, workspace_id: i32, user: &User) -> bool {
    PlatformRole::from_db(&user.platform_role).is_platform_admin()
        || workspace_role_in(conn, workspace_id, user.uuid)
            .is_some_and(|r| r.meets(WorkspaceRole::Agent))
}

/// True when `user` is an administrator: a platform admin, or a
/// workspace admin/owner in the current workspace. Mirrors the old
/// `legacy_role_for_user(...) == "admin"` check used to guard
/// admin-account deletion.
pub fn user_is_admin(conn: &mut DbConnection, user: &User) -> bool {
    PlatformRole::from_db(&user.platform_role).is_platform_admin()
        || workspace_role(conn, user.uuid).is_some_and(|r| r.meets(WorkspaceRole::Admin))
}

/// Observer fired after a user record is successfully committed to the
/// database. Implementors react to user creation (e.g. the search
/// service maintains its index, audit logs append a row). The
/// repository helpers invoke this *after* the surrounding transaction
/// commits, so a rolled-back insert never fires the hook.
///
/// Defined here in the repository layer so the helpers don't have to
/// import any service module — the search service implements the
/// trait on its own type.
pub trait UserCreatedObserver: Send + Sync {
    fn user_created(&self, user: &User, primary_email: &str);
}

/// Who holds an address in a workspace, as [`primary_email_holders`] reports
/// it.
pub enum PrimaryEmailHolder {
    /// An active member of the workspace, with their account and their
    /// membership role there.
    Member { user: User, role: String },
    /// One of the workspace's people without an active seat there. Nothing
    /// about them is returned.
    NotMember,
}

// sync-audit-only: read-only (resolves import rows to this workspace's people)
/// For each of `emails`, keyed lower-case, who it stands for in
/// `workspace_id` (`addresses::resolve`): an active member there, or one of
/// its people without a seat. Addresses the workspace holds for nobody, or as
/// one of its own, are absent: they are new to it whatever other workspaces
/// know.
pub fn primary_email_holders(
    conn: &mut DbConnection,
    workspace_id: i32,
    emails: &[String],
) -> QueryResult<std::collections::HashMap<String, PrimaryEmailHolder>> {
    let parties = crate::repository::addresses::resolve_many(conn, workspace_id, emails)?;
    let mut out = std::collections::HashMap::new();
    for (key, party) in parties {
        let Some(user) = party.into_person() else {
            continue;
        };
        let role =
            crate::repository::workspaces::get_membership_role(conn, workspace_id, user.uuid)?;
        let holder = match role {
            Some(role) => PrimaryEmailHolder::Member { user, role },
            None => PrimaryEmailHolder::NotMember,
        };
        out.insert(key, holder);
    }
    Ok(out)
}

/// One of a workspace's people holding an address there, as
/// [`address_holders`] reports it.
#[derive(Debug, Clone)]
pub struct AddressHolder {
    pub uuid: Uuid,
    /// The address is the person's mail address in the workspace.
    pub primary: bool,
    /// The address stands for the person in the workspace. Every row does:
    /// a workspace maps an address to one party.
    pub trusted: bool,
    /// Their role in the workspace when they hold an active seat there.
    pub active_role: Option<String>,
    /// One of the workspace's people. Always true: other workspaces' people
    /// are never visible here.
    pub person: bool,
}

// sync-audit-only: read-only (resolves an import's people)
/// For each of `emails`, keyed lower-case, the person of `workspace_id` it
/// stands for there (`addresses::resolve`). Addresses the workspace holds for
/// nobody, or as one of its own, are absent.
pub fn address_holders(
    conn: &mut DbConnection,
    workspace_id: i32,
    emails: &[String],
) -> QueryResult<std::collections::HashMap<String, AddressHolder>> {
    let parties = crate::repository::addresses::resolve_many(conn, workspace_id, emails)?;
    let mut out = std::collections::HashMap::new();
    for (key, party) in parties {
        let crate::repository::addresses::Party::Person { user, row } = party else {
            continue;
        };
        let active_role =
            crate::repository::workspaces::get_membership_role(conn, workspace_id, user.uuid)?;
        out.insert(
            key,
            AddressHolder {
                uuid: user.uuid,
                primary: row.is_mail_address,
                trusted: true,
                active_role,
                person: true,
            },
        );
    }
    Ok(out)
}

/// Outcome of [`create_user_with_email`].
pub enum CreateUserWithEmailOutcome {
    /// The person and the address they were created with.
    Created(User, String),
    /// A product-initiated attempt to create a control-plane-owned staff seat in
    /// hosted; refused, nothing created. Hand off to the control plane.
    ExternallyManaged,
}

impl CreateUserWithEmailOutcome {
    /// Unwrap the created `(user, email)`. For callers that pass `ControlPlane`
    /// authority or a requester (`member`) role and so can never be refused; a
    /// refusal collapses to a rollback error rather than being handled inline.
    pub fn into_created(self) -> Result<(User, String), diesel::result::Error> {
        match self {
            Self::Created(u, e) => Ok((u, e)),
            Self::ExternallyManaged => Err(diesel::result::Error::RollbackTransaction),
        }
    }
}

/// Whether a new person with `role` (and `new_user`'s platform role or claim)
/// is an account: a staff seat, a platform role or an explicit claim. Everyone
/// else is a contact of the pinned workspace.
fn creates_account(new_user: &crate::models::NewUser, role: WorkspaceRole) -> bool {
    role.is_staff()
        || new_user.claim_reason.is_some()
        || new_user
            .platform_role
            .as_deref()
            .is_some_and(|r| PlatformRole::from_db(r) != PlatformRole::User)
}

/// Create a person with their address in the pinned workspace, atomically.
///
/// A requester (`member`) with no other account reason is a **contact** of
/// the pinned workspace: the address becomes its mail address there
/// (`addresses::create_contact`), at the trust `email_verified` stands for (a
/// directory's or SSO's vouch). Anyone else (a staff seat, a platform role,
/// an explicit claim) is an **account**: the address is its own primary
/// (`user_emails`), and a staff seat claims it, held.
///
/// `workspace_role` is the membership role written to `workspace_members`,
/// first-write-wins. `authority` gates the grant: a product-initiated staff
/// seat in hosted is refused (`ExternallyManaged`); the control plane's own
/// projection passes `ControlPlane`. Run pinned (`with_actor_context`).
// sync-audit-only: sends user.created through addresses::emit_person_created
#[allow(clippy::too_many_arguments)]
pub fn create_user_with_email(
    new_user: crate::models::NewUser,
    workspace_role: WorkspaceRole,
    email: String,
    email_verified: bool,
    email_source: Option<String>,
    conn: &mut DbConnection,
    observer: Option<&dyn UserCreatedObserver>,
    authority: crate::repository::workspaces::SeatWriteAuthority,
) -> Result<CreateUserWithEmailOutcome, diesel::result::Error> {
    use crate::repository::addresses::{self, Recorded, Trust};

    // In hosted, creating a staff seat is the control plane's job; a
    // product-initiated staff create is refused before any write.
    if authority.refuses_role(workspace_role.as_str()) {
        return Ok(CreateUserWithEmailOutcome::ExternallyManaged);
    }
    let workspace_id = crate::sync::session::current_workspace_id(conn)?;

    let result = conn.transaction::<_, diesel::result::Error, _>(|conn| {
        if !creates_account(&new_user, workspace_role) {
            let workspace_id = workspace_id.ok_or(diesel::result::Error::NotFound)?;
            let directory = email_source.as_deref().is_some_and(|s| {
                matches!(s, "microsoft" | "entra" | "ldap") || s.starts_with("http")
            });
            let (recorded, trust) = match (directory, email_verified) {
                (true, true) => (Recorded::Directory, Trust::Vouched),
                (true, false) => (Recorded::Directory, Trust::None),
                (false, true) => (Recorded::Typed, Trust::ProvenHere),
                (false, false) => (Recorded::Typed, Trust::None),
            };
            // A contact: the insert below is pinned and names no claim.
            if let Some(party) = addresses::resolve(conn, workspace_id, &email)? {
                // The workspace already maps the address to someone.
                let _ = party;
                return Err(addresses::held_in_workspace_error());
            }
            let mut contact = new_user;
            contact.claim_reason = None;
            let user: User = diesel::insert_into(crate::schema::users::table)
                .values(&contact)
                .get_result(conn)?;
            crate::repository::workspaces::grant_first_membership(
                conn,
                user.uuid,
                workspace_role.as_str(),
                authority,
            )?;
            match addresses::add_address(
                conn,
                workspace_id,
                user.uuid,
                &email,
                recorded,
                trust,
                None,
                true,
            )? {
                addresses::Added::Added | addresses::Added::Already => {}
                _ => return Err(addresses::held_in_workspace_error()),
            }
            addresses::emit_person_created(conn, &user)?;
            return Ok((user, email.clone()));
        }

        // An account. The claim reason is the seat (or platform role) it is
        // created with; the database checks one exists at commit.
        let mut account = new_user;
        if account.claim_reason.is_none() {
            account.claim_reason = Some(if workspace_role.is_staff() {
                "staff_seat".to_string()
            } else {
                "platform_role".to_string()
            });
        }
        let user: User = diesel::insert_into(crate::schema::users::table)
            .values(&account)
            .get_result(conn)?;
        crate::repository::user_emails::insert_own_primary(
            conn,
            user.uuid,
            &email,
            email_verified,
            email_source.clone(),
        )?;
        // After the address, so a staff seat's claim on it (D2 under
        // `Product` authority) can find it. The grant is first-write-wins, so
        // a re-entrant create never escalates or downgrades a membership.
        if workspace_id.is_some() {
            crate::repository::workspaces::grant_first_membership(
                conn,
                user.uuid,
                workspace_role.as_str(),
                authority,
            )?;
        }
        addresses::emit_person_created(conn, &user)?;
        Ok((user, email.clone()))
    })?;

    // Fire the observer after the transaction commits so a rolled-
    // back insert never invokes downstream side effects.
    if let Some(observer) = observer {
        observer.user_created(&result.0, &result.1);
    }

    Ok(CreateUserWithEmailOutcome::Created(result.0, result.1))
}

/// Create a contact of the pinned workspace with `email` as its mail address
/// there, as one of its people with no seat: a persona under `name`.
/// Nothing signs it in. For a helpdesk import's former
/// staff and people suspended at the source.
pub fn create_contact_with_email(
    conn: &mut DbConnection,
    new_user: crate::models::NewUser,
    email: String,
    email_source: Option<String>,
) -> Result<User, diesel::result::Error> {
    let _ = email_source;
    create_named_contact(conn, new_user, Some(&email))
}

/// Create a contact of the pinned workspace under `name`, with `email` as
/// its mail address there when given, as one of its people with no seat.
/// Nothing signs it in. For a helpdesk import's people and the source
/// authors it can't attach to an account.
pub fn create_named_contact(
    conn: &mut DbConnection,
    new_user: crate::models::NewUser,
    email: Option<&str>,
) -> Result<User, diesel::result::Error> {
    use crate::repository::addresses::{self, Recorded, Trust};
    let workspace_id =
        crate::sync::session::current_workspace_id(conn)?.ok_or(diesel::result::Error::NotFound)?;
    conn.transaction::<_, diesel::result::Error, _>(|conn| {
        let user = addresses::create_contact(
            conn,
            workspace_id,
            &new_user.name,
            email,
            Recorded::Typed,
            Trust::None,
            None,
            false,
        )?;
        crate::repository::user_contact::set_display_name_if_unset(
            conn, user.uuid, &user.name, None,
        )?;
        addresses::emit_person_created(conn, &user)?;
        Ok(user)
    })
}

/// Source tag for a person created by a public request-form submission.
pub const GUEST_EMAIL_SOURCE: &str = "guest_submission";

/// Outcome of [`find_or_create_guest_user`].
pub enum GuestUserResult {
    /// A new contact was just created for the address. Callers that send
    /// confirmation emails send them only on this variant.
    Created(User),
    /// The workspace's contact for the address.
    Existing(User),
    /// The workspace maps the address to an account: the form always holds
    /// its request for a confirmation to the account's own address (3.9).
    Account(User),
    /// One of the workspace's own addresses: nobody to file for.
    EmailClaimed,
}

/// The person an address stands for when mail or a requester brings them
/// into a ticket in `workspace_id`: whoever the workspace maps it to, else a
/// new contact (`addresses::ensure_contact`). `NotFound` for one of the
/// workspace's own addresses.
pub fn find_or_provision_requester(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    display_name: &str,
    observer: Option<&dyn UserCreatedObserver>,
) -> Result<User, diesel::result::Error> {
    use crate::repository::addresses::{self, Ensured, Recorded};
    match addresses::ensure_contact(
        conn,
        workspace_id,
        email,
        display_name,
        Recorded::Typed,
        None,
    )? {
        Ensured::Existing(u) => Ok(u),
        Ensured::Created(u) => {
            if let Some(observer) = observer {
                observer.user_created(&u, email.trim());
            }
            Ok(u)
        }
        Ensured::Ours => Err(diesel::result::Error::NotFound),
    }
}

/// Find or create the requester for a public request-form submission in
/// `workspace_id`, from that workspace's records alone: its contact for the
/// address, a new contact, or the account it maps the address to (which the
/// form holds for confirmation). A created contact gets a requester seat; an
/// existing one keeps its seat as it is.
pub fn find_or_create_guest_user(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    name: &str,
    observer: Option<&dyn UserCreatedObserver>,
) -> Result<GuestUserResult, diesel::result::Error> {
    use crate::repository::addresses::{self, Ensured, Party, Recorded};
    if let Some(party) = addresses::resolve(conn, workspace_id, email)? {
        return Ok(match party {
            Party::Ours(_) => GuestUserResult::EmailClaimed,
            Party::Person { user, .. } if user.is_contact() => GuestUserResult::Existing(user),
            Party::Person { user, .. } => GuestUserResult::Account(user),
        });
    }
    match addresses::ensure_contact(conn, workspace_id, email, name, Recorded::Typed, None)? {
        Ensured::Created(u) => {
            // What made the contact, for the cleanup of contacts the form
            // made for an address that never confirmed.
            addresses::set_source(conn, workspace_id, email, GUEST_EMAIL_SOURCE)?;
            if let Some(observer) = observer {
                observer.user_created(&u, email.trim());
            }
            Ok(GuestUserResult::Created(u))
        }
        // A racing submission made it first.
        Ensured::Existing(u) if u.is_contact() => Ok(GuestUserResult::Existing(u)),
        Ensured::Existing(u) => Ok(GuestUserResult::Account(u)),
        Ensured::Ours => Ok(GuestUserResult::EmailClaimed),
    }
}

/// The person mail From `email` is from in `workspace_id`, when their
/// identity is worth claiming there (`addresses::Party::is_trusted`): an
/// account, or a contact whose address the workspace proved or vouched for.
/// Inbound attribution (D8) included. For the inbound impersonation guards.
pub fn find_verified_user_by_email(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> Result<Option<User>, diesel::result::Error> {
    Ok(
        crate::repository::addresses::resolve_inbound(conn, workspace_id, email)?
            .filter(|p| p.is_trusted())
            .and_then(|p| p.into_person()),
    )
}

/// [`get_user_with_primary_email`] for the person themselves (their own
/// session, their sign-in): when the workspace holds no mail address for them
/// (their address became the workspace's own, or they hold no seat there),
/// their own address. It alone says whether the setup flow is still to be
/// offered to them (`setup_flow_pending`).
pub fn get_self_with_primary_email(
    user: crate::models::User,
    conn: &mut DbConnection,
) -> crate::models::UserResponse {
    let uuid = user.uuid;
    let mut response = get_user_with_primary_email(user, conn);
    if response.email.is_none() {
        response.email = crate::repository::addresses::own_address(conn, uuid)
            .ok()
            .flatten();
    }
    response.setup_flow_pending = crate::repository::user_preferences::get(conn, uuid)
        .ok()
        .map(|p| p.setup_flow_at.is_none());
    response
}

/// Helper to get user with their primary email + preferences for
/// API responses. Flattens `user_preferences` columns back into
/// the response shape so the frontend doesn't need to know the
/// fields moved tables.
///
/// The address is the person's mail address in the pinned workspace, or
/// their own address when nothing is pinned.
pub fn get_user_with_primary_email(
    user: crate::models::User,
    conn: &mut DbConnection,
) -> crate::models::UserResponse {
    // Their mail address in the pinned workspace (never an address the
    // workspace doesn't know, design P3); with nothing pinned, their own.
    let primary_email = match crate::sync::session::current_workspace_id(conn)
        .ok()
        .flatten()
    {
        Some(ws) => crate::repository::addresses::mail_address(conn, ws, user.uuid)
            .ok()
            .flatten(),
        None => crate::repository::addresses::own_address(conn, user.uuid)
            .ok()
            .flatten(),
    };
    let managed = crate::repository::workspaces::nosdesk_account_managed(conn, &[user.uuid]);
    let prefs = crate::repository::user_preferences::get(conn, user.uuid).ok();
    let workspace_role = workspace_role(conn, user.uuid);
    // O7: render the per-workspace persona (name + avatar) when set (RLS-scoped
    // to the active workspace), else the global control-plane record. Loaded in
    // one pass so name and avatar stay together. When the avatar is overridden
    // there is no per-workspace thumbnail, so clear the thumb and let the UI
    // fall back to the full avatar_url.
    let persona = crate::repository::user_contact::persona_overrides(conn, &[user.uuid])
        .ok()
        .and_then(|mut m| m.remove(&user.uuid))
        .unwrap_or_default();
    let display_name = persona.display_name.unwrap_or(user.name);
    let (avatar_url, avatar_thumb) = match persona.avatar_url {
        Some(url) => (Some(url), None),
        None => (user.avatar_url, user.avatar_thumb),
    };

    crate::models::UserResponse {
        uuid: user.uuid,
        name: display_name,
        email: primary_email,
        platform_role: PlatformRole::from_db(&user.platform_role),
        workspace_role,
        pronouns: user.pronouns,
        avatar_url,
        banner_url: user.banner_url,
        avatar_thumb,
        theme: prefs.as_ref().and_then(|p| p.theme.clone()),
        microsoft_uuid: user.microsoft_uuid,
        created_at: user.created_at,
        updated_at: user.updated_at,
        open_ticket_count: None,
        device_count: None,
        dashboard_layout: prefs.as_ref().and_then(|p| p.dashboard_layout.clone()),
        signature: prefs.as_ref().and_then(|p| p.signature.clone()),
        locale: prefs.as_ref().and_then(|p| p.locale.clone()),
        timezone: prefs.as_ref().and_then(|p| p.timezone.clone()),
        currency_code: prefs.as_ref().and_then(|p| p.currency_code.clone()),
        // Their own business: only `get_self_with_primary_email` says.
        setup_flow_pending: None,
        effective_locale: None,
        effective_timezone: None,
        workspace_currency: None,
        effective_currency: None,
        managed_by: Some(identity_owner(&managed, user.uuid)),
        deleted_at: user.deleted_at,
        erased_at: user.erased_at,
    }
}

/// Helper to convert multiple users to UserResponses with their
/// emails AND preferences. Batches both queries so a 100-row
/// table load fires 3 SELECTs (users + emails + prefs) rather
/// than 1 + 2N.
pub fn get_users_with_primary_emails(
    users: Vec<crate::models::User>,
    conn: &mut DbConnection,
    workspace_id: i32,
) -> Vec<crate::models::UserResponse> {
    let user_uuids: Vec<Uuid> = users.iter().map(|u| u.uuid).collect();

    let email_map = crate::repository::addresses::mail_addresses(conn, workspace_id, &user_uuids)
        .unwrap_or_default();

    // Batch-fetch preferences keyed by user_uuid. Missing rows
    // (shouldn't happen given the auto-create trigger) fall
    // through to None on every preference field.
    let prefs_map: std::collections::HashMap<Uuid, crate::models::UserPreferences> =
        crate::repository::user_preferences::get_many(conn, &user_uuids)
            .unwrap_or_default()
            .into_iter()
            .map(|p| (p.user_uuid, p))
            .collect();

    // Batch the workspace_members role lookup so the per-row
    // legacy-role derivation doesn't do N+1 queries. The displayed role
    // is the caller's role in the request's workspace (passed in), so the
    // list shows correct per-workspace roles under hosted multi-tenancy.
    let workspace_role_map: std::collections::HashMap<Uuid, String> = {
        use crate::schema::workspace_members;
        workspace_members::table
            .filter(workspace_members::workspace_id.eq(workspace_id))
            .filter(workspace_members::user_uuid.eq_any(&user_uuids))
            .filter(workspace_members::removed_at.is_null())
            .select((workspace_members::user_uuid, workspace_members::role))
            .load::<(Uuid, String)>(conn)
            .unwrap_or_default()
            .into_iter()
            .collect()
    };

    // O7: per-workspace persona overrides (RLS-scoped), applied over the global
    // name AND avatar so rosters/pickers show the workspace persona when set.
    let persona_map =
        crate::repository::user_contact::persona_overrides(conn, &user_uuids).unwrap_or_default();
    let managed = crate::repository::workspaces::nosdesk_account_managed(conn, &user_uuids);

    users
        .into_iter()
        .map(|user| {
            let email = email_map.get(&user.uuid).cloned();
            let prefs = prefs_map.get(&user.uuid);
            let workspace_role = workspace_role_map
                .get(&user.uuid)
                .map(|r| WorkspaceRole::from_db(r));
            let persona = persona_map.get(&user.uuid);
            let name = persona
                .and_then(|p| p.display_name.clone())
                .unwrap_or(user.name);
            // Override avatar -> clear the (global) thumb so the UI uses the
            // full per-workspace image, mirroring the single-record funnel.
            let (avatar_url, avatar_thumb) = match persona.and_then(|p| p.avatar_url.clone()) {
                Some(url) => (Some(url), None),
                None => (user.avatar_url, user.avatar_thumb),
            };
            crate::models::UserResponse {
                uuid: user.uuid,
                name,
                email,
                platform_role: PlatformRole::from_db(&user.platform_role),
                workspace_role,
                pronouns: user.pronouns,
                avatar_url,
                banner_url: user.banner_url,
                avatar_thumb,
                theme: prefs.and_then(|p| p.theme.clone()),
                microsoft_uuid: user.microsoft_uuid,
                created_at: user.created_at,
                updated_at: user.updated_at,
                open_ticket_count: None,
                device_count: None,
                dashboard_layout: prefs.and_then(|p| p.dashboard_layout.clone()),
                signature: prefs.and_then(|p| p.signature.clone()),
                locale: prefs.and_then(|p| p.locale.clone()),
                timezone: prefs.and_then(|p| p.timezone.clone()),
                currency_code: prefs.and_then(|p| p.currency_code.clone()),
                // A list names other people: whether they've been through
                // the setup flow is theirs to know, not the reader's.
                setup_flow_pending: None,
                effective_locale: None,
                effective_timezone: None,
                workspace_currency: None,
                effective_currency: None,
                managed_by: Some(identity_owner(&managed, user.uuid)),
                deleted_at: user.deleted_at,
                erased_at: user.erased_at,
            }
        })
        .collect()
}

fn identity_owner(
    managed: &std::collections::HashSet<Uuid>,
    user_uuid: Uuid,
) -> crate::models::IdentityOwner {
    if managed.contains(&user_uuid) {
        crate::models::IdentityOwner::NosdeskAccount
    } else {
        crate::models::IdentityOwner::Workspace
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    fn new_user(name: &str, claim: Option<&str>) -> crate::models::NewUser {
        crate::models::NewUser {
            uuid: Uuid::new_v4(),
            name: name.into(),
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: None,
            claim_reason: claim.map(str::to_string),
        }
    }

    #[test]
    fn a_requester_is_a_contact_with_the_workspaces_mail_address() {
        let mut conn = setup_test_connection();
        let (user, email) = create_user_with_email(
            new_user("Atomic", None),
            WorkspaceRole::Member,
            "atomic@test.com".into(),
            false,
            None,
            &mut conn,
            None,
            crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
        .and_then(|o| o.into_created())
        .unwrap();
        assert_eq!(email, "atomic@test.com");
        assert!(user.is_contact());
        assert_eq!(user.home_workspace_id, Some(1));
        assert_eq!(
            crate::repository::addresses::mail_address(&mut conn, 1, user.uuid).unwrap(),
            Some("atomic@test.com".to_string())
        );
        assert!(crate::repository::addresses::own_rows(&mut conn, user.uuid)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn a_staff_member_is_an_account_whose_address_is_held() {
        let mut conn = setup_test_connection();
        let (user, _) = create_user_with_email(
            new_user("Agent", None),
            WorkspaceRole::Agent,
            "agent@test.com".into(),
            false,
            None,
            &mut conn,
            None,
            crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
        .and_then(|o| o.into_created())
        .unwrap();
        assert!(!user.is_contact());
        assert_eq!(user.claim_reason.as_deref(), Some("staff_seat"));
        let holder = crate::repository::addresses::resolve_global(&mut conn, "agent@test.com")
            .unwrap()
            .expect("held");
        assert_eq!(holder.user.uuid, user.uuid);
        assert_eq!(holder.address.standing, "held");
    }

    #[test]
    fn the_request_form_reads_its_own_workspace_only() {
        let mut conn = setup_test_connection();
        // A new address: a contact here.
        let fresh =
            match find_or_create_guest_user(&mut conn, 1, "fresh@example.com", "Fresh", None)
                .unwrap()
            {
                GuestUserResult::Created(u) => u,
                _ => panic!("a new contact"),
            };
        assert!(fresh.is_contact());
        // Again: the same contact.
        match find_or_create_guest_user(&mut conn, 1, "FRESH@example.com", "Again", None).unwrap() {
            GuestUserResult::Existing(u) => assert_eq!(u.uuid, fresh.uuid),
            _ => panic!("the workspace's contact"),
        }
        // An account the workspace maps the address to is held for
        // confirmation, never filed under live.
        let member = TestFixtures::create_user(&mut conn, "member", "user");
        TestFixtures::create_user_email(&mut conn, member.uuid, "member@example.com", true);
        match find_or_create_guest_user(&mut conn, 1, "member@example.com", "Spoof", None).unwrap()
        {
            GuestUserResult::Account(u) => assert_eq!(u.uuid, member.uuid),
            _ => panic!("the workspace's account"),
        }
    }

    #[test]
    fn another_accounts_row_for_the_exact_text_elsewhere_blocks_nothing() {
        // Before contacts this collided with the exact UNIQUE(email) and
        // the requester was lost.
        let mut conn = setup_test_connection();
        let stranger = TestFixtures::create_user(&mut conn, "stranger", "user");
        TestFixtures::create_user_email(&mut conn, stranger.uuid, "own@stranger.example", true);
        TestFixtures::create_user_email(&mut conn, stranger.uuid, "dup@corp.example", false);
        let requester =
            find_or_provision_requester(&mut conn, 1, "dup@corp.example", "Dee", None).unwrap();
        assert_ne!(requester.uuid, stranger.uuid);
        assert!(requester.is_contact());
    }

    /// A long OIDC issuer (a tenant-scoped Entra one is 75 characters) fits
    /// the address's `source` and the identity's `provider_type` alike.
    #[test]
    fn a_long_oidc_issuer_survives_account_creation() {
        let mut conn = setup_test_connection();
        let entra_issuer =
            "https://login.microsoftonline.com/72f988bf-86f1-41af-91ab-2d7cd011db47/v2.0";
        assert!(entra_issuer.len() > 50);
        let (user, _) = create_user_with_email(
            new_user("Long Issuer", Some("global_identity")),
            WorkspaceRole::Member,
            "long-issuer@test.com".into(),
            true,
            Some(entra_issuer.to_string()),
            &mut conn,
            None,
            crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
        .and_then(|o| o.into_created())
        .expect("a 75-character issuer must not fail account creation");
        let own = crate::repository::addresses::own_rows(&mut conn, user.uuid).unwrap();
        assert_eq!(own[0].source.as_deref(), Some(entra_issuer));
        use crate::schema::user_auth_identities;
        diesel::insert_into(user_auth_identities::table)
            .values((
                user_auth_identities::user_uuid.eq(user.uuid),
                user_auth_identities::provider_type.eq(entra_issuer),
                user_auth_identities::external_id.eq("sub-abc123"),
            ))
            .execute(&mut conn)
            .expect("a 75-character issuer must fit provider_type too");
    }
}
