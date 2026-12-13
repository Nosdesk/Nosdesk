//! A workspace's people, and identity resolution scoped to them.
//!
//! `users` carries no row-level security, deliberately: one account can hold
//! memberships in several workspaces, so the table is global and RLS has no
//! workspace column to key on. The consequence is that a uuid-keyed read of
//! `users` is unscoped. Pinning the request's workspace does not help, because
//! the pin constrains the RLS-bearing tables joined alongside it (the role
//! lookup), not the identity row itself. Any authenticated member could
//! therefore read any user in the deployment by uuid, primary email included.
//!
//! The scope has to come from the workspace's own records. A user is one of a
//! workspace's people when that workspace names them:
//!
//! - in a membership, current or former (`workspace_members`);
//! - in a profile kept for them there, such as a directory-synced contact
//!   (`user_profiles`);
//! - on one of its tickets: requester, assignee, creator, closer, watcher, or
//!   author of a comment;
//! - on its documentation: a page's creator, last editor or verifier, or a
//!   revision's author;
//! - on its assets: a device's user or manager, or a loan's borrower.
//!
//! Members cover staff and most requesters, and everyone who has left since a
//! membership row began to outlive the membership. The other sources hold the
//! rest: people whose account began somewhere else (a sender whose address
//! already had an account, from before such senders were seated where they
//! write, or who holds no seat anywhere else; a directory-synced employee with
//! no membership row), and people removed before then, whose row is gone but
//! whose work still names them. A membership row means membership and nothing
//! else, so none is made up for them. `PEOPLE_SOURCES` is the one definition. The sync
//! bootstrap, the read-side sync filter, the people lists and the lookups
//! below all use it, so they cannot disagree about who is in a workspace.
//!
//! Not every viewer may know of every one of them. Staff do. Anyone else
//! (a requester) may know of themselves, the workspace's staff, and the
//! people the records they can see name: their tickets' requesters,
//! assignees, watchers and public commenters, among others. [`roster`] is
//! that one definition (`SEEN_SOURCES`, a subset of `PEOPLE_SOURCES`). The
//! sync bootstrap, delta and live stream, the people routes and the mention
//! names a requester reads all go through it, so a requester's client never
//! holds the name of another requester none of their records name.
//!
//! The workspace export (`services::workspace_export`) collects its users
//! differently on purpose: every user any exported row names through a user
//! foreign key (about a hundred columns, found by introspection), because an
//! import must satisfy each of those keys. That set contains this one. It is
//! too broad to compute on every request, and most of it (notification
//! recipients, token owners, saved-view authors) is never shown as a person.
//!
//! **Membership status is deliberately ignored here.** These functions resolve
//! *who someone is*, not *what they may do*: a former colleague still has to
//! render as a name on the tickets and comments they left behind. Everything
//! that decides authority reads `workspace_members` with `removed_at IS NULL`
//! instead; see `workspace_members_active_filter_lint`.

use std::collections::HashSet;

use diesel::prelude::*;
use diesel::sql_types::Bool;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::User;
use crate::repository::ticket_visibility::{self, VisibilityContext};
use crate::schema::users;

/// Where a workspace's own records name a person: `(table, user column)`, each
/// table carrying `workspace_id`. The one definition of a workspace's people;
/// [`listed_people`] and [`is_person_sql`] render it, so a list and a lookup
/// can't disagree. Each pair has a `(workspace_id, column)` index (the
/// `people_indexes` migration, or a primary key), so a list reads only the
/// workspace's own index entries and a lookup is one probe per source.
///
/// Membership comes first and covers almost everyone. The rest name people
/// the workspace's records show by name (see the module docs).
// members-any-status: a former member is still one of the workspace's people;
// the tickets and comments they left behind must keep rendering their name.
const PEOPLE_SOURCES: [(&str, &str); 15] = [
    ("workspace_members", "user_uuid"),
    ("user_profiles", "user_uuid"),
    ("tickets", "requester_uuid"),
    ("tickets", "assignee_uuid"),
    ("tickets", "created_by"),
    ("tickets", "closed_by"),
    ("ticket_watchers", "user_uuid"),
    ("comments", "user_uuid"),
    ("documentation_pages", "created_by"),
    ("documentation_pages", "last_edited_by"),
    ("documentation_pages", "verified_by"),
    ("documentation_revisions", "created_by"),
    ("assets", "primary_user_uuid"),
    ("assets", "managed_by_user_uuid"),
    ("asset_loans", "borrower_user_uuid"),
];

