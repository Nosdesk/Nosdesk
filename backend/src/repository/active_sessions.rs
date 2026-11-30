use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{ActiveSession, NewActiveSession, ProvenBy};
use crate::schema::active_sessions;

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Delete sessions whose `expires_at` is in the past. Intended to be
/// called on a periodic schedule (see `services::scheduler`) so the
/// `active_sessions` table doesn't accrete dead rows indefinitely.
/// Returns the number of rows removed.
pub fn cleanup_expired(conn: &mut DbConnection) -> Result<usize, diesel::result::Error> {
    diesel::delete(
        active_sessions::table.filter(active_sessions::expires_at.lt(Utc::now().naive_utc())),
    )
    .execute(conn)
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Create a new active session, proven as `proven_by` says and bound to
/// `workspace_id` when it opened that workspace's portal. A vouched session
/// is always bound (the database refuses one that isn't).
pub fn create_session(
    conn: &mut DbConnection,
    new_session: NewActiveSession,
    proven_by: ProvenBy,
    workspace_id: Option<i32>,
) -> Result<ActiveSession, diesel::result::Error> {
    diesel::insert_into(active_sessions::table)
        .values((
            &new_session,
            active_sessions::proven_by.eq(proven_by.as_str()),
            active_sessions::workspace_id.eq(workspace_id),
        ))
        .get_result(conn)
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Create a session and enforce the per-user cap, returning the new session
/// and how many stale ones were evicted to make room.
///
/// Eviction is by `last_active` ascending, so the sessions that go are the ones
/// the user has not touched. The new session is inserted first and carries a
/// fresh `last_active`, so it can never evict itself.
///
/// Insert and prune share one transaction. Two simultaneous logins may both
/// prune; because both order by the same column and keep the same newest N,
/// the second is a no-op rather than a conflict.
///
/// The account's own sessions and a workspace's vouched ones are counted
/// apart: a vouched session against the person's vouched sessions in its
/// workspace, an account session against the account's own. A workspace
/// signing someone in again and again never pushes out the account's own
/// sessions.
pub fn create_session_capped(
    conn: &mut DbConnection,
    new_session: NewActiveSession,
    proven_by: ProvenBy,
    workspace_id: Option<i32>,
) -> Result<(ActiveSession, usize), diesel::result::Error> {
    conn.transaction(|conn| {
        let user_uuid = new_session.user_uuid;
        let session = create_session(conn, new_session, proven_by, workspace_id)?;

        // The sessions this one is counted with.
        let counted = || {
            let mut q = active_sessions::table
                .filter(active_sessions::user_uuid.eq(user_uuid))
                .filter(active_sessions::proven_by.eq(proven_by.as_str()))
                .into_boxed();
            if proven_by == ProvenBy::WorkspaceVouch {
                q = q.filter(active_sessions::workspace_id.is_not_distinct_from(workspace_id));
            }
            q
        };
        // The ids to keep: the newest N by activity. Diesel has no DELETE ...
        // USING a subquery of the same table, so select then delete.
        let keep: Vec<i32> = counted()
            .select(active_sessions::id)
            .order_by(active_sessions::last_active.desc())
            .limit(crate::utils::session_policy::max_sessions_per_user())
            .load(conn)?;
        let evict: Vec<i32> = counted()
            .select(active_sessions::id)
            .filter(active_sessions::id.ne_all(keep))
            .load(conn)?;

        let evicted =
            diesel::delete(active_sessions::table.filter(active_sessions::id.eq_any(evict)))
                .execute(conn)?;

        Ok((session, evicted))
    })
}

/// How long an embedded portal session lasts: the portal token it backs (15
/// minutes), renewed each time the host signs the person in again.
pub const EMBEDDED_SESSION_MINUTES: i64 = 15;

/// Where the portal is embedded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbedHost {
    /// The help widget on a customer's site.
    Widget,
    /// The Microsoft Teams personal tab.
    Teams,
}

impl EmbedHost {
    /// The session's device name (shown in the person's session list).
    pub fn device_name(self) -> &'static str {
        match self {
            EmbedHost::Widget => "Help widget",
            EmbedHost::Teams => "Microsoft Teams",
        }
    }
}

