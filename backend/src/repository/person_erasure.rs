//! Erasure in place: a contact of one workspace stops being anyone.
//!
//! The person's row becomes a tombstone (`users.erased_at` set, `name` empty,
//! every other identity column at its default) and stays, so every ticket,
//! comment, loan and history row that names them keeps resolving and shows
//! "Erased person". What the data class registry says belongs to them goes:
//! every identity and trace table's rows whose subject column names them
//! (`data_class_subjects()`), their addresses, their sessions. What they wrote
//! stays as the workspace's content, no longer linked to anyone. The
//! workspace's setting decides whether the tickets they requested stay or go.
//!
//! Their copies go too (`repository::person_copies`): mail to and from
//! their addresses, notifications to them or about what they did, their
//! searches and searches for them, and the originals of their messages.
//! So does their home (`repository::places::erasure`): the site that is one,
//! and every copy of its address on a ticket, keep the suburb alone.
//!
//! One transaction writes all of it, a ledger row (the uuid and keyed hashes
//! of their addresses, kept [`KEYS_KEPT_DAYS`] days) and the certificate,
//! and sends `user.erased` to the workspace. Files and search documents go
//! after commit (`services::person_erasure`).
//!
//! In place only: the person must be a contact homed in the workspace and
//! named by no other. An account, or a contact another workspace's rows name
//! (a legacy shared person), lives on outside the workspace and needs its
//! references moved to a tombstone of its own first, which this engine does
//! not do yet; it refuses them. It also refuses a person the workspace holds.
//!
//! The result is pseudonymised, not anonymous: what the person wrote may
//! still name them. Copy says "unlinked", never "anonymised".

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Text};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::User;
use crate::schema::{
    attachments, comments, erasure_ledger, person_holds, site_settings, tickets, users,
};

/// The engine's version, recorded with each erasure, so a replay after a
/// restore knows what the erasure did.
/// Version 2 erases the person's copies (mail, notifications, searches and
/// original messages) as well. Version 3 erases their home from places.
pub const ENGINE_VERSION: i32 = 3;

/// How long the ledger keeps the person's uuid and address hashes: long
/// enough to replay an erasure after restoring a backup (35 days) and to
/// recognise the person in an import soon after.
pub const KEYS_KEPT_DAYS: i64 = 90;

/// Why a person can't be erased in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// No such person among the workspace's contacts.
    NotFound,
    /// An account: it lives on outside this workspace.
    Account,
    /// A contact another workspace's records name as well.
    NamedElsewhere,
    /// Merged into an account already.
    Absorbed,
    /// Erased already.
    AlreadyErased,
    /// The workspace holds them.
    Held,
}

impl Refusal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotFound => "not_found",
            Self::Account => "account",
            Self::NamedElsewhere => "named_elsewhere",
            Self::Absorbed => "absorbed",
            Self::AlreadyErased => "already_erased",
            Self::Held => "held",
        }
    }
}

/// Why the person was erased.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// A workspace admin chose Erase.
    WorkspaceAction,
    /// A soft-deleted contact's grace period ran out.
    Retention,
}

impl Basis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WorkspaceAction => "workspace_action",
            Self::Retention => "retention",
        }
    }
}

/// What the workspace does with the tickets an erased person requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestedTickets {
    /// They stay, requested by an erased person.
    Keep,
    /// They go with the person.
    Delete,
}

impl RequestedTickets {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Keep => "keep",
            Self::Delete => "delete",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "keep" => Some(Self::Keep),
            "delete" => Some(Self::Delete),
            _ => None,
        }
    }
}

/// The pinned workspace's choice; `keep` until an admin changes it.
pub fn requested_tickets_setting(conn: &mut DbConnection) -> QueryResult<RequestedTickets> {
    let stored: Option<String> = site_settings::table
        .filter(
            site_settings::workspace_id
                .nullable()
                .eq(crate::repository::pinned_workspace().nullable()),
        )
        .select(site_settings::erasure_requested_tickets)
        .first(conn)
        .optional()?;
    Ok(stored
        .as_deref()
        .and_then(RequestedTickets::parse)
        .unwrap_or(RequestedTickets::Keep))
}

/// What an erasure of the person would touch, for the confirmation.
#[derive(Debug, Clone, Serialize)]
pub struct Preview {
    pub tickets_requested: i64,
    pub open_tickets_requested: i64,
    pub comments: i64,
    pub attachments: i64,
    pub addresses: i64,
    pub sessions: i64,
    pub requested_tickets: RequestedTickets,
}

/// The tickets a person requested in the pinned workspace that are still
/// open (any category before done).
const OPEN_CATEGORIES: [&str; 4] = ["triage", "backlog", "active", "in_review"];