/// A filter on `users` keeping the workspace's people, as one subquery the
/// planner runs once per query: for a list (the people pages, the pickers,
/// the bootstrap roster), not a per-row check. `workspace_id` is an `i32`, so
/// interpolating it is injection-safe.
pub fn listed_people(workspace_id: i32) -> diesel::expression::SqlLiteral<Bool> {
    let union = PEOPLE_SOURCES
        .iter()
        .map(|(table, column)| {
            format!(
                "SELECT {table}.{column} FROM {table} \
                 WHERE {table}.workspace_id = {workspace_id} AND {table}.{column} IS NOT NULL"
            )
        })
        .collect::<Vec<_>>()
        .join(" UNION ");
    diesel::dsl::sql::<Bool>(&format!("users.uuid IN ({union})"))
}

/// Whether the user `uuid_expr` (a SQL expression, such as `users.uuid`) is
/// one of the workspace's people, as one probe per source rather than a scan
/// of the workspace. For checking a few known users.
fn is_person_sql(workspace_id: i32, uuid_expr: &str) -> String {
    person_probes_sql(&workspace_id.to_string(), uuid_expr)
}

/// [`is_person_sql`] with the workspace as a SQL expression too (such as
/// `workspaces.id`). Both expressions come from code, never from input.
fn person_probes_sql(workspace_expr: &str, uuid_expr: &str) -> String {
    let probes = PEOPLE_SOURCES
        .iter()
        .map(|(table, column)| {
            format!(
                "EXISTS (SELECT 1 FROM {table} \
                 WHERE {table}.workspace_id = {workspace_expr} AND {table}.{column} = {uuid_expr})"
            )
        })
        .collect::<Vec<_>>()
        .join(" OR ");
    format!("({probes})")
}

/// Every one of the workspace's people (see the module docs).
pub fn people(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<HashSet<Uuid>> {
    Ok(users::table
        .filter(listed_people(workspace_id))
        .select(users::uuid)
        .load::<Uuid>(conn)?
        .into_iter()
        .collect())
}

/// Where the records a viewer who isn't staff can see name a person:
/// `(table, user column, condition)`. Each pair is one of [`PEOPLE_SOURCES`],
/// so whoever a viewer may see is one of the workspace's people (the
/// `seen_sources_are_people_sources` test holds them to it). The conditions
/// read the parameters [`seen_sql`] binds: `$1` the workspace, `$2` the
/// viewer, `$3` the tickets they can see.
///
/// - The workspace's staff: active members at agent tier and up, who answer
///   every request.
/// - On the tickets they can see: the requester, assignee, creator and
///   closer, the watchers, and the authors of public comments. Internal notes
///   are not theirs to read, so their authors don't count.
/// - Documentation authors. Only staff write documentation, so these are
///   staff, or were.
///
/// An asset's user, manager or borrower is not among them: a workspace that
/// shows requesters its assets shows the devices, not who holds them. The
/// asset routes name such a person only when this roster already holds them.
/// A requester receives only their own loans.
// members-any-status: not a read; `seen_sql` renders the staff row with removed_at IS NULL.
const SEEN_SOURCES: [(&str, &str, &str); 11] = [
    (
        "workspace_members",
        "user_uuid",
        "workspace_members.removed_at IS NULL AND workspace_members.role IN ('agent', 'admin', 'owner')",
    ),
    ("tickets", "requester_uuid", "tickets.id = ANY($3)"),
    ("tickets", "assignee_uuid", "tickets.id = ANY($3)"),
    ("tickets", "created_by", "tickets.id = ANY($3)"),
    ("tickets", "closed_by", "tickets.id = ANY($3)"),
    ("ticket_watchers", "user_uuid", "ticket_watchers.ticket_id = ANY($3)"),
    (
        "comments",
        "user_uuid",
        "comments.ticket_id = ANY($3) AND NOT comments.is_internal",
    ),
    ("documentation_pages", "created_by", "TRUE"),
    ("documentation_pages", "last_edited_by", "TRUE"),
    ("documentation_pages", "verified_by", "TRUE"),
    ("documentation_revisions", "created_by", "TRUE"),
];

/// Which of a workspace's people a viewer may know of: their name and avatar
/// in the sync pool, the people lists and the pickers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Roster {
    /// Staff: every one of the workspace's people.
    Everyone,
    /// Anyone else: themselves, the workspace's staff, and the people the
    /// records they can see name ([`SEEN_SOURCES`]).
    Only(HashSet<Uuid>),
}

