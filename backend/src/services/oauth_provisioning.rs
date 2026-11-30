//! Shared user-provisioning core, keyed on `(provider_type, external_id)`.
//!
//! Transport-neutral: the OIDC/OAuth login + control-plane paths provision
//! GLOBAL login identities (`identity_workspace_id = None`, the (iss, sub)
//! pair), and the directory-sync transports (LDAP/SCIM) provision
//! WORKSPACE-SCOPED identities (`identity_workspace_id = Some(ws)`, an
//! entryUUID/objectGUID/externalId). The scope drives both the identity lookup
//! and the insert; everything downstream (user creation, the verified-email
//! fallback link, workspace membership, role) is identical, so the transports
//! share ONE provisioning + role path rather than forking it.
//!
//! The OIDC/OAuth callers exercise this code path two ways:
//!
//!  * **Lazy** — `handlers::auth_providers::find_or_create_oauth_user`,
//!    invoked when an OIDC user logs in for the first time. The
//!    provider hands us a user_info JSON; we either link to an
//!    existing local user or mint a fresh one.
//!
//!  * **Eager** — `handlers::internal_workspaces::upsert_projected_user`
//!    (M5 Task 4), invoked by the control plane during workspace
//!    provisioning. The owner's `users` row is created **before**
//!    they ever log in, so the `workspace_members` FK has a target
//!    by the time the provisioning sequence finishes.
//!
//! Both paths share the same resolution rules:
//!
//!  1. Find a `user_auth_identities` row matching `(provider_type,
//!     external_id)` — for OIDC this is `(iss, sub)`, the stable
//!     identity per D7 of the convergence doc.
//!  2. On miss, fall back to looking up by email. If found, attach
//!     a fresh identity row to the existing user. This covers
//!     "operator created the user manually, OIDC now signing in"
//!     and "two providers share the same user" cases without
//!     duplicating the local user row.
//!  3. On both misses, mint a fresh local user, identity, and
//!     primary email row.
//!  4. Either way, ensure the workspace membership row exists. The
//!     repo's `add_membership` uses `ON CONFLICT DO NOTHING` so
//!     re-projecting an existing membership is a no-op — the role
//!     on the existing row is preserved (no silent escalation /
//!     downgrade; see handoff doc Task 4 gotcha).
//!
//! The function returns whether the local user was newly minted
//! (`created = true`) vs found via either lookup (`created = false`)
//! so the eager endpoint can pick its 201/200 response code and
//! the lazy caller can ignore the bool.

use diesel::result::{DatabaseErrorKind, Error as DieselError};
use tracing::{error, warn};

use crate::db::DbConnection;
use crate::models::{NewUserAuthIdentity, NewUserEmail, PlatformRole, User, WorkspaceRole};
use crate::repository::{
    addresses, user_auth_identities, user_emails, user_helpers, users as users_repo, workspaces,
};
use crate::utils::user::NewUserBuilder;

/// Inputs to [`find_or_create_projected_user`]. Both callers build
/// one of these and hand it off; the function has no side
/// dependencies on the request context.
pub struct ProjectedUserInput {
    /// The identity provider key. Mapped onto
    /// `user_auth_identities.provider_type`. For OIDC this is the `iss` claim;
    /// for directory sync it is "ldap"/"scim".
    pub iss: String,
    /// The provider-stable user identifier. Mapped onto
    /// `user_auth_identities.external_id`. For OIDC this is the `sub` claim; for
    /// directory sync it is the entryUUID/objectGUID/SCIM externalId.
    pub sub: String,
    /// Identity scope. `None` = a GLOBAL login identity (OIDC/local/microsoft),
    /// unique on (provider_type, external_id) instance-wide. `Some(ws)` = a
    /// directory identity scoped to that workspace, so the same external_id can
    /// belong to a different user in another workspace. Drives both the lookup
    /// and the insert.
    pub identity_workspace_id: Option<i32>,
    pub email: String,
    /// Whether the provider asserts this email is verified. Gates the
    /// email-fallback account link in [`resolve_user_by_identity_or_email`]:
    /// a new `(iss, sub)` is only attached to an existing email-matched user
    /// when the provider vouches for the address, since email-alone linking on
    /// an unverified address is an account-takeover vector. The control plane
    /// passes `true` (it provisions verified seat emails); the login paths read
    /// the IdP's `email_verified` claim (Entra directory emails count as
    /// verified).
    pub email_verified: bool,
    /// Display name for a new user. May be a handle (an OIDC login's
    /// configured username claim, or its fallback); never renames an
    /// existing user.
    pub name: Option<String>,
    /// The person's name as the source states it (an OIDC `name` claim, the
    /// control plane's name, a directory display name). The only value a
    /// re-projection renames an existing user from, and only when it isn't
    /// the user's handle or address (see [`is_real_name`]).
    pub real_name: Option<String>,
    /// Global username handle (orchestration O4). The control plane
    /// validates + owns it; the product stores what's projected and
    /// updates it on re-projection. `None` from callers that don't
    /// carry a handle (LDAP/directory sync).
    pub username: Option<String>,
    /// CP-hosted global avatar (orchestration O5). `Option<Option<_>>`
    /// tri-state: `None` → no change (login/LDAP); `Some(Some(url))` → set;
    /// `Some(None)` → clear. Only the authoritative reproject sends the
    /// outer-`Some` form.
    pub avatar_url: Option<Option<String>>,
    /// The user's full VERIFIED email set (orchestration O6). `Some(_)`
    /// marks this projection AUTHORITATIVE for the set: reconcile
    /// `user_emails` to it (add each as a verified non-primary row,
    /// drop stale non-primary rows, never touch the primary/invited
    /// address). `None` from callers that don't carry it (login/LDAP),
    /// which leaves the product's emails untouched.
    pub verified_email_set: Option<Vec<String>>,
    /// Workspace membership role to grant: `"owner"`, `"admin"`,
    /// or `"member"`. ON CONFLICT DO NOTHING semantics mean
    /// re-projecting an existing membership preserves the prior
    /// role; this value only takes effect on first grant.
    pub role: String,
    /// Workspace to grant membership in. Resolved by the caller
    /// (the eager endpoint looks up by slug; the lazy path threads
    /// it from the request's WorkspaceContext).
    pub workspace_id: i32,
    /// Optional password hash to stash on the identity row. The
    /// lazy OIDC path generates a random one and stores it (the
    /// identity carries it for legacy password-fallback support);
    /// the eager path passes `None` since the eager-projected user
    /// authenticates exclusively via the OIDC flow once they log in.
    pub password_hash: Option<String>,
    /// Optional metadata blob to stash on the identity row. Lazy
    /// path stuffs the provider's user_info JSON; eager passes
    /// `None` (the control plane already knows what it sent).
    pub metadata: Option<serde_json::Value>,
    /// Who vouches for a global identity's address, which decides which
    /// account an unknown `(iss, sub)` may link onto by address and the
    /// claim the address gets. Ignored for a directory identity
    /// (`identity_workspace_id = Some`), which never claims.
    pub global_link: EmailLink,
}

