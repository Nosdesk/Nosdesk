//! Clients: the organisations a workspace serves, NetBox's tenants
//! (location 1.2, P14).
//!
//! A client is a label on sites, people, assets and tickets, never a level
//! of the place tree. It is the soft wall inside a workspace: the reader
//! rule in [`super::access`] gives a requester their own client's sites and
//! nothing of another client's. The workspace stays the hard wall.
//!
//! **Membership.** A person of a workspace belongs to at most one client
//! there (`user_profiles.client_id`, decision A4), set:
//!
//! - by staff, by hand ([`set_person_client`]): their own record, trusted;
//! - by a domain, only once the workspace trusts the person's mail address
//!   at `vouched` or better ([`assign_by_domain`], decision A5): when that
//!   trust is earned (`repository::addresses` calls it), and when a domain
//!   is added to a client ([`replace_domains`]). Never on inbound mail
//!   alone, or anyone could send from `x@acme.com` and inherit Acme's sites;
//! - by an import (`import`).
//!
//! A domain assignment never replaces a client someone already has, and a
//! domain taken off a client takes back only the people it brought in.
//!
//! **Tickets** take a client once, when they open ([`for_new_ticket`]); staff
//! change it after. **Assets** take one only explicitly (decision A13).
//!
//! A change to someone's client changes what they may see, so it records
//! `user.access_changed` for them: their live streams end and their next
//! delta takes a fresh snapshot. The workspace's first client closes its
//! unassigned sites to requesters, and a site moved between clients changes
//! who sees it; both send the sites again, so each viewer's sync decides it
//! anew ([`super::access::retracts`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::Utc;
use diesel::dsl::count_star;
use diesel::prelude::*;
use diesel::QueryResult;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{check_len, required_name, trimmed, PlaceError, CODE_MAX, NOTES_MAX};
use crate::db::DbConnection;
use crate::models::{
    Client, ClientChanges, ClientDomain, ClientSource, NewClient, NewClientDomain, SiteSource,
    SyncAggregate, SyncOp,
};
use crate::repository::addresses::{self, Trust};
use crate::schema::{assets, client_domains, clients, sites, tickets, user_profiles};
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// The longest client name and external reference, in characters.
pub const CLIENT_NAME_MAX: usize = 200;
const EXTERNAL_REF_MAX: usize = 255;

/// A new client, as a caller gives it.
#[derive(Debug, Default, Clone)]
pub struct ClientInput {
    pub name: String,
    pub code: Option<String>,
    pub notes: Option<String>,
    pub external_ref: Option<String>,
    pub source: Option<SiteSource>,
    pub import_job_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
}

/// An edit. `None` leaves a field; `Some(None)` clears it.
#[derive(Debug, Default)]
pub struct ClientEdit {
    pub name: Option<String>,
    pub code: Option<Option<String>>,
    pub notes: Option<Option<String>>,
    pub external_ref: Option<Option<String>>,
}

fn optional_text(
    field: &'static str,
    value: Option<String>,
    max: usize,
) -> Result<Option<String>, PlaceError> {
    let value = trimmed(value);
    check_len(field, value.as_deref(), max)?;
    Ok(value)
}

impl ClientInput {
    fn validate(self) -> Result<NewClient, PlaceError> {
        Ok(NewClient {
            name: required_name("name", &self.name, CLIENT_NAME_MAX)?,
            code: optional_text("code", self.code, CODE_MAX)?,
            notes: optional_text("notes", self.notes, NOTES_MAX)?,
            external_ref: optional_text("external_ref", self.external_ref, EXTERNAL_REF_MAX)?,
            source: self
                .source
                .unwrap_or(SiteSource::Manual)
                .as_str()
                .to_string(),
            import_job_id: self.import_job_id,
            created_by: self.created_by,
        })
    }
}

impl ClientEdit {
    fn validate(self) -> Result<ClientChanges, PlaceError> {
        let text = |field, value: Option<Option<String>>, max| {
            value.map(|v| optional_text(field, v, max)).transpose()
        };
        Ok(ClientChanges {
            name: self
                .name
                .map(|n| required_name("name", &n, CLIENT_NAME_MAX))
                .transpose()?,
            code: text("code", self.code, CODE_MAX)?,
            notes: text("notes", self.notes, NOTES_MAX)?,
            external_ref: text("external_ref", self.external_ref, EXTERNAL_REF_MAX)?,
            archived_at: None,
        })
    }
}

/// Check a new client's fields as [`create`] does, writing nothing: an
/// import's plan refuses what its commit would.
pub fn check_input(input: ClientInput) -> Result<(), PlaceError> {
    input.validate().map(|_| ())
}

/// The sync payload of a client: its name and code, never its notes. Staff
/// receive every client, a requester their own.
pub fn sync_payload(client: &Client) -> Value {
    json!({
        "id": client.id,
        "name": client.name,
        "code": client.code,
        "archived_at": client.archived_at,
        "updated_at": client.updated_at,
    })
}

