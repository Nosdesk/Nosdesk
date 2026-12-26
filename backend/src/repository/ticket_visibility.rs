//! Ticket visibility primitive.
//!
//! Single source of truth for "which tickets is this user allowed
//! to read." Built to OWASP A01:2021 / 2025 (Broken Access Control)
//! and OWASP IDOR Cheatsheet guidance: scope the query at the data
//! layer, not in the handler. Both list and single-record endpoints
//! consume the same predicate so they can't drift.
//!
//! ## Visibility model (v1)
//!
//! | Role         | Sees                                                 |
//! |--------------|------------------------------------------------------|
//! | `Admin`      | All tickets                                          |
//! | `Technician` | All tickets                                          |
//! | `User`       | Tickets where they are the requester OR a watcher    |
//!
//! Matches the Zendesk / JSM default: agents see everything in
//! scope, restriction is opt-in. v1.1 will likely add a
//! "restricted technician" mode that filters by group membership;
//! the match arm in `visible_tickets_query` is the one-place hook
//! for that extension.
//!
//! ## Internal notes
//!
//! Whole-ticket visibility and internal-note visibility are
//! deliberately separate concerns. A `User` who is the requester
//! sees the ticket but never sees `is_internal` comments — that
//! filter lives at the comment layer (search filter, notification
//! gate). This module is just about "which `tickets` rows can the
//! user reach at all."
//!
//! ## 404 vs 403
//!
//! Per OWASP IDOR Cheatsheet: unauthorized read of a resource the
//! user shouldn't know exists returns `404 Not Found`. `403
//! Forbidden` would leak existence and enable ID enumeration.
//! Handlers call `can_view_ticket(...)` and map `false` to
//! `errors::not_found_msg("Ticket not found")`.

use diesel::dsl::exists;
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::select;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::extractors::AuthContext;
use crate::models::{Claims, PlatformRole, WorkspaceRole};
use crate::schema::{ticket_watchers, tickets};

/// Which comments a reader may see on a ticket they can already reach.
///
/// Ticket-level access is coarse. A requester can legitimately see their own
/// ticket, and must still not see the agent's internal notes on it. The sync
/// bootstrap, the sync delta, SSE and the portal all already draw this line;
/// the REST readers did not, which is the gap this closes.
///
/// It is a REQUIRED argument on every comment reader rather than an option with
/// a default, so adding a call site is a compile error until its audience is
/// stated, and "everything" can never be inherited by accident.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentAudience {
    /// Staff (agent tier and above): every comment, internal notes included.
    All,
    /// Requester tier: public comments only.
    PublicOnly,
}

/// Who a complete ticket is assembled for
/// ([`get_complete_ticket`](crate::repository::tickets::get_complete_ticket)):
/// the comments they read, and what of the ticket's assets reaches them. A
/// required argument, so no caller can return the ticket's raw asset rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketReader {
    /// Staff (agent tier and above): every comment and every asset field.
    Staff,
    /// Anyone else: public comments, and the ticket's assets as the asset
    /// routes give them to `user` (`services::assets::projection::requester_rows`),
    /// with the places of the sites their client opens to them.
    Requester { user: Uuid },
}

impl TicketReader {
    /// The reader a request's caller is.
    pub fn from_auth(auth: &AuthContext) -> Self {
        if auth.can_handle_tickets() {
            Self::Staff
        } else {
            Self::Requester {
                user: auth.user_uuid,
            }
        }
    }

    /// The comments this reader sees.
    pub fn audience(self) -> CommentAudience {
        match self {
            Self::Staff => CommentAudience::All,
            Self::Requester { .. } => CommentAudience::PublicOnly,
        }
    }

    /// The places reader this reader is, for what a ticket embeds of
    /// places (its assets' place keys).
    pub fn places(self) -> crate::repository::places::PlaceReader {
        match self {
            Self::Staff => crate::repository::places::PlaceReader::Staff,
            Self::Requester { user } => crate::repository::places::PlaceReader::Requester { user },
        }
    }
}

impl CommentAudience {
    /// The audience a request's caller belongs to.
    pub fn from_auth(auth: &AuthContext) -> Self {
        if auth.can_handle_tickets() {
            Self::All
        } else {
            Self::PublicOnly
        }
    }