/// Who asserts a global identity's address, and so what an email-fallback
/// link may land on (`repository::addresses`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailLink {
    /// The control plane: its projection, and hosted sign-in through the
    /// platform's issuer. Links onto the address's `proven` holder, and
    /// claims the address as the control plane's, which outranks another
    /// account's `held` claim. A projection into a workspace also promotes
    /// that workspace's contact holding the address in place
    /// (`addresses::contact_in`, design 3.4 step 3); a sign-in never does.
    ControlPlane {
        /// The workspace a projection seats the person in; `None` for a
        /// sign-in, which only resolves.
        projecting_into: Option<i32>,
    },
    /// The deployment's own sign-in provider (self-hosted OIDC, Microsoft).
    /// Links onto the address's held or proven holder, else onto the one
    /// account holding it as its primary when nobody holds it; the address
    /// is claimed as proven by the provider.
    Deployment,
}

impl EmailLink {
    /// The link a sign-in that only resolves (never creates) uses: the
    /// control plane's on hosted, the deployment's own elsewhere.
    pub fn for_sign_in() -> Self {
        match crate::middleware::DeploymentMode::current() {
            crate::middleware::DeploymentMode::Hosted => Self::ControlPlane {
                projecting_into: None,
            },
            crate::middleware::DeploymentMode::SelfHosted => Self::Deployment,
        }
    }

    fn how(self) -> addresses::How {
        match self {
            Self::ControlPlane { .. } => addresses::How::ControlPlane,
            Self::Deployment => addresses::How::Oidc,
        }
    }
}

/// Claim `email` for `user` as `link` asserts it, when the provider verified
/// it. A refusal is logged by the claim and leaves sign-in alone: the
/// identity, not the address, is what signed them in.
fn claim_linked_address(
    conn: &mut DbConnection,
    user: uuid::Uuid,
    email: &str,
    link: EmailLink,
) -> Result<(), String> {
    addresses::claim(conn, user, email, link.how())
        .map(|_| ())
        .map_err(|e| format!("claim the sign-in address: {e:?}"))
}

/// Outcome of [`find_or_create_projected_user`].
pub enum ProjectionOutcome {
    /// The local user row was minted in this call (returns 201
    /// from the eager handler).
    Created(User),
    /// The local user already existed — either by `(iss, sub)`
    /// identity match or by email fallback. The eager handler
    /// returns 200 in this case.
    Existed(User),
}

impl ProjectionOutcome {
    pub fn into_user(self) -> User {
        match self {
            Self::Created(u) | Self::Existed(u) => u,
        }
    }
    pub fn is_created(&self) -> bool {
        matches!(self, Self::Created(_))
    }
}

/// Resolve an OIDC identity to an EXISTING local user, without creating one.
///
/// Steps 1-2 of the projection lookup, shared by the full provisioner (which
/// creates a user when this returns `None`) and the central-origin agent login
/// (which DENIES when this returns `None`, because the seat and its workspace
/// membership are provisioned upstream by the control plane, not at login):
///
///  1. `(iss, sub)` identity match -> that user.
///  2. no identity, but the email matches a user AND the provider vouches the
///     email is verified -> attach the identity to them (the first OIDC login
///     for a pre-provisioned seat) and return them.
///  3. neither (or email matched but unverified) -> `Ok(None)`; the caller
///     decides create-vs-deny.
///
/// The `email_verified` gate on step 2 is load-bearing: linking a fresh
/// `(iss, sub)` to an existing user on an UNVERIFIED email lets anyone who can
/// make the IdP assert a victim's address take over that account. Step 1 is a
/// cryptographic identity match and is never gated.
#[allow(clippy::too_many_arguments)]
pub fn resolve_user_by_identity_or_email(
    conn: &mut DbConnection,
    iss: &str,
    sub: &str,
    identity_workspace_id: Option<i32>,
    email: &str,
    email_verified: bool,
    metadata: &Option<serde_json::Value>,
    password_hash: &Option<String>,
    link: EmailLink,
) -> Result<Option<User>, String> {
    // Global login identities look up across the instance; directory identities
    // look up within their workspace.
    let identity_lookup = match identity_workspace_id {
        Some(ws) => user_auth_identities::find_user_by_scoped_identity(ws, iss, sub, conn),
        None => user_auth_identities::find_user_by_identity(iss, sub, conn),
    };
    match identity_lookup {
        Ok(Some(user_uuid)) => {
            let user = users_repo::find_active_by_uuid(&user_uuid, conn)
                .map_err(|e| format!("identity {iss}/{sub} resolved a user that's gone: {e:?}"))?;
            Ok(Some(user))
        }
        // Email-fallback link, but only for a provider-verified address. An
        // unverified email match is treated as no match (caller creates or
        // denies) rather than silently attaching to the existing account.
        Ok(None) if !email_verified => {
            warn!(
                %iss,
                "OIDC email-fallback link refused: provider did not verify the email; \
                 not attaching a new identity to the email-matched account"
            );
            Ok(None)
        }
        // A directory identity matches the address in any case; a login
        // identity, the address's global holder as `link` allows.
        Ok(None) => match match identity_workspace_id {
            Some(ws) => directory_address_holder(conn, ws, email)?,
            None => global_link_target(conn, email, link)?.ok_or(DieselError::NotFound),
        } {
            Ok(user) => {
                // A directory speaks for its own workspace's people: its
                // identity is scoped to that workspace, and the sessions it
                // opens are bound there.
                let new_identity = NewUserAuthIdentity {
                    user_uuid: user.uuid,
                    provider_type: iss.to_string(),
                    external_id: sub.to_string(),
                    email: Some(email.to_string()),
                    metadata: metadata.clone(),
                    password_hash: password_hash.clone(),
                    workspace_id: identity_workspace_id,
                };
                // Step 1 found no identity under (iss, sub), so a
                // UniqueViolation here means a SEPARATE identity row already
                // owns (iss, sub) and points at a different user. Silently
                // linking would route the projected workspace member to user A
                // while OIDC login resolves (iss, sub) to user B above, so B
                // would log in with no membership and access would be broken
                // with no failure surfaced. Surface as a hard error instead.
                // The transient case (any other DieselError) also returns Err
                // so the control plane retries via the idempotency key rather
                // than being told `created: false` for a row we did not link.
                match user_auth_identities::create_identity(new_identity, conn) {
                    Ok(_) => {
                        // Record the provider's address: the account's own for
                        // a global identity, the workspace's for a directory.
                        ensure_email_linked(conn, &user, iss, identity_workspace_id, email);
                        // A global login identity is an account event: the
                        // address becomes the account's, as `link` asserts it.
                        if identity_workspace_id.is_none() {
                            claim_linked_address(conn, user.uuid, email, link)?;
                        }
                        Ok(Some(user))
                    }
                    Err(DieselError::DatabaseError(DatabaseErrorKind::UniqueViolation, _)) => {
                        Err(format!(
                            "OIDC identity ({iss}, {sub}) is already attached to a different \
                             user; refusing to silently link to the email-matched user {}",
                            user.uuid,
                        ))
                    }
                    Err(e) => Err(format!("attach OIDC identity to email-matched user: {e:?}")),
                }
            }
            Err(_) => Ok(None),
        },
        Err(e) => Err(format!("find_user_by_identity: {e:?}")),
    }
}