impl Roster {
    /// Whether `person` is someone this viewer may know of. For
    /// [`Roster::Everyone`], anyone the caller already holds as one of the
    /// workspace's people.
    pub fn admits(&self, person: &Uuid) -> bool {
        match self {
            Self::Everyone => true,
            Self::Only(seen) => seen.contains(person),
        }
    }
}

/// `SEEN_SOURCES` as SQL: with no `candidates_param`, a list of every person
/// the viewer may see (one union, read once per request); with one, the
/// candidates in that `uuid[]` parameter the viewer may see, as one indexed
/// probe per source.
fn seen_sql(candidates_param: Option<&str>) -> String {
    match candidates_param {
        None => {
            let union = SEEN_SOURCES
                .iter()
                .map(|(table, column, condition)| {
                    format!(
                        "SELECT {table}.{column} FROM {table} \
                         WHERE {table}.workspace_id = $1 AND ({condition})"
                    )
                })
                .collect::<Vec<_>>()
                .join(" UNION ");
            format!(
                "SELECT DISTINCT seen.uuid FROM (SELECT $2::uuid AS uuid UNION {union}) seen(uuid) \
                 WHERE seen.uuid IS NOT NULL"
            )
        }
        Some(param) => {
            let probes = SEEN_SOURCES
                .iter()
                .map(|(table, column, condition)| {
                    format!(
                        "EXISTS (SELECT 1 FROM {table} WHERE {table}.workspace_id = $1 \
                         AND {table}.{column} = candidate.uuid AND ({condition}))"
                    )
                })
                .collect::<Vec<_>>()
                .join(" OR ");
            format!(
                "SELECT DISTINCT candidate.uuid FROM unnest({param}::uuid[]) candidate(uuid) \
                 WHERE candidate.uuid = $2 OR {probes}"
            )
        }
    }
}

#[derive(QueryableByName)]
struct SeenRow {
    #[diesel(sql_type = diesel::sql_types::Uuid)]
    uuid: Uuid,
}

/// The people a viewer who isn't staff may see, or those of `candidates`.
/// Two reads, whatever the workspace's size: the tickets they can see
/// (`ticket_visibility::visible_tickets_query`, so a shared domain, a link's
/// scope and a ticket awaiting confirmation all count as they do for the
/// tickets themselves), and the people.
fn seen_by(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: &VisibilityContext,
    candidates: Option<&[Uuid]>,
) -> QueryResult<HashSet<Uuid>> {
    use diesel::sql_types::{Array, Integer, Uuid as SqlUuid};
    let tickets: Vec<i32> = ticket_visibility::visible_tickets_query(viewer)
        .select(crate::schema::tickets::id)
        .load(conn)?;
    let rows: Vec<SeenRow> = match candidates {
        None => diesel::sql_query(seen_sql(None))
            .bind::<Integer, _>(workspace_id)
            .bind::<SqlUuid, _>(viewer.user_uuid)
            .bind::<Array<Integer>, _>(&tickets)
            .load(conn)?,
        Some(candidates) => diesel::sql_query(seen_sql(Some("$4")))
            .bind::<Integer, _>(workspace_id)
            .bind::<SqlUuid, _>(viewer.user_uuid)
            .bind::<Array<Integer>, _>(&tickets)
            .bind::<Array<SqlUuid>, _>(candidates)
            .load(conn)?,
    };
    Ok(rows.into_iter().map(|r| r.uuid).collect())
}