    /// Maintenance paths with no viewer, which must see every row.
    ///
    /// Deletion is the one that matters: it loads every comment to collect the
    /// attachment storage paths before removing them, so a filtered read would
    /// silently orphan files in object storage. Named rather than implicit so
    /// its use is visible in review.
    pub fn system() -> Self {
        Self::All
    }

    /// Whether internal notes are included.
    pub fn includes_internal(self) -> bool {
        matches!(self, Self::All)
    }
}

/// Lightweight projection of `Claims` carrying only the visibility-
/// relevant fields. Letting handlers pass a `&Claims` directly keeps
/// the call sites short. `Copy` (two scalar fields) so the sync read
/// paths can stash it in a `SyncViewer` and move copies into blocking
/// closures without re-deriving the role split.
#[derive(Clone, Copy)]
pub struct VisibilityContext {
    pub user_uuid: Uuid,
    /// True when the user sees every ticket (staff: platform admin or
    /// workspace agent/admin/owner). False restricts them to tickets
    /// they requested or watch.
    sees_all: bool,
    /// Portal only: also tickets requested by people at the viewer's verified
    /// email domain (the workspace's organisation-visibility setting). Set by
    /// [`Self::portal_sharing`] only after the domain is known to be shareable.
    share_domain: bool,
    /// With `share_domain`: also requests raised by staff
    /// (`tickets.raised_by_staff`). Off, a request an agent or admin raised
    /// under their own name isn't shared.
    share_staff: bool,
    /// Portal only: a session opened from one ticket's link reaches that
    /// ticket alone, within what the rest of the context allows. Set by
    /// [`Self::limited_to`].
    only: Option<TicketScope>,
}

/// The tickets a scoped portal session reaches: the one its link named, and
/// the ticket it was merged into, so the link still opens the conversation
/// after a merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TicketScope {
    pub ticket_id: i32,
    pub merged_into: Option<i32>,
}

impl TicketScope {
    fn ids(self) -> Vec<i32> {
        std::iter::once(self.ticket_id)
            .chain(self.merged_into)
            .collect()
    }
}

impl VisibilityContext {
    /// Build from an explicit role split. `sees_all` is true for
    /// platform admins and anyone at workspace-agent tier or higher.
    pub fn new(
        user_uuid: Uuid,
        platform_role: PlatformRole,
        workspace_role: Option<WorkspaceRole>,
    ) -> Self {
        let sees_all = platform_role.is_platform_admin()
            || workspace_role.is_some_and(|r| r.meets(WorkspaceRole::Agent));
        Self {
            user_uuid,
            sees_all,
            share_domain: false,
            share_staff: false,
            only: None,
        }
    }

    /// Build from JWT claims plus a connection. Claims carry the
    /// platform role but not the per-workspace role (the token is
    /// workspace-independent), so the workspace role is looked up in
    /// the bootstrap workspace. Returns `None` for a malformed subject
    /// UUID — the caller maps that to 401.
    ///
    /// Prefer [`from_auth`](Self::from_auth) when an `AuthContext` is
    /// already in scope: it resolved the workspace role for the
    /// request's workspace without an extra query.
    pub fn resolve(claims: &Claims, conn: &mut DbConnection) -> Option<Self> {
        let user_uuid = Uuid::parse_str(&claims.sub).ok()?;
        let platform_role = PlatformRole::from_db(&claims.platform_role);
        let workspace_role = crate::repository::user_helpers::workspace_role(conn, user_uuid);
        Some(Self::new(user_uuid, platform_role, workspace_role))
    }

    /// Visibility for the customer portal: ALWAYS requester-scoped, never
    /// sees-all, whatever the underlying user's role. The portal is an
    /// ownership-bounded surface, so a user who also happens to be an agent
    /// must still see only their own tickets there. Do not derive portal
    /// visibility from a role lookup; it must be forced.
    pub fn requester_only(user_uuid: Uuid) -> Self {
        Self {
            user_uuid,
            sees_all: false,
            share_domain: false,
            share_staff: false,
            only: None,
        }
    }

    /// Build from the `AuthContext` extractor that most handlers
    /// already destructure out of the request. Uses the workspace
    /// role AuthContext already resolved for the request's workspace.
    pub fn from_auth(auth: &AuthContext) -> Self {
        Self {
            user_uuid: auth.user_uuid,
            sees_all: auth.can_handle_tickets(),
            share_domain: false,
            share_staff: false,
            only: None,
        }
    }