fn count_sql(conn: &mut DbConnection, sql: &str, person: Uuid) -> QueryResult<i64> {
    #[derive(QueryableByName)]
    struct N {
        #[diesel(sql_type = BigInt)]
        n: i64,
    }
    Ok(diesel::sql_query(sql)
        .bind::<diesel::sql_types::Uuid, _>(person)
        .get_result::<N>(conn)?
        .n)
}

fn preview_counts(conn: &mut DbConnection, person: Uuid) -> QueryResult<Preview> {
    let tickets_requested: i64 = tickets::table
        .filter(tickets::requester_uuid.eq(person))
        .count()
        .get_result(conn)?;
    let open_tickets_requested = count_sql(
        conn,
        &format!(
            "SELECT COUNT(*) AS n FROM tickets t JOIN workflow_states s ON s.id = t.workflow_state_id \
             WHERE t.requester_uuid = $1 AND s.category IN ({})",
            OPEN_CATEGORIES
                .iter()
                .map(|c| format!("'{c}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        person,
    )?;
    let comments: i64 = comments::table
        .filter(comments::user_uuid.eq(person))
        .count()
        .get_result(conn)?;
    let attachments: i64 = attachments::table
        .filter(attachments::uploaded_by.eq(person))
        .count()
        .get_result(conn)?;
    let addresses = crate::repository::addresses::every_address_of(conn, person)?.len() as i64;
    let sessions = count_sql(
        conn,
        "SELECT COUNT(*) AS n FROM active_sessions WHERE user_uuid = $1",
        person,
    )?;
    Ok(Preview {
        tickets_requested,
        open_tickets_requested,
        comments,
        attachments,
        addresses,
        sessions,
        requested_tickets: requested_tickets_setting(conn)?,
    })
}

/// Whether `person` can be erased in place in `workspace_id` (pinned), and
/// their row if so.
fn eligible(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    lock: bool,
) -> QueryResult<Result<User, Refusal>> {
    let query = users::table.find(person);
    let user: Option<User> = if lock {
        query.for_update().first(conn).optional()?
    } else {
        query.first(conn).optional()?
    };
    let Some(user) = user else {
        return Ok(Err(Refusal::NotFound));
    };
    if user.erased_at.is_some() {
        // Only the workspace that erased them can tell; to anyone else the
        // tombstone is no one.
        return Ok(Err(if user.home_workspace_id == Some(workspace_id) {
            Refusal::AlreadyErased
        } else {
            Refusal::NotFound
        }));
    }
    if !user.is_contact() {
        // An account is someone else's too; say so only to a workspace that
        // names them.
        let here = crate::repository::directory::find_member(conn, workspace_id, person)?;
        return Ok(Err(if here.is_some() {
            Refusal::Account
        } else {
            Refusal::NotFound
        }));
    }
    if user.home_workspace_id != Some(workspace_id) {
        return Ok(Err(Refusal::NotFound));
    }
    if user.absorbed_into.is_some() {
        return Ok(Err(Refusal::Absorbed));
    }
    let named_by = crate::repository::directory::workspaces_of_person(conn, person)?;
    if named_by.iter().any(|w| *w != workspace_id) {
        return Ok(Err(Refusal::NamedElsewhere));
    }
    if hold_of(conn, person)?.is_some() {
        return Ok(Err(Refusal::Held));
    }
    Ok(Ok(user))
}

/// What erasing `person` in the pinned `workspace_id` would do, or why it
/// can't.
pub fn preview(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
) -> QueryResult<Result<Preview, Refusal>> {
    match eligible(conn, workspace_id, person, false)? {
        Ok(_) => preview_counts(conn, person).map(Ok),
        Err(refusal) => Ok(Err(refusal)),
    }
}

/// One line of a certificate: a kind of record and how many.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CertificateLine {
    pub item: String,
    pub count: i64,
    /// Why it was kept (kept lines only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl CertificateLine {
    fn erased(item: &str, count: i64) -> Self {
        Self {
            item: item.to_string(),
            count,
            reason: None,
        }
    }

    fn kept(item: &str, count: i64, reason: &str) -> Self {
        Self {
            item: item.to_string(),
            count,
            reason: Some(reason.to_string()),
        }
    }
}

/// What an erasure did, with no identity: what was erased, what was kept and
/// why, and what it could not reach.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Certificate {
    pub engine_version: i32,
    pub scope: String,
    pub basis: String,
    pub erased_at: DateTime<Utc>,
    pub erased: Vec<CertificateLine>,
    pub kept: Vec<CertificateLine>,
    /// Copies outside the workspace's reach.
    pub not_reached: Vec<String>,
}

/// Copies no erasure can reach, as the certificate names them.
const NOT_REACHED: [&str; 4] = [
    "mail_already_delivered",
    "webhook_receivers",
    "downloaded_exports",
    "backups",
];

/// A finished erasure: the ledger row, its certificate, and the work left for
/// after commit.
#[derive(Debug)]
pub struct Erased {
    pub ledger_id: i64,
    pub person: Uuid,
    pub workspace_id: i32,
    pub certificate: Certificate,
    /// Tickets deleted with the person (the workspace's setting).
    pub deleted_tickets: Vec<i32>,
    /// The files and search documents left to delete after commit, as the
    /// ledger row also keeps them until they are gone.
    pub cleanup: Cleanup,
}

/// What an erasure leaves to do once it commits: storage and the search
/// index sit outside the transaction. Kept on the ledger row until done, so
/// a failure is retried (`services::person_erasure::retry_cleanups`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cleanup {
    pub person: Uuid,
    /// Storage keys the person's photo columns named, where they name the
    /// person's own files; their prefix goes too.
    pub photo_keys: Vec<String>,
    /// Stored files of the tickets deleted with the person.
    pub ticket_files: Vec<String>,
    /// The deleted tickets and their comments, for the search index.
    pub tickets: Vec<i32>,
    pub comments: Vec<i32>,
    /// The stored originals of the messages they sent. Absent on rows an
    /// earlier engine wrote.
    #[serde(default)]
    pub raw_mail: Vec<crate::repository::person_copies::RawMail>,
}

