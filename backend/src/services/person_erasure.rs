//! What an erasure does after its transaction commits: the person's files,
//! the originals of their messages and their search documents go, and so do
//! the files of any tickets deleted with them. The database half is
//! `repository::person_erasure`.

use std::sync::Arc;

use uuid::Uuid;

use crate::repository::person_copies::RawMail;
use crate::repository::person_erasure::{Cleanup, Erased};
use crate::services::search::SearchService;
use crate::utils::storage::Storage;

/// The storage keys a person's photos have had: their own prefix
/// (`users/{uuid}/`, where uploads go) is deleted whole; these are the names
/// uploads used before it.
fn legacy_photo_keys(person: Uuid) -> [String; 3] {
    [
        format!("users/avatars/{person}_avatar.webp"),
        format!("users/banners/{person}_banner.webp"),
        format!("users/thumbs/{person}_thumb.webp"),
    ]
}

/// Delete `person`'s photo files: their prefix, the keys from before it, and
/// `named` (the keys their photo columns held). A failure is logged and the
/// rest still go. Returns how many went and whether every step worked.
async fn delete_person_files_checked(
    storage: &dyn Storage,
    person: Uuid,
    named: &[String],
) -> (usize, bool) {
    let mut removed = 0;
    let mut ok = true;
    match storage
        .delete_prefix(&crate::utils::image::person_storage_prefix(person))
        .await
    {
        Ok(n) => removed += n,
        Err(e) => {
            ok = false;
            tracing::warn!(user_uuid = %person, error = ?e, "erasure: photo prefix not deleted")
        }
    }
    for key in legacy_photo_keys(person).iter().chain(named) {
        match delete_if_present(storage, key).await {
            Ok(true) => removed += 1,
            Ok(false) => {}
            Err(()) => ok = false,
        }
    }
    (removed, ok)
}

/// Delete `key` if it is there: `Ok(true)` when it went, `Ok(false)` when it
/// was already gone, `Err` (logged) when storage failed.
async fn delete_if_present(storage: &dyn Storage, key: &str) -> Result<bool, ()> {
    match storage.file_exists(key).await {
        Ok(true) => match storage.delete_file(key).await {
            Ok(()) => Ok(true),
            Err(e) => {
                tracing::warn!(error = ?e, "erasure: a file not deleted");
                Err(())
            }
        },
        Ok(false) => Ok(false),
        Err(e) => {
            tracing::warn!(error = ?e, "erasure: a file not checked");
            Err(())
        }
    }
}

/// Delete stored original messages, each from its workspace's storage. A
/// failure is logged and the rest still go; `true` when every one is gone.
pub async fn delete_raw_mail(storage: &dyn Storage, raw_mail: &[RawMail]) -> bool {
    let mut ok = true;
    for mail in raw_mail {
        let key = crate::utils::storage::workspace_key(mail.workspace_id, &mail.path);
        ok &= delete_if_present(storage, &key).await.is_ok();
    }
    ok
}

/// Delete `person`'s photo files, as [`delete_person_files_checked`] does;
/// for the account purge, which keeps no ledger row to retry from.
pub async fn delete_person_files(storage: &dyn Storage, person: Uuid, named: &[String]) -> usize {
    delete_person_files_checked(storage, person, named).await.0
}

/// Do an erasure's cleanup: the person's files and search documents, and the
/// files and search documents of any tickets deleted with them. Every step
/// runs whatever an earlier one did; `true` when all of them worked, so the
/// ledger row can record it done.
pub async fn run_cleanup(
    cleanup: &Cleanup,
    storage: &dyn Storage,
    search: Option<&SearchService>,
) -> bool {
    let (_, mut ok) =
        delete_person_files_checked(storage, cleanup.person, &cleanup.photo_keys).await;
    for path in &cleanup.ticket_files {
        ok &= delete_if_present(storage, path).await.is_ok();
    }
    ok &= delete_raw_mail(storage, &cleanup.raw_mail).await;
    let Some(search) = search else {
        // Nothing to say the search index is clean: a retry with it does.
        return false;
    };
    // The tombstone has no documents: replacing the person's with none
    // removes every one, in every workspace.
    if let Err(e) = search.reindex_user(cleanup.person) {
        ok = false;
        tracing::warn!(user_uuid = %cleanup.person, error = %e, "erasure: search documents not removed");
    }
    for id in &cleanup.tickets {
        if let Err(e) = search.delete_ticket(*id) {
            ok = false;
            tracing::warn!(ticket_id = id, error = %e, "erasure: deleted ticket left in search");
        }
    }
    for id in &cleanup.comments {
        if let Err(e) = search.delete_comment(*id) {
            ok = false;
            tracing::warn!(comment_id = id, error = %e, "erasure: deleted comment left in search");
        }
    }
    ok
}