    /// [`Self::requester_only`] that also reads requests from colleagues at the
    /// same verified domain. The caller decides the domain may share (setting
    /// on, viewer's primary address verified, not a free-mail domain), and
    /// whether requests raised by staff are among them (`include_staff`).
    pub fn portal_sharing(user_uuid: Uuid, include_staff: bool) -> Self {
        Self {
            user_uuid,
            sees_all: false,
            share_domain: true,
            share_staff: include_staff,
            only: None,
        }
    }

    /// This context, reaching only `scope`'s tickets.
    pub fn limited_to(self, scope: TicketScope) -> Self {
        Self {
            only: Some(scope),
            ..self
        }
    }

    /// True when the user is unrestricted (sees every ticket). Public so
    /// the sync visibility layer can short-circuit ticket-family filtering
    /// for staff without re-deriving the role split.
    pub fn sees_all(&self) -> bool {
        self.sees_all
    }
}

/// Tickets whose requester's mail address in the ticket's workspace is at the
/// domain of the viewer's mail address there, both vouched for or proven in
/// that workspace (design 3.9: `trust` above `none`), so an unconfirmed guest
/// address can't plant a ticket in a company's shared view, and nothing
/// another workspace knows counts.
fn same_domain_requester(
    viewer: Uuid,
) -> Box<dyn diesel::BoxableExpression<tickets::table, Pg, SqlType = diesel::sql_types::Bool>> {
    Box::new(
        diesel::dsl::sql::<diesel::sql_types::Bool>(concat!(
            "tickets.requester_uuid IN (",
            // address-rules: share-by-domain reads the workspace's own trust in both mail addresses (design 3.9)
            "SELECT peer.user_uuid FROM person_addresses peer \
               WHERE peer.workspace_id = tickets.workspace_id \
                 AND peer.is_mail_address AND peer.trust <> 'none' \
                 AND split_part(peer.email_key, '@', 2) = (",
            // address-rules: the viewer's own mail address in the same workspace (design 3.9)
            "SELECT split_part(me.email_key, '@', 2) FROM person_addresses me \
                   WHERE me.workspace_id = tickets.workspace_id AND me.user_uuid = ",
        ))
        .bind::<diesel::sql_types::Uuid, _>(viewer)
        .sql(" AND me.is_mail_address AND me.trust <> 'none' LIMIT 1))"),
    )
}

/// The ticket filter `ctx`'s scope adds: its tickets only, or no limit.
fn within_scope(
    ctx: &VisibilityContext,
) -> Box<dyn diesel::BoxableExpression<tickets::table, Pg, SqlType = diesel::sql_types::Bool>> {
    match ctx.only {
        Some(scope) => Box::new(tickets::id.eq_any(scope.ids())),
        None => Box::new(diesel::dsl::sql::<diesel::sql_types::Bool>("TRUE")),
    }
}

/// Tickets not awaiting guest email confirmation (NULL or any other state).
fn not_pending() -> diesel::dsl::Or<
    diesel::dsl::IsNull<tickets::verification_state>,
    diesel::dsl::NotEq<tickets::verification_state, &'static str>,
> {
    tickets::verification_state
        .is_null()
        .or(tickets::verification_state.ne(crate::sync::groups::PENDING_VERIFICATION))
}

/// Returns a boxed Diesel query filtered to tickets the given user
/// is allowed to read. List endpoints consume this directly so they
/// can paginate / order / filter without re-deriving the predicate.
///
/// Boxed because the predicate shape differs per role (no filter
/// for staff, two `OR`-combined clauses for end-users) and Diesel's
/// type-level branching would force every caller to use a trait
/// object anyway.
pub fn visible_tickets_query<'a>(ctx: &VisibilityContext) -> tickets::BoxedQuery<'a, Pg> {
    // A guest ticket awaiting email confirmation isn't in the workspace yet:
    // nobody sees it, staff included, until the submitter confirms.
    let base = tickets::table
        .into_boxed()
        .filter(not_pending())
        .filter(within_scope(ctx));
    if ctx.sees_all() {
        return base;
    }
    // User role: requester OR present in ticket_watchers.
    let watched_ticket_ids = ticket_watchers::table
        .filter(ticket_watchers::user_uuid.eq(ctx.user_uuid))
        .select(ticket_watchers::ticket_id);
    let own = base.filter(
        tickets::requester_uuid
            .eq(ctx.user_uuid)
            .or(tickets::id.eq_any(watched_ticket_ids)),
    );
    if !ctx.share_domain {
        return own;
    }
    // `or_filter` ORs this with everything before it, so it repeats the
    // pending and scope filters `base` applied.
    let shared = not_pending()
        .and(within_scope(ctx))
        .and(same_domain_requester(ctx.user_uuid));
    if ctx.share_staff {
        own.or_filter(shared)
    } else {
        own.or_filter(shared.and(tickets::raised_by_staff.eq(false)))
    }
}