/// The storage key a photo column names, when it is one of `person`'s own
/// uploads (under `users/` and carrying their uuid), never a shared image.
fn own_photo_key(url: &str, person: Uuid) -> Option<String> {
    let key = url
        .strip_prefix("/uploads/")
        .or_else(|| url.strip_prefix("uploads/"))?
        .trim_start_matches('/');
    (key.starts_with("users/") && key.contains(&person.to_string())).then(|| key.to_string())
}

/// The id of the key [`address_hash`] uses, stored on each ledger row so a
/// later key can sit beside it.
pub const LEDGER_KEY_ID: &str = "v1";

/// The environment variable that sets the ledger key directly: 64 hex
/// characters (32 bytes). Unset or empty, the key is derived from
/// `JWT_SECRET` as [`ledger_key_bytes`] describes.
pub const LEDGER_KEY_ENV: &str = "ERASURE_LEDGER_KEY";

/// The label the ledger key is derived from `JWT_SECRET` under.
const LEDGER_KEY_LABEL: &[u8] = b"nosdesk erasure ledger v1";

/// The ledger key's bytes, from an `ERASURE_LEDGER_KEY` value when one is
/// given (64 hex characters), otherwise `HMAC-SHA256(JWT_SECRET, label)`.
/// Setting `ERASURE_LEDGER_KEY` to the hex of the derived bytes keeps every
/// hash already in the ledger matching after `JWT_SECRET` changes.
/// `Ok(None)` when neither is set; `Err` when `ERASURE_LEDGER_KEY` is set
/// but malformed. Empty values count as unset.
pub fn ledger_key_bytes(
    explicit: Option<&str>,
    jwt_secret: Option<&str>,
) -> Result<Option<[u8; 32]>, String> {
    if let Some(value) = explicit.map(str::trim).filter(|v| !v.is_empty()) {
        if value.len() != 64 {
            return Err(format!(
                "{LEDGER_KEY_ENV} must be 64 hex characters (32 bytes), got {} characters",
                value.len()
            ));
        }
        let mut key = [0u8; 32];
        hex::decode_to_slice(value, &mut key)
            .map_err(|_| format!("{LEDGER_KEY_ENV} must contain only hex characters"))?;
        return Ok(Some(key));
    }
    let Some(secret) = jwt_secret.filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let root = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret.as_bytes());
    let derived = ring::hmac::sign(&root, LEDGER_KEY_LABEL);
    let mut key = [0u8; 32];
    key.copy_from_slice(derived.as_ref());
    Ok(Some(key))
}

/// [`ledger_key_bytes`] read from the process environment.
pub fn ledger_key_bytes_from_env() -> Result<Option<[u8; 32]>, String> {
    ledger_key_bytes(
        std::env::var(LEDGER_KEY_ENV).ok().as_deref(),
        std::env::var("JWT_SECRET").ok().as_deref(),
    )
}

/// The ledger key: HMAC-SHA256 under [`ledger_key_bytes_from_env`]. `None`
/// without a key (or with a malformed `ERASURE_LEDGER_KEY`, which startup
/// refuses), and then nothing is erased: a key made up for one process would
/// leave hashes nothing can match later. Changing the effective key orphans
/// the hashes already kept under this id.
fn ledger_key() -> Option<&'static ring::hmac::Key> {
    use ring::hmac;
    static KEY: std::sync::OnceLock<hmac::Key> = std::sync::OnceLock::new();
    if let Some(key) = KEY.get() {
        return Some(key);
    }
    let bytes = ledger_key_bytes_from_env().ok().flatten()?;
    Some(KEY.get_or_init(|| hmac::Key::new(hmac::HMAC_SHA256, &bytes)))
}