/// The account an unknown global identity's verified `email` links onto, as
/// `link` allows (see [`EmailLink`]); `None` creates (projection) or denies
/// (resolve-only sign-in).
fn global_link_target(
    conn: &mut DbConnection,
    email: &str,
    link: EmailLink,
) -> Result<Option<User>, String> {
    let read = |e: DieselError| format!("email link: reading the address: {e:?}");
    match link {
        EmailLink::ControlPlane { projecting_into } => {
            if let Some(holder) = addresses::resolve_global_proven(conn, email).map_err(read)? {
                return Ok(Some(holder.user));
            }
            let Some(ws) = projecting_into else {
                return Ok(None);
            };
            // Design 3.4 step 3: the workspace's contact for the address
            // becomes the account in place, and the identity links to it.
            match addresses::resolve(conn, ws, email).map_err(read)? {
                Some(addresses::Party::Person { user, .. }) if user.is_contact() => {
                    addresses::promote(conn, user.uuid, "global_identity").map_err(read)?;
                    addresses::log_promoted_contact(conn, user.uuid, email, ws).map_err(read)?;
                    let promoted = users_repo::get_user_by_uuid(&user.uuid, conn).map_err(read)?;
                    Ok(Some(promoted))
                }
                _ => Ok(None),
            }
        }
        EmailLink::Deployment => {
            if let Some(holder) = addresses::resolve_global(conn, email).map_err(read)? {
                return Ok(Some(holder.user));
            }
            // A sign-in on a workspace's host: that workspace's contact for
            // the address becomes the account in place (the sign-in is an
            // account event in that workspace).
            let Some(ws) = crate::sync::session::current_workspace_id(conn).map_err(read)? else {
                return Ok(None);
            };
            match addresses::resolve(conn, ws, email).map_err(read)? {
                Some(addresses::Party::Person { user, .. }) if user.is_contact() => {
                    addresses::promote(conn, user.uuid, "global_identity").map_err(read)?;
                    let promoted = users_repo::get_user_by_uuid(&user.uuid, conn).map_err(read)?;
                    Ok(Some(promoted))
                }
                _ => Ok(None),
            }
        }
    }
}

/// The person a directory's address links to in its workspace `ws`: whom the
/// workspace maps the address to (`addresses::resolve`), contact or account;
/// `NotFound` when nobody (the entry is created). One of the workspace's own
/// addresses refuses the entry.
fn directory_address_holder(
    conn: &mut DbConnection,
    ws: i32,
    email: &str,
) -> Result<Result<User, DieselError>, String> {
    match addresses::resolve(conn, ws, email)
        .map_err(|e| format!("directory link: reading the address: {e:?}"))?
    {
        None => Ok(Err(DieselError::NotFound)),
        Some(addresses::Party::Ours(_)) => {
            Err("directory identity not linked: the address is one of the workspace's own".into())
        }
        Some(addresses::Party::Person { user, .. }) => Ok(Ok(user)),
    }
}

/// Whether `name` is a person's name to rename a user to, rather than what a
/// source sends when it has none: one of the user's handles (`handles`: the
/// projected one, and the stored one for a projection that carries none),
/// their address, or the address's local part with or without its `+tag`.
fn is_real_name(name: &str, email: &str, handles: &[Option<&str>]) -> bool {
    let name = name.trim();
    let local = email.trim().split('@').next().unwrap_or_default();
    let same = |other: &str| name.eq_ignore_ascii_case(other.trim());
    !name.is_empty()
        && !handles.iter().flatten().any(|h| same(h))
        && !same(email)
        && !same(local)
        && !crate::utils::name_from_email(email).is_some_and(|n| same(&n))
}

/// Resolve a user from an OIDC identity, creating one if needed,
/// and ensure they're a member of the target workspace. See the
/// module docs for the four-step lookup order.
///
/// One transaction (a savepoint inside a caller's): an account's reason is
/// checked at commit (design 3.2), so a person made or promoted into an
/// account commits with the identity that is its reason, and a failure
/// leaves nothing behind.
pub fn find_or_create_projected_user(
    conn: &mut DbConnection,
    input: ProjectedUserInput,
) -> Result<ProjectionOutcome, String> {
    let mut outcome: Result<ProjectionOutcome, String> = Err(String::new());
    let committed = diesel::Connection::transaction::<_, DieselError, _>(conn, |conn| {
        outcome = project_user(conn, input);
        match outcome {
            Ok(_) => Ok(()),
            Err(_) => Err(DieselError::RollbackTransaction),
        }
    });
    match (committed, outcome) {
        (_, Err(e)) => Err(e),
        (Err(e), Ok(_)) => Err(format!("projection: {e:?}")),
        (Ok(()), Ok(outcome)) => Ok(outcome),
    }
}

