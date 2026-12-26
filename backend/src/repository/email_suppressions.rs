//! Email suppression-list repository.
//!
//! Backs J Pass 2.2b: addresses that bounced hard or were
//! manually blocked are stored here, and the outbound enqueue
//! path consults this table before scheduling a send.
//!
//! All writes canonicalise the email to lower-case so that
//! `Alice@Example.com` and `alice@example.com` hash to the same
//! row. The primary key is `(workspace_id, lower(email))`, so
//! re-inserting bumps `bounce_count` and `last_seen_at` via
//! `ON CONFLICT DO UPDATE` rather than failing.
//!
//! **Every function here takes a `workspace_id`, and none of them may be
//! given one it inferred.** Suppression is a property of a relationship: it
//! records that a particular workspace should stop writing to someone. The
//! table also carries FORCE row-level security now, which makes an unpinned
//! read return zero rows — and for `is_suppressed`, zero rows reads as "go
//! ahead and send". Passing the workspace explicitly means the query filters
//! on it directly and RLS is the backstop rather than the mechanism, so a
//! caller that forgets to pin still gets the right answer instead of a
//! silent green light.

use chrono::{DateTime, Utc};
use diesel::prelude::*;

use crate::db::DbConnection;
use crate::models::{EmailSuppression, NewEmailSuppression};
use crate::schema::email_suppressions;

/// How a suppression an erased person asked for keeps their address: a
/// keyed hash (`person_erasure::address_hash`), so the address is still
/// refused and no longer readable. `None` without the hash key.
pub fn hashed_address(email: &str) -> Option<String> {
    crate::repository::person_erasure::address_hash(email).map(|h| format!("hash:{h}"))
}

/// The forms a suppression of `email` may be stored under: the address,
/// and its hash once its person was erased.
fn stored_forms(email: &str) -> Vec<String> {
    let normalized = email.trim().to_ascii_lowercase();
    let mut forms = vec![normalized.clone()];
    forms.extend(hashed_address(&normalized));
    forms
}

// sync-audit-only: suppression list mutation; operational table for email deliverability
/// Insert a suppression for `email` (case-folded). If a row already
/// exists, bump `bounce_count` and refresh `last_seen_at` /
/// `bounce_diagnostic`. The lower-case fold means we treat email
/// addresses as case-insensitive identifiers, matching how almost
/// every receiving MTA actually behaves in 2026.
pub fn upsert(
    conn: &mut DbConnection,
    new: NewEmailSuppression,
) -> Result<EmailSuppression, diesel::result::Error> {
    let normalized = NewEmailSuppression {
        email: new.email.trim().to_ascii_lowercase(),
        ..new
    };
    diesel::insert_into(email_suppressions::table)
        .values(&normalized)
        .on_conflict((email_suppressions::workspace_id, email_suppressions::email))
        .do_update()
        .set((
            // A chosen reason (a stop link, an admin, a complaint) replacing
            // a hard bounce keeps that bounce's count and diagnostic; any
            // other repeat counts and records its own.
            email_suppressions::bounce_count.eq(diesel::dsl::sql::<diesel::sql_types::Integer>(
                "CASE WHEN email_suppressions.reason = 'hard_bounce' \
                   AND EXCLUDED.reason <> 'hard_bounce' \
                 THEN email_suppressions.bounce_count \
                 ELSE email_suppressions.bounce_count + 1 END",
            )),
            email_suppressions::last_seen_at.eq(diesel::dsl::now),
            email_suppressions::bounce_diagnostic.eq(diesel::dsl::sql::<
                diesel::sql_types::Nullable<diesel::sql_types::Text>,
            >(
                "CASE WHEN email_suppressions.reason = 'hard_bounce' \
                   AND EXCLUDED.reason <> 'hard_bounce' \
                 THEN email_suppressions.bounce_diagnostic \
                 ELSE EXCLUDED.bounce_diagnostic END",
            )),
            // A reason the address or the workspace chose (a stop link, an
            // admin, a complaint) replaces a hard bounce, which a forged DSN
            // can add; a bounce never replaces a chosen reason.
            email_suppressions::reason.eq(diesel::dsl::sql::<diesel::sql_types::Text>(
                "CASE WHEN email_suppressions.reason = 'hard_bounce' \
                 THEN EXCLUDED.reason ELSE email_suppressions.reason END",
            )),
        ))
        .get_result(conn)
}

/// [`is_suppressed`], counting only entries made for one of `reasons`.
pub fn is_suppressed_for(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
    reasons: &[&str],
) -> Result<bool, diesel::result::Error> {
    use diesel::dsl::exists;
    use diesel::select;
    select(exists(
        email_suppressions::table
            .filter(email_suppressions::workspace_id.eq(workspace_id))
            .filter(email_suppressions::email.eq_any(stored_forms(email)))
            .filter(email_suppressions::reason.eq_any(reasons)),
    ))
    .get_result(conn)
}

/// Is the given address on the suppression list? Case-insensitive
/// match via lower-case fold (mirrors `upsert`). The caller uses
/// this on the outbound enqueue hot path, so it's a single keyed
/// lookup rather than a list scan.
pub fn is_suppressed(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> Result<bool, diesel::result::Error> {
    use diesel::dsl::exists;
    use diesel::select;
    select(exists(
        email_suppressions::table
            .filter(email_suppressions::workspace_id.eq(workspace_id))
            .filter(email_suppressions::email.eq_any(stored_forms(email))),
    ))
    .get_result(conn)
}

/// Paginated list for the admin view, newest first.
pub fn list(
    conn: &mut DbConnection,
    workspace_id: i32,
    limit: i64,
    before: Option<DateTime<Utc>>,
) -> Result<Vec<EmailSuppression>, diesel::result::Error> {
    let mut q = email_suppressions::table
        .filter(email_suppressions::workspace_id.eq(workspace_id))
        .order(email_suppressions::created_at.desc())
        .limit(limit)
        .into_boxed();
    if let Some(b) = before {
        q = q.filter(email_suppressions::created_at.lt(b));
    }
    q.load(conn)
}

/// Total count for the admin stats card.
pub fn count(conn: &mut DbConnection, workspace_id: i32) -> Result<i64, diesel::result::Error> {
    email_suppressions::table
        .filter(email_suppressions::workspace_id.eq(workspace_id))
        .count()
        .get_result(conn)
}

// sync-audit-only: suppression list mutation; operational table for email deliverability
/// Remove a suppression. Returns the number of rows deleted so the
/// admin handler can disambiguate "address not on the list" from
/// "removed successfully" without a separate existence check.
pub fn remove(
    conn: &mut DbConnection,
    workspace_id: i32,
    email: &str,
) -> Result<usize, diesel::result::Error> {
    diesel::delete(
        email_suppressions::table
            .filter(email_suppressions::workspace_id.eq(workspace_id))
            .filter(email_suppressions::email.eq_any(stored_forms(email))),
    )
    .execute(conn)
}
