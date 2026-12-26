//! Feedback: problem reports, feature requests and requests for help, one row
//! per submission from the Help page, in the `bug_reports` table. Writes are
//! workspace-scoped via RLS; the handler establishes the workspace context
//! before calling into this module. Row security isolates workspaces only, so
//! every read for a person filters on them here.

use crate::db::DbConnection;
use crate::models::{BugReport, FeedbackAnswerChangeset, NewBugReport, OwnFeedback};
use diesel::prelude::*;
use diesel::result::Error as DieselError;

/// The most requests Your requests lists.
pub const MAX_OWN: i64 = 100;

// sync-audit-only: user-submitted feedback; product feedback log, no sync subscriber
/// Insert a freshly captured request. Returns the persisted row so the
/// handler can log the generated id.
pub fn insert(conn: &mut DbConnection, report: NewBugReport) -> Result<BugReport, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    diesel::insert_into(bug_reports)
        .values(&report)
        .get_result::<BugReport>(conn)
}

/// The requests `person` sent in the workspace the connection is pinned to,
/// newest first. The person filter is this function's: row security only
/// keeps other workspaces out.
pub fn list_own(
    conn: &mut DbConnection,
    person: uuid::Uuid,
    limit: i64,
) -> Result<Vec<OwnFeedback>, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    bug_reports
        .filter(user_uuid.eq(person))
        .order((received_at.desc(), id.desc()))
        .limit(limit.clamp(1, MAX_OWN))
        .select(OwnFeedback::as_select())
        .load(conn)
}

/// List requests across every workspace, newest first, for the
/// platform-admin operator view. Cross-tenant by design, so the caller
/// must supply a BYPASSRLS connection (`PlatformConn`). `limit` is
/// clamped by the handler; `offset` drives simple page-through. `state`
/// narrows to one state (`received` lists what nobody has read).
pub fn list_recent(
    conn: &mut DbConnection,
    state_filter: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<BugReport>, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    let mut listed = bug_reports.into_boxed();
    if let Some(s) = state_filter {
        listed = listed.filter(state.eq(s.to_string()));
    }
    listed
        .order((received_at.desc(), id.desc()))
        .limit(limit)
        .offset(offset)
        .load::<BugReport>(conn)
}

/// How many requests across every workspace nobody has read yet. BYPASSRLS
/// connection, as [`list_recent`].
pub fn count_unread(conn: &mut DbConnection) -> Result<i64, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    bug_reports
        .filter(state.eq(crate::models::feedback_state::RECEIVED))
        .count()
        .get_result(conn)
}

/// The workspace a request belongs to. BYPASSRLS connection: the
/// platform-admin write finds the workspace to pin to from the request.
pub fn workspace_of(conn: &mut DbConnection, request_id: i64) -> Result<Option<i32>, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    bug_reports
        .filter(id.eq(request_id))
        .select(workspace_id)
        .first(conn)
        .optional()
}

/// Lock one request of `workspace` for an answer. `None` when the workspace
/// has no such request.
pub fn lock_in_workspace(
    conn: &mut DbConnection,
    workspace: i32,
    request_id: i64,
) -> Result<Option<BugReport>, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    bug_reports
        .filter(id.eq(request_id))
        .filter(workspace_id.eq(workspace))
        .for_no_key_update()
        .first::<BugReport>(conn)
        .optional()
}

// sync-audit-only: an operator's state and answer on product feedback; no sync subscriber
/// Set a request's state and answer. The caller has locked the row with
/// [`lock_in_workspace`] and validated the change.
pub fn set_answer(
    conn: &mut DbConnection,
    request_id: i64,
    change: &FeedbackAnswerChangeset,
) -> Result<BugReport, DieselError> {
    use crate::schema::bug_reports::dsl::*;

    diesel::update(bug_reports.filter(id.eq(request_id)))
        .set(change)
        .get_result::<BugReport>(conn)
}

/// Whether `person` may still hear an answer from `workspace_id`: a staff
/// seat there today, on an account that is neither closed nor erased.
pub fn sender_is_current_staff(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: uuid::Uuid,
) -> Result<bool, DieselError> {
    use crate::schema::users;
    let Some(role) =
        crate::repository::workspaces::get_membership_role(conn, workspace_id, person)?
    else {
        return Ok(false);
    };
    if !crate::repository::workspaces::admits_agent_surface(&role) {
        return Ok(false);
    }
    let open: i64 = users::table
        .filter(users::uuid.eq(person))
        .filter(users::deleted_at.is_null())
        .filter(users::erased_at.is_null())
        .count()
        .get_result(conn)?;
    Ok(open > 0)
}