/// True when the user can read this specific ticket. Derived from
/// the same predicate as `visible_tickets_query` via a single
/// `SELECT EXISTS (...)` so list and single-record access never
/// drift apart.
///
/// Single-record handlers use this as a gate before loading detail:
///
/// ```ignore
/// let ctx = VisibilityContext::from_claims(&claims)
///     .ok_or_else(|| errors::unauthorized("Authentication required"))?;
/// if !ticket_visibility::can_view_ticket(&mut conn, &ctx, ticket_id)? {
///     return errors::not_found_msg("Ticket not found");
/// }
/// // ... load full ticket detail ...
/// ```
/// Given a candidate list of ticket ids, return the subset the
/// caller can read. Used by search and any other surface that
/// produces a pre-baked list of ticket references (search index,
/// in-memory caches) and needs to filter them post-hoc against
/// the visibility predicate.
///
/// Returns an empty set on empty input and a fast all-pass for
/// staff (still a single `IN`-filtered SELECT so callers don't
/// have to special-case role).
pub fn visible_ticket_ids(
    conn: &mut DbConnection,
    ctx: &VisibilityContext,
    candidate_ids: &[i32],
) -> QueryResult<std::collections::HashSet<i32>> {
    if candidate_ids.is_empty() {
        return Ok(std::collections::HashSet::new());
    }
    let ids: Vec<i32> = visible_tickets_query(ctx)
        .filter(tickets::id.eq_any(candidate_ids))
        .select(tickets::id)
        .load(conn)?;
    Ok(ids.into_iter().collect())
}