/// Which of the workspace's people `viewer` may know of: everyone for staff,
/// else themselves, the staff, and whoever the records they can see name
/// (see [`SEEN_SOURCES`]). The one definition the sync bootstrap, delta and
/// live stream, the people routes and the mention names read, so none of
/// them can show a requester someone another doesn't.
///
/// A requester learns of someone when a record they can see starts naming
/// them (a watcher added to their ticket): the client asks for the new key
/// (`/users/batch`), and this answers from the records as they are now. It
/// doesn't take anyone back: a client keeps a person until its next
/// snapshot.
pub fn roster(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: &VisibilityContext,
) -> QueryResult<Roster> {
    if viewer.sees_all() {
        return Ok(Roster::Everyone);
    }
    Ok(Roster::Only(seen_by(conn, workspace_id, viewer, None)?))
}

/// The workspace's people `viewer` may know of ([`roster`]), as a set: all of
/// [`people`] for staff.
pub fn visible_people(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: &VisibilityContext,
) -> QueryResult<HashSet<Uuid>> {
    match roster(conn, workspace_id, viewer)? {
        Roster::Everyone => people(conn, workspace_id),
        Roster::Only(seen) => Ok(seen),
    }
}

/// Those of `candidates` who are the workspace's people `viewer` may know of
/// ([`roster`]): [`people_among`] for staff, an indexed probe per candidate
/// for anyone else.
pub fn visible_people_among(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: &VisibilityContext,
    candidates: &[Uuid],
) -> QueryResult<HashSet<Uuid>> {
    if candidates.is_empty() {
        return Ok(HashSet::new());
    }
    if viewer.sees_all() {
        return people_among(conn, workspace_id, candidates);
    }
    seen_by(conn, workspace_id, viewer, Some(candidates))
}

/// [`roster`] in the workspace the connection is pinned to. With nothing
/// pinned, a viewer who isn't staff knows of no one but themselves.
pub fn roster_here(conn: &mut DbConnection, viewer: &VisibilityContext) -> QueryResult<Roster> {
    if viewer.sees_all() {
        return Ok(Roster::Everyone);
    }
    match crate::sync::session::current_workspace_id(conn)? {
        Some(workspace_id) => roster(conn, workspace_id, viewer),
        None => Ok(Roster::Only([viewer.user_uuid].into_iter().collect())),
    }
}

/// [`list_people`], of the people `viewer` may know of.
pub fn list_visible_people(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: &VisibilityContext,
) -> QueryResult<Vec<User>> {
    match roster(conn, workspace_id, viewer)? {
        Roster::Everyone => list_people(conn, workspace_id),
        Roster::Only(seen) => {
            let seen: Vec<Uuid> = seen.into_iter().collect();
            users::table
                .filter(listed_people(workspace_id))
                .filter(users::uuid.eq_any(seen))
                .filter(users::erased_at.is_null())
                .order((users::name.asc(), users::uuid.asc()))
                .load::<User>(conn)
        }
    }
}