fn project_user(
    conn: &mut DbConnection,
    input: ProjectedUserInput,
) -> Result<ProjectionOutcome, String> {
    let ProjectedUserInput {
        iss,
        sub,
        identity_workspace_id,
        email,
        email_verified,
        name,
        real_name,
        username,
        avatar_url,
        verified_email_set,
        role,
        workspace_id,
        password_hash,
        metadata,
        global_link,
    } = input;
    // A directory's address is stored lowercase, as every lookup compares
    // addresses case-insensitively.
    let email = match identity_workspace_id {
        Some(_) => email.trim().to_lowercase(),
        None => email,
    };

    // A global identity's projection claims its address and, when the
    // control plane sends it, every address in its verified set: take all
    // their locks first, in one sorted pass, so two projections can't
    // deadlock on each other's addresses. Reconcile's own pass then takes
    // nothing new.
    if identity_workspace_id.is_none() {
        let mut locks: Vec<&str> = vec![email.as_str()];
        if let Some(set) = verified_email_set.as_ref() {
            locks.extend(set.iter().map(String::as_str));
        }
        addresses::lock(conn, &locks).map_err(|e| format!("address locks: {e:?}"))?;
    }

    // --- 1-2. resolve an existing user (by identity, then email-link) ---
    // --- 3. none matched -> create a fresh user + identity + email ---
    let outcome = match resolve_user_by_identity_or_email(
        conn,
        &iss,
        &sub,
        identity_workspace_id,
        &email,
        email_verified,
        &metadata,
        &password_hash,
        global_link,
    )? {
        Some(user) => {
            // Identity orchestration O1: the projecting IdP is authoritative for
            // the person's name, so update it on RE-projection when the
            // projection carries a real name that differs: a control-plane (or
            // SSO) name change reaches an already-projected user instead of
            // being lost. Only `real_name` counts, never the display name's
            // handle fallback, and never a value that is the user's handle or
            // address. Goes through `update_user` so the sync event fires.
            // A directory renames only an account its workspace holds alone;
            // for one another workspace also holds, the name is this
            // workspace's, and one only other workspaces hold isn't touched.
            let reach = match identity_workspace_id {
                Some(ws) => Some(
                    workspaces::directory_reach(conn, ws, user.uuid)
                        .map_err(|e| format!("reproject: reading seats: {e:?}"))?,
                ),
                None => None,
            };
            if reach == Some(workspaces::DirectoryReach::Foreign) {
                return Err(format!(
                    "directory identity {iss}/{sub} names an account another workspace holds"
                ));
            }
            let shared_with_others = reach == Some(workspaces::DirectoryReach::Shared);
            let may_rename = reach.is_none_or(|r| r.owns_account());
            match real_name.as_ref() {
                Some(new_name)
                    if shared_with_others
                        && is_real_name(
                            new_name,
                            &email,
                            &[username.as_deref(), user.username.as_deref()],
                        ) =>
                {
                    crate::repository::user_contact::set_directory_display_name(
                        conn, user.uuid, new_name,
                    )
                    .map_err(|e| format!("reproject local name: {e:?}"))?;
                    ProjectionOutcome::Existed(user)
                }
                Some(new_name)
                    if may_rename
                        && *new_name != user.name
                        && is_real_name(
                            new_name,
                            &email,
                            &[username.as_deref(), user.username.as_deref()],
                        ) =>
                {
                    let upd = crate::models::UserUpdate {
                        name: Some(new_name.clone()),
                        pronouns: None,
                        avatar_url: None,
                        banner_url: None,
                        avatar_thumb: None,
                        microsoft_uuid: None,
                        updated_at: None,
                    };
                    let updated =
                        crate::repository::users::update_user(&user.uuid, upd, conn, None)
                            .map_err(|e| format!("reproject rename: {e:?}"))?;
                    ProjectionOutcome::Existed(updated)
                }
                _ => ProjectionOutcome::Existed(user),
            }
        }
        None => {
            // Fallback for callers that didn't send a name (or sent an empty
            // one): a best guess from the address, which the operator can
            // rename later.
            let display_name = name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .or_else(|| crate::utils::name_from_email(&email))
                .unwrap_or_else(|| email.clone());
            // A brand-new OIDC user has no platform privileges; their
            // workspace role comes from the projection's requested `role`,
            // set explicitly below.
            let mut new_user =
                NewUserBuilder::local_user(display_name, email.clone(), PlatformRole::User).build();
            // A global identity is an account reason; a directory's scoped one
            // makes a contact of its workspace unless the role is staff.
            if identity_workspace_id.is_none() {
                new_user.claim_reason = Some("global_identity".to_string());
            }
            // Mint via the sync-wired helper so the OIDC address lands as the
            // user's PRIMARY email in user_emails. get_user_by_email (step 2)
            // and the MFA / password-reset flows resolve only the primary
            // email, so a user minted without one would miss the email
            // fallback on the next projection and get a duplicate row. The
            // low-level users_repo::create_user writes only the users table and
            // is vestigial for exactly this reason. Address is
            // provider-verified, so seed it verified; source records the issuer.
            //
            // The membership role is the projection's requested `role` (e.g.
            // `owner`), passed as an explicit WorkspaceRole. Deriving it from
            // `user_role` would wrongly write `member` for an owner-projection,
            // since `UserRole` has no `Owner`.
            // The person and the identity that is its account reason commit
            // together (design 3.2: the reason is checked at commit).
            #[derive(Debug)]
            enum Create {
                User(diesel::result::Error),
                Identity(diesel::result::Error),
            }
            impl From<diesel::result::Error> for Create {
                fn from(e: diesel::result::Error) -> Self {
                    Self::User(e)
                }
            }
            let created = diesel::Connection::transaction::<User, Create, _>(conn, |conn| {
                let (user, _email) = user_helpers::create_user_with_email(
                    new_user,
                    WorkspaceRole::from_db(&role),
                    email.clone(),
                    true,
                    Some(iss.clone()),
                    conn,
                    None,
                    // Authoritative CP login-time projection.
                    crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
                )
                .and_then(|o| o.into_created())?;
                let new_identity = NewUserAuthIdentity {
                    user_uuid: user.uuid,
                    provider_type: iss.clone(),
                    external_id: sub.clone(),
                    email: Some(email.clone()),
                    metadata,
                    password_hash,
                    workspace_id: identity_workspace_id,
                };
                user_auth_identities::create_identity(new_identity, conn)
                    .map_err(Create::Identity)?;
                Ok(user)
            });
            let user = match created {
                Ok(user) => user,
                Err(Create::User(e)) => return Err(format!("create_user: {e:?}")),
                Err(Create::Identity(e)) => {
                    return Err(format!("created user but failed to attach identity: {e:?}"))
                }
            };
            ProjectionOutcome::Created(user)
        }
    };

    // --- 3.5. O4: sync the CP-owned global handle onto the user (created or
    // existing). The control plane validates + owns the handle, so it goes
    // through its own writer rather than the general-purpose `UserUpdate` profile
    // surface (which is for product-side self-edits). Additive: an absent/empty
    // handle never clears a stored one; a differing handle updates. The change
    // is reflected on the returned user without a re-query.
    let outcome = {
        let (created, mut user) = match outcome {
            ProjectionOutcome::Created(u) => (true, u),
            ProjectionOutcome::Existed(u) => (false, u),
        };
        if let Some(new_username) = username.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            if user.username.as_deref() != Some(new_username) {
                users_repo::set_username(conn, &user.uuid, new_username)
                    .map_err(|e| format!("reproject username: {e:?}"))?;
                user.username = Some(new_username.to_string());
            }
        }
        // O5: sync the CP-hosted avatar when the projection is authoritative for
        // it. `Some(av)` sets (av `None` => clear); outer `None` => no change.
        // CP-owned, so written through its own writer (not the general
        // UserUpdate surface), which tells every workspace holding the row.
        if let Some(av) = avatar_url {
            if user.avatar_url != av {
                crate::repository::users::set_avatar_url(conn, &user.uuid, av.as_deref())
                    .map_err(|e| format!("reproject avatar: {e:?}"))?;
                user.avatar_url = av;
            }
        }
        // A global login identity is an account event: the address it signed
        // in or was projected with becomes the account's, as `global_link`
        // asserts it. A directory identity is a vouch and never claims.
        if identity_workspace_id.is_none() && email_verified {
            claim_linked_address(conn, user.uuid, &email, global_link)?;
        }
        // O6: reconcile the verified email set when the projection is
        // authoritative for it. user_emails carries no audit trigger, so these
        // writes need no actor context (unlike the `users` table above).
        if let Some(ref set) = verified_email_set {
            reconcile_projected_emails(conn, user.uuid, set)
                .map_err(|e| format!("reproject emails: {e:?}"))?;
        }
        if created {
            ProjectionOutcome::Created(user)
        } else {
            ProjectionOutcome::Existed(user)
        }
    };

    // --- 4. ensure workspace_members row exists ---
    // For a freshly-created user, create_user_with_email already wrote
    // the membership with the requested role above, so this is an
    // idempotent no-op. For an EXISTING user (matched by identity or
    // email) it grants membership in this workspace if they lacked
    // one. Either way `add_membership` uses ON CONFLICT DO NOTHING, so
    // re-projection never silently escalates or downgrades an existing
    // role: the handoff doc's "first-write-wins on role" gotcha. The
    // sanctioned way to CORRECT a wrong role afterwards is the W3
    // role-change endpoint (`PATCH /api/workspace/members/{uuid}` or the
    // operator console), which updates the row and is audit-logged by the
    // tr_audit_workspace_members trigger; re-projection is not a
    // correction path by design.
    let user_uuid = match &outcome {
        ProjectionOutcome::Created(u) | ProjectionOutcome::Existed(u) => u.uuid,
    };
    // Grant membership under a BYPASSRLS context, with an EXPLICIT
    // workspace_id. Membership is a privileged provisioning write: under
    // the tenant `nosdesk_app` role it is subject to the workspace_members
    // RLS `WITH CHECK`, the wrong policy surface for a control-plane grant
    // (and the reason `set_member_role` already uses a bypass context for
    // the same table). Passing the workspace_id explicitly (rather than
    // leaning on the `app.workspace_id` column default) means the row can
    // never silently land in, or be filtered against, the wrong workspace.
    let membership_actor = crate::sync::actor::ActorContext::system("provisioning:add_membership")
        .with_workspace(workspace_id);
    // SELF-VERIFYING: `ensure_membership` returns the role read back via
    // RETURNING, so this errors (and the whole projection fails loudly)
    // if the membership row isn't actually present after the write —
    // rather than reporting `created: true` over a phantom row. First-
    // write-wins on the role (re-projection keeps the existing role).
    // elevated-in-workspace: a control-plane membership grant, which workspace_members' row policy
    // would check against the wrong caller.
    let persisted_role = crate::sync::session::with_actor_bypass_context::<String, DieselError>(
        conn,
        &membership_actor,
        |c| workspaces::ensure_membership(c, workspace_id, user_uuid, &role),
    )
    .map_err(|e| format!("ensure workspace membership: {e:?}"))?;
    debug_assert!(!persisted_role.is_empty());

    Ok(outcome)
}