/// A keyed hash of an address under `key`, of the address trimmed and
/// lowercased, in lowercase hex.
fn address_hash_with(key: &ring::hmac::Key, address: &str) -> String {
    let tag = ring::hmac::sign(key, address.trim().to_lowercase().as_bytes());
    hex::encode(tag.as_ref())
}

/// A keyed hash of an address, as the ledger keeps it, of the address trimmed
/// and lowercased, under the key [`LEDGER_KEY_ID`] names. `None` without the
/// key.
pub fn address_hash(address: &str) -> Option<String> {
    Some(address_hash_with(ledger_key()?, address))
}

#[derive(QueryableByName)]
struct Subject {
    #[diesel(sql_type = Text)]
    table_name: String,
    #[diesel(sql_type = Text)]
    column_name: String,
    #[diesel(sql_type = Text)]
    class: String,
}

/// Delete every identity and trace row whose subject column names `person`,
/// as the registry lists them. Returns rows deleted per class.
fn delete_subject_rows(
    conn: &mut DbConnection,
    person: Uuid,
) -> QueryResult<BTreeMap<String, i64>> {
    // Tables the app role may delete from here; the append-only rest go
    // through `person_erase_withheld_rows`, as their owner.
    let subjects: Vec<Subject> = diesel::sql_query(
        "SELECT table_name, column_name, class FROM public.data_class_subjects() \
         WHERE has_table_privilege('nosdesk_app', 'public.' || quote_ident(table_name), 'DELETE')",
    )
    .load(conn)?;
    let mut deleted: BTreeMap<String, i64> = BTreeMap::new();
    for s in subjects {
        let n = diesel::sql_query(format!(
            "DELETE FROM public.{} WHERE {} = $1",
            quote_ident(&s.table_name),
            quote_ident(&s.column_name)
        ))
        .bind::<diesel::sql_types::Uuid, _>(person)
        .execute(conn)?;
        *deleted.entry(s.class).or_default() += n as i64;
    }
    #[derive(QueryableByName)]
    struct Withheld {
        #[diesel(sql_type = Text)]
        class: String,
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        deleted: i64,
    }
    let withheld: Vec<Withheld> =
        diesel::sql_query("SELECT class, deleted FROM public.person_erase_withheld_rows($1)")
            .bind::<diesel::sql_types::Uuid, _>(person)
            .load(conn)?;
    for w in withheld {
        *deleted.entry(w.class).or_default() += w.deleted;
    }
    Ok(deleted)
}

fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

#[derive(QueryableByName)]
struct IdentityColumn {
    #[diesel(sql_type = Text)]
    column_name: String,
    #[diesel(sql_type = diesel::sql_types::Bool)]
    required: bool,
}

/// Turn the person's row into a tombstone: every identity column the
/// registry lists for `users` goes to its default (`name`, which has none,
/// to empty), and so do the sign-in state the row carries and its flags.
/// `deleted_at` is set too, so every surface that hides a deleted person
/// hides the tombstone.
fn tombstone(conn: &mut DbConnection, person: Uuid) -> QueryResult<User> {
    let columns: Vec<IdentityColumn> = diesel::sql_query(
        "SELECT l.column_name, (a.attnotnull AND NOT a.atthasdef) AS required \
         FROM public.data_class_listed_columns() l \
         JOIN pg_attribute a ON a.attrelid = 'public.users'::regclass \
          AND a.attname = l.column_name AND NOT a.attisdropped \
         WHERE l.table_name = 'users' AND l.class = 'identity' \
         ORDER BY 1",
    )
    .load(conn)?;
    let mut sets: Vec<String> = columns
        .iter()
        .map(|c| {
            if c.required {
                format!("{} = ''", quote_ident(&c.column_name))
            } else {
                format!("{} = DEFAULT", quote_ident(&c.column_name))
            }
        })
        .collect();
    sets.extend(
        [
            // Content in the registry (a fixed vocabulary the audit trail
            // keeps by value), but a tombstone holds no role.
            "platform_role = DEFAULT",
            "mfa_enabled = false",
            "mfa_secret_kek_id = NULL",
            "password_changed_at = NULL",
            "is_shared = false",
            "deleted_at = COALESCE(deleted_at, now())",
            "erased_at = now()",
            "updated_at = now()",
        ]
        .map(String::from),
    );
    diesel::sql_query(format!(
        "UPDATE public.users SET {} WHERE uuid = $1",
        sets.join(", ")
    ))
    .bind::<diesel::sql_types::Uuid, _>(person)
    .execute(conn)?;
    users::table.find(person).first(conn)
}