/// A client as the REST routes give it to staff: the row, notes included.
pub fn rest_json(client: &Client) -> Value {
    json!(client)
}

/// A client as a requester is given their own: its name and code.
pub fn requester_json(client: &Client) -> Value {
    json!({
        "id": client.id,
        "name": client.name,
        "code": client.code,
    })
}

/// A client as `reader` is given it.
pub fn json_for(client: &Client, reader: &PlaceReader) -> Value {
    if reader.sees_everything() {
        rest_json(client)
    } else {
        requester_json(client)
    }
}

// place-reader-exempt: sends the record of a client its caller already read and locked under its reader
fn emit_client(
    conn: &mut DbConnection,
    op: SyncOp,
    event_type: &'static str,
    client: &Client,
) -> QueryResult<()> {
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::Client,
            aggregate_id: client.id.to_string(),
            op,
            event_type,
            data: sync_payload(client),
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;
    Ok(())
}

/// The clients `reader` sees, by name: live ones, and archived ones too
/// when asked.
pub fn list(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    include_archived: bool,
) -> QueryResult<Vec<Client>> {
    let Some(mut query) = access::clients_query(reader) else {
        return Ok(Vec::new());
    };
    if !include_archived {
        query = query.filter(clients::archived_at.is_null());
    }
    query
        .order((
            diesel::dsl::sql::<diesel::sql_types::Text>("lower(clients.name)"),
            clients::id,
        ))
        .select(Client::as_select())
        .load(conn)
}

/// The client `id`, when `reader` sees it.
pub fn get(conn: &mut DbConnection, reader: &PlaceReader, id: i32) -> QueryResult<Option<Client>> {
    let Some(query) = access::clients_query(reader) else {
        return Ok(None);
    };
    query
        .filter(clients::id.eq(id))
        .select(Client::as_select())
        .first(conn)
        .optional()
}

/// The client `id`, when `reader` may change it, locked against other
/// writes until the transaction ends.
fn locked(conn: &mut DbConnection, reader: &PlaceReader, id: i32) -> Result<Client, PlaceError> {
    access::require_writer(reader)?;
    get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
    Ok(clients::table
        .find(id)
        .for_no_key_update()
        .select(Client::as_select())
        .first(conn)?)
}

/// Refuse a client a writer names that isn't one of the workspace's, or is
/// archived: tickets, assets, sites and people take only a live client.
pub fn require_live(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Client, PlaceError> {
    let client = get(conn, reader, id)?.ok_or_else(|| PlaceError::Invalid {
        field: "client_id",
        message: "no such client".into(),
    })?;
    if client.archived_at.is_some() {
        return Err(PlaceError::Invalid {
            field: "client_id",
            message: "the client is archived".into(),
        });
    }
    Ok(client)
}

/// Make a client. The workspace's first one closes its sites with no client
/// to requesters (decision A8), so those sites are sent again for each
/// viewer's sync to decide.
pub fn create(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    input: ClientInput,
) -> Result<Client, PlaceError> {
    access::require_writer(reader)?;
    let new = input.validate()?;
    conn.transaction(|conn| {
        let client: Client = diesel::insert_into(clients::table)
            .values(&new)
            .returning(Client::as_returning())
            .get_result(conn)
            .map_err(client_error)?;
        // emit::record fires inside emit_client.
        emit_client(conn, SyncOp::Insert, "client.created", &client)?;
        let count: i64 = clients::table.select(count_star()).get_result(conn)?;
        if count == 1 {
            super::sites::resend_unassigned(conn, reader)?;
        }
        Ok(client)
    })
}

/// The refusals the database makes of a client write, by constraint.
fn client_error(e: diesel::result::Error) -> PlaceError {
    use diesel::result::{DatabaseErrorKind, Error};
    if let Error::DatabaseError(DatabaseErrorKind::UniqueViolation, info) = &e {
        match info.constraint_name().unwrap_or_default() {
            "clients_name_key" => return PlaceError::NameTaken,
            "clients_code_key" => return PlaceError::CodeTaken,
            "clients_external_ref_key" => return PlaceError::ExternalRefTaken,
            _ => {}
        }
    }
    PlaceError::from(e)
}

/// Edit a client. An edit that changes nothing writes nothing.
pub fn update(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    edit: ClientEdit,
) -> Result<Client, PlaceError> {
    access::require_writer(reader)?;
    let changes = edit.validate()?;
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if changes.is_empty() {
            return Ok(before);
        }
        let client: Client = diesel::update(clients::table.find(id))
            .set(&changes)
            .returning(Client::as_returning())
            .get_result(conn)
            .map_err(client_error)?;
        // emit::record fires inside emit_client.
        emit_client(conn, SyncOp::Update, "client.updated", &client)?;
        Ok(client)
    })
}

