//! The helpdesk import's id map: every record brought across from another
//! helpdesk, and the Nosdesk row it became.
//!
//! It is what makes an import safe to run again. A run that died resumes at
//! the first unmapped ticket; a rerun skips what landed and appends only the
//! new replies; a reply finds its ticket and an author their account. It
//! outlives the import job and its pruning, for the life of the workspace.

use std::collections::HashMap;

use chrono::NaiveDateTime;
use diesel::prelude::*;
use diesel::QueryResult;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::schema::import_source_ids;

/// What a mapped record is. Stored as text; the variants are the whole set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Entity {
    Person,
    Ticket,
    Comment,
    Attachment,
    Category,
    /// A person's profile fill (organization, phone) was done: source id the
    /// person, target their account. Done once, so a value cleared here
    /// stays cleared.
    Profile,
    /// The phone a profile fill added: source id the person, target the
    /// phone row.
    Phone,
}

impl Entity {
    pub fn as_str(self) -> &'static str {
        match self {
            Entity::Person => "person",
            Entity::Ticket => "ticket",
            Entity::Comment => "comment",
            Entity::Attachment => "attachment",
            Entity::Category => "category",
            Entity::Profile => "profile",
            Entity::Phone => "phone",
        }
    }
}

/// The entities that hang off a person's mapping and go with it.
const PERSON_ENTITIES: [Entity; 3] = [Entity::Person, Entity::Profile, Entity::Phone];

/// Which source instance a lookup is about, in which workspace:
/// `("zendesk", "acme")` brought into workspace 3. Every read and write
/// names the workspace itself rather than leaving it to row security.
#[derive(Debug, Clone, Copy)]
pub struct Scope<'a> {
    pub workspace_id: i32,
    pub source: &'a str,
    pub instance: &'a str,
}

/// The person id the source's placeholder author is mapped under: not a
/// shape any source uses for its own ids.
pub const PLACEHOLDER_PERSON: &str = "~placeholder";

#[derive(Debug, Insertable)]
#[diesel(table_name = import_source_ids)]
struct NewSourceId<'a> {
    workspace_id: i32,
    source: &'a str,
    source_scope: &'a str,
    entity: &'a str,
    source_id: &'a str,
    target_id: &'a str,
    job_id: Uuid,
    source_updated_at: Option<NaiveDateTime>,
}

/// The Nosdesk id `source_id` became, if it has been brought across.
pub fn target_of(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    entity: Entity,
    source_id: &str,
) -> QueryResult<Option<String>> {
    import_source_ids::table
        .filter(import_source_ids::workspace_id.eq(scope.workspace_id))
        .filter(import_source_ids::source.eq(scope.source))
        .filter(import_source_ids::source_scope.eq(scope.instance))
        .filter(import_source_ids::entity.eq(entity.as_str()))
        .filter(import_source_ids::source_id.eq(source_id))
        .select(import_source_ids::target_id)
        .first(conn)
        .optional()
}

/// The Nosdesk ids of those of `source_ids` already brought across, keyed by
/// source id. One query for a batch.
pub fn targets_of(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    entity: Entity,
    source_ids: &[String],
) -> QueryResult<HashMap<String, String>> {
    if source_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(String, String)> = import_source_ids::table
        .filter(import_source_ids::workspace_id.eq(scope.workspace_id))
        .filter(import_source_ids::source.eq(scope.source))
        .filter(import_source_ids::source_scope.eq(scope.instance))
        .filter(import_source_ids::entity.eq(entity.as_str()))
        .filter(import_source_ids::source_id.eq_any(source_ids))
        .select((import_source_ids::source_id, import_source_ids::target_id))
        .load(conn)?;
    Ok(rows.into_iter().collect())
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    n: i64,
}