/// [`find_members`], of the people `viewer` may know of. Someone they may
/// not is absent, as a stranger is.
pub fn find_visible(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: &VisibilityContext,
    user_uuids: &[Uuid],
) -> QueryResult<Vec<User>> {
    if viewer.sees_all() {
        return find_members(conn, workspace_id, user_uuids);
    }
    let known: Vec<Uuid> = visible_people_among(conn, workspace_id, viewer, user_uuids)?
        .into_iter()
        .collect();
    if known.is_empty() {
        return Ok(Vec::new());
    }
    users::table
        .filter(users::uuid.eq_any(known))
        .load::<User>(conn)
}

/// Those of `candidates` who are the workspace's people. Probes each source
/// by its index, so this stays cheap however large the workspace is.
pub fn people_among(
    conn: &mut DbConnection,
    workspace_id: i32,
    candidates: &[Uuid],
) -> QueryResult<HashSet<Uuid>> {
    if candidates.is_empty() {
        return Ok(HashSet::new());
    }
    Ok(users::table
        .filter(users::uuid.eq_any(candidates))
        .filter(diesel::dsl::sql::<Bool>(&is_person_sql(
            workspace_id,
            "users.uuid",
        )))
        .select(users::uuid)
        .load::<Uuid>(conn)?
        .into_iter()
        .collect())
}

/// The workspace's people as user rows, by name. An erased person is not
/// listed; their tombstone still resolves by uuid.
pub fn list_people(conn: &mut DbConnection, workspace_id: i32) -> QueryResult<Vec<User>> {
    users::table
        .filter(listed_people(workspace_id))
        .filter(users::erased_at.is_null())
        .order((users::name.asc(), users::uuid.asc()))
        .load::<User>(conn)
}

/// The identity of one user, if they are one of this workspace's people.
/// `Ok(None)` for a stranger, so a caller cannot tell "no such user" from
/// "not someone you can see".
pub fn find_member(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuid: Uuid,
) -> QueryResult<Option<User>> {
    if !people_among(conn, workspace_id, &[user_uuid])?.contains(&user_uuid) {
        return Ok(None);
    }
    users::table.find(user_uuid).first::<User>(conn).optional()
}

/// Whether `user_uuid` is one of the workspace's people.
pub fn is_person(conn: &mut DbConnection, workspace_id: i32, user_uuid: Uuid) -> QueryResult<bool> {
    Ok(people_among(conn, workspace_id, &[user_uuid])?.contains(&user_uuid))
}