/// Archive a client: it leaves pickers and its domains bring no one in.
/// Every label stays, and its people still see its sites. Archiving an
/// archived client changes nothing.
pub fn archive(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Client, PlaceError> {
    set_archived(conn, reader, id, true)
}

/// Bring an archived client back. Refused when a live client has taken its
/// name.
pub fn restore(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Client, PlaceError> {
    set_archived(conn, reader, id, false)
}

fn set_archived(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    archived: bool,
) -> Result<Client, PlaceError> {
    conn.transaction(|conn| {
        let before = locked(conn, reader, id)?;
        if before.archived_at.is_some() == archived {
            return Ok(before);
        }
        let at = archived.then(Utc::now);
        let client: Client = diesel::update(clients::table.find(id))
            .set(clients::archived_at.eq(at))
            .returning(Client::as_returning())
            .get_result(conn)
            .map_err(client_error)?;
        let event = if archived {
            "client.archived"
        } else {
            "client.restored"
        };
        // emit::record fires inside emit_client.
        emit_client(conn, SyncOp::Update, event, &client)?;
        Ok(client)
    })
}

/// Every client `reader` sees, archived ones too, as sync rows: the
/// bootstrap snapshot's.
pub fn snapshot_rows(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Value>> {
    let Some(query) = access::clients_query(reader) else {
        return Ok(Vec::new());
    };
    Ok(query
        .order(clients::id)
        .select(Client::as_select())
        .load(conn)?
        .iter()
        .map(sync_payload)
        .collect())
}

/// Whether `reader` sees a live client: the `has_clients` capability flag.
pub fn has_clients(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<bool> {
    let Some(query) = access::clients_query(reader) else {
        return Ok(false);
    };
    Ok(query
        .filter(clients::archived_at.is_null())
        .select(clients::id)
        .first::<i32>(conn)
        .optional()?
        .is_some())
}

/// Which of `ids` are clients of the workspace `reader` sees, archived or
/// not: what a rule condition naming one checks.
pub fn existing(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ids: &[i32],
) -> QueryResult<Vec<i32>> {
    let Some(query) = access::clients_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(clients::id.eq_any(ids.to_vec()))
        .select(clients::id)
        .load(conn)
}

/// Clients by name for an import: the external reference, else a live
/// client's name, ignoring case. Staff and the system only.
pub fn find_for_import(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    external_ref: &str,
    name: &str,
) -> QueryResult<Option<Client>> {
    if !reader.sees_everything() {
        return Ok(None);
    }
    let by_ref = clients::table
        .filter(clients::external_ref.eq(external_ref))
        .select(Client::as_select())
        .first(conn)
        .optional()?;
    if by_ref.is_some() {
        return Ok(by_ref);
    }
    clients::table
        .filter(clients::archived_at.is_null())
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("lower(clients.name) = lower(")
                .bind::<diesel::sql_types::Text, _>(name.trim().to_string())
                .sql(")"),
        )
        .select(Client::as_select())
        .first(conn)
        .optional()
}

// ---------------------------------------------------------------------------
// Domains
// ---------------------------------------------------------------------------

/// A client's domains, by name. Staff only: a domain says who joins.
pub fn domains(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<Vec<ClientDomain>, PlaceError> {
    access::require_writer(reader)?;
    get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
    Ok(client_domains::table
        .filter(client_domains::client_id.eq(id))
        .order(client_domains::domain)
        .select(ClientDomain::as_select())
        .load(conn)?)
}

/// What one of a client's domains means for the people at it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DomainPeople {
    pub domain: String,
    /// Added by this change (false: it was the client's already).
    pub added: bool,
    /// Join the client now: their address there is trusted and they have no
    /// client.
    pub joining: usize,
    /// At the domain with no client, whose address the workspace doesn't
    /// trust yet: they join once it does.
    pub waiting: usize,
    /// At the domain in another client already, which a domain never
    /// replaces. People already in this client are in no count.
    pub elsewhere: usize,
}

/// What replacing a client's domains does: per domain kept or added, who
/// joins and who waits; per domain taken off, how many leave.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DomainChange {
    pub domains: Vec<DomainPeople>,
    pub removed: Vec<String>,
    /// People a removed domain had brought in, who leave the client.
    pub leaving: usize,
    /// Nothing was written: the answer previews the change.
    pub preview: bool,
}

// sync-audit-only: a client's domains are in no sync record (staff read them over REST); the people a change moves are sent by write_person_client
/// Replace client `id`'s domains with `wanted`, or, with `preview`, say what
/// that would do and write nothing (the Clients page's "12 people at
/// acme.com will join Acme"). Each domain is lowercased and checked; a
/// free-mail domain, one of the workspace's own (`organisation_domains`)
/// and one another client has are refused. People at an added domain whose
/// address the workspace trusts at `vouched` or better, and who have no
/// client, join; people a removed domain brought in leave.
pub fn replace_domains(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    wanted: &[String],
    created_by: Option<Uuid>,
    preview: bool,
) -> Result<DomainChange, PlaceError> {
    access::require_writer(reader)?;
    let wanted =
        crate::utils::email_domains::clean_domains(wanted).map_err(|e| PlaceError::Invalid {
            field: "domains",
            message: e.to_string(),
        })?;
    conn.transaction(|conn| {
        let client = locked(conn, reader, id)?;
        let ours = crate::repository::site_settings::organisation_domains(conn)?;
        if let Some(own) = wanted.iter().find(|d| ours.contains(d)) {
            return Err(PlaceError::Invalid {
                field: "domains",
                message: format!("{own} is one of this workspace's own domains"),
            });
        }
        let taken: Vec<(String, i32)> = client_domains::table
            .filter(client_domains::domain.eq_any(&wanted))
            .filter(client_domains::client_id.ne(id))
            .select((client_domains::domain, client_domains::client_id))
            .load(conn)?;
        if let Some((domain, _)) = taken.first() {
            return Err(PlaceError::Invalid {
                field: "domains",
                message: format!("{domain} names another client"),
            });
        }
        let current: BTreeSet<String> = client_domains::table
            .filter(client_domains::client_id.eq(id))
            .select(client_domains::domain)
            .load::<String>(conn)?
            .into_iter()
            .collect();
        let wanted_set: BTreeSet<String> = wanted.iter().cloned().collect();
        let removed: Vec<String> = current.difference(&wanted_set).cloned().collect();
        let workspace_id = client.workspace_id;

        let mut change = DomainChange {
            preview,
            removed: removed.clone(),
            ..Default::default()
        };
        // Who a removed domain brought in, and who each kept or added
        // domain brings in now.
        let leaving = people_from_domains(conn, workspace_id, id, &removed)?;
        change.leaving = leaving.len();
        let mut joining: Vec<Uuid> = Vec::new();
        for domain in &wanted {
            let at = addresses::people_at_domain(conn, workspace_id, domain)?;
            let profiles = clients_of(conn, &at.iter().map(|(u, _)| *u).collect::<Vec<_>>())?;
            let mut people = DomainPeople {
                domain: domain.clone(),
                added: !current.contains(domain),
                ..Default::default()
            };
            for (person, trusted) in at {
                let current = profiles
                    .get(&person)
                    .copied()
                    .flatten()
                    .filter(|_| !leaving.contains(&person));
                if current == Some(id) {
                    // In the client already: the domain changes nothing.
                    continue;
                }
                if current.is_some() {
                    people.elsewhere += 1;
                } else if trusted && client.archived_at.is_none() {
                    people.joining += 1;
                    joining.push(person);
                } else {
                    people.waiting += 1;
                }
            }
            change.domains.push(people);
        }
        if preview {
            return Ok(change);
        }

        if !removed.is_empty() {
            diesel::delete(
                client_domains::table
                    .filter(client_domains::client_id.eq(id))
                    .filter(client_domains::domain.eq_any(&removed)),
            )
            .execute(conn)?;
        }
        let added: Vec<NewClientDomain> = wanted
            .iter()
            .filter(|d| !current.contains(*d))
            .map(|d| NewClientDomain {
                client_id: id,
                domain: d.clone(),
                created_by,
            })
            .collect();
        if !added.is_empty() {
            diesel::insert_into(client_domains::table)
                .values(&added)
                .execute(conn)?;
        }
        for person in leaving {
            write_person_client(conn, workspace_id, person, None, None)?;
        }
        for person in joining {
            write_person_client(
                conn,
                workspace_id,
                person,
                Some(id),
                Some(ClientSource::Domain),
            )?;
        }
        Ok(change)
    })
}

/// The people of client `client_id` who joined it by one of `domains`: their
/// source is `domain` and their mail address is at one of them.
// place-reader-exempt: a read for a writer that holds the client's lock under its reader
fn people_from_domains(
    conn: &mut DbConnection,
    workspace_id: i32,
    client_id: i32,
    domains: &[String],
) -> QueryResult<BTreeSet<Uuid>> {
    if domains.is_empty() {
        return Ok(BTreeSet::new());
    }
    let members: Vec<Uuid> = user_profiles::table
        .filter(user_profiles::client_id.eq(client_id))
        .filter(user_profiles::client_source.eq(ClientSource::Domain.as_str()))
        .select(user_profiles::user_uuid)
        .load(conn)?;
    let mail = addresses::mail_addresses(conn, workspace_id, &members)?;
    Ok(members
        .into_iter()
        .filter(|u| {
            mail.get(u)
                .and_then(|m| domain_of(m))
                .is_some_and(|d| domains.iter().any(|x| domain_matches(&d, x)))
        })
        .collect())
}

/// The domain part of a mail address, lowercased.
fn domain_of(email: &str) -> Option<String> {
    email
        .rsplit_once('@')
        .map(|(_, d)| d.trim().trim_end_matches('.').to_ascii_lowercase())
        .filter(|d| !d.is_empty())
}

/// Whether an address at `domain` is at a client's `listed` domain: the
/// same domain, as share-by-domain compares them. A subdomain is a domain of
/// its own to list.
fn domain_matches(domain: &str, listed: &str) -> bool {
    domain == listed
}

/// The live client whose domain `email` is at.
// place-reader-exempt: a lookup for the system's writers (domain joins, a new ticket's client)
fn client_for_address(conn: &mut DbConnection, email: &str) -> QueryResult<Option<i32>> {
    let Some(domain) = domain_of(email) else {
        return Ok(None);
    };
    let candidates = vec![domain];
    let rows: Vec<(String, i32)> = client_domains::table
        .inner_join(
            clients::table.on(clients::id
                .eq(client_domains::client_id)
                .and(clients::workspace_id.eq(client_domains::workspace_id))),
        )
        .filter(client_domains::domain.eq_any(&candidates))
        .filter(clients::archived_at.is_null())
        .select((client_domains::domain, client_domains::client_id))
        .load(conn)?;
    let by_domain: HashMap<String, i32> = rows.into_iter().collect();
    Ok(candidates.iter().find_map(|d| by_domain.get(d).copied()))
}

// ---------------------------------------------------------------------------
// People
// ---------------------------------------------------------------------------

/// The client each of `people` belongs to in the pinned workspace, named by
/// the pin rather than left to row security: webhook delivery reads past it.
// place-reader-exempt: profile reads for writers and previews that already hold a staff or system reader
fn clients_of(conn: &mut DbConnection, people: &[Uuid]) -> QueryResult<HashMap<Uuid, Option<i32>>> {
    if people.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(user_profiles::table
        .filter(
            user_profiles::workspace_id
                .nullable()
                .eq(crate::repository::pinned_workspace().nullable()),
        )
        .filter(user_profiles::user_uuid.eq_any(people))
        .select((user_profiles::user_uuid, user_profiles::client_id))
        .load::<(Uuid, Option<i32>)>(conn)?
        .into_iter()
        .collect())
}

/// The client `person` belongs to here, and how they came to, as `reader`
/// may see it: staff see anyone's, a requester only their own.
pub fn client_of(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
) -> QueryResult<Option<(i32, ClientSource)>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => {}
        PlaceReader::Requester { user } if *user == person => {}
        PlaceReader::Requester { .. } => return Ok(None),
    }
    let row: Option<(Option<i32>, Option<String>)> = user_profiles::table
        .filter(user_profiles::user_uuid.eq(person))
        .select((user_profiles::client_id, user_profiles::client_source))
        .first(conn)
        .optional()?;
    Ok(row.and_then(|(client, source)| {
        Some((
            client?,
            source
                .as_deref()
                .and_then(ClientSource::parse)
                .unwrap_or(ClientSource::Manual),
        ))
    }))
}