/// O6: reconcile the product's `user_emails` cache to the control plane's
/// authoritative VERIFIED set. Adds each address as a verified, NON-primary row
/// (so the user is resolvable by any of them on the OIDC identity-match paths)
/// WITHOUT touching the existing primary — the invited/login address stays
/// primary, so admin-visible surfaces and notification routing don't move and a
/// member's other addresses never surface to workspace admins. Then drops stale
/// non-primary rows so a removal at the control plane propagates here.
///
/// Each address is the control plane's assertion, so it is claimed through
/// `repository::addresses`, every address's lock taken first in one sorted
/// pass. The control plane outranks another account's `held` claim (demoted
/// and logged); another account's `proven` one is a conflict, logged. An
/// address whose exact text is another account's row can't be added while the
/// exact UNIQUE(email) stands, and is logged as blocked rather than skipped
/// silently. `user_emails` carries no audit trigger, so these writes need no
/// actor context.
fn reconcile_projected_emails(
    conn: &mut DbConnection,
    user_uuid: uuid::Uuid,
    verified_addresses: &[String],
) -> Result<(), DieselError> {
    // Trimmed, not folded: every comparison below folds in SQL, as email_key
    // is generated, never with Rust's to_lowercase.
    let normalized: Vec<String> = verified_addresses
        .iter()
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty())
        .collect();
    let locks: Vec<&str> = normalized.iter().map(String::as_str).collect();
    addresses::lock(conn, &locks)?;

    for addr in &normalized {
        // The address as it is stored: lowercase, folded in SQL.
        let stored = user_emails::folded(conn, addr)?;
        let addr = &stored;
        let mine = addresses::own_rows(conn, user_uuid)?
            .into_iter()
            .find(|row| row.email_key == *addr);
        match mine {
            // Present and ours: ensure it reads verified.
            Some(row) => {
                user_emails::mark_address_verified(conn, &user_uuid, &row.email)?;
            }
            // Absent: add as a verified, non-primary row, stored lowercase.
            None => {
                user_emails::add_email(
                    conn,
                    &NewUserEmail {
                        user_uuid,
                        email: addr.clone(),
                        email_type: "work".to_string(),
                        is_primary: false,
                        is_verified: true,
                        source: Some("control-plane".to_string()),
                    },
                )?;
            }
        }
        addresses::claim(conn, user_uuid, addr, addresses::How::ControlPlane)?;
    }

    // Drop stale non-primary rows (addresses removed at the control plane),
    // whichever source added them; the primitive never deletes the primary.
    user_emails::remove_unlisted_addresses(conn, &user_uuid, &normalized)?;
    Ok(())
}