/// Finish `erased` after commit: run its cleanup and, when every step
/// worked, record it done on the ledger row. Otherwise the row keeps its
/// list and [`retry_cleanups`] picks it up.
pub async fn finish(
    pool: &crate::db::Pool,
    erased: &Erased,
    storage: Arc<dyn Storage>,
    search: Option<&SearchService>,
) {
    if run_cleanup(&erased.cleanup, storage.as_ref(), search).await {
        record_cleaned(pool, erased.workspace_id, erased.ledger_id);
    }
}

fn record_cleaned(pool: &crate::db::Pool, workspace_id: i32, ledger_id: i64) {
    if let Err(e) = crate::sync::session::run_in_workspace(
        pool,
        "background:erasure_cleanup",
        workspace_id,
        |conn| crate::repository::person_erasure::mark_cleaned(conn, ledger_id),
    ) {
        tracing::warn!(ledger_id, error = ?e, "erasure: cleanup not recorded (will retry)");
    }
}

/// How long an erasure's own finish has before the retry job takes over.
const CLEANUP_GRACE_MINUTES: i64 = 15;

/// Run the cleanup of every erasure that hasn't recorded it done, erased at
/// least [`CLEANUP_GRACE_MINUTES`] ago. Returns how many were finished.
pub async fn retry_cleanups(
    pool: &crate::db::Pool,
    storage: Arc<dyn Storage>,
    search: Option<&SearchService>,
) -> Result<usize, crate::sync::session::BackgroundRunError> {
    let before = chrono::Utc::now() - chrono::Duration::minutes(CLEANUP_GRACE_MINUTES);
    // cross-tenant: the scan reads every workspace's unfinished erasures; each is recorded done pinned to its own workspace.
    let pending =
        crate::sync::session::background_run(pool, "scheduler:erasure_cleanup", |conn| {
            crate::repository::person_erasure::pending_cleanups(conn, before, 200)
        })?;
    let mut done = 0;
    for row in pending {
        if run_cleanup(&row.cleanup, storage.as_ref(), search).await {
            record_cleaned(pool, row.workspace_id, row.id);
            done += 1;
        }
    }
    Ok(done)
}

/// What the retention purge or a platform admin's permanent delete did to a
/// soft-deleted person.
#[derive(Debug)]
pub enum Removal {
    /// A contact, erased in place in their home workspace: the row stays as a
    /// tombstone and their comments stay, unlinked.
    Erased(Erased),
    /// An account or a contact the engine can't erase in place yet, purged
    /// (`repository::users::purge_user_with_mail`): rows deleted, and the
    /// originals of their messages left to delete after commit.
    Purged(usize, Vec<RawMail>),
    /// The person's home workspace holds them; nothing happened.
    Held,
    /// Erased already; nothing happened.
    AlreadyErased,
    /// An account in no workspace, left in place: the purge needs one to
    /// record itself in.
    Homeless,
}

/// Remove a soft-deleted `user` for good. A contact is erased in place in
/// their home workspace as `actor` (carried there); anyone the engine
/// refuses but for a hold (an account, a contact other workspaces name) is
/// purged as before, on a bypass connection recorded in their home workspace.
/// Files and search documents are the caller's to finish after this returns
/// ([`finish`], or [`delete_person_files`] and [`delete_raw_mail`] after a
/// purge).
pub fn erase_or_purge(
    conn: &mut crate::db::DbConnection,
    actor: &crate::sync::actor::ActorContext,
    user: &crate::models::User,
    basis: crate::repository::person_erasure::Basis,
    observer: Option<&dyn crate::repository::users::UserDeletedObserver>,
) -> diesel::QueryResult<Removal> {
    use crate::repository::person_erasure::{erase_in_place, Refusal};
    if let (true, Some(home)) = (user.is_contact(), user.home_workspace_id) {
        let here = actor.clone().with_workspace(home);
        let actor_uuid = (here.kind == crate::sync::actor::ActorKind::User)
            .then_some(here.uuid)
            .flatten();
        match crate::sync::session::with_actor_context(conn, &here, |conn| {
            erase_in_place(conn, home, user.uuid, actor_uuid, basis)
        })? {
            Ok(erased) => return Ok(Removal::Erased(erased)),
            Err(Refusal::Held) => return Ok(Removal::Held),
            Err(Refusal::AlreadyErased) => return Ok(Removal::AlreadyErased),
            Err(_) => {}
        }
    }
    // cross-tenant: purging an account reaches every workspace it belongs to.
    crate::sync::session::with_actor_bypass_context(conn, actor, |conn| {
        let Some(workspace_id) = crate::repository::users::home_workspace_id(conn, &user.uuid)?
        else {
            return Ok(Removal::Homeless);
        };
        crate::sync::session::pin_workspace(conn, workspace_id)?;
        crate::repository::users::purge_user_with_mail(&user.uuid, conn, observer)
            .map(|(count, raw_mail)| Removal::Purged(count, raw_mail))
    })
}