/// The clients of every one of `people` here, for staff: a contact card, a
/// person's sync row, the rules engine.
pub fn clients_of_people(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, i32>> {
    if !reader.sees_everything() {
        return Ok(HashMap::new());
    }
    Ok(clients_of(conn, people)?
        .into_iter()
        .filter_map(|(u, c)| c.map(|c| (u, c)))
        .collect())
}

/// Write `person`'s client in `workspace_id`, making their profile row if
/// they have none, and tell their sessions: `user.updated` for their row,
/// and `user.access_changed`, since the places they may see changed. Writes
/// nothing when the client is the same. A work site that no longer fits the
/// new client is cleared in the same write
/// ([`super::work_sites::clear_unfit`]).
// place-reader-exempt: the one writer of a person's client, reached only through functions that check their reader
fn write_person_client(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    client: Option<i32>,
    source: Option<ClientSource>,
) -> QueryResult<bool> {
    crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
        let before = clients_of(conn, &[person])?.remove(&person).flatten();
        let source = client.and(source).map(|s| s.as_str().to_string());
        if before == client {
            // Same client: keep how they came to it unless staff now say so.
            if client.is_some() && source.as_deref() == Some(ClientSource::Manual.as_str()) {
                diesel::update(user_profiles::table.filter(user_profiles::user_uuid.eq(person)))
                    .set(user_profiles::client_source.eq(source))
                    .execute(conn)?;
            }
            return Ok(false);
        }
        diesel::insert_into(user_profiles::table)
            .values((
                user_profiles::user_uuid.eq(person),
                user_profiles::custom_fields.eq(json!({})),
                user_profiles::directory_synced.eq(false),
                user_profiles::client_id.eq(client),
                user_profiles::client_source.eq(&source),
            ))
            .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
            .do_update()
            .set((
                user_profiles::client_id.eq(client),
                user_profiles::client_source.eq(&source),
            ))
            .execute(conn)?;
        // Where they work goes with the old client when it was that
        // client's site, or when it doesn't fit the new one: carried by the
        // same `user.updated`.
        super::work_sites::clear_unfit(conn, &PlaceReader::System, person, before, client)?;
        crate::repository::users::emit_user_updated_in(conn, workspace_id, person)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::User,
                aggregate_id: person.to_string(),
                op: SyncOp::Update,
                event_type: crate::repository::documentation::ACCESS_CHANGED,
                data: json!({ "uuid": person }),
                groups: groups::private_to_user(person),
                causation_id: None,
            },
        )?;
        Ok(true)
    })
}