#[derive(Insertable)]
#[diesel(table_name = erasure_ledger)]
struct NewLedgerEntry {
    person_uuid: Option<Uuid>,
    scope: String,
    basis: String,
    actor_uuid: Option<Uuid>,
    erased_at: DateTime<Utc>,
    engine_version: i32,
    address_hashes: Option<Vec<Option<String>>>,
    key_id: String,
    certificate: serde_json::Value,
    keys_expire_at: DateTime<Utc>,
    cleanup: Option<serde_json::Value>,
}

/// Erase `person` in place in `workspace_id`, which the connection must be
/// pinned to (inside `with_actor_context`, so row security keeps every write
/// to the workspace). `actor` is who actioned it, if a person did. Refuses
/// anyone [`preview`] refuses. Idempotent in effect: a second call refuses
/// with [`Refusal::AlreadyErased`].
// sync-audit-only: user.erased is emitted through users::emit_user_erased in the same transaction
pub fn erase_in_place(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    actor: Option<Uuid>,
    basis: Basis,
) -> QueryResult<Result<Erased, Refusal>> {
    conn.transaction(|conn| {
        if ledger_key().is_none() {
            return Err(diesel::result::Error::QueryBuilderError(
                "erasure needs the ledger key (ERASURE_LEDGER_KEY or JWT_SECRET); nothing was erased".into(),
            ));
        }
        let pinned = crate::sync::session::current_workspace_id(conn)?;
        if pinned != Some(workspace_id) {
            return Err(diesel::result::Error::QueryBuilderError(
                "erase_in_place runs pinned to the workspace it erases in".into(),
            ));
        }
        let user = match eligible(conn, workspace_id, person, true)? {
            Ok(user) => user,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let before = preview_counts(conn, person)?;
        let addresses = crate::repository::addresses::every_address_of(conn, person)?;
        let hashes: Vec<Option<String>> = addresses.iter().map(|a| address_hash(a)).collect();
        let photo_urls = [&user.avatar_url, &user.banner_url, &user.avatar_thumb];
        let photos = photo_urls.iter().filter(|u| u.is_some()).count() as i64;
        let photo_keys: Vec<String> = photo_urls
            .iter()
            .filter_map(|u| u.as_deref().and_then(|u| own_photo_key(u, person)))
            .collect();

        // Their copies: mail, notifications, searches and originals, read
        // before any of their comments go with a ticket.
        let copies = crate::repository::person_copies::forget(conn, person, &addresses)?;

        // Their home, before their tickets, addresses and profile go: those
        // are what finds it.
        let places = crate::repository::places::erasure::purge_person(
            conn,
            &crate::repository::places::PlaceReader::System,
            person,
        )
        .map_err(crate::repository::places::PlaceError::into_db)?;

        // The tickets they requested, if the workspace deletes them.
        let mut deleted_tickets = Vec::new();
        let mut deleted_ticket_files = Vec::new();
        let mut deleted_comments = Vec::new();
        if before.requested_tickets == RequestedTickets::Delete {
            let ids: Vec<i32> = tickets::table
                .filter(tickets::requester_uuid.eq(person))
                .select(tickets::id)
                .load(conn)?;
            // Their comments' search documents go with them.
            deleted_comments = comments::table
                .filter(comments::ticket_id.eq_any(&ids))
                .select(comments::id)
                .load(conn)?;
            for id in ids {
                let deleted = crate::repository::tickets::delete_ticket_with_cleanup(conn, id)?;
                if deleted.rows_affected > 0 {
                    deleted_tickets.push(id);
                    // Kept as keys in the workspace's scope: the cleanup
                    // deletes through unscoped storage.
                    deleted_ticket_files.extend(
                        deleted
                            .attachment_paths
                            .iter()
                            .map(|p| crate::utils::storage::workspace_key(workspace_id, p)),
                    );
                }
            }
        }

        // Their sessions end, and with them every standing way to sign in.
        crate::repository::active_sessions::revoke_all_sessions(conn, &person)?;
        // Their groups, so each workspace member's pool drops the membership.
        for group_id in crate::repository::groups::get_group_ids_for_user(conn, &person)? {
            crate::repository::groups::remove_user_from_group(conn, &person, group_id)?;
        }
        // Saved import answers and source mappings that name them.
        crate::repository::imports::forget_person_answers(conn, person, &addresses)?;
        crate::repository::import_source_ids::forget_account(conn, person)?;
        // Their addresses, then every row the registry says is theirs.
        crate::repository::addresses::forget_person(conn, person)?;
        let deleted = delete_subject_rows(conn, person)?;

        let tombstone = tombstone(conn, person)?;
        let erased_at = tombstone
            .erased_at
            .map(|t| t.and_utc())
            .unwrap_or_else(Utc::now);

        let mut erased = vec![
            CertificateLine::erased("person_record", 1),
            CertificateLine::erased("addresses", before.addresses),
            CertificateLine::erased(
                "identity_records",
                deleted.get("identity").copied().unwrap_or(0) + places.contacts as i64,
            ),
            CertificateLine::erased(
                "activity_records",
                deleted.get("trace").copied().unwrap_or(0),
            ),
            CertificateLine::erased("sessions", before.sessions),
            CertificateLine::erased("photos", photos),
            CertificateLine::erased("mail_records", copies.mail),
            CertificateLine::erased("original_messages", copies.raw_mail.len() as i64),
            CertificateLine::erased("notifications", copies.notifications),
            CertificateLine::erased("searches", copies.searches),
            CertificateLine::erased("homes", places.sites as i64),
            CertificateLine::erased("home_addresses_on_tickets", places.ticket_places as i64),
        ];
        let mut kept = vec![
            CertificateLine::kept("comments", before.comments, "content_unlinked"),
            CertificateLine::kept("attachments", before.attachments, "content_unlinked"),
        ];
        match before.requested_tickets {
            RequestedTickets::Keep => kept.push(CertificateLine::kept(
                "requested_tickets",
                before.tickets_requested,
                "workspace_setting",
            )),
            RequestedTickets::Delete => erased.push(CertificateLine::erased(
                "requested_tickets",
                deleted_tickets.len() as i64,
            )),
        }
        // A stop the address asked for still holds, under a keyed hash.
        if copies.suppressions_kept > 0 {
            kept.push(CertificateLine::kept(
                "mail_suppressions",
                copies.suppressions_kept,
                "suppression_hashed",
            ));
        }
        // Not yet reached by this engine version: earlier change history.
        kept.push(CertificateLine::kept(
            "change_history",
            0,
            "not_yet_reached",
        ));
        let certificate = Certificate {
            engine_version: ENGINE_VERSION,
            scope: "workspace".to_string(),
            basis: basis.as_str().to_string(),
            erased_at,
            erased,
            kept,
            not_reached: NOT_REACHED.iter().map(|s| s.to_string()).collect(),
        };
        let cleanup = Cleanup {
            person,
            photo_keys,
            ticket_files: deleted_ticket_files,
            tickets: deleted_tickets.clone(),
            comments: deleted_comments,
            raw_mail: copies.raw_mail,
        };
        let ledger_id: i64 = diesel::insert_into(erasure_ledger::table)
            .values(NewLedgerEntry {
                person_uuid: Some(person),
                scope: certificate.scope.clone(),
                basis: certificate.basis.clone(),
                actor_uuid: actor,
                erased_at,
                engine_version: ENGINE_VERSION,
                address_hashes: Some(hashes),
                key_id: LEDGER_KEY_ID.to_string(),
                certificate: serde_json::to_value(&certificate)
                    .map_err(|e| diesel::result::Error::SerializationError(Box::new(e)))?,
                keys_expire_at: erased_at + chrono::Duration::days(KEYS_KEPT_DAYS),
                cleanup: Some(
                    serde_json::to_value(&cleanup)
                        .map_err(|e| diesel::result::Error::SerializationError(Box::new(e)))?,
                ),
            })
            .returning(erasure_ledger::id)
            .get_result(conn)?;

        crate::repository::users::emit_user_erased(conn, workspace_id, &tombstone)?;

        tracing::info!(
            user_uuid = %person,
            workspace_id,
            ledger_id,
            deleted_tickets = deleted_tickets.len(),
            "person erased in place"
        );
        Ok(Ok(Erased {
            ledger_id,
            person,
            workspace_id,
            certificate,
            deleted_tickets,
            cleanup,
        }))
    })
}

/// One erasure as the workspace's Erasures list shows it.
#[derive(Debug, Clone, Serialize, Queryable)]
pub struct ErasureRecord {
    pub id: i64,
    pub erased_at: DateTime<Utc>,
    pub basis: String,
    pub actor_uuid: Option<Uuid>,
    pub certificate: serde_json::Value,
}

// sync-audit-only: read-only list of the pinned workspace's erasures
/// The pinned workspace's erasures, newest first.
pub fn list_erasures(conn: &mut DbConnection) -> QueryResult<Vec<ErasureRecord>> {
    erasure_ledger::table
        .filter(
            erasure_ledger::workspace_id
                .nullable()
                .eq(crate::repository::pinned_workspace().nullable()),
        )
        .order((erasure_ledger::erased_at.desc(), erasure_ledger::id.desc()))
        .select((
            erasure_ledger::id,
            erasure_ledger::erased_at,
            erasure_ledger::basis,
            erasure_ledger::actor_uuid,
            erasure_ledger::certificate,
        ))
        .load(conn)
}

// sync-audit-only: marks the ledger row's cleanup done; no synced row changes
/// Record that ledger row `id`'s cleanup is done: the list goes, the time
/// stays.
pub fn mark_cleaned(conn: &mut DbConnection, id: i64) -> QueryResult<usize> {
    diesel::update(erasure_ledger::table.find(id))
        .set((
            erasure_ledger::cleanup.eq(None::<serde_json::Value>),
            erasure_ledger::cleaned_at.eq(Some(Utc::now())),
        ))
        .execute(conn)
}

/// A ledger row whose cleanup hasn't been recorded done.
#[derive(Debug, Clone)]
pub struct PendingCleanup {
    pub id: i64,
    pub workspace_id: i32,
    pub cleanup: Cleanup,
}

// sync-audit-only: read-only scan of unfinished cleanups
/// Every ledger row, in every workspace the connection can read, whose
/// cleanup is still to do and which was erased before `before`, oldest
/// first. A row whose list doesn't read is skipped.
pub fn pending_cleanups(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<Vec<PendingCleanup>> {
    let rows: Vec<(i64, i32, Option<serde_json::Value>)> = erasure_ledger::table
        .filter(erasure_ledger::cleaned_at.is_null())
        .filter(erasure_ledger::erased_at.lt(before))
        .order(erasure_ledger::erased_at.asc())
        .limit(limit)
        .select((
            erasure_ledger::id,
            erasure_ledger::workspace_id,
            erasure_ledger::cleanup,
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(id, workspace_id, cleanup)| PendingCleanup {
            id,
            workspace_id,
            cleanup: cleanup
                .and_then(|v| serde_json::from_value(v).ok())
                .unwrap_or_default(),
        })
        .collect())
}

// sync-audit-only: clears ledger keys past their date; no synced row changes
/// Clear the uuid and address hashes of every ledger row past its
/// `keys_expire_at`, across workspaces (run elevated). Returns how many.
pub fn expire_keys(conn: &mut DbConnection, now: DateTime<Utc>) -> QueryResult<usize> {
    diesel::update(
        erasure_ledger::table
            .filter(erasure_ledger::keys_expire_at.le(now))
            .filter(
                erasure_ledger::person_uuid
                    .is_not_null()
                    .or(erasure_ledger::address_hashes.is_not_null()),
            ),
    )
    .set((
        erasure_ledger::person_uuid.eq(None::<Uuid>),
        erasure_ledger::address_hashes.eq(None::<Vec<Option<String>>>),
    ))
    .execute(conn)
}

/// A hold on a person: the workspace must not erase them yet.
#[derive(Debug, Clone, Serialize, Queryable)]
pub struct Hold {
    pub user_uuid: Uuid,
    pub reason: String,
    pub placed_by: Option<Uuid>,
    pub placed_at: DateTime<Utc>,
}

/// The pinned workspace's hold on `person`, if any.
pub fn hold_of(conn: &mut DbConnection, person: Uuid) -> QueryResult<Option<Hold>> {
    person_holds::table
        .filter(
            person_holds::workspace_id
                .nullable()
                .eq(crate::repository::pinned_workspace().nullable()),
        )
        .filter(person_holds::user_uuid.eq(person))
        .select((
            person_holds::user_uuid,
            person_holds::reason,
            person_holds::placed_by,
            person_holds::placed_at,
        ))
        .first(conn)
        .optional()
}

// sync-audit-only: a hold is the workspace's own record, read where an erasure is offered
/// Hold `person` in the pinned workspace, or change the reason of a hold.
pub fn place_hold(
    conn: &mut DbConnection,
    person: Uuid,
    reason: &str,
    placed_by: Option<Uuid>,
) -> QueryResult<Hold> {
    diesel::insert_into(person_holds::table)
        .values((
            person_holds::user_uuid.eq(person),
            person_holds::reason.eq(reason),
            person_holds::placed_by.eq(placed_by),
        ))
        .on_conflict((person_holds::workspace_id, person_holds::user_uuid))
        .do_update()
        .set((
            person_holds::reason.eq(reason),
            person_holds::placed_by.eq(placed_by),
            person_holds::placed_at.eq(Utc::now()),
        ))
        .returning((
            person_holds::user_uuid,
            person_holds::reason,
            person_holds::placed_by,
            person_holds::placed_at,
        ))
        .get_result(conn)
}

// sync-audit-only: a hold is the workspace's own record, read where an erasure is offered
/// Release the pinned workspace's hold on `person`. Returns whether there was one.
pub fn release_hold(conn: &mut DbConnection, person: Uuid) -> QueryResult<bool> {
    let n = diesel::delete(
        person_holds::table
            .filter(
                person_holds::workspace_id
                    .nullable()
                    .eq(crate::repository::pinned_workspace().nullable()),
            )
            .filter(person_holds::user_uuid.eq(person)),
    )
    .execute(conn)?;
    Ok(n > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_hashes_the_same_however_it_is_written() {
        if std::env::var("JWT_SECRET").is_err() {
            std::env::set_var("JWT_SECRET", "test-secret-key-for-testing-only");
        }
        assert_eq!(
            address_hash("Sam@Example.test "),
            address_hash("sam@example.test")
        );
        assert_ne!(
            address_hash("sam@example.test"),
            address_hash("sal@example.test")
        );
        assert_eq!(address_hash("sam@example.test").map(|h| h.len()), Some(64));
    }

    /// `HMAC-SHA256("pinned-jwt-secret-for-the-ledger-vector",
    /// "nosdesk erasure ledger v1")`, and the hash of `sam@example.test`
    /// under it, computed outside this code with `openssl dgst -hmac`.
    const PINNED_JWT: &str = "pinned-jwt-secret-for-the-ledger-vector";
    const PINNED_KEY: &str = "a88e52d3c06e2d4d7acf10f67e4112001a8bed784c8eea5965bdb43c9a456ea9";
    const PINNED_HASH: &str = "efe1305b7e7704241ed88ff2e4fb5aa86377016f517c742c32334e3030db41ca";

    fn hash_under(bytes: [u8; 32], address: &str) -> String {
        address_hash_with(
            &ring::hmac::Key::new(ring::hmac::HMAC_SHA256, &bytes),
            address,
        )
    }

    #[test]
    fn without_an_explicit_key_the_key_is_derived_from_jwt_secret_as_before() {
        let bytes = ledger_key_bytes(None, Some(PINNED_JWT)).unwrap().unwrap();
        assert_eq!(hex::encode(bytes), PINNED_KEY);
        assert_eq!(hash_under(bytes, "Sam@Example.test "), PINNED_HASH);
        // An empty ERASURE_LEDGER_KEY counts as unset.
        assert_eq!(
            ledger_key_bytes(Some("  "), Some(PINNED_JWT)).unwrap(),
            Some(bytes)
        );
        assert_eq!(ledger_key_bytes(None, None).unwrap(), None);
        assert_eq!(ledger_key_bytes(None, Some("")).unwrap(), None);
    }

    #[test]
    fn the_printed_key_keeps_old_hashes_matching_after_jwt_secret_changes() {
        let before = ledger_key_bytes(None, Some(PINNED_JWT)).unwrap().unwrap();
        let stored = hash_under(before, "sam@example.test");
        let printed = hex::encode(before);

        let after = ledger_key_bytes(Some(&printed), Some("a-different-rotated-jwt-secret"))
            .unwrap()
            .unwrap();
        assert_eq!(after, before);
        assert_eq!(hash_under(after, "sam@example.test"), stored);
        // Upper case and surrounding whitespace read the same key.
        let shouted = format!(" {} ", printed.to_uppercase());
        assert_eq!(
            ledger_key_bytes(Some(&shouted), None).unwrap(),
            Some(before)
        );

        // Without it, the rotated secret gives a key the old hashes miss.
        let rotated = ledger_key_bytes(None, Some("a-different-rotated-jwt-secret"))
            .unwrap()
            .unwrap();
        assert_ne!(hash_under(rotated, "sam@example.test"), stored);
    }

    #[test]
    fn a_malformed_explicit_key_is_refused() {
        for bad in [
            "abc",
            &PINNED_KEY[..62],
            &format!("{PINNED_KEY}00"),
            &format!("{}zz", &PINNED_KEY[..62]),
            &"g".repeat(64),
        ] {
            let err = ledger_key_bytes(Some(bad), Some(PINNED_JWT)).unwrap_err();
            assert!(err.contains(LEDGER_KEY_ENV), "{err}");
        }
    }

    #[test]
    fn only_the_persons_own_uploads_are_their_photos() {
        let person = Uuid::new_v4();
        assert_eq!(
            own_photo_key(&format!("/uploads/users/{person}/avatar.webp"), person),
            Some(format!("users/{person}/avatar.webp"))
        );
        assert_eq!(
            own_photo_key(
                &format!("/uploads/users/avatars/{person}_avatar.webp"),
                person
            ),
            Some(format!("users/avatars/{person}_avatar.webp"))
        );
        assert_eq!(
            own_photo_key("/uploads/users/avatars/default.webp", person),
            None
        );
        assert_eq!(own_photo_key("https://example.test/a.png", person), None);
        assert_eq!(
            own_photo_key(&format!("/uploads/tickets/1/{person}.png"), person),
            None
        );
    }

    #[test]
    fn requested_tickets_round_trip() {
        for v in [RequestedTickets::Keep, RequestedTickets::Delete] {
            assert_eq!(RequestedTickets::parse(v.as_str()), Some(v));
        }
        assert_eq!(RequestedTickets::parse("archive"), None);
    }
}