/// [`is_person`] in the workspace the connection is pinned to; `false` when
/// nothing is pinned. For a write that names someone the workspace must
/// already know (an asset's user or manager, a borrower, a contact).
pub fn is_person_here(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<bool> {
    match crate::sync::session::current_workspace_id(conn)? {
        Some(workspace_id) => is_person(conn, workspace_id, user_uuid),
        None => Ok(false),
    }
}

/// Whether `user_uuid` holds an active seat in the workspace the connection
/// is pinned to; `false` when nothing is pinned. For a write that gives
/// someone standing here now (a group, an API token), where a former member
/// or a contact the workspace only knows of won't do.
pub fn is_active_member_here(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<bool> {
    match crate::sync::session::current_workspace_id(conn)? {
        Some(workspace_id) => {
            Ok(crate::repository::workspaces::membership(conn, workspace_id, user_uuid)?.is_some())
        }
        None => Ok(false),
    }
}

/// The one of the pinned workspace's people whose account is named exactly
/// `name`, the first by uuid when several share it; `None` when nothing is
/// pinned. Nobody outside the workspace is found, so a name says nothing
/// about accounts elsewhere.
pub fn find_person_by_name_here(conn: &mut DbConnection, name: &str) -> QueryResult<Option<User>> {
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Ok(None);
    };
    users::table
        .filter(users::name.eq(name))
        .filter(listed_people(workspace_id))
        .order(users::uuid.asc())
        .first::<User>(conn)
        .optional()
}

/// [`find_member`] for many uuids at once. Strangers are absent from the
/// result rather than reported, matching the singular form: a batch lookup
/// must not become an oracle for which uuids exist in other workspaces.
pub fn find_members(
    conn: &mut DbConnection,
    workspace_id: i32,
    user_uuids: &[Uuid],
) -> QueryResult<Vec<User>> {
    let known: Vec<Uuid> = people_among(conn, workspace_id, user_uuids)?
        .into_iter()
        .collect();
    if known.is_empty() {
        return Ok(Vec::new());
    }
    users::table
        .filter(users::uuid.eq_any(known))
        .load::<User>(conn)
}

#[derive(QueryableByName)]
struct WorkspaceIdRow {
    #[diesel(sql_type = diesel::sql_types::Integer)]
    id: i32,
}

// sync-audit-only: read-only lookup
/// Every workspace `user_uuid` is one of the people of, whatever workspace the
/// connection is pinned to: the workspaces whose sync pools hold the person's
/// row, former members included, so a change to it is sent to each of them.
/// One probe per source per workspace, each on its `(workspace_id, column)`
/// index.
///
/// Reads through the bypass role inside a savepoint that is then rolled back,
/// as `workspaces::workspace_ids_of_user` does, so the caller's transaction
/// carries on with its own role, actor and pin.
pub fn workspaces_of_person(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<Vec<i32>> {
    let sql = format!(
        "SELECT workspaces.id FROM workspaces WHERE {} ORDER BY workspaces.id",
        person_probes_sql("workspaces.id", "$1")
    );
    let mut ids = None;
    let outcome = conn.transaction::<(), diesel::result::Error, _>(|conn| {
        let actor = crate::sync::actor::ActorContext::system("repository:workspaces_of_person");
        // cross-tenant: which workspaces name a person, for a change to their user row, which every one of those workspaces' pools holds; ids only, and rolled back with the savepoint.
        let read = crate::sync::session::with_actor_bypass_context(conn, &actor, |conn| {
            diesel::sql_query(&sql)
                .bind::<diesel::sql_types::Uuid, _>(user_uuid)
                .load::<WorkspaceIdRow>(conn)
        })?;
        ids = Some(read.into_iter().map(|r| r.id).collect());
        Err(diesel::result::Error::RollbackTransaction)
    });
    match (ids, outcome) {
        (Some(ids), _) => Ok(ids),
        (None, Err(e)) => Err(e),
        (None, Ok(())) => Err(diesel::result::Error::NotFound),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever a viewer may see is one of the workspace's people: every
    /// source of [`SEEN_SOURCES`] is one of [`PEOPLE_SOURCES`].
    #[test]
    fn seen_sources_are_people_sources() {
        for (table, column, _) in SEEN_SOURCES {
            assert!(
                PEOPLE_SOURCES.contains(&(table, column)),
                "{table}.{column} names a person but isn't one of PEOPLE_SOURCES"
            );
        }
    }

    /// A requester in the portal, sharing by domain, may know of the people
    /// on the colleague's ticket they can read, and no one on a ticket they
    /// can't. Mentions name only those.
    #[test]
    fn a_shared_domain_shows_the_people_on_the_tickets_it_shares() {
        use crate::repository::addresses::{raise_trust, Trust};
        use crate::test_helpers::{setup_test_connection, TestFixtures};
        let mut conn = setup_test_connection();
        let person = |conn: &mut DbConnection, name: &str, role: &str, email: &str| {
            let u = TestFixtures::create_user(conn, name, role);
            TestFixtures::create_user_email(conn, u.uuid, email, true);
            raise_trust(conn, 1, email, Trust::Vouched).expect("vouch");
            u
        };
        let alice = person(&mut conn, "roster_alice", "user", "alice@acme.test");
        let bob = person(&mut conn, "roster_bob", "user", "bob@acme.test");
        let dave = person(&mut conn, "roster_dave", "user", "dave@other.test");
        let agent = person(&mut conn, "roster_agent", "technician", "agent@desk.test");
        let replier = person(&mut conn, "roster_replier", "user", "replier@else.test");
        let noter = person(&mut conn, "roster_noter", "user", "noter@else.test");
        let daves_replier = person(&mut conn, "roster_dr", "user", "dr@else.test");

        let bobs = TestFixtures::create_ticket(&mut conn, "Bob's", Some(bob.uuid), None);
        TestFixtures::create_comment(&mut conn, bobs.id, replier.uuid, "Same here");
        diesel::insert_into(crate::schema::comments::table)
            .values(&crate::models::NewComment {
                content: "Internal".to_string(),
                ticket_id: bobs.id,
                user_uuid: noter.uuid,
                is_internal: true,
                ..Default::default()
            })
            .execute(&mut conn)
            .expect("internal note");
        let daves = TestFixtures::create_ticket(&mut conn, "Dave's", Some(dave.uuid), None);
        TestFixtures::create_comment(&mut conn, daves.id, daves_replier.uuid, "Me too");

        let shared = VisibilityContext::portal_sharing(alice.uuid, false);
        let Roster::Only(seen) = roster(&mut conn, 1, &shared).expect("roster") else {
            panic!("a requester's roster is limited");
        };
        for (who, why) in [
            (alice.uuid, "themselves"),
            (agent.uuid, "the staff"),
            (bob.uuid, "the requester of a shared ticket"),
            (replier.uuid, "a public reply on a shared ticket"),
        ] {
            assert!(seen.contains(&who), "{why}");
        }
        for (who, why) in [
            (dave.uuid, "another domain's requester"),
            (daves_replier.uuid, "a reply on a ticket they can't see"),
            (noter.uuid, "an internal note's author"),
        ] {
            assert!(!seen.contains(&who), "{why}");
        }
        assert!(
            seen.is_subset(&people(&mut conn, 1).expect("people")),
            "whoever a viewer may see is one of the workspace's people"
        );

        // Without sharing, the colleague's ticket and its people are out.
        let own = VisibilityContext::requester_only(alice.uuid);
        let among = visible_people_among(&mut conn, 1, &own, &[bob.uuid, agent.uuid, dave.uuid])
            .expect("among");
        assert_eq!(among, [agent.uuid].into_iter().collect());

        // Staff know of everyone.
        let staff = VisibilityContext::new(
            agent.uuid,
            crate::models::PlatformRole::User,
            Some(crate::models::WorkspaceRole::Agent),
        );
        assert_eq!(
            roster(&mut conn, 1, &staff).expect("roster"),
            Roster::Everyone
        );
        let among =
            visible_people_among(&mut conn, 1, &staff, &[bob.uuid, dave.uuid]).expect("among");
        assert_eq!(among, [bob.uuid, dave.uuid].into_iter().collect());

        // A mention reads a name only for someone the reader may know of.
        let names =
            crate::repository::users::display_names_for(&mut conn, &shared, &[bob.uuid, dave.uuid])
                .expect("names");
        assert_eq!(names[&bob.uuid], "roster_bob");
        assert_eq!(names[&dave.uuid], "Someone");
        let names =
            crate::repository::users::display_names(&mut conn, &[dave.uuid]).expect("names");
        assert_eq!(names[&dave.uuid], "roster_dave", "staff and system readers");
    }

    /// The staff row is the active staff: agent tier and up, still seated.
    #[test]
    fn the_staff_source_reads_active_staff_roles() {
        let (_, _, condition) = SEEN_SOURCES[0];
        assert!(condition.contains("removed_at IS NULL"));
        for role in [
            crate::models::WorkspaceRole::Agent,
            crate::models::WorkspaceRole::Admin,
            crate::models::WorkspaceRole::Owner,
        ] {
            assert!(
                condition.contains(&format!("'{}'", role.as_str())),
                "{role:?}"
            );
        }
        assert!(!condition.contains(&format!(
            "'{}'",
            crate::models::WorkspaceRole::Member.as_str()
        )));
    }
}
