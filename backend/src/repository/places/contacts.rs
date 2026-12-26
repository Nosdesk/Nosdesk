//! Who to contact at a site: a person of the workspace, with a role
//! (primary, after hours, keys, billing, or free text) and an order. Staff
//! only, whatever the reader sees of the site.

use std::collections::{HashMap, HashSet};

use diesel::prelude::*;
use diesel::QueryResult;
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{check_len, trimmed, PlaceError};
use crate::db::DbConnection;
use crate::models::{NewSiteContact, SiteContact, SyncAggregate, SyncOp};
use crate::schema::{site_contacts, sites};
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// The longest role.
pub const ROLE_MAX: usize = 32;
/// The most contacts one site holds.
pub const CONTACTS_MAX: usize = 50;

/// One contact of a site's list, as a caller gives it.
#[derive(Debug, Clone)]
pub struct ContactInput {
    pub user_uuid: Uuid,
    pub role: Option<String>,
    /// 1 first; the contact's place in the list when not given.
    pub priority: Option<i16>,
}

/// The sync payload of a contact.
pub fn sync_payload(contact: &SiteContact) -> Value {
    json!({
        "id": contact.id,
        "site_id": contact.site_id,
        "user_uuid": contact.user_uuid,
        "role": contact.role,
        "priority": contact.priority,
    })
}

fn emit_contact(
    conn: &mut DbConnection,
    op: SyncOp,
    event_type: &'static str,
    id: i32,
    data: Value,
) -> QueryResult<()> {
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::SiteContact,
            aggregate_id: id.to_string(),
            op,
            event_type,
            data,
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;
    Ok(())
}

/// A site's contacts, first first. Not found when `reader` doesn't see the
/// site or isn't staff.
pub fn list(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
) -> Result<Vec<SiteContact>, PlaceError> {
    super::sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
    let Some(query) = access::contacts_query(reader) else {
        return Err(PlaceError::NotFound);
    };
    Ok(query
        .filter(site_contacts::site_id.eq(site_id))
        .order((site_contacts::priority, site_contacts::id))
        .select(SiteContact::as_select())
        .load(conn)?)
}

/// Make `contacts` a site's whole list, in order: people left out are
/// removed, people kept keep their row, and new people are added.
pub fn replace(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    contacts: Vec<ContactInput>,
    created_by: Option<Uuid>,
) -> Result<Vec<SiteContact>, PlaceError> {
    access::require_writer(reader)?;
    if contacts.len() > CONTACTS_MAX {
        return Err(PlaceError::Invalid {
            field: "contacts",
            message: format!("a site has at most {CONTACTS_MAX} contacts"),
        });
    }
    let mut wanted: Vec<(Uuid, Option<String>, i16)> = Vec::with_capacity(contacts.len());
    let mut seen = HashSet::new();
    for (i, c) in contacts.into_iter().enumerate() {
        if !seen.insert(c.user_uuid) {
            return Err(PlaceError::Invalid {
                field: "contacts",
                message: "a person is a site's contact once".into(),
            });
        }
        let role = trimmed(c.role);
        check_len("role", role.as_deref(), ROLE_MAX)?;
        let priority = c.priority.unwrap_or((i + 1).min(100) as i16);
        if !(1..=100).contains(&priority) {
            return Err(PlaceError::Invalid {
                field: "priority",
                message: "priority is between 1 and 100".into(),
            });
        }
        wanted.push((c.user_uuid, role, priority));
    }
    conn.transaction(|conn| {
        super::sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
        sites::table
            .find(site_id)
            .select(sites::id)
            .for_no_key_update()
            .first::<i32>(conn)?;
        let people: Vec<Uuid> = wanted.iter().map(|(u, _, _)| *u).collect();
        let workspace =
            crate::sync::session::current_workspace_id(conn)?.ok_or(PlaceError::UnknownPerson)?;
        let known = crate::repository::directory::people_among(conn, workspace, &people)?;
        if people.iter().any(|p| !known.contains(p)) {
            return Err(PlaceError::UnknownPerson);
        }

        let existing: HashMap<Uuid, SiteContact> = site_contacts::table
            .filter(site_contacts::site_id.eq(site_id))
            .select(SiteContact::as_select())
            .load(conn)?
            .into_iter()
            .map(|c| (c.user_uuid, c))
            .collect();
        for gone in existing.values().filter(|c| !seen.contains(&c.user_uuid)) {
            diesel::delete(site_contacts::table.find(gone.id)).execute(conn)?;
            emit_contact(
                conn,
                SyncOp::Delete,
                "site_contact.removed",
                gone.id,
                json!({ "id": gone.id }),
            )?;
        }
        for (user_uuid, role, priority) in wanted {
            match existing.get(&user_uuid) {
                Some(kept) if kept.role == role && kept.priority == priority => {}
                Some(kept) => {
                    let updated: SiteContact = diesel::update(site_contacts::table.find(kept.id))
                        .set((
                            site_contacts::role.eq(role),
                            site_contacts::priority.eq(priority),
                        ))
                        .returning(SiteContact::as_returning())
                        .get_result(conn)?;
                    emit_contact(
                        conn,
                        SyncOp::Update,
                        "site_contact.updated",
                        updated.id,
                        sync_payload(&updated),
                    )?;
                }
                None => {
                    let added: SiteContact = diesel::insert_into(site_contacts::table)
                        .values(&NewSiteContact {
                            site_id,
                            user_uuid,
                            role,
                            priority,
                            created_by,
                        })
                        .returning(SiteContact::as_returning())
                        .get_result(conn)?;
                    emit_contact(
                        conn,
                        SyncOp::Insert,
                        "site_contact.added",
                        added.id,
                        sync_payload(&added),
                    )?;
                }
            }
        }
        // emit::record fires inside emit_contact.
        list(conn, reader, site_id)
    })
}

/// The contact rows that name `person`, each with its workspace: what an
/// erasure removes.
pub(super) fn of_person(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
) -> QueryResult<Vec<(i32, i32)>> {
    let Some(query) = access::contacts_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(site_contacts::user_uuid.eq(person))
        .order(site_contacts::id)
        .select((site_contacts::workspace_id, site_contacts::id))
        .load(conn)
}

/// Remove the contacts `ids`, each sent as removed, so every pool that holds
/// one drops it. The workspace must be pinned.
pub(super) fn remove(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ids: &[i32],
) -> Result<(), PlaceError> {
    access::require_writer(reader)?;
    for id in ids {
        diesel::delete(site_contacts::table.find(id)).execute(conn)?;
        // emit::record fires inside emit_contact.
        emit_contact(
            conn,
            SyncOp::Delete,
            "site_contact.removed",
            *id,
            json!({ "id": id }),
        )?;
    }
    Ok(())
}

/// Every contact `reader` sees, as sync rows: the bootstrap snapshot's.
pub fn snapshot_rows(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Value>> {
    let Some(query) = access::contacts_query(reader) else {
        return Ok(Vec::new());
    };
    Ok(query
        .order(site_contacts::id)
        .select(SiteContact::as_select())
        .load(conn)?
        .iter()
        .map(sync_payload)
        .collect())
}