// sync-audit-only: read-only (counts the workspace's tickets the map doesn't name)
/// How many of the workspace's tickets this source didn't bring: its own,
/// or another import's. Zero means the source's numbers can't collide with
/// anything but themselves, however many of its tickets were deleted here.
pub fn other_tickets(conn: &mut DbConnection, scope: Scope<'_>) -> QueryResult<i64> {
    diesel::sql_query(
        "SELECT count(*) AS n FROM tickets t \
         WHERE t.workspace_id = $1 AND NOT EXISTS ( \
             SELECT 1 FROM import_source_ids m \
             WHERE m.workspace_id = $1 AND m.source = $2 AND m.source_scope = $3 \
               AND m.entity = 'ticket' AND m.target_id = t.id::text)",
    )
    .bind::<diesel::sql_types::Integer, _>(scope.workspace_id)
    .bind::<diesel::sql_types::Text, _>(scope.source)
    .bind::<diesel::sql_types::Text, _>(scope.instance)
    .get_result::<Count>(conn)
    .map(|c| c.n)
}

/// A ticket a source brought across before, as it stands here now.
#[derive(Debug, Clone, QueryableByName)]
pub struct ImportedTicket {
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub source_id: String,
    #[diesel(sql_type = diesel::sql_types::Integer)]
    pub ticket_id: i32,
    /// Merged into another ticket here: closed to new replies for good.
    #[diesel(sql_type = diesel::sql_types::Bool)]
    pub merged: bool,
    /// Nobody has changed it here since the import last wrote it (see
    /// [`untouched`]). Read without a lock: [`lock_imported_ticket`] asks
    /// again before anything is written.
    #[diesel(sql_type = diesel::sql_types::Bool)]
    pub untouched: bool,
    /// When the source last changed it, as of that write.
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::Timestamptz>)]
    pub source_updated_at: Option<NaiveDateTime>,
}

