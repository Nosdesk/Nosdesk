//! "Remove this import": delete the tickets a helpdesk import job brought
//! across that nobody has touched since, once, within 30 days of the run.
//!
//! A ticket is untouched when its `updated_at` is no later than the import's
//! last write and its activity since holds nothing but import writes
//! (`repository::import_source_ids::untouched`, the rule a rerun uses to
//! decide whether it may bring a ticket up to date), and nothing was merged
//! into it or it into another. A touched ticket is kept and listed with why.
//! Each one is checked again under its row lock before it goes.
//!
//! Removing forgets the ticket's mappings (its own, its replies', its
//! files'), so importing the source again brings it back. The accounts the
//! import created or seated stay: an account may have signed in, been
//! mentioned or been given a seat by hand since, and the report lists them.
//!
//! Run it as the import (`sync::session::as_import`): nobody was told the
//! tickets arrived, so nobody is told they went.

use chrono::{DateTime, Utc};
use diesel::QueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::ImportJob;
use crate::repository::import_source_ids::{self as idmap, Scope};

/// Why a ticket stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeptReason {
    /// Someone changed it here since the import wrote it.
    ChangedHere,
    /// It was merged into another ticket, or another into it.
    Merged,
}

#[derive(Debug, Clone, Serialize)]
pub struct Kept {
    pub ticket_id: i32,
    pub number: i32,
    pub reason: KeptReason,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RemovalPlan {
    /// Tickets that would go, by number.
    pub removable: Vec<i32>,
    pub kept: Vec<Kept>,
}

#[derive(Default, Serialize)]
pub struct Removed {
    pub deleted: u64,
    pub deleted_ticket_ids: Vec<i32>,
    pub kept: Vec<Kept>,
    /// Each deleted ticket's stored files, for the caller to clean up once
    /// the transaction commits (`repository::tickets::spawn_delete_cleanup`).
    #[serde(skip)]
    pub cleanup: Vec<(i32, crate::repository::tickets::DeletedTicket)>,
}

/// Why the job can't be removed now, if it can't.
pub fn refusal(job: &ImportJob, now: DateTime<Utc>) -> Option<&'static str> {
    if job.removed_at.is_some() {
        return Some("This import was removed already.");
    }
    if job.status == "committing" {
        return Some("The import is still running.");
    }
    let Some(completed) = job.completed_at else {
        return Some("Nothing has been imported yet.");
    };
    if now >= super::super::remove::window_closes_at(completed) {
        return Some("An import can be removed for 30 days after it ran.");
    }
    None
}

/// What [`remove`] would do now.
pub fn plan(conn: &mut DbConnection, workspace_id: i32, job_id: Uuid) -> QueryResult<RemovalPlan> {
    let mut out = RemovalPlan::default();
    for t in idmap::tickets_of_job(conn, workspace_id, job_id)? {
        match kept_reason(&t) {
            Some(reason) => out.kept.push(Kept {
                ticket_id: t.ticket_id,
                number: t.number,
                reason,
            }),
            None => out.removable.push(t.number),
        }
    }
    Ok(out)
}

fn kept_reason(t: &idmap::JobTicket) -> Option<KeptReason> {
    if t.merged {
        Some(KeptReason::Merged)
    } else if !t.untouched {
        Some(KeptReason::ChangedHere)
    } else {
        None
    }
}

/// Delete the job's untouched tickets, in the caller's transaction.
pub fn remove(conn: &mut DbConnection, workspace_id: i32, job_id: Uuid) -> QueryResult<Removed> {
    let mut out = Removed::default();
    for t in idmap::tickets_of_job(conn, workspace_id, job_id)? {
        if let Some(reason) = kept_reason(&t) {
            out.kept.push(Kept {
                ticket_id: t.ticket_id,
                number: t.number,
                reason,
            });
            continue;
        }
        let scope = Scope {
            workspace_id,
            source: &t.source,
            instance: &t.source_scope,
        };
        // Asked again under the lock: an edit may have landed since.
        match idmap::lock_imported_ticket(conn, scope, &t.source_id)? {
            Some((id, true)) if id == t.ticket_id => {}
            Some(_) => {
                out.kept.push(Kept {
                    ticket_id: t.ticket_id,
                    number: t.number,
                    reason: KeptReason::ChangedHere,
                });
                continue;
            }
            None => continue,
        }
        idmap::forget_ticket(conn, workspace_id, t.ticket_id)?;
        let deleted = crate::repository::tickets::delete_ticket_with_cleanup(conn, t.ticket_id)?;
        out.cleanup.push((t.ticket_id, deleted));
        out.deleted += 1;
        out.deleted_ticket_ids.push(t.ticket_id);
    }
    Ok(out)
}