pub fn can_view_ticket(
    conn: &mut DbConnection,
    ctx: &VisibilityContext,
    ticket_id: i32,
) -> QueryResult<bool> {
    if ctx.sees_all() {
        // Admin / Technician: visibility check collapses to "does the ticket
        // exist (and isn't awaiting confirmation)?" Cheap single-keyed lookup.
        return select(exists(
            tickets::table
                .find(ticket_id)
                .filter(not_pending())
                .filter(within_scope(ctx)),
        ))
        .get_result(conn);
    }
    if ctx.share_domain {
        // The list predicate, keyed: one definition for both.
        return select(exists(
            visible_tickets_query(ctx).filter(tickets::id.eq(ticket_id)),
        ))
        .get_result(conn);
    }
    // End-user: requester OR watcher.
    let watched_ticket_ids = ticket_watchers::table
        .filter(ticket_watchers::user_uuid.eq(ctx.user_uuid))
        .select(ticket_watchers::ticket_id);
    select(exists(
        tickets::table
            .find(ticket_id)
            .filter(not_pending())
            .filter(within_scope(ctx))
            .filter(
                tickets::requester_uuid
                    .eq(ctx.user_uuid)
                    .or(tickets::id.eq_any(watched_ticket_ids)),
            ),
    ))
    .get_result(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    fn ctx(user_uuid: Uuid, role: &str) -> VisibilityContext {
        let (platform_role, workspace_role) = crate::utils::parse_roles(role).unwrap();
        VisibilityContext::new(user_uuid, platform_role, Some(workspace_role))
    }

    #[test]
    fn admin_sees_every_ticket() {
        let mut conn = setup_test_connection();
        let admin = TestFixtures::create_user(&mut conn, "admin", "admin");
        let other = TestFixtures::create_user(&mut conn, "stranger", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "shh", Some(other.uuid), None);

        assert!(can_view_ticket(&mut conn, &ctx(admin.uuid, "admin"), ticket.id).unwrap());
    }

    #[test]
    fn visibility_is_governed_by_the_pinned_workspace_not_ambient_connection() {
        // Regression for the TicketAccess unpinned-connection bug: the gate
        // ran can_view_ticket on a raw connection whose app.workspace_id was
        // whatever lingered on the pooled connection (now scrubbed on every
        // checkout by ResettingManager). Since the query carries no explicit workspace filter
        // and leans on the tickets RLS policy, an unpinned connection scoped
        // to no workspace, 404ing every ticket; a leaked one could scope to
        // the wrong tenant. Lock the precondition: even an all-seeing admin
        // resolves nothing without a pinned workspace, and re-pinning
        // restores the gate.
        use diesel::sql_types::{Nullable, Text};

        let mut conn = setup_test_connection();
        let admin = TestFixtures::create_user(&mut conn, "admin", "admin");
        let ticket = TestFixtures::create_ticket(&mut conn, "scoped", Some(admin.uuid), None);
        let vis = ctx(admin.uuid, "admin");

        // Baseline: the fixture connection is pinned to the ticket's workspace.
        assert!(can_view_ticket(&mut conn, &vis, ticket.id).unwrap());

        // Capture, then clear, the pinned workspace to mimic a freshly
        // checked-out connection that nothing has re-pinned.
        let pinned: Option<String> = diesel::select(diesel::dsl::sql::<Nullable<Text>>(
            "current_setting('app.workspace_id', true)",
        ))
        .get_result(&mut conn)
        .unwrap();
        diesel::sql_query("SELECT set_config('app.workspace_id', '', false)")
            .execute(&mut conn)
            .unwrap();
        assert!(
            !can_view_ticket(&mut conn, &vis, ticket.id).unwrap(),
            "an unpinned connection must resolve no ticket, even for an admin"
        );

        // Re-pin: visibility is restored, proving the workspace pin (not
        // ambient connection state) is what governs the gate.
        diesel::sql_query("SELECT set_config('app.workspace_id', $1, false)")
            .bind::<Text, _>(pinned.unwrap_or_default())
            .execute(&mut conn)
            .unwrap();
        assert!(can_view_ticket(&mut conn, &vis, ticket.id).unwrap());
    }

    #[test]
    fn technician_sees_every_ticket() {
        let mut conn = setup_test_connection();
        let tech = TestFixtures::create_user(&mut conn, "tech", "technician");
        let requester = TestFixtures::create_user(&mut conn, "req", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "other", Some(requester.uuid), None);

        assert!(can_view_ticket(&mut conn, &ctx(tech.uuid, "technician"), ticket.id).unwrap());
    }

    #[test]
    fn requester_only_confines_even_a_technician_to_their_own() {
        // The portal is ownership-bounded regardless of role: a user who is
        // ALSO a technician (and would otherwise see every ticket) must see
        // only their own tickets through the portal's forced-requester context.
        let mut conn = setup_test_connection();
        let tech = TestFixtures::create_user(&mut conn, "tech-portal", "technician");
        let other = TestFixtures::create_user(&mut conn, "other-cust", "user");
        let theirs = TestFixtures::create_ticket(&mut conn, "not yours", Some(other.uuid), None);
        let own = TestFixtures::create_ticket(&mut conn, "yours", Some(tech.uuid), None);

        // Role-derived context: the tech sees the other customer's ticket.
        assert!(can_view_ticket(&mut conn, &ctx(tech.uuid, "technician"), theirs.id).unwrap());

        // Portal (requester_only): forced non-sees-all, confined to own tickets.
        let portal = VisibilityContext::requester_only(tech.uuid);
        assert!(!portal.sees_all(), "portal visibility must never see all");
        assert!(
            !can_view_ticket(&mut conn, &portal, theirs.id).unwrap(),
            "portal must not see another customer's ticket"
        );
        assert!(
            can_view_ticket(&mut conn, &portal, own.id).unwrap(),
            "portal sees the user's own ticket"
        );
    }

    #[test]
    fn user_sees_own_ticket_as_requester() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "alice", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "mine", Some(user.uuid), None);

        assert!(can_view_ticket(&mut conn, &ctx(user.uuid, "user"), ticket.id).unwrap());
    }

    #[test]
    fn user_cannot_see_unrelated_ticket() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "alice", "user");
        let bob = TestFixtures::create_user(&mut conn, "bob", "user");
        let bob_ticket = TestFixtures::create_ticket(&mut conn, "bob's", Some(bob.uuid), None);

        assert!(!can_view_ticket(&mut conn, &ctx(alice.uuid, "user"), bob_ticket.id).unwrap());
    }

    #[test]
    fn user_sees_ticket_they_watch() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "alice", "user");
        let bob = TestFixtures::create_user(&mut conn, "bob", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "shared", Some(bob.uuid), None);
        crate::repository::ticket_watchers::add_watcher(&mut conn, ticket.id, alice.uuid, false)
            .unwrap();

        assert!(can_view_ticket(&mut conn, &ctx(alice.uuid, "user"), ticket.id).unwrap());
    }

    #[test]
    fn visible_ticket_ids_filters_to_subset() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "alice", "user");
        let bob = TestFixtures::create_user(&mut conn, "bob", "user");
        let mine = TestFixtures::create_ticket(&mut conn, "mine", Some(alice.uuid), None);
        let hers = TestFixtures::create_ticket(&mut conn, "hers", Some(bob.uuid), None);

        let visible = visible_ticket_ids(
            &mut conn,
            &ctx(alice.uuid, "user"),
            &[mine.id, hers.id, 999_999],
        )
        .unwrap();
        assert!(visible.contains(&mine.id));
        assert!(!visible.contains(&hers.id));
        assert!(!visible.contains(&999_999));
    }

    #[test]
    fn visible_ticket_ids_empty_input_returns_empty() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "alice", "user");
        let visible = visible_ticket_ids(&mut conn, &ctx(alice.uuid, "user"), &[]).unwrap();
        assert!(visible.is_empty());
    }

    #[test]
    fn visible_tickets_query_filters_for_user() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "alice", "user");
        let bob = TestFixtures::create_user(&mut conn, "bob", "user");
        let mine = TestFixtures::create_ticket(&mut conn, "mine", Some(alice.uuid), None);
        let _hers = TestFixtures::create_ticket(&mut conn, "hers", Some(bob.uuid), None);
        let watched = TestFixtures::create_ticket(&mut conn, "watched", Some(bob.uuid), None);
        crate::repository::ticket_watchers::add_watcher(&mut conn, watched.id, alice.uuid, false)
            .unwrap();

        let alice_ctx = ctx(alice.uuid, "user");
        let ids: Vec<i32> = visible_tickets_query(&alice_ctx)
            .select(tickets::id)
            .load(&mut conn)
            .unwrap();
        assert!(ids.contains(&mine.id));
        assert!(ids.contains(&watched.id));
        assert!(!ids.contains(&_hers.id));
    }

    /// A context limited to one ticket (and what it was merged into) reaches
    /// nothing else, its own requests or a colleague's shared ones alike.
    #[test]
    fn a_limited_context_reaches_only_its_tickets() {
        let mut conn = setup_test_connection();
        let alice = TestFixtures::create_user(&mut conn, "scope_alice", "user");
        TestFixtures::create_user_email(&mut conn, alice.uuid, "alice@scope.test", true);
        let bob = TestFixtures::create_user(&mut conn, "scope_bob", "user");
        TestFixtures::create_user_email(&mut conn, bob.uuid, "bob@scope.test", true);
        // Sharing by domain reads the workspace's trust in each address
        // (design §3.9), as a proof in the workspace leaves it.
        for email in ["alice@scope.test", "bob@scope.test"] {
            crate::repository::addresses::raise_trust(
                &mut conn,
                1,
                email,
                crate::repository::addresses::Trust::ProvenHere,
            )
            .unwrap();
        }
        let linked = TestFixtures::create_ticket(&mut conn, "Linked", Some(alice.uuid), None);
        let merged_into = TestFixtures::create_ticket(&mut conn, "Into", Some(alice.uuid), None);
        let other = TestFixtures::create_ticket(&mut conn, "Other", Some(alice.uuid), None);
        let bobs = TestFixtures::create_ticket(&mut conn, "Bob's", Some(bob.uuid), None);
        let all = [linked.id, merged_into.id, other.id, bobs.id];
        let scope = TicketScope {
            ticket_id: linked.id,
            merged_into: Some(merged_into.id),
        };

        let shared = VisibilityContext::portal_sharing(alice.uuid, true);
        assert_eq!(
            visible_ticket_ids(&mut conn, &shared, &all).unwrap(),
            all.into_iter().collect(),
            "unlimited, she reads her own and her colleague's"
        );
        for ctx in [
            VisibilityContext::requester_only(alice.uuid).limited_to(scope),
            shared.limited_to(scope),
        ] {
            assert_eq!(
                visible_ticket_ids(&mut conn, &ctx, &all).unwrap(),
                [linked.id, merged_into.id].into_iter().collect()
            );
            assert!(can_view_ticket(&mut conn, &ctx, linked.id).unwrap());
            assert!(can_view_ticket(&mut conn, &ctx, merged_into.id).unwrap());
            assert!(!can_view_ticket(&mut conn, &ctx, other.id).unwrap());
            assert!(!can_view_ticket(&mut conn, &ctx, bobs.id).unwrap());
        }
        // The limit narrows; it never grants a ticket the person can't read.
        let bobs_scope = TicketScope {
            ticket_id: bobs.id,
            merged_into: None,
        };
        let own = VisibilityContext::requester_only(alice.uuid).limited_to(bobs_scope);
        assert!(!can_view_ticket(&mut conn, &own, bobs.id).unwrap());
    }

    #[test]
    fn portal_sharing_reads_colleagues_at_a_verified_domain_only() {
        use crate::models::TicketUpdate;
        let mut conn = setup_test_connection();
        // The workspace's trust in each person's mail address there decides
        // (design 3.9): vouched for or proven here, or not.
        let person = |conn: &mut DbConnection, name: &str, email: &str, verified: bool| {
            let u = TestFixtures::create_user(conn, name, "user");
            TestFixtures::create_user_email(conn, u.uuid, email, true);
            if verified {
                crate::repository::addresses::raise_trust(
                    conn,
                    1,
                    email,
                    crate::repository::addresses::Trust::Vouched,
                )
                .unwrap();
            }
            u
        };
        let alice = person(&mut conn, "share_alice", "alice@acme.test", true);
        let bob = person(&mut conn, "share_bob", "bob@ACME.test", true);
        let carol = person(&mut conn, "share_carol", "carol@acme.test", false);
        let dave = person(&mut conn, "share_dave", "dave@other.test", true);
        let bobs = TestFixtures::create_ticket(&mut conn, "Bob's", Some(bob.uuid), None);
        let carols = TestFixtures::create_ticket(&mut conn, "Carol's", Some(carol.uuid), None);
        let daves = TestFixtures::create_ticket(&mut conn, "Dave's", Some(dave.uuid), None);
        let pending = TestFixtures::create_ticket(&mut conn, "Held", Some(bob.uuid), None);
        crate::repository::tickets::update_ticket_partial(
            &mut conn,
            pending.id,
            TicketUpdate {
                verification_state: Some(Some(crate::sync::groups::PENDING_VERIFICATION.into())),
                ..Default::default()
            },
            None,
        )
        .unwrap();

        let shared = VisibilityContext::portal_sharing(alice.uuid, false);
        let own = VisibilityContext::requester_only(alice.uuid);
        assert!(
            can_view_ticket(&mut conn, &shared, bobs.id).unwrap(),
            "verified colleague"
        );
        assert!(
            !can_view_ticket(&mut conn, &own, bobs.id).unwrap(),
            "off without sharing"
        );
        for (id, why) in [
            (carols.id, "unverified address"),
            (daves.id, "another domain"),
            (pending.id, "awaiting confirmation"),
        ] {
            assert!(!can_view_ticket(&mut conn, &shared, id).unwrap(), "{why}");
        }
        let listed = visible_ticket_ids(
            &mut conn,
            &shared,
            &[bobs.id, carols.id, daves.id, pending.id],
        )
        .unwrap();
        assert_eq!(listed, [bobs.id].into_iter().collect());
    }

    #[test]
    fn portal_sharing_leaves_out_staff_requests_unless_included() {
        use crate::schema::{users, workspace_members};
        let mut conn = setup_test_connection();
        let person = |conn: &mut DbConnection, name: &str, role: &str, email: &str| {
            let u = TestFixtures::create_user(conn, name, role);
            TestFixtures::create_user_email(conn, u.uuid, email, true);
            crate::repository::addresses::raise_trust(
                conn,
                1,
                email,
                crate::repository::addresses::Trust::Vouched,
            )
            .unwrap();
            u
        };
        let alice = person(&mut conn, "staff_share_alice", "user", "alice@corp.test");
        let bob = person(&mut conn, "staff_share_bob", "user", "bob@corp.test");
        let agent = person(
            &mut conn,
            "staff_share_agent",
            "technician",
            "agent@corp.test",
        );
        let admin = person(&mut conn, "staff_share_admin", "admin", "admin@corp.test");
        // A platform admin whose membership here is only `member`.
        let root = person(&mut conn, "staff_share_root", "user", "root@corp.test");
        diesel::update(users::table.find(root.uuid))
            .set(users::platform_role.eq(PlatformRole::PlatformAdmin.as_str()))
            .execute(&mut conn)
            .unwrap();
        let former = person(
            &mut conn,
            "staff_share_former",
            "technician",
            "former@corp.test",
        );

        let ticket = |conn: &mut DbConnection, who: &crate::models::User| {
            TestFixtures::create_ticket(conn, &who.name, Some(who.uuid), None).id
        };
        let bobs = ticket(&mut conn, &bob);
        let staff = [
            ticket(&mut conn, &agent),
            ticket(&mut conn, &admin),
            ticket(&mut conn, &root),
            ticket(&mut conn, &former),
        ];
        // The agent leaves after raising theirs: it was still raised by staff.
        diesel::update(
            workspace_members::table.filter(workspace_members::user_uuid.eq(former.uuid)),
        )
        .set(workspace_members::removed_at.eq(Some(chrono::Utc::now())))
        .execute(&mut conn)
        .unwrap();
        let all: Vec<i32> = std::iter::once(bobs).chain(staff).collect();

        let without = VisibilityContext::portal_sharing(alice.uuid, false);
        assert_eq!(
            visible_ticket_ids(&mut conn, &without, &all).unwrap(),
            [bobs].into_iter().collect(),
            "only the ordinary colleague's request is shared"
        );
        for id in staff {
            assert!(!can_view_ticket(&mut conn, &without, id).unwrap(), "{id}");
        }

        let with = VisibilityContext::portal_sharing(alice.uuid, true);
        assert_eq!(
            visible_ticket_ids(&mut conn, &with, &all).unwrap(),
            all.iter().copied().collect(),
            "staff requests are shared once included"
        );
    }

    /// `raised_by_staff` is fixed when the ticket is raised: an update that
    /// keeps the requester can't rewrite it.
    #[test]
    fn raised_by_staff_survives_an_update_that_keeps_the_requester() {
        let mut conn = setup_test_connection();
        let agent = TestFixtures::create_user(&mut conn, "raised_keep_agent", "technician");
        let ticket = TestFixtures::create_ticket(&mut conn, "Offboarding", Some(agent.uuid), None);
        diesel::update(tickets::table.find(ticket.id))
            .set((
                tickets::raised_by_staff.eq(false),
                tickets::title.eq("Offboarding, done"),
            ))
            .execute(&mut conn)
            .unwrap();
        let marked: bool = tickets::table
            .find(ticket.id)
            .select(tickets::raised_by_staff)
            .first(&mut conn)
            .unwrap();
        assert!(marked, "still raised by staff");
    }

    /// A workspace import inserts the exported value as it is, whichever of
    /// tickets and memberships loads first.
    #[test]
    fn an_import_keeps_the_exported_raised_by_staff() {
        let mut conn = setup_test_connection();
        let agent = TestFixtures::create_user(&mut conn, "raised_import_agent", "technician");
        let member = TestFixtures::create_user(&mut conn, "raised_import_member", "user");
        let state = crate::repository::workflow_states::default_state(&mut conn)
            .unwrap()
            .id;
        // What workspace_import sets for its transaction.
        diesel::sql_query("SET LOCAL nosdesk.in_audit_read = 'true'")
            .execute(&mut conn)
            .unwrap();
        let insert = |conn: &mut DbConnection, requester: Uuid, marked: bool| -> bool {
            diesel::insert_into(tickets::table)
                .values((
                    tickets::title.eq("Imported"),
                    tickets::workflow_state_id.eq(state),
                    tickets::requester_uuid.eq(requester),
                    tickets::raised_by_staff.eq(marked),
                ))
                .returning(tickets::raised_by_staff)
                .get_result(conn)
                .unwrap()
        };
        assert!(
            !insert(&mut conn, agent.uuid, false),
            "raised before they were an agent"
        );
        assert!(
            insert(&mut conn, member.uuid, true),
            "raised while they were staff"
        );
    }
}