// sync-audit-only: session bookkeeping; an embedded sign-in reuses one short session per person and host
/// The person's session for an embedded portal: their current one, renewed,
/// or a new one. One short session per person and host, outside the per-user
/// cap, so a host that signs people in on every page view doesn't push their
/// other sessions out.
pub fn embedded_session(
    conn: &mut DbConnection,
    host: EmbedHost,
    user_uuid: Uuid,
    workspace_id: i32,
    ip_address: Option<ipnetwork::IpNetwork>,
    user_agent: Option<String>,
) -> Result<ActiveSession, diesel::result::Error> {
    let now = chrono::Utc::now();
    let expires = (now + chrono::Duration::minutes(EMBEDDED_SESSION_MINUTES)).naive_utc();
    let current = active_sessions::table
        .filter(active_sessions::user_uuid.eq(user_uuid))
        .filter(active_sessions::device_name.eq(host.device_name()))
        .filter(active_sessions::workspace_id.eq(workspace_id))
        .filter(active_sessions::proven_by.eq(ProvenBy::WorkspaceVouch.as_str()))
        .filter(active_sessions::expires_at.gt(now))
        .order_by(active_sessions::last_active.desc())
        .first::<ActiveSession>(conn)
        .optional()?;
    if let Some(session) = current {
        return diesel::update(active_sessions::table.find(session.id))
            .set((
                active_sessions::expires_at.eq(expires),
                active_sessions::last_active.eq(now),
            ))
            .get_result(conn);
    }
    // The host's vouch signed the person in: bound to its workspace.
    create_session(
        conn,
        NewActiveSession {
            user_uuid,
            device_name: Some(host.device_name().to_string()),
            ip_address,
            user_agent,
            location: None,
            expires_at: expires,
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        },
        ProvenBy::WorkspaceVouch,
        Some(workspace_id),
    )
}

/// Get all active sessions for a user
pub fn get_user_sessions(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
) -> Result<Vec<ActiveSession>, diesel::result::Error> {
    active_sessions::table
        .filter(active_sessions::user_uuid.eq(user_uuid))
        .filter(active_sessions::expires_at.gt(Utc::now().naive_utc()))
        .order_by(active_sessions::last_active.desc())
        .load::<ActiveSession>(conn)
}

