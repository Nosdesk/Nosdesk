use diesel::prelude::*;
use diesel::result::Error;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{NewUserAuthIdentity, UserAuthIdentity, UserAuthIdentityDisplay};
use crate::schema::user_auth_identities;

/// The `provider_type` value for a local (username/password) credential.
pub const LOCAL_PROVIDER: &str = "local";

/// Error from a local-credential write. Distinct from a plain DB error so a
/// caller can tell "local auth is disabled here" apart from a query failure.
#[derive(Debug)]
pub enum LocalCredentialError {
    /// A local credential write was refused because local auth is disabled
    /// (hosted mode). See `workspace_context::local_credentials_permitted`.
    LocalAuthDisabled,
    Db(Error),
}

impl std::fmt::Display for LocalCredentialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LocalAuthDisabled => {
                write!(f, "local password authentication is disabled")
            }
            Self::Db(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LocalCredentialError {}

impl From<Error> for LocalCredentialError {
    fn from(e: Error) -> Self {
        Self::Db(e)
    }
}

impl LocalCredentialError {
    /// Collapse into a `diesel::Error` for callers inside a transaction closure
    /// whose error type is fixed to `diesel::Error`. Only correct when the
    /// caller has already checked `local_credentials_permitted()` before
    /// entering the transaction, so `LocalAuthDisabled` is unreachable; it maps
    /// to `RollbackTransaction` as a fail-safe.
    pub fn into_diesel(self) -> Error {
        match self {
            Self::Db(e) => e,
            Self::LocalAuthDisabled => Error::RollbackTransaction,
        }
    }
}

// Create a user auth identity. `NewUserAuthIdentity.workspace_id` is NULL for a
// global login identity (local/microsoft/oidc) or set for a workspace-scoped
// directory identity (ldap/scim).
//
// LOCAL credentials must go through [`create_local_identity`], which enforces
// the hosted local-auth gate; a `local` identity here is a programming error
// (asserted in debug) so a new caller can't quietly bypass the gate.
// sync-pending-wire: needs sync aggregate wiring
pub fn create_identity(
    new_identity: NewUserAuthIdentity,
    conn: &mut DbConnection,
) -> Result<UserAuthIdentity, Error> {
    debug_assert!(
        new_identity.provider_type != LOCAL_PROVIDER,
        "local credentials must be written via create_local_identity (gated)"
    );
    diesel::insert_into(user_auth_identities::table)
        .values(new_identity)
        .get_result::<UserAuthIdentity>(conn)
}

// Create a LOCAL (username/password) auth identity, refusing the write when
// local auth is disabled (hosted mode). The single gated entry for
// local-credential creation; handlers must not insert a `local` identity any
// other way.
// sync-pending-wire: needs sync aggregate wiring
pub fn create_local_identity(
    new_identity: NewUserAuthIdentity,
    conn: &mut DbConnection,
) -> Result<UserAuthIdentity, LocalCredentialError> {
    debug_assert_eq!(
        new_identity.provider_type, LOCAL_PROVIDER,
        "create_local_identity is only for local credentials"
    );
    if !crate::middleware::workspace_context::local_credentials_permitted() {
        return Err(LocalCredentialError::LocalAuthDisabled);
    }
    let user_uuid = new_identity.user_uuid;
    let sets_password = new_identity.password_hash.is_some();
    // One transaction, so a refused claim leaves no password behind.
    conn.transaction(|conn| {
        let identity = diesel::insert_into(user_auth_identities::table)
            .values(new_identity)
            .get_result::<UserAuthIdentity>(conn)
            .map_err(LocalCredentialError::Db)?;
        if sets_password {
            claim_for_credential(conn, user_uuid)?;
        }
        Ok(identity)
    })
}

/// A password set is an account event: the account's primary address becomes
/// its held sign-in identifier, or the write fails as "address in use" when
/// another account holds it (`repository::addresses`).
fn claim_for_credential(
    conn: &mut DbConnection,
    user_uuid: Uuid,
) -> Result<(), LocalCredentialError> {
    crate::repository::addresses::require(crate::repository::addresses::claim_primary(
        conn,
        user_uuid,
        crate::repository::addresses::How::Credential,
    ))
    .map(|_| ())
    .map_err(LocalCredentialError::Db)
}

// Get all auth identities for a user by UUID
pub fn get_user_identities(
    user_uuid: &Uuid,
    conn: &mut DbConnection,
) -> Result<Vec<UserAuthIdentity>, Error> {
    user_auth_identities::table
        .filter(user_auth_identities::user_uuid.eq(user_uuid))
        .load::<UserAuthIdentity>(conn)
}

// Get identities with provider info for display by UUID
pub fn get_user_identities_display(
    user_uuid: &Uuid,
    conn: &mut DbConnection,
) -> Result<Vec<UserAuthIdentityDisplay>, Error> {
    user_auth_identities::table
        .filter(user_auth_identities::user_uuid.eq(user_uuid))
        .select((
            user_auth_identities::id,
            user_auth_identities::provider_type,
            user_auth_identities::provider_type, // Use provider_type as provider_name too
            user_auth_identities::email,
            user_auth_identities::created_at,
        ))
        .load::<(i32, String, String, Option<String>, chrono::NaiveDateTime)>(conn)
        .map(|results| {
            results
                .into_iter()
                .map(|(id, provider_type, provider_name, email, created_at)| {
                    UserAuthIdentityDisplay {
                        id,
                        provider_type,
                        provider_name,
                        email,
                        created_at,
                    }
                })
                .collect()
        })
}

/// Find a user by their GLOBAL login identity (local/microsoft/oidc), keyed on
/// (provider_type, external_id) across the instance. Excludes workspace-scoped
/// directory identities (ldap/scim) via the `workspace_id IS NULL` filter.
pub fn find_user_by_identity(
    provider_type: &str,
    provider_user_id: &str,
    conn: &mut DbConnection,
) -> Result<Option<Uuid>, Error> {
    let result = user_auth_identities::table
        .filter(user_auth_identities::provider_type.eq(provider_type))
        .filter(user_auth_identities::external_id.eq(provider_user_id))
        .filter(user_auth_identities::workspace_id.is_null())
        .select(user_auth_identities::user_uuid)
        .first::<Uuid>(conn)
        .optional()?;

    Ok(result)
}

/// Find a user by a WORKSPACE-SCOPED directory identity (ldap/scim), keyed
/// within the workspace. The same external_id can resolve to different users in
/// different workspaces; this is the lookup the directory sync + auth paths use.
pub fn find_user_by_scoped_identity(
    workspace_id: i32,
    provider_type: &str,
    external_id: &str,
    conn: &mut DbConnection,
) -> Result<Option<Uuid>, Error> {
    user_auth_identities::table
        .filter(user_auth_identities::workspace_id.eq(workspace_id))
        .filter(user_auth_identities::provider_type.eq(provider_type))
        .filter(user_auth_identities::external_id.eq(external_id))
        .select(user_auth_identities::user_uuid)
        .first::<Uuid>(conn)
        .optional()
}

// Delete an auth identity by user UUID
// sync-pending-wire: needs sync aggregate wiring
pub fn delete_identity(
    identity_id: i32,
    user_uuid: &Uuid, // For security, ensure the identity belongs to this user
    conn: &mut DbConnection,
) -> Result<usize, Error> {
    diesel::delete(
        user_auth_identities::table
            .filter(user_auth_identities::id.eq(identity_id))
            .filter(user_auth_identities::user_uuid.eq(user_uuid)),
    )
    .execute(conn)
}

// sync-pending-wire: needs sync aggregate wiring
/// Delete auth identities matching a `(provider_type, external_id)`
/// pair, regardless of which user they point at. Used to clean up an
/// orphaned OAuth/OIDC identity whose user row no longer exists before
/// re-linking the provider account.
pub fn delete_identities_by_provider_external(
    conn: &mut DbConnection,
    provider_type: &str,
    external_id: &str,
) -> Result<usize, Error> {
    diesel::delete(
        user_auth_identities::table
            .filter(user_auth_identities::provider_type.eq(provider_type))
            .filter(user_auth_identities::external_id.eq(external_id)),
    )
    .execute(conn)
}

// sync-pending-wire: needs sync aggregate wiring
/// Replace the `metadata` JSON on one identity row (Microsoft Graph
/// sync refreshes the stored directory payload).
pub fn update_identity_metadata(
    conn: &mut DbConnection,
    identity_id: i32,
    metadata: Option<serde_json::Value>,
) -> Result<UserAuthIdentity, Error> {
    diesel::update(user_auth_identities::table.find(identity_id))
        .set(user_auth_identities::metadata.eq(metadata))
        .get_result::<UserAuthIdentity>(conn)
}

// sync-pending-wire: needs sync aggregate wiring
/// Replace the password hash on a user's `local` auth identity.
/// Used by the CLI admin password-reset path. Returns the number of
/// rows updated, which the caller can use to confirm the user
/// actually had a local identity (a Microsoft/OIDC-only account
/// would hit zero rows).
pub fn update_local_password_hash(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
    new_hash: &str,
) -> Result<usize, LocalCredentialError> {
    if !crate::middleware::workspace_context::local_credentials_permitted() {
        return Err(LocalCredentialError::LocalAuthDisabled);
    }
    // One transaction, so a refused claim leaves the old password in place.
    conn.transaction(|conn| {
        let rows = diesel::update(
            user_auth_identities::table
                .filter(user_auth_identities::user_uuid.eq(user_uuid))
                .filter(user_auth_identities::provider_type.eq(LOCAL_PROVIDER)),
        )
        .set(user_auth_identities::password_hash.eq(new_hash))
        .execute(conn)
        .map_err(LocalCredentialError::Db)?;
        if rows > 0 {
            claim_for_credential(conn, *user_uuid)?;
        }
        Ok(rows)
    })
}

/// Get the local-auth password hash for a user, if they have a local
/// identity with a password set.
///
/// Returns the collapsed `Result<String, String>` shape the auth and
/// passkey handlers consume: a DB failure and a missing local password
/// both surface as `Err`, and callers only ever distinguish "got a
/// hash" from "didn't". Previously duplicated verbatim in
/// `handlers/auth.rs` and `handlers/passkeys.rs`.
pub fn get_local_password_hash(
    user_uuid: &Uuid,
    conn: &mut DbConnection,
) -> Result<String, String> {
    let password_hash: Option<String> = user_auth_identities::table
        .filter(user_auth_identities::user_uuid.eq(user_uuid))
        .filter(user_auth_identities::provider_type.eq("local"))
        .select(user_auth_identities::password_hash)
        .first::<Option<String>>(conn)
        .optional()
        .map_err(|e| format!("Database error: {e}"))?
        .flatten();

    password_hash.ok_or_else(|| "No local password found for this user".to_string())
}

/// The subset of `user_uuids` that have an identity for `provider_type`.
/// Batched form of `get_user_identities(..).any(|i| i.provider_type == ..)`
/// run per user. Filters on `provider_type` alone (a Microsoft identity is
/// global, `workspace_id` is null), matching `get_user_identities`.
pub fn users_with_provider(
    conn: &mut DbConnection,
    provider_type: &str,
    user_uuids: &[Uuid],
) -> Result<std::collections::HashSet<Uuid>, Error> {
    Ok(user_auth_identities::table
        .filter(user_auth_identities::provider_type.eq(provider_type))
        .filter(user_auth_identities::user_uuid.eq_any(user_uuids))
        .select(user_auth_identities::user_uuid)
        .distinct()
        .load::<Uuid>(conn)?
        .into_iter()
        .collect())
}

/// The subset of `user_uuids` that can sign in: a local identity with a
/// password set, or an identity from any sign-in provider.
pub fn users_with_sign_in(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> Result<std::collections::HashSet<Uuid>, Error> {
    Ok(user_auth_identities::table
        .filter(user_auth_identities::user_uuid.eq_any(user_uuids))
        .filter(
            user_auth_identities::provider_type
                .ne(LOCAL_PROVIDER)
                .or(user_auth_identities::password_hash.is_not_null()),
        )
        .select(user_auth_identities::user_uuid)
        .distinct()
        .load::<Uuid>(conn)?
        .into_iter()
        .collect())
}

/// Whether `user_uuid` can already sign in: a local password, an identity
/// from any sign-in provider ([`users_with_sign_in`]), or a passkey. A
/// request-form confirmation never sets a password for such an account.
pub fn has_credentials(conn: &mut DbConnection, user_uuid: Uuid) -> Result<bool, Error> {
    Ok(users_with_sign_in(conn, &[user_uuid])?.contains(&user_uuid)
        || crate::repository::passkey_credentials::count_for_user(conn, &user_uuid)? > 0)
}

/// Batched `find_identity_by_provider_user_id`: resolve many external IDs to
/// their full identity rows in one query, keyed by `external_id`. The user
/// sync pre-resolves a whole page's identities with this instead of a query
/// per user. Matches the singular lookup's filter (provider_type + external_id,
/// no workspace scope).
pub fn find_identities_by_provider_user_ids(
    conn: &mut DbConnection,
    provider_type: &str,
    external_ids: &[&str],
) -> Result<std::collections::HashMap<String, UserAuthIdentity>, Error> {
    Ok(user_auth_identities::table
        .filter(user_auth_identities::provider_type.eq(provider_type))
        .filter(user_auth_identities::external_id.eq_any(external_ids))
        .load::<UserAuthIdentity>(conn)?
        .into_iter()
        .map(|identity| (identity.external_id.clone(), identity))
        .collect())
}

/// Get multiple user UUIDs by their external IDs (batch lookup for efficiency)
pub fn get_user_uuids_by_external_ids(
    external_ids: &[&str],
    provider_type: &str,
    conn: &mut DbConnection,
) -> Result<Vec<(String, Uuid)>, Error> {
    user_auth_identities::table
        .filter(user_auth_identities::external_id.eq_any(external_ids))
        .filter(user_auth_identities::provider_type.eq(provider_type))
        .filter(user_auth_identities::workspace_id.is_null())
        .select((
            user_auth_identities::external_id,
            user_auth_identities::user_uuid,
        ))
        .load::<(String, Uuid)>(conn)
}

// sync-pending-wire: directory DN/SID refreshed each sync for group membership resolution
/// Store/refresh the LDAP DN + primary-group SID (in metadata) on a
/// workspace-scoped `ldap` identity, so the group sync can resolve membership:
/// the DN for explicit `member` entries, the primary-group SID for the primary
/// group AD omits from that list. Idempotent; called for every user each sync.
pub fn set_ldap_identity_meta(
    conn: &mut DbConnection,
    workspace_id: i32,
    external_id: &str,
    dn: &str,
    primary_group_sid: Option<&str>,
) -> Result<usize, Error> {
    let mut meta = serde_json::Map::new();
    meta.insert("ldap_dn".into(), serde_json::Value::from(dn));
    if let Some(sid) = primary_group_sid {
        meta.insert("primary_group_sid".into(), serde_json::Value::from(sid));
    }
    diesel::update(
        user_auth_identities::table
            .filter(user_auth_identities::workspace_id.eq(workspace_id))
            .filter(user_auth_identities::provider_type.eq("ldap"))
            .filter(user_auth_identities::external_id.eq(external_id)),
    )
    .set(user_auth_identities::metadata.eq(serde_json::Value::Object(meta)))
    .execute(conn)
}

/// `(primary-group SID hex -> user_uuid)` for the workspace's `ldap` identities.
/// The group sync matches a group's own `objectSid` against these to add the
/// primary-group membership (Domain Users etc.) that isn't in the member list.
pub fn ldap_primary_group_members(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> Result<Vec<(String, Uuid)>, Error> {
    let rows: Vec<(Option<serde_json::Value>, Uuid)> = user_auth_identities::table
        .filter(user_auth_identities::workspace_id.eq(workspace_id))
        .filter(user_auth_identities::provider_type.eq("ldap"))
        .select((
            user_auth_identities::metadata,
            user_auth_identities::user_uuid,
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|(meta, uuid)| {
            meta.as_ref()
                .and_then(|m| m.get("primary_group_sid"))
                .and_then(|v| v.as_str())
                .map(|sid| (sid.to_string(), uuid))
        })
        .collect())
}

/// All `user_uuid`s that have a `provider_type` identity in the workspace. Used by
/// the group->role mapper to scope role management to directory-sourced users (a
/// locally-created account, with no directory identity, is never touched).
pub fn directory_user_uuids(
    conn: &mut DbConnection,
    workspace_id: i32,
    provider_type: &str,
) -> Result<Vec<Uuid>, Error> {
    user_auth_identities::table
        .filter(user_auth_identities::workspace_id.eq(workspace_id))
        .filter(user_auth_identities::provider_type.eq(provider_type))
        .select(user_auth_identities::user_uuid)
        .load(conn)
}

/// `(lowercased DN -> user_uuid)` for the workspace's `ldap` identities. Keys
/// are lowercased because AD returns a group's member DNs identical (modulo
/// case) to each object's own distinguishedName, so a case-fold suffices here;
/// this is an AD referential-consistency shortcut, not full RFC 4514 DN
/// normalization (which also folds insignificant whitespace/escaping). Used by
/// the group sync to resolve membership.
pub fn ldap_dn_map(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> Result<Vec<(String, Uuid)>, Error> {
    let rows: Vec<(Option<serde_json::Value>, Uuid)> = user_auth_identities::table
        .filter(user_auth_identities::workspace_id.eq(workspace_id))
        .filter(user_auth_identities::provider_type.eq("ldap"))
        .select((
            user_auth_identities::metadata,
            user_auth_identities::user_uuid,
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|(meta, uuid)| {
            meta.as_ref()
                .and_then(|m| m.get("ldap_dn"))
                .and_then(|v| v.as_str())
                .map(|dn| (dn.to_lowercase(), uuid))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NewUserAuthIdentity;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    fn make_identity(user_uuid: Uuid, provider: &str, external_id: &str) -> NewUserAuthIdentity {
        NewUserAuthIdentity {
            user_uuid,
            provider_type: provider.to_string(),
            external_id: external_id.to_string(),
            email: None,
            metadata: None,
            password_hash: None,
            workspace_id: None,
        }
    }

    #[test]
    fn create_and_find_identity() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "iduser", "user");

        create_identity(make_identity(user.uuid, "github", "gh_123"), &mut conn).unwrap();

        let found = find_user_by_identity("github", "gh_123", &mut conn).unwrap();
        assert_eq!(found, Some(user.uuid));
    }

    #[test]
    fn local_credential_writes_refused_in_hosted() {
        // The repo gate is the structural backstop: a caller that reaches the
        // local-credential write directly (e.g. a handler that forgot its
        // guard) is still refused in hosted mode, before any DB write.
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _env = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev = std::env::var("NOSDESK_DEPLOYMENT_MODE").ok();

        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "gateuser", "user");
        let ext = user.uuid.to_string();

        std::env::set_var("NOSDESK_DEPLOYMENT_MODE", "hosted");
        assert!(matches!(
            create_local_identity(make_identity(user.uuid, LOCAL_PROVIDER, &ext), &mut conn),
            Err(LocalCredentialError::LocalAuthDisabled)
        ));
        assert!(matches!(
            update_local_password_hash(&mut conn, &user.uuid, "hash"),
            Err(LocalCredentialError::LocalAuthDisabled)
        ));

        // Self-hosted: the same create succeeds.
        std::env::remove_var("NOSDESK_DEPLOYMENT_MODE");
        assert!(
            create_local_identity(make_identity(user.uuid, LOCAL_PROVIDER, &ext), &mut conn)
                .is_ok()
        );

        match prev {
            Some(v) => std::env::set_var("NOSDESK_DEPLOYMENT_MODE", v),
            None => std::env::remove_var("NOSDESK_DEPLOYMENT_MODE"),
        }
    }

    #[test]
    fn delete_identity_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "delid", "user");

        let identity =
            create_identity(make_identity(user.uuid, "google", "g_456"), &mut conn).unwrap();
        let rows = delete_identity(identity.id, &user.uuid, &mut conn).unwrap();
        assert_eq!(rows, 1);

        let found = find_user_by_identity("google", "g_456", &mut conn).unwrap();
        assert_eq!(found, None);
    }

    #[test]
    fn users_with_provider_returns_only_matching_subset() {
        let mut conn = setup_test_connection();
        let ms_user = TestFixtures::create_user(&mut conn, "msuser", "user");
        let gh_user = TestFixtures::create_user(&mut conn, "ghuser", "user");
        let no_identity = TestFixtures::create_user(&mut conn, "plainuser", "user");

        create_identity(make_identity(ms_user.uuid, "microsoft", "ms_1"), &mut conn).unwrap();
        create_identity(make_identity(gh_user.uuid, "github", "gh_1"), &mut conn).unwrap();

        let synced = users_with_provider(
            &mut conn,
            "microsoft",
            &[ms_user.uuid, gh_user.uuid, no_identity.uuid],
        )
        .unwrap();
        assert!(
            synced.contains(&ms_user.uuid),
            "microsoft identity included"
        );
        assert!(!synced.contains(&gh_user.uuid), "other provider excluded");
        assert!(!synced.contains(&no_identity.uuid), "no identity excluded");
    }

    #[test]
    fn find_identities_by_provider_user_ids_batches() {
        let mut conn = setup_test_connection();
        let u1 = TestFixtures::create_user(&mut conn, "extid1", "user");
        let u2 = TestFixtures::create_user(&mut conn, "extid2", "user");
        create_identity(make_identity(u1.uuid, "microsoft", "ext-1"), &mut conn).unwrap();
        create_identity(make_identity(u2.uuid, "microsoft", "ext-2"), &mut conn).unwrap();

        let map = find_identities_by_provider_user_ids(
            &mut conn,
            "microsoft",
            &["ext-1", "ext-2", "ext-missing"],
        )
        .unwrap();
        assert_eq!(map.get("ext-1").map(|i| i.user_uuid), Some(u1.uuid));
        assert_eq!(map.get("ext-2").map(|i| i.user_uuid), Some(u2.uuid));
        assert!(!map.contains_key("ext-missing"));
    }

    #[test]
    fn get_user_identities_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "multiid", "user");

        create_identity(make_identity(user.uuid, "github", "gh_a"), &mut conn).unwrap();
        create_identity(make_identity(user.uuid, "google", "g_b"), &mut conn).unwrap();

        let identities = get_user_identities(&user.uuid, &mut conn).unwrap();
        assert!(identities.len() >= 2);
    }

    #[test]
    fn global_and_scoped_identities_coexist() {
        let mut conn = setup_test_connection();
        let global_user = TestFixtures::create_user(&mut conn, "globalid", "user");
        let scoped_user = TestFixtures::create_user(&mut conn, "scopedid", "user");

        // Same (provider_type, external_id): one global (workspace_id NULL), one
        // directory-scoped (workspace 1). The two partial uniques let them coexist.
        create_identity(
            make_identity(global_user.uuid, "ldap", "uid-shared"),
            &mut conn,
        )
        .unwrap();
        diesel::insert_into(user_auth_identities::table)
            .values((
                user_auth_identities::user_uuid.eq(scoped_user.uuid),
                user_auth_identities::provider_type.eq("ldap"),
                user_auth_identities::external_id.eq("uid-shared"),
                user_auth_identities::workspace_id.eq(Some(1)),
            ))
            .execute(&mut conn)
            .expect("a global + a scoped identity with the same external_id must coexist");

        // Each lookup resolves to its own side without crossing the boundary.
        assert_eq!(
            find_user_by_identity("ldap", "uid-shared", &mut conn).unwrap(),
            Some(global_user.uuid)
        );
        assert_eq!(
            find_user_by_scoped_identity(1, "ldap", "uid-shared", &mut conn).unwrap(),
            Some(scoped_user.uuid)
        );
    }

    #[test]
    fn ldap_dn_map_stores_and_lowercases() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "ldapdn", "user");
        diesel::insert_into(user_auth_identities::table)
            .values((
                user_auth_identities::user_uuid.eq(user.uuid),
                user_auth_identities::provider_type.eq("ldap"),
                user_auth_identities::external_id.eq("guid-1"),
                user_auth_identities::workspace_id.eq(Some(1)),
            ))
            .execute(&mut conn)
            .unwrap();

        // Refresh the DN + primary-group SID; the DN map lowercases so
        // case-varying group member DNs still resolve (DNs are case-insensitive).
        let rows = set_ldap_identity_meta(
            &mut conn,
            1,
            "guid-1",
            "CN=Jane Doe,OU=Staff,DC=corp",
            Some("0102abcd"),
        )
        .unwrap();
        assert_eq!(rows, 1);

        let map: std::collections::HashMap<_, _> =
            ldap_dn_map(&mut conn, 1).unwrap().into_iter().collect();
        assert_eq!(map.get("cn=jane doe,ou=staff,dc=corp"), Some(&user.uuid));

        // The primary-group SID is keyed for the group sync to match.
        let pg: std::collections::HashMap<_, _> = ldap_primary_group_members(&mut conn, 1)
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(pg.get("0102abcd"), Some(&user.uuid));

        // A later sync moves the user's OU; the DN refreshes in place.
        set_ldap_identity_meta(&mut conn, 1, "guid-1", "CN=Jane Doe,OU=Eng,DC=corp", None).unwrap();
        let map: std::collections::HashMap<_, _> =
            ldap_dn_map(&mut conn, 1).unwrap().into_iter().collect();
        assert_eq!(map.get("cn=jane doe,ou=eng,dc=corp"), Some(&user.uuid));
        assert!(map.get("cn=jane doe,ou=staff,dc=corp").is_none());
        // Dropping the SID clears it from the primary-group map.
        assert!(ldap_primary_group_members(&mut conn, 1).unwrap().is_empty());
    }

    #[test]
    fn global_identity_uniqueness_still_enforced() {
        let mut conn = setup_test_connection();
        let u1 = TestFixtures::create_user(&mut conn, "dup1", "user");
        let u2 = TestFixtures::create_user(&mut conn, "dup2", "user");

        create_identity(make_identity(u1.uuid, "oidc", "sub-x"), &mut conn).unwrap();
        let dup = create_identity(make_identity(u2.uuid, "oidc", "sub-x"), &mut conn);
        assert!(
            dup.is_err(),
            "a duplicate global identity must violate the partial unique"
        );
    }
}