/// Record the provider's address for `user` when it isn't already: one of the
/// account's own addresses for a global identity, a directory row of the
/// workspace for a directory's scoped one (vouched: the directory verified
/// it). Best-effort: errors are logged and swallowed because the auth flow is
/// more important than a perfectly-populated address list.
fn ensure_email_linked(
    conn: &mut DbConnection,
    user: &User,
    provider_type: &str,
    identity_workspace_id: Option<i32>,
    email: &str,
) {
    let done = match identity_workspace_id {
        Some(ws) => addresses::add_address(
            conn,
            ws,
            user.uuid,
            email,
            addresses::Recorded::Directory,
            addresses::Trust::Vouched,
            None,
            false,
        )
        .map(|_| ()),
        None if user.is_contact() => Ok(()),
        None => addresses::own_rows(conn, user.uuid).and_then(|rows| {
            let key = user_emails::folded(conn, email)?;
            if rows.iter().any(|r| r.email_key == key) {
                return Ok(());
            }
            user_emails::add_email(
                conn,
                &NewUserEmail {
                    user_uuid: user.uuid,
                    email: key,
                    email_type: "work".to_string(),
                    is_primary: false,
                    is_verified: true,
                    source: Some(provider_type.to_string()),
                },
            )
            .map(|_| ())
        }),
    };
    if let Err(e) = done {
        error!(
            provider = %provider_type,
            user_uuid = %user.uuid,
            error = ?e,
            "failed to record the provider's address; the person can sign in but \
             address-based flows may not find it",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::setup_test_connection;
    use diesel::prelude::*;

    /// Closes the eager-then-lazy half of the (iss, sub) byte-identical
    /// invariant at the service layer: project a user via the eager
    /// endpoint's input, then call the same service with a lazy-style
    /// input (same iss/sub, plus password_hash + metadata as the OIDC
    /// callback would supply). The second call must hit step 1
    /// (find_by_identity) and return `Existed` with the same user row,
    /// not mint a duplicate. Operator misconfiguration of
    /// `auth_providers.provider_type` is NOT covered here.
    #[test]
    fn lazy_login_finds_eagerly_projected_user() {
        let mut conn = setup_test_connection();
        let iss = "https://api.nosdesk.com/";
        let sub = format!("owner-{}", uuid::Uuid::new_v4());
        let email = format!("owner+{}@acme.example", uuid::Uuid::new_v4());

        let eager = ProjectedUserInput {
            iss: iss.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Owner One".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };
        let first = find_or_create_projected_user(&mut conn, eager).expect("eager project");
        assert!(first.is_created(), "eager call must mint the user");
        let first_uuid = first.into_user().uuid;

        let lazy = ProjectedUserInput {
            iss: iss.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Owner One renamed by IdP".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: Some("$2b$12$placeholder".to_string()),
            metadata: Some(serde_json::json!({ "source": "lazy_oidc_callback" })),
            global_link: EmailLink::Deployment,
        };
        let second = find_or_create_projected_user(&mut conn, lazy).expect("lazy project");
        assert!(
            !second.is_created(),
            "lazy call must resolve the existing user via (iss, sub), not mint a second"
        );
        assert_eq!(
            second.into_user().uuid,
            first_uuid,
            "(iss, sub) lookup must return the same user uuid the eager call minted"
        );
    }

    /// A re-projection renames the user only to a real name. One that is the
    /// user's handle, address or address local part is what a source sends
    /// when it has no name, and must not replace the name the user has.
    #[test]
    fn reprojection_never_renames_to_the_handle_or_address() {
        let mut conn = setup_test_connection();
        let iss = "https://api.nosdesk.com/";
        let sub = format!("agent-{}", uuid::Uuid::new_v4());
        let tag = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
        let email = format!("nosbot+{tag}@nosdesk.example");
        let input = |name: &str| ProjectedUserInput {
            iss: iss.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some(name.to_string()),
            real_name: Some(name.to_string()),
            username: Some(format!("probe-{tag}")),
            avatar_url: None,
            verified_email_set: None,
            role: "member".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };
        let name_of = |conn: &mut DbConnection, name: &str| {
            find_or_create_projected_user(conn, input(name))
                .expect("project")
                .into_user()
                .name
        };

        assert_eq!(
            name_of(&mut conn, "Workspace Agent Probe"),
            "Workspace Agent Probe"
        );
        for not_a_name in [
            format!("probe-{tag}"),
            email.clone(),
            format!("nosbot+{tag}"),
            "nosbot".to_string(),
        ] {
            assert_eq!(
                name_of(&mut conn, &not_a_name),
                "Workspace Agent Probe",
                "{not_a_name:?}"
            );
        }
        // A projection without a handle (the control plane's seat accept
        // sends none) still can't rename to the handle the user already has.
        let mut handleless = input(&format!("probe-{tag}"));
        handleless.username = None;
        let user = find_or_create_projected_user(&mut conn, handleless)
            .expect("project without a handle")
            .into_user();
        assert_eq!(user.name, "Workspace Agent Probe", "stored handle");
        assert_eq!(name_of(&mut conn, "Agent Probe"), "Agent Probe");
    }

    /// An empty name on create falls back like a missing one, to a guess from
    /// the address, instead of minting a nameless user.
    #[test]
    fn an_empty_name_on_create_falls_back_to_the_address() {
        let mut conn = setup_test_connection();
        let tag = uuid::Uuid::new_v4().simple().to_string()[..8].to_string();
        let user = find_or_create_projected_user(
            &mut conn,
            ProjectedUserInput {
                iss: "https://api.nosdesk.com/".to_string(),
                sub: format!("blank-{tag}"),
                identity_workspace_id: None,
                email: format!("dana+{tag}@acme.example"),
                email_verified: true,
                name: Some(String::new()),
                real_name: Some(String::new()),
                username: None,
                avatar_url: None,
                verified_email_set: None,
                role: "member".to_string(),
                workspace_id: 1,
                password_hash: None,
                metadata: None,
                global_link: EmailLink::Deployment,
            },
        )
        .expect("create")
        .into_user();
        assert_eq!(user.name, "dana");
    }

    /// O4: the projected global handle is stored on create, updated on
    /// re-projection when it differs, and left untouched when the projection
    /// omits it — an absent handle must never blank a stored one.
    #[test]
    fn projected_username_is_stored_updated_and_never_cleared() {
        let mut conn = setup_test_connection();
        let iss = "https://api.nosdesk.com/";
        let sub = format!("owner-{}", uuid::Uuid::new_v4());
        let email = format!("owner+{}@acme.example", uuid::Uuid::new_v4());

        let input = || ProjectedUserInput {
            iss: iss.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Handle Holder".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };

        // Create carrying a handle -> stored on the fresh row.
        let mut created = input();
        created.username = Some("handle_one".to_string());
        let u = find_or_create_projected_user(&mut conn, created)
            .expect("create")
            .into_user();
        assert_eq!(
            u.username.as_deref(),
            Some("handle_one"),
            "handle stored on create"
        );

        // Re-project with a DIFFERENT handle -> updated in place.
        let mut renamed = input();
        renamed.username = Some("handle_two".to_string());
        let u = find_or_create_projected_user(&mut conn, renamed)
            .expect("reproject")
            .into_user();
        assert_eq!(
            u.username.as_deref(),
            Some("handle_two"),
            "handle updated on re-projection"
        );

        // Re-project WITHOUT a handle (input.username = None) -> unchanged.
        let u = find_or_create_projected_user(&mut conn, input())
            .expect("reproject bare")
            .into_user();
        assert_eq!(
            u.username.as_deref(),
            Some("handle_two"),
            "an absent handle must not clear the stored one"
        );
    }

    /// O5: the CP-hosted avatar is set on create, updated on re-projection,
    /// left untouched by a login-shaped projection (outer `None`), and cleared
    /// by an explicit `Some(None)`.
    #[test]
    fn projected_avatar_set_updated_unchanged_and_cleared() {
        let mut conn = setup_test_connection();
        let iss = "https://api.nosdesk.com/";
        let sub = format!("owner-{}", uuid::Uuid::new_v4());
        let email = format!("owner+{}@acme.example", uuid::Uuid::new_v4());

        let input = |avatar: Option<Option<String>>| ProjectedUserInput {
            iss: iss.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Avatar Holder".to_string()),
            real_name: None,
            username: None,
            avatar_url: avatar,
            verified_email_set: None,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };

        // Create carrying an avatar -> stored.
        let u = find_or_create_projected_user(
            &mut conn,
            input(Some(Some("https://cdn/a.webp?v=1".into()))),
        )
        .expect("create")
        .into_user();
        assert_eq!(u.avatar_url.as_deref(), Some("https://cdn/a.webp?v=1"));

        // Re-project with a new URL -> updated.
        let u = find_or_create_projected_user(
            &mut conn,
            input(Some(Some("https://cdn/a.webp?v=2".into()))),
        )
        .expect("reproject")
        .into_user();
        assert_eq!(u.avatar_url.as_deref(), Some("https://cdn/a.webp?v=2"));

        // Outer None (a login-shaped projection) -> no change.
        let u = find_or_create_projected_user(&mut conn, input(None))
            .expect("reproject none")
            .into_user();
        assert_eq!(
            u.avatar_url.as_deref(),
            Some("https://cdn/a.webp?v=2"),
            "outer None must not touch the avatar"
        );

        // Some(None) -> explicit clear.
        let u = find_or_create_projected_user(&mut conn, input(Some(None)))
            .expect("reproject clear")
            .into_user();
        assert_eq!(u.avatar_url, None, "Some(None) clears the avatar");
    }

    /// O6: a projected verified set adds each address as a verified non-primary
    /// row, leaves the primary (invited/login) address untouched, and a shrunk
    /// set on re-projection drops the stale secondary — while the primary
    /// survives.
    #[test]
    fn reconcile_projected_emails_adds_removes_and_keeps_primary() {
        let mut conn = setup_test_connection();
        let iss = "https://api.nosdesk.com/";
        let sub = format!("owner-{}", uuid::Uuid::new_v4());
        let primary = format!("primary+{}@acme.example", uuid::Uuid::new_v4());
        let secondary = format!("secondary+{}@acme.example", uuid::Uuid::new_v4());

        let input = |emails: Option<Vec<String>>| ProjectedUserInput {
            iss: iss.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: primary.clone(),
            email_verified: true,
            name: Some("Email Holder".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: emails,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };

        // Create with a two-address verified set.
        let uuid = find_or_create_projected_user(
            &mut conn,
            input(Some(vec![primary.clone(), secondary.clone()])),
        )
        .expect("create")
        .into_user()
        .uuid;

        let rows = crate::repository::user_emails::get_user_emails_by_uuid(&mut conn, &uuid)
            .expect("list emails");
        assert!(
            rows.iter()
                .any(|r| r.email.eq_ignore_ascii_case(&primary) && r.is_primary),
            "the invited/login address stays the primary row"
        );
        assert!(
            rows.iter().any(|r| r.email.eq_ignore_ascii_case(&secondary)
                && !r.is_primary
                && r.is_verified),
            "the extra verified address is added as a verified, non-primary row"
        );

        // Re-project WITHOUT the secondary -> it's dropped; primary survives.
        find_or_create_projected_user(&mut conn, input(Some(vec![primary.clone()])))
            .expect("reproject shrink");
        let rows = crate::repository::user_emails::get_user_emails_by_uuid(&mut conn, &uuid)
            .expect("list emails");
        assert!(
            rows.iter()
                .any(|r| r.email.eq_ignore_ascii_case(&primary) && r.is_primary),
            "primary is never removed by reconciliation"
        );
        assert!(
            !rows
                .iter()
                .any(|r| r.email.eq_ignore_ascii_case(&secondary)),
            "a secondary removed at the control plane is dropped from the product"
        );
    }

    /// Same shape as above but asserts the trailing slash matters: a
    /// lazy lookup with `iss` minus the trailing slash misses, falls
    /// to the email-fallback branch, and (since this test reuses the
    /// already-attached email) attaches a SECOND identity row to the
    /// same user. The user uuid stays the same because of the email
    /// match, but the duplicate identity row is the symptom an operator
    /// misconfiguring `auth_providers.provider_type` would see. Locks
    /// in the byte-identicality requirement: a separate row, not a
    /// silent reuse, is what diverges on issuer drift.
    #[test]
    fn iss_trailing_slash_drift_produces_separate_identity_row() {
        let mut conn = setup_test_connection();
        let iss_canonical = "https://api.nosdesk.com/";
        let iss_drifted = "https://api.nosdesk.com"; // no trailing slash
        let sub = format!("owner-{}", uuid::Uuid::new_v4());
        let email = format!("owner+{}@acme.example", uuid::Uuid::new_v4());

        let eager = ProjectedUserInput {
            iss: iss_canonical.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Owner Two".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };
        let first = find_or_create_projected_user(&mut conn, eager).expect("eager project");
        let first_uuid = first.into_user().uuid;

        let drifted = ProjectedUserInput {
            iss: iss_drifted.to_string(),
            sub: sub.clone(),
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Owner Two".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "owner".to_string(),
            workspace_id: 1,
            password_hash: Some("$2b$12$placeholder".to_string()),
            metadata: None,
            global_link: EmailLink::Deployment,
        };
        let second =
            find_or_create_projected_user(&mut conn, drifted).expect("drifted-iss project");
        assert_eq!(
            second.into_user().uuid,
            first_uuid,
            "email fallback resolves to the same user when the address matches"
        );

        // Two identity rows now: one per iss value. The canonical row
        // is what an OIDC login with byte-identical iss would hit;
        // the drifted row is what a misconfigured `provider_type`
        // would write. Asserting two rows locks in that the drift
        // produced divergent state, not a silent merge.
        use crate::schema::user_auth_identities::dsl as i;
        let count: i64 = i::user_auth_identities
            .filter(i::user_uuid.eq(first_uuid))
            .filter(i::external_id.eq(&sub))
            .count()
            .get_result(&mut conn)
            .expect("count identities");
        assert_eq!(
            count, 2,
            "drifted iss must store a separate identity row, not reuse the canonical one"
        );
    }

    /// The email-fallback link (step 2) must refuse to attach a fresh
    /// `(iss, sub)` to an existing email-matched user when the provider has
    /// NOT verified the email: that is the account-takeover vector. A later
    /// call with the same identity but a verified email links as normal.
    #[test]
    fn email_fallback_link_requires_a_verified_email() {
        let mut conn = setup_test_connection();
        let iss = "https://api.nosdesk.com/";
        let email = format!("victim+{}@acme.example", uuid::Uuid::new_v4());

        // Seed an existing user that owns the email (via the verified eager
        // projection), under a DIFFERENT identity than the attacker will use.
        let owner_sub = format!("owner-{}", uuid::Uuid::new_v4());
        let owner = ProjectedUserInput {
            iss: iss.to_string(),
            sub: owner_sub,
            identity_workspace_id: None,
            email: email.clone(),
            email_verified: true,
            name: Some("Victim".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "member".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };
        let owner_uuid = find_or_create_projected_user(&mut conn, owner)
            .expect("seed owner")
            .into_user()
            .uuid;

        // A new identity arrives matching the email but unverified: no link.
        let attacker_sub = format!("attacker-{}", uuid::Uuid::new_v4());
        let unverified = resolve_user_by_identity_or_email(
            &mut conn,
            iss,
            &attacker_sub,
            None,
            &email,
            false,
            &None,
            &None,
            EmailLink::Deployment,
        )
        .expect("resolve must not error");
        assert!(
            unverified.is_none(),
            "unverified email must not link a new identity to the existing account"
        );

        // The same identity with a verified email links to the owner.
        let verified = resolve_user_by_identity_or_email(
            &mut conn,
            iss,
            &attacker_sub,
            None,
            &email,
            true,
            &None,
            &None,
            EmailLink::Deployment,
        )
        .expect("resolve must not error")
        .expect("verified email links to the email-matched user");
        assert_eq!(
            verified.uuid, owner_uuid,
            "a verified email links the new identity to the email-matched user"
        );
    }

    /// A directory transport (`identity_workspace_id = Some(ws)`) provisions a
    /// WORKSPACE-SCOPED identity through the same core: the identity row carries
    /// the workspace, a global lookup can't see it, the scoped lookup resolves
    /// it, and re-provisioning the same (provider, external_id) in the workspace
    /// returns the same user rather than minting a second. This is the entryUUID
    /// path the directory sync (P3/P5) drives.
    #[test]
    fn scoped_directory_identity_provisions_and_resolves() {
        let mut conn = setup_test_connection();
        let provider = "ldap";
        let external_id = format!("entryuuid-{}", uuid::Uuid::new_v4());
        let email = format!("dir+{}@acme.example", uuid::Uuid::new_v4());

        let make_input = || ProjectedUserInput {
            iss: provider.to_string(),
            sub: external_id.clone(),
            identity_workspace_id: Some(1),
            email: email.clone(),
            email_verified: true,
            name: Some("Directory User".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "member".to_string(),
            workspace_id: 1,
            password_hash: None,
            metadata: None,
            global_link: EmailLink::Deployment,
        };

        let first =
            find_or_create_projected_user(&mut conn, make_input()).expect("scoped provision");
        assert!(first.is_created(), "first scoped provision mints the user");
        let user_uuid = first.into_user().uuid;

        // The identity row carries its workspace scope.
        use crate::schema::user_auth_identities::dsl as i;
        let ws: Option<i32> = i::user_auth_identities
            .filter(i::user_uuid.eq(user_uuid))
            .filter(i::provider_type.eq(provider))
            .select(i::workspace_id)
            .first(&mut conn)
            .expect("identity row exists");
        assert_eq!(
            ws,
            Some(1),
            "directory identity must store its workspace scope"
        );

        // The global lookup can't see a scoped identity; the scoped one resolves it.
        assert_eq!(
            user_auth_identities::find_user_by_identity(provider, &external_id, &mut conn).unwrap(),
            None,
            "a scoped directory identity must not leak into the global login lookup"
        );
        assert_eq!(
            user_auth_identities::find_user_by_scoped_identity(
                1,
                provider,
                &external_id,
                &mut conn
            )
            .unwrap(),
            Some(user_uuid)
        );

        // Re-provisioning the same scoped identity resolves the same user.
        let second = find_or_create_projected_user(&mut conn, make_input()).expect("re-provision");
        assert!(
            !second.is_created(),
            "the scoped identity must resolve on re-sync, not mint a duplicate"
        );
        assert_eq!(second.into_user().uuid, user_uuid);
    }
}