/// Get a session by its stable UUID
pub fn get_session_by_session_id(
    conn: &mut DbConnection,
    sid: &Uuid,
) -> Result<ActiveSession, diesel::result::Error> {
    active_sessions::table
        .filter(active_sessions::session_id.eq(sid))
        .first::<ActiveSession>(conn)
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Revoke a session by its stable UUID (CASCADE deletes linked refresh_tokens)
pub fn revoke_session_by_uuid(
    conn: &mut DbConnection,
    sid: &Uuid,
) -> Result<usize, diesel::result::Error> {
    diesel::delete(active_sessions::table.filter(active_sessions::session_id.eq(sid))).execute(conn)
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Update session activity timestamp and expiry
pub fn update_session_activity(
    conn: &mut DbConnection,
    sid: &Uuid,
    new_expires_at: chrono::NaiveDateTime,
) -> Result<usize, diesel::result::Error> {
    diesel::update(active_sessions::table.filter(active_sessions::session_id.eq(sid)))
        .set((
            active_sessions::last_active.eq(Utc::now().naive_utc()),
            active_sessions::expires_at.eq(new_expires_at),
        ))
        .execute(conn)
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Revoke every session for a user, including the caller's own. Used where the
/// account's credentials just changed out from under all of them (password
/// reset) or the account lost its upstream identity (a removed SSO mapping).
/// To keep the caller signed in, use [`revoke_other_sessions_by_uuid`]. Both
/// also end what could sign the account in again later: see
/// [`end_standing_sign_ins`].
pub fn revoke_all_sessions(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
) -> Result<usize, diesel::result::Error> {
    conn.transaction(|conn| {
        let revoked =
            diesel::delete(active_sessions::table.filter(active_sessions::user_uuid.eq(user_uuid)))
                .execute(conn)?;
        end_standing_sign_ins(conn, user_uuid)?;
        Ok(revoked)
    })
}

/// Stop every way to sign `user_uuid` in that outlives a session: raise their
/// credential epoch, so a "View request" or approval link issued before now
/// is refused, and spend their unused portal sign-in links and codes.
fn end_standing_sign_ins(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
) -> Result<(), diesel::result::Error> {
    crate::repository::credential_epochs::raise(conn, user_uuid)?;
    for unused in [
        crate::utils::reset_tokens::TokenType::PortalMagicLink,
        crate::utils::reset_tokens::TokenType::PortalHandoff,
    ] {
        crate::repository::reset_tokens::invalidate_tokens_by_type(
            conn,
            *user_uuid,
            unused.as_str(),
        )?;
    }
    Ok(())
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Revoke all sessions for a user except the one with the given UUID
pub fn revoke_other_sessions_by_uuid(
    conn: &mut DbConnection,
    user_uuid: &Uuid,
    current_session_uuid: &Uuid,
) -> Result<usize, diesel::result::Error> {
    conn.transaction(|conn| {
        let revoked = diesel::delete(
            active_sessions::table
                .filter(active_sessions::user_uuid.eq(user_uuid))
                .filter(active_sessions::session_id.ne(current_session_uuid)),
        )
        .execute(conn)?;
        end_standing_sign_ins(conn, user_uuid)?;
        Ok(revoked)
    })
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Limit session `sid` to one ticket: a portal session opened from that
/// ticket's link.
pub fn limit_to_ticket(
    conn: &mut DbConnection,
    sid: &Uuid,
    ticket_id: i32,
) -> Result<usize, diesel::result::Error> {
    diesel::update(active_sessions::table.filter(active_sessions::session_id.eq(sid)))
        .set(active_sessions::scope_ticket_id.eq(Some(ticket_id)))
        .execute(conn)
}

/// How session `sid` was proven and the workspace it is bound to.
/// `NotFound` when there is no such session.
pub fn proof_of(
    conn: &mut DbConnection,
    sid: &Uuid,
) -> Result<(ProvenBy, Option<i32>), diesel::result::Error> {
    active_sessions::table
        .filter(active_sessions::session_id.eq(sid))
        .select((active_sessions::proven_by, active_sessions::workspace_id))
        .first::<(String, Option<i32>)>(conn)
        .map(|(proven_by, ws)| (ProvenBy::from_db(&proven_by), ws))
}

/// The workspace session `sid` is bound to, if any. `NotFound` when there is
/// no such session.
pub fn bound_workspace(
    conn: &mut DbConnection,
    sid: &Uuid,
) -> Result<Option<i32>, diesel::result::Error> {
    active_sessions::table
        .filter(active_sessions::session_id.eq(sid))
        .select(active_sessions::workspace_id)
        .first(conn)
}

/// The ticket session `sid` is limited to, if any. `NotFound` when there is
/// no such session.
pub fn ticket_scope(
    conn: &mut DbConnection,
    sid: &Uuid,
) -> Result<Option<i32>, diesel::result::Error> {
    active_sessions::table
        .filter(active_sessions::session_id.eq(sid))
        .select(active_sessions::scope_ticket_id)
        .first(conn)
}

// sync-audit-only: Sessions / auth tokens (covered by security_events)
/// Record that session `sid` of `user_uuid` proved who is using it at `at`,
/// and when `id_token` is given, keep it as the session's provider id_token
/// (a fresh provider sign-in starts a new provider session). Never moves the
/// time backwards. Returns the rows changed: 0 when the session is gone, is
/// someone else's, or already holds a later confirmation.
pub fn record_confirmation(
    conn: &mut DbConnection,
    sid: &Uuid,
    user_uuid: &Uuid,
    at: chrono::NaiveDateTime,
    id_token: Option<&str>,
) -> Result<usize, diesel::result::Error> {
    let target = active_sessions::table
        .filter(active_sessions::session_id.eq(sid))
        .filter(active_sessions::user_uuid.eq(user_uuid))
        .filter(active_sessions::expires_at.gt(Utc::now().naive_utc()))
        .filter(
            active_sessions::confirmed_at
                .is_null()
                .or(active_sessions::confirmed_at.lt(at)),
        );
    match id_token {
        Some(token) => diesel::update(target)
            .set((
                active_sessions::confirmed_at.eq(at),
                active_sessions::oidc_id_token.eq(token),
            ))
            .execute(conn),
        None => diesel::update(target)
            .set(active_sessions::confirmed_at.eq(at))
            .execute(conn),
    }
}

/// When live session `sid` of `user_uuid` last proved who is using it.
/// `Ok(None)` when it never has, or the session is gone or someone else's.
pub fn confirmed_at(
    conn: &mut DbConnection,
    sid: &Uuid,
    user_uuid: &Uuid,
) -> Result<Option<chrono::NaiveDateTime>, diesel::result::Error> {
    active_sessions::table
        .filter(active_sessions::session_id.eq(sid))
        .filter(active_sessions::user_uuid.eq(user_uuid))
        .filter(active_sessions::expires_at.gt(Utc::now().naive_utc()))
        .select(active_sessions::confirmed_at)
        .first::<Option<chrono::NaiveDateTime>>(conn)
        .optional()
        .map(Option::flatten)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};
    use chrono::Utc;

    fn make_session(user_uuid: Uuid) -> NewActiveSession {
        NewActiveSession {
            user_uuid,
            device_name: None,
            ip_address: None,
            user_agent: Some("test-agent".to_string()),
            location: None,
            expires_at: (Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        }
    }

    #[test]
    fn create_and_get_session() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "sessuser", "user");

        let session =
            create_session(&mut conn, make_session(user.uuid), ProvenBy::Account, None).unwrap();
        let fetched = get_session_by_session_id(&mut conn, &session.session_id).unwrap();
        assert_eq!(fetched.id, session.id);
    }

    #[test]
    fn revoke_session_by_uuid_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "revokuuid", "user");

        let session =
            create_session(&mut conn, make_session(user.uuid), ProvenBy::Account, None).unwrap();
        let rows = revoke_session_by_uuid(&mut conn, &session.session_id).unwrap();
        assert_eq!(rows, 1);
        assert!(get_session_by_session_id(&mut conn, &session.session_id).is_err());
    }

    #[test]
    fn get_user_sessions_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "multiuser", "user");

        create_session(&mut conn, make_session(user.uuid), ProvenBy::Account, None).unwrap();
        create_session(&mut conn, make_session(user.uuid), ProvenBy::Account, None).unwrap();

        let sessions = get_user_sessions(&mut conn, &user.uuid).unwrap();
        assert!(sessions.len() >= 2);
    }

    #[test]
    fn update_session_activity_test() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "actuser", "user");

        let session =
            create_session(&mut conn, make_session(user.uuid), ProvenBy::Account, None).unwrap();
        let new_expires = (Utc::now() + chrono::Duration::days(7)).naive_utc();
        let rows = update_session_activity(&mut conn, &session.session_id, new_expires).unwrap();
        assert_eq!(rows, 1);
    }

    #[test]
    fn capped_create_evicts_the_least_recently_active() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "cappeduser", "user");
        let cap = crate::utils::session_policy::max_sessions_per_user() as usize;

        // Fill to the cap, giving each a distinct last_active so "stalest" is
        // unambiguous. The first one created is the one that should go.
        let mut created = Vec::new();
        for i in 0..cap {
            let session =
                create_session(&mut conn, make_session(user.uuid), ProvenBy::Account, None)
                    .unwrap();
            let backdated = (Utc::now() - chrono::Duration::minutes((cap - i) as i64)).naive_utc();
            diesel::update(active_sessions::table.find(session.id))
                .set(active_sessions::last_active.eq(backdated))
                .execute(&mut conn)
                .unwrap();
            created.push(session);
        }

        let (newest, evicted) =
            create_session_capped(&mut conn, make_session(user.uuid), ProvenBy::Account, None)
                .unwrap();

        assert_eq!(evicted, 1, "one over the cap should evict exactly one");
        let remaining = get_user_sessions(&mut conn, &user.uuid).unwrap();
        assert_eq!(remaining.len(), cap);
        // The stalest is gone and the new one survived.
        assert!(get_session_by_session_id(&mut conn, &created[0].session_id).is_err());
        assert!(get_session_by_session_id(&mut conn, &newest.session_id).is_ok());
    }

    #[test]
    fn capped_create_is_a_plain_insert_below_the_cap() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "undercapuser", "user");

        let (first, evicted) =
            create_session_capped(&mut conn, make_session(user.uuid), ProvenBy::Account, None)
                .unwrap();
        assert_eq!(evicted, 0);
        assert!(get_session_by_session_id(&mut conn, &first.session_id).is_ok());
    }

    #[test]
    fn cap_is_per_user() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "capmine", "user");
        let other = TestFixtures::create_user(&mut conn, "captheirs", "user");
        let cap = crate::utils::session_policy::max_sessions_per_user() as usize;

        let theirs =
            create_session(&mut conn, make_session(other.uuid), ProvenBy::Account, None).unwrap();
        for _ in 0..=cap {
            create_session_capped(&mut conn, make_session(user.uuid), ProvenBy::Account, None)
                .unwrap();
        }

        // Filling one user's quota must not touch anyone else's sessions.
        assert!(get_session_by_session_id(&mut conn, &theirs.session_id).is_ok());
    }
}