/// Set `person`'s client here by hand (`client_id` `None` takes them out of
/// theirs). Staff only: it is their own record, so it is trusted whatever
/// the person's address. `person` must be one of the workspace's people,
/// and the client live. Answers whether anything changed.
pub fn set_person_client(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
    client_id: Option<i32>,
    source: ClientSource,
) -> Result<bool, PlaceError> {
    access::require_writer(reader)?;
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Err(PlaceError::UnknownPerson);
    };
    if !crate::repository::directory::people_among(conn, workspace_id, &[person])?.contains(&person)
    {
        return Err(PlaceError::UnknownPerson);
    }
    conn.transaction(|conn| {
        if let Some(id) = client_id {
            require_live(conn, reader, id)?;
        }
        Ok(write_person_client(
            conn,
            workspace_id,
            person,
            client_id,
            Some(source),
        )?)
    })
}

/// Bring `person` into the client whose domain their mail address in
/// `workspace_id` is at, when the workspace trusts that address at `vouched`
/// or better and they have no client yet (decision A5). Called when that
/// trust is earned: a portal proof, requester sign-in, a directory sync. A
/// staff or system reader only. Answers the client they joined.
pub fn assign_by_domain(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    person: Uuid,
) -> QueryResult<Option<i32>> {
    if !reader.sees_everything() {
        return Ok(None);
    }
    crate::sync::session::with_workspace_pinned(conn, workspace_id, |conn| {
        if clients_of(conn, &[person])?
            .remove(&person)
            .flatten()
            .is_some()
        {
            return Ok(None);
        }
        let Some(email) =
            addresses::trusted_mail_address(conn, workspace_id, person, Trust::Vouched)?
        else {
            return Ok(None);
        };
        let Some(client) = client_for_address(conn, &email)? else {
            return Ok(None);
        };
        write_person_client(
            conn,
            workspace_id,
            person,
            Some(client),
            Some(ClientSource::Domain),
        )?;
        Ok(Some(client))
    })
}