/// Whether ticket `t` is as the import (map row `m`) last left it: its
/// `updated_at` no later than the map's `written_at`, and nothing in its
/// activity since then but writes of imports from this same source
/// instance (a job with a map row in `m`'s source and scope). Any other
/// write counts as a change here, another import's included (old mail a
/// mailbox brought in, a different helpdesk's import). The activity log catches what
/// leaves `updated_at` alone: a tag, watcher, file or link change, a merge
/// into it. The quiet ticket events aren't edits (a reorder leaves
/// `updated_at` alone; a reply moving the last activity comes with the reply),
/// so a board drag doesn't hold a ticket back. Import writes are told apart
/// by `sync::actor::IMPORT_REF_PREFIX`.
fn untouched() -> String {
    let quiet = crate::repository::tickets::QUIET_TICKET_EVENTS
        .iter()
        .map(|e| format!("'{e}'"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "(t.updated_at <= m.written_at AND NOT EXISTS ( \
         SELECT 1 FROM sync_actions s \
         WHERE s.workspace_id = m.workspace_id \
           AND s.groups @> ARRAY['ticket:' || t.id::text] \
           AND s.occurred_at > m.written_at \
           AND s.event_type NOT IN ({quiet}) \
           AND NOT (COALESCE(s.actor_ref, '') ~ '^import:[0-9a-f-]{{36}}$' AND EXISTS ( \
               SELECT 1 FROM import_source_ids j \
               WHERE j.workspace_id = m.workspace_id \
                 AND j.job_id = (CASE WHEN COALESCE(s.actor_ref, '') ~ '^import:[0-9a-f-]{{36}}$' \
                                      THEN substr(s.actor_ref, 8)::uuid END) \
                 AND j.source = m.source AND j.source_scope = m.source_scope))))"
    )
}

// sync-audit-only: read-only (the tickets a source brought, as they stand here)
/// Those of `source_ids` brought across before whose ticket is still in
/// the workspace, keyed by source id. A mapped ticket missing from the
/// answer was deleted here.
pub fn imported_tickets(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    source_ids: &[String],
) -> QueryResult<HashMap<String, ImportedTicket>> {
    if source_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let untouched = untouched();
    let rows: Vec<ImportedTicket> = diesel::sql_query(format!(
        "SELECT m.source_id, t.id AS ticket_id, \
                EXISTS (SELECT 1 FROM ticket_merges g WHERE g.ticket_id = t.id) AS merged, \
                {untouched} AS untouched, m.source_updated_at \
         FROM import_source_ids m \
         JOIN tickets t ON t.id::text = m.target_id AND t.workspace_id = m.workspace_id \
         WHERE m.workspace_id = $1 AND m.source = $2 AND m.source_scope = $3 \
           AND m.entity = 'ticket' AND m.source_id = ANY($4)"
    ))
    .bind::<diesel::sql_types::Integer, _>(scope.workspace_id)
    .bind::<diesel::sql_types::Text, _>(scope.source)
    .bind::<diesel::sql_types::Text, _>(scope.instance)
    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(source_ids)
    .load(conn)?;
    Ok(rows.into_iter().map(|r| (r.source_id.clone(), r)).collect())
}

#[derive(QueryableByName)]
struct Locked {
    #[diesel(sql_type = diesel::sql_types::Integer)]
    ticket_id: i32,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    untouched: bool,
}

// sync-audit-only: takes a row lock and reads, writes nothing
/// Lock the ticket `source_id` became (`FOR NO KEY UPDATE`, as every ticket
/// write does) for the rest of the transaction and say again whether it is
/// untouched, now that no one can change it until the import's write lands.
/// None when it is gone.
pub fn lock_imported_ticket(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    source_id: &str,
) -> QueryResult<Option<(i32, bool)>> {
    let untouched = untouched();
    diesel::sql_query(format!(
        "SELECT t.id AS ticket_id, {untouched} AS untouched \
         FROM tickets t \
         JOIN import_source_ids m ON t.id::text = m.target_id AND t.workspace_id = m.workspace_id \
         WHERE m.workspace_id = $1 AND m.source = $2 AND m.source_scope = $3 \
           AND m.entity = 'ticket' AND m.source_id = $4 \
         FOR NO KEY UPDATE OF t"
    ))
    .bind::<diesel::sql_types::Integer, _>(scope.workspace_id)
    .bind::<diesel::sql_types::Text, _>(scope.source)
    .bind::<diesel::sql_types::Text, _>(scope.instance)
    .bind::<diesel::sql_types::Text, _>(source_id)
    .get_result::<Locked>(conn)
    .optional()
    .map(|row| row.map(|r| (r.ticket_id, r.untouched)))
}

// sync-audit-only: import bookkeeping no client reads; the ticket write it follows is synced and audited
/// Record that the import has brought ticket `source_id` up to date with the
/// source as it was at `source_updated_at`. `written_at` is the `updated_at`
/// the import's own write left (None when it wrote nothing, which keeps
/// the old mark): a change anyone makes later is later than it.
pub fn touch_ticket(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    source_id: &str,
    source_updated_at: NaiveDateTime,
    written_at: Option<NaiveDateTime>,
) -> QueryResult<()> {
    diesel::sql_query(
        "UPDATE import_source_ids \
         SET written_at = COALESCE($6, written_at), source_updated_at = $5 \
         WHERE workspace_id = $1 AND source = $2 AND source_scope = $3 \
           AND entity = 'ticket' AND source_id = $4",
    )
    .bind::<diesel::sql_types::Integer, _>(scope.workspace_id)
    .bind::<diesel::sql_types::Text, _>(scope.source)
    .bind::<diesel::sql_types::Text, _>(scope.instance)
    .bind::<diesel::sql_types::Text, _>(source_id)
    .bind::<diesel::sql_types::Timestamptz, _>(source_updated_at)
    .bind::<diesel::sql_types::Nullable<diesel::sql_types::Timestamptz>, _>(written_at)
    .execute(conn)
    .map(|_| ())
}

// sync-audit-only: import bookkeeping no client reads, cleared with the account it names
/// Forget every mapping, in every workspace, to the account `user_uuid`:
/// the account is being purged, so a rerun brings the person across again
/// rather than finding a mapping to nothing. Run on the purge's bypass
/// connection, which sees every workspace's rows.
/// The person's profile and phone entries go too: a phone entry names its
/// row, not the account, so it is found through the person entries first.
pub fn forget_account(conn: &mut DbConnection, user_uuid: Uuid) -> QueryResult<usize> {
    let phones = diesel::sql_query(
        "DELETE FROM import_source_ids p USING import_source_ids m \
         WHERE m.entity = 'person' AND m.target_id = $1 \
           AND p.workspace_id = m.workspace_id AND p.source = m.source \
           AND p.source_scope = m.source_scope AND p.source_id = m.source_id \
           AND p.entity = 'phone'",
    )
    .bind::<diesel::sql_types::Text, _>(user_uuid.to_string())
    .execute(conn)?;
    let mapped = diesel::delete(
        import_source_ids::table
            .filter(
                import_source_ids::entity
                    .eq_any([Entity::Person.as_str(), Entity::Profile.as_str()]),
            )
            .filter(import_source_ids::target_id.eq(user_uuid.to_string())),
    )
    .execute(conn)?;
    Ok(phones + mapped)
}

// sync-audit-only: import bookkeeping no client reads; the mapped rows are synced and audited as they are written, and the job row records who ran the import
/// Forget a person's mapping whose account is no longer one of the
/// workspace's people, with their profile and phone entries, so they are
/// brought across again whole.
pub fn forget_person(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    source_id: &str,
) -> QueryResult<()> {
    diesel::delete(
        import_source_ids::table
            .filter(import_source_ids::workspace_id.eq(scope.workspace_id))
            .filter(import_source_ids::source.eq(scope.source))
            .filter(import_source_ids::source_scope.eq(scope.instance))
            .filter(import_source_ids::entity.eq_any(PERSON_ENTITIES.map(Entity::as_str)))
            .filter(import_source_ids::source_id.eq(source_id)),
    )
    .execute(conn)
    .map(|_| ())
}

/// When the source last changed each of `source_ids` as of the import that
/// mapped it, keyed by source id: the mapped ones only, None when the
/// source didn't say.
pub fn source_updated_at_of(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    entity: Entity,
    source_ids: &[String],
) -> QueryResult<HashMap<String, Option<NaiveDateTime>>> {
    if source_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(String, Option<NaiveDateTime>)> = import_source_ids::table
        .filter(import_source_ids::workspace_id.eq(scope.workspace_id))
        .filter(import_source_ids::source.eq(scope.source))
        .filter(import_source_ids::source_scope.eq(scope.instance))
        .filter(import_source_ids::entity.eq(entity.as_str()))
        .filter(import_source_ids::source_id.eq_any(source_ids))
        .select((
            import_source_ids::source_id,
            import_source_ids::source_updated_at,
        ))
        .load(conn)?;
    Ok(rows.into_iter().collect())
}

/// Those of `user_uuids` that are an import's placeholder author in the
/// active workspace: the account replies are credited to when their author
/// couldn't be brought across. No one signs in as one.
pub fn placeholders_among(
    conn: &mut DbConnection,
    user_uuids: &[Uuid],
) -> QueryResult<std::collections::HashSet<Uuid>> {
    if user_uuids.is_empty() {
        return Ok(Default::default());
    }
    let targets: Vec<String> = user_uuids.iter().map(Uuid::to_string).collect();
    let rows: Vec<String> = import_source_ids::table
        .filter(import_source_ids::workspace_id.eq(crate::repository::pinned_workspace()))
        .filter(import_source_ids::entity.eq(Entity::Person.as_str()))
        .filter(import_source_ids::source_id.eq(PLACEHOLDER_PERSON))
        .filter(import_source_ids::target_id.eq_any(&targets))
        .select(import_source_ids::target_id)
        .load(conn)?;
    Ok(rows
        .iter()
        .filter_map(|t| Uuid::parse_str(t).ok())
        .collect())
}

// sync-audit-only: takes a lock and writes nothing
/// Hold, until the transaction ends, the lock that makes writes from one
/// source instance into this workspace one batch at a time. Two runs of the
/// same import (an operator's retry while the first still runs) then
/// interleave whole batches, each reading the map after the other's commit,
/// instead of both writing the same ticket.
pub fn lock_source(conn: &mut DbConnection, scope: Scope<'_>) -> QueryResult<()> {
    diesel::sql_query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind::<diesel::sql_types::Text, _>(format!(
            "helpdesk-import:{}:{}:{}",
            scope.workspace_id, scope.source, scope.instance
        ))
        .execute(conn)
        .map(|_| ())
}

// sync-audit-only: import bookkeeping no client reads; the mapped rows are synced and audited as they are written, and the job row records who ran the import
/// Drop a mapping whose Nosdesk row is gone (a person whose account was
/// purged), so the record can be brought across again.
pub fn forget(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    entity: Entity,
    source_id: &str,
) -> QueryResult<()> {
    diesel::delete(
        import_source_ids::table
            .filter(import_source_ids::workspace_id.eq(scope.workspace_id))
            .filter(import_source_ids::source.eq(scope.source))
            .filter(import_source_ids::source_scope.eq(scope.instance))
            .filter(import_source_ids::entity.eq(entity.as_str()))
            .filter(import_source_ids::source_id.eq(source_id)),
    )
    .execute(conn)
    .map(|_| ())
}

// sync-audit-only: import bookkeeping no client reads; the mapped rows are synced and audited as they are written, and the job row records who ran the import
/// Record that `source_id` became `target_id`. Written in the transaction
/// that writes the row, so the two land or roll back together. A record
/// mapped already is an error, not a second mapping: it means two writes of
/// the same record, and the transaction must roll back rather than keep a
/// duplicate the map can't see.
pub fn record(
    conn: &mut DbConnection,
    scope: Scope<'_>,
    entity: Entity,
    source_id: &str,
    target_id: &str,
    job_id: Uuid,
    source_updated_at: Option<NaiveDateTime>,
) -> QueryResult<()> {
    diesel::insert_into(import_source_ids::table)
        .values(&NewSourceId {
            workspace_id: scope.workspace_id,
            source: scope.source,
            source_scope: scope.instance,
            entity: entity.as_str(),
            source_id,
            target_id,
            job_id,
            source_updated_at,
        })
        .execute(conn)
        .map(|_| ())
}

/// A ticket an import job brought across, as it stands here.
#[derive(Debug, Clone, QueryableByName)]
pub struct JobTicket {
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub source: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub source_scope: String,
    #[diesel(sql_type = diesel::sql_types::Text)]
    pub source_id: String,
    #[diesel(sql_type = diesel::sql_types::Integer)]
    pub ticket_id: i32,
    #[diesel(sql_type = diesel::sql_types::Integer)]
    pub number: i32,
    /// Nobody has changed it here since the import last wrote it
    /// ([`untouched`]).
    #[diesel(sql_type = diesel::sql_types::Bool)]
    pub untouched: bool,
    /// Merged into another ticket, or another merged into it.
    #[diesel(sql_type = diesel::sql_types::Bool)]
    pub merged: bool,
    /// Put in a project or a cycle, linked to an asset or to another ticket
    /// here.
    #[diesel(sql_type = diesel::sql_types::Bool)]
    pub linked: bool,
}

// sync-audit-only: read-only (what "Remove this import" would remove)
/// The tickets job `job_id` brought into `workspace_id` that are still here,
/// numbered after `after`, at most `limit`, by number. A rerun's new replies
/// on them are on the map under the rerun's job; the tickets stay this
/// job's.
pub fn tickets_of_job(
    conn: &mut DbConnection,
    workspace_id: i32,
    job_id: Uuid,
    after: i32,
    limit: i64,
) -> QueryResult<Vec<JobTicket>> {
    let untouched = untouched();
    diesel::sql_query(format!(
        "SELECT m.source::text AS source, m.source_scope, m.source_id, t.id AS ticket_id, \
                t.number, {untouched} AS untouched, \
                EXISTS (SELECT 1 FROM ticket_merges g \
                        WHERE g.ticket_id = t.id OR g.merged_into_ticket_id = t.id) AS merged, \
                (EXISTS (SELECT 1 FROM project_tickets p WHERE p.ticket_id = t.id) \
                 OR EXISTS (SELECT 1 FROM ticket_assets a WHERE a.ticket_id = t.id) \
                 OR EXISTS (SELECT 1 FROM cycle_tickets c WHERE c.ticket_id = t.id) \
                 OR EXISTS (SELECT 1 FROM linked_tickets l \
                            WHERE l.ticket_id = t.id OR l.linked_ticket_id = t.id)) AS linked \
         FROM import_source_ids m \
         JOIN tickets t ON t.id::text = m.target_id AND t.workspace_id = m.workspace_id \
         WHERE m.workspace_id = $1 AND m.job_id = $2 AND m.entity = 'ticket' \
           AND t.number > $3 \
         ORDER BY t.number LIMIT $4"
    ))
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(job_id)
    .bind::<diesel::sql_types::Integer, _>(after)
    .bind::<diesel::sql_types::BigInt, _>(limit)
    .load(conn)
}

// sync-audit-only: import bookkeeping no client reads; the ticket's own delete is synced and audited
/// Forget ticket `ticket_id`'s mappings, its replies' and its files', before
/// "Remove this import" deletes it: importing the source again brings it
/// back, where a ticket someone deleted by hand stays deleted.
pub fn forget_ticket(
    conn: &mut DbConnection,
    workspace_id: i32,
    ticket_id: i32,
) -> QueryResult<usize> {
    diesel::sql_query(
        "DELETE FROM import_source_ids m WHERE m.workspace_id = $1 AND ( \
           (m.entity = 'ticket' AND m.target_id = $2::text) \
           OR (m.entity = 'comment' AND m.target_id IN \
                (SELECT c.id::text FROM comments c WHERE c.ticket_id = $2)) \
           OR (m.entity = 'attachment' AND m.target_id IN \
                (SELECT a.id::text FROM attachments a JOIN comments c ON c.id = a.comment_id \
                 WHERE c.ticket_id = $2)))",
    )
    .bind::<diesel::sql_types::Integer, _>(workspace_id)
    .bind::<diesel::sql_types::Integer, _>(ticket_id)
    .execute(conn)
}

// sync-audit-only: read-only
/// The accounts job `job_id` brought its source's people across as, in
/// `workspace_id`: those it created, seated or matched. The placeholder
/// author is no one's account.
pub fn people_of_job(
    conn: &mut DbConnection,
    workspace_id: i32,
    job_id: Uuid,
) -> QueryResult<Vec<Uuid>> {
    let targets: Vec<String> = import_source_ids::table
        .filter(import_source_ids::workspace_id.eq(workspace_id))
        .filter(import_source_ids::job_id.eq(job_id))
        .filter(import_source_ids::entity.eq(Entity::Person.as_str()))
        .filter(import_source_ids::source_id.ne(PLACEHOLDER_PERSON))
        .select(import_source_ids::target_id)
        .load(conn)?;
    let mut out: Vec<Uuid> = targets
        .iter()
        .filter_map(|t| Uuid::parse_str(t).ok())
        .collect();
    out.sort_unstable();
    out.dedup();
    Ok(out)
}