#[cfg(test)]
mod proof_cap_tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    fn session(user_uuid: Uuid) -> NewActiveSession {
        NewActiveSession {
            user_uuid,
            device_name: None,
            ip_address: None,
            user_agent: None,
            location: None,
            expires_at: (Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        }
    }

    /// A workspace's vouched sign-ins and the account's own are capped
    /// apart: neither pushes the other out (design 3.6).
    #[test]
    fn vouched_and_account_sessions_never_evict_each_other() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "proof_cap", "user");
        let cap = crate::utils::session_policy::max_sessions_per_user() as usize;
        let (own, _) =
            create_session_capped(&mut conn, session(user.uuid), ProvenBy::Account, None).unwrap();
        for _ in 0..cap + 2 {
            create_session_capped(
                &mut conn,
                session(user.uuid),
                ProvenBy::WorkspaceVouch,
                Some(1),
            )
            .unwrap();
        }
        assert!(get_session_by_session_id(&mut conn, &own.session_id).is_ok());
        let vouched = get_user_sessions(&mut conn, &user.uuid)
            .unwrap()
            .into_iter()
            .filter(|s| s.proven_by == ProvenBy::WorkspaceVouch.as_str())
            .count();
        assert_eq!(vouched, cap);
        let (_, evicted) =
            create_session_capped(&mut conn, session(user.uuid), ProvenBy::Account, None).unwrap();
        assert_eq!(
            evicted, 0,
            "the account's sign-in evicts none of the vouched"
        );
    }
}

#[cfg(test)]
mod widget_session_tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    #[test]
    fn repeat_embedded_sign_ins_reuse_one_short_session_per_host() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "widget_sessions", "user");
        let first =
            embedded_session(&mut conn, EmbedHost::Widget, user.uuid, 1, None, None).unwrap();
        let again =
            embedded_session(&mut conn, EmbedHost::Widget, user.uuid, 1, None, None).unwrap();
        assert_eq!(first.session_id, again.session_id);
        let rows = get_user_sessions(&mut conn, &user.uuid).unwrap();
        assert_eq!(rows.len(), 1);
        let left = again.expires_at - chrono::Utc::now().naive_utc();
        assert!(
            left <= chrono::Duration::minutes(EMBEDDED_SESSION_MINUTES),
            "short-lived"
        );
        let teams =
            embedded_session(&mut conn, EmbedHost::Teams, user.uuid, 1, None, None).unwrap();
        assert_ne!(teams.session_id, first.session_id, "one per host");
        assert_eq!(teams.device_name.as_deref(), Some("Microsoft Teams"));
    }
}