/// The client a new ticket takes (architecture 5.2), in order:
///
/// 1. the client of the site the ticket's place is at;
/// 2. the requester's client;
/// 3. the live client whose domain the requester's mail address is at, at
///    any trust. This tags staff's metadata and grants nothing: the
///    requester's places come from their own client, never a ticket's;
/// 4. none.
pub fn for_new_ticket(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    requester: Option<Uuid>,
    site_id: Option<i32>,
) -> QueryResult<Option<i32>> {
    if !reader.sees_everything() {
        return Ok(None);
    }
    if let Some(site) = site_id {
        let client: Option<Option<i32>> = sites::table
            .find(site)
            .select(sites::client_id)
            .first(conn)
            .optional()?;
        if let Some(Some(client)) = client {
            return Ok(Some(client));
        }
    }
    let Some(requester) = requester else {
        return Ok(None);
    };
    if let Some(client) = clients_of(conn, &[requester])?.remove(&requester).flatten() {
        return Ok(Some(client));
    }
    match addresses::mail_address_here(conn, requester)? {
        Some(email) => client_for_address(conn, &email),
        None => Ok(None),
    }
}

// ---------------------------------------------------------------------------
// Assets
// ---------------------------------------------------------------------------

/// Set whose equipment asset `asset_id` is: a live client, or none for the
/// workspace's own. Explicit, never inferred from where the asset stands
/// (decision A13): an MSP's loaner at a client's site stays the MSP's. The
/// UI offers the target site's client on create and on the first move. A
/// staff reader only.
pub fn set_asset_client(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    asset_id: i32,
    client_id: Option<i32>,
) -> Result<crate::models::Asset, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        // The lifecycle's lock, so this and a status change serialise.
        let before: Option<crate::models::Asset> = assets::table
            .find(asset_id)
            .for_no_key_update()
            .first(conn)
            .optional()?;
        let before = before.ok_or(PlaceError::NotFound)?;
        if before.client_id == client_id {
            return Ok(before);
        }
        if let Some(id) = client_id {
            require_live(conn, reader, id)?;
        }
        Ok(crate::repository::assets::set_client(
            conn, asset_id, client_id,
        )?)
    })
}

// ---------------------------------------------------------------------------
// Imports: another helpdesk's organizations
// ---------------------------------------------------------------------------

/// The external reference a helpdesk import keeps an organization under: the
/// source, its account and the organization's id there, so two accounts
/// imported into one workspace never collide and a rerun finds its own.
pub fn import_ref(source: &str, instance: &str, organization_id: &str) -> String {
    format!("{source}:{instance}:{organization_id}")
}

/// The client kept under `external_ref`, archived or not. Staff and the
/// system only.
pub fn by_external_ref(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    external_ref: &str,
) -> QueryResult<Option<Client>> {
    if !reader.sees_everything() {
        return Ok(None);
    }
    clients::table
        .filter(clients::external_ref.eq(external_ref))
        .select(Client::as_select())
        .first(conn)
        .optional()
}

