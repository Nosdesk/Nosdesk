//! What an erasure does after its transaction commits: the person's files
//! and search documents go, and so do the files of any tickets deleted with
//! them. The database half is `repository::person_erasure`.

use std::sync::Arc;

use uuid::Uuid;

use crate::repository::person_erasure::Erased;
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
/// rest still go.
pub async fn delete_person_files(storage: &dyn Storage, person: Uuid, named: &[String]) -> usize {
    let mut removed = 0;
    match storage
        .delete_prefix(&crate::utils::image::person_storage_prefix(person))
        .await
    {
        Ok(n) => removed += n,
        Err(e) => {
            tracing::warn!(user_uuid = %person, error = ?e, "erasure: photo prefix not deleted")
        }
    }
    for key in legacy_photo_keys(person).iter().chain(named) {
        match storage.file_exists(key).await {
            Ok(true) => match storage.delete_file(key).await {
                Ok(()) => removed += 1,
                Err(e) => {
                    tracing::warn!(user_uuid = %person, error = ?e, "erasure: photo not deleted")
                }
            },
            Ok(false) => {}
            Err(e) => tracing::warn!(user_uuid = %person, error = ?e, "erasure: photo not checked"),
        }
    }
    removed
}

/// Finish `erased` after commit: files and search documents.
pub async fn finish(erased: &Erased, storage: Arc<dyn Storage>, search: Option<&SearchService>) {
    delete_person_files(storage.as_ref(), erased.person, &erased.photo_keys).await;
    for path in &erased.deleted_ticket_files {
        if let Err(e) = storage.delete_file(path).await {
            tracing::warn!(path, error = ?e, "erasure: a deleted ticket's file not deleted");
        }
    }
    if let Some(search) = search {
        // The tombstone has no documents: replacing the person's with none
        // removes every one, in every workspace.
        if let Err(e) = search.reindex_user(erased.person) {
            tracing::warn!(user_uuid = %erased.person, error = %e, "erasure: search documents not removed");
        }
        for id in &erased.deleted_tickets {
            if let Err(e) = search.delete_ticket(*id) {
                tracing::warn!(ticket_id = id, error = %e, "erasure: deleted ticket left in search");
            }
        }
    }
}

/// What the retention purge or a platform admin's permanent delete did to a
/// soft-deleted person.
#[derive(Debug)]
pub enum Removal {
    /// A contact, erased in place in their home workspace: the row stays as a
    /// tombstone and their comments stay, unlinked.
    Erased(Erased),
    /// An account or a contact the engine can't erase in place yet, purged
    /// as before (`repository::users::purge_user`): rows deleted.
    Purged(usize),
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
/// ([`finish`], or [`delete_person_files`] after a purge).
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
        crate::repository::users::purge_user(&user.uuid, conn, observer).map(Removal::Purged)
    })
}