/// An organization another helpdesk had, as an import brings it across.
#[derive(Debug, Clone)]
pub struct OrganizationImport {
    pub external_ref: String,
    pub name: String,
    pub domains: Vec<String>,
    pub import_job_id: Uuid,
    pub created_by: Option<Uuid>,
}

/// What became of one organization.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportedClient {
    pub client_id: i32,
    /// Made by this run (false: found by its reference or its name).
    pub created: bool,
    pub domains_added: usize,
    /// Domains not kept, each with why: free mail, the workspace's own,
    /// another client's, or not a domain.
    pub domains_refused: Vec<(String, String)>,
    /// People at an added domain whose address the workspace trusts, who
    /// joined.
    pub joined: usize,
}

// sync-audit-only: the client is sent by create and the people a domain brings in by write_person_client; its domains are in no sync record
/// Bring an organization across as a client: the one kept under its
/// reference, else the live client of its name, else a new one. Its domains
/// are stored and bring in only people whose address the workspace already
/// trusts at `vouched` or better (decision A5); everyone else joins once it
/// does. A domain that can't be kept is reported, never an error.
pub fn import_organization(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    org: &OrganizationImport,
) -> Result<ImportedClient, PlaceError> {
    access::require_writer(reader)?;
    conn.transaction(|conn| {
        let found = match by_external_ref(conn, reader, &org.external_ref)? {
            Some(c) => Some(c),
            None => find_for_import(conn, reader, &org.external_ref, &org.name)?,
        };
        let (client, created) = match found {
            Some(c) => (c, false),
            None => {
                let new = ClientInput {
                    name: org.name.clone(),
                    external_ref: Some(org.external_ref.clone()),
                    source: Some(SiteSource::Import),
                    import_job_id: Some(org.import_job_id),
                    created_by: org.created_by,
                    ..Default::default()
                };
                (create(conn, reader, new)?, true)
            }
        };
        let mut out = ImportedClient {
            client_id: client.id,
            created,
            ..Default::default()
        };
        let ours = crate::repository::site_settings::organisation_domains(conn)?;
        let mut added = Vec::new();
        for raw in &org.domains {
            let domain = match crate::utils::email_domains::clean_domains(std::slice::from_ref(raw))
            {
                Ok(mut d) if d.len() == 1 => d.remove(0),
                Ok(_) => continue,
                Err(e) => {
                    out.domains_refused.push((raw.clone(), e.to_string()));
                    continue;
                }
            };
            if ours.contains(&domain) {
                out.domains_refused
                    .push((domain, "one of this workspace's own domains".into()));
                continue;
            }
            let holder: Option<i32> = client_domains::table
                .filter(client_domains::domain.eq(&domain))
                .select(client_domains::client_id)
                .first(conn)
                .optional()?;
            match holder {
                Some(id) if id == client.id => {}
                Some(_) => out
                    .domains_refused
                    .push((domain, "another client's domain".into())),
                None => {
                    diesel::insert_into(client_domains::table)
                        .values(&NewClientDomain {
                            client_id: client.id,
                            domain: domain.clone(),
                            created_by: org.created_by,
                        })
                        .execute(conn)?;
                    out.domains_added += 1;
                    added.push(domain);
                }
            }
        }
        if client.archived_at.is_none() {
            for domain in &added {
                let at = addresses::people_at_domain(conn, client.workspace_id, domain)?;
                let people: Vec<Uuid> = at.iter().map(|(u, _)| *u).collect();
                let current = clients_of(conn, &people)?;
                for (person, trusted) in at {
                    let free = current.get(&person).is_none_or(|c| c.is_none());
                    if trusted
                        && free
                        && write_person_client(
                            conn,
                            client.workspace_id,
                            person,
                            Some(client.id),
                            Some(ClientSource::Domain),
                        )?
                    {
                        out.joined += 1;
                    }
                }
            }
        }
        Ok(out)
    })
}

/// What an import did with one person's organization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportedMembership {
    /// They joined the client.
    Joined,
    /// They had a client here already, which an import never replaces.
    Kept,
    /// Their address is at one of the client's domains and the workspace
    /// doesn't trust it yet: the source may have joined them on an
    /// unverified sender, so they join once the address is trusted.
    Waiting,
}

/// Put `person` in client `client_id` as the source had them, unless they
/// have a client already or the membership could rest on an unverified
/// sender (their address is at one of the client's domains and the
/// workspace's trust in it is below `vouched`; the domain brings them in
/// once it is trusted). A staff or system reader only.
pub fn import_membership(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
    client_id: i32,
) -> Result<ImportedMembership, PlaceError> {
    access::require_writer(reader)?;
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Err(PlaceError::UnknownPerson);
    };
    if clients_of(conn, &[person])?
        .remove(&person)
        .flatten()
        .is_some()
    {
        return Ok(ImportedMembership::Kept);
    }
    let domains: Vec<String> = client_domains::table
        .filter(client_domains::client_id.eq(client_id))
        .select(client_domains::domain)
        .load(conn)?;
    if let Some(email) = addresses::mail_address(conn, workspace_id, person)? {
        let at_domain = domain_of(&email)
            .is_some_and(|d| domains.iter().any(|listed| domain_matches(&d, listed)));
        let trusted =
            addresses::trusted_mail_address(conn, workspace_id, person, Trust::Vouched)?.is_some();
        if at_domain && !trusted {
            return Ok(ImportedMembership::Waiting);
        }
    }
    write_person_client(
        conn,
        workspace_id,
        person,
        Some(client_id),
        Some(ClientSource::Import),
    )?;
    Ok(ImportedMembership::Joined)
}

// ---------------------------------------------------------------------------
// The client's brief
// ---------------------------------------------------------------------------

/// A client at a glance, for staff: who it is, its domains, and how much of
/// the workspace carries its label.
#[derive(Debug, Clone, Serialize)]
pub struct ClientBrief {
    pub client: Value,
    pub domains: Vec<String>,
    pub counts: ClientCounts,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ClientCounts {
    /// Live sites.
    pub sites: i64,
    /// People of the workspace in the client, by how they came to it.
    pub people: i64,
    pub people_by_source: BTreeMap<String, i64>,
    pub assets: i64,
    pub open_tickets: i64,
}

/// Client `id`'s brief. Staff only; anyone else reads it as not found.
pub fn brief(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> Result<ClientBrief, PlaceError> {
    access::require_writer(reader)?;
    let client = get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
    let domains = domains(conn, reader, id)?
        .into_iter()
        .map(|d| d.domain)
        .collect();
    let sites: i64 = sites::table
        .filter(sites::client_id.eq(id))
        .filter(sites::archived_at.is_null())
        .select(count_star())
        .get_result(conn)?;
    let people: Vec<(Option<String>, i64)> = user_profiles::table
        .filter(user_profiles::client_id.eq(id))
        .group_by(user_profiles::client_source)
        .select((user_profiles::client_source, count_star()))
        .load(conn)?;
    let assets: i64 = assets::table
        .filter(assets::client_id.eq(id))
        .select(count_star())
        .get_result(conn)?;
    let open_tickets: i64 = tickets::table
        .filter(tickets::client_id.eq(id))
        .filter(tickets::closed_at.is_null())
        .select(count_star())
        .get_result(conn)?;
    let mut counts = ClientCounts {
        sites,
        assets,
        open_tickets,
        ..Default::default()
    };
    for (source, n) in people {
        counts.people += n;
        counts
            .people_by_source
            .insert(source.unwrap_or_else(|| "manual".into()), n);
    }
    Ok(ClientBrief {
        client: rest_json(&client),
        domains,
        counts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_is_trimmed_and_checked() {
        let new = ClientInput {
            name: "  Acme Freight ".into(),
            code: Some(" ".into()),
            ..Default::default()
        }
        .validate()
        .expect("valid");
        assert_eq!(new.name, "Acme Freight");
        assert_eq!(new.code, None);
        assert_eq!(new.source, "manual");
        assert!(matches!(
            ClientInput::default().validate(),
            Err(PlaceError::Required("name"))
        ));
        assert!(matches!(
            ClientInput {
                name: "A".into(),
                code: Some("x".repeat(33)),
                ..Default::default()
            }
            .validate(),
            Err(PlaceError::TooLong { field: "code", .. })
        ));
        assert!(ClientEdit::default().validate().expect("valid").is_empty());
    }

    #[test]
    fn an_address_is_at_its_own_domain_only() {
        assert_eq!(domain_of("Jo@Acme.COM").as_deref(), Some("acme.com"));
        assert_eq!(domain_of("nobody"), None);
        assert!(domain_matches("acme.com", "acme.com"));
        assert!(!domain_matches("sydney.acme.com", "acme.com"));
        assert!(!domain_matches("notacme.com", "acme.com"));
        assert!(!domain_matches("acme.com", "sydney.acme.com"));
    }

    #[test]
    fn a_requester_is_given_a_clients_name_and_code_only() {
        let client = Client {
            id: 3,
            workspace_id: 1,
            name: "Acme Freight".into(),
            code: Some("ACME".into()),
            notes: Some("Gate code 4412".into()),
            external_ref: Some("zendesk:9".into()),
            source: "import".into(),
            import_job_id: None,
            archived_at: None,
            created_at: Utc::now(),
            created_by: None,
            updated_at: Utc::now(),
        };
        let theirs = json_for(&client, &PlaceReader::Requester { user: Uuid::nil() });
        assert_eq!(
            theirs,
            json!({ "id": 3, "name": "Acme Freight", "code": "ACME" })
        );
        let staff = json_for(&client, &PlaceReader::Staff);
        assert_eq!(staff["notes"], "Gate code 4412");
        assert!(!sync_payload(&client).to_string().contains("Gate code"));
    }
}
