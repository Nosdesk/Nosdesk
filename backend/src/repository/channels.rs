//! Repository functions for the channels framework.
//!
//! Three concerns live here:
//!   1. CRUD on `channels` rows (admin config).
//!   2. Encrypted secrets via `channel_credentials` — plaintext never
//!      leaves this module once stored.
//!   3. Dedup + threading lookups on `channel_messages`.
//!
//! Higher-level orchestration (which adapter handles which provider,
//! thread-resolution cascade) lives in `services::channels`.

use diesel::prelude::*;
use diesel::QueryResult;
use serde_json::json;

use crate::db::DbConnection;
use crate::models::{
    Channel, ChannelCredential, ChannelMessage, ChannelUpdate, NewChannel, NewChannelCredential,
    NewChannelMessage, SyncAggregate, SyncOp,
};
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;
use crate::utils::encryption;

/// Sync-event payload for a channel. Excludes `runtime_state` +
/// `last_polled_at` (operational poll churn) and carries no
/// credentials — those live encrypted in channel_credentials and
/// never touch the channel row.
fn channel_sync_payload(c: &Channel) -> serde_json::Value {
    json!({
        "id": c.id,
        "provider": c.provider,
        "name": c.name,
        "enabled": c.enabled,
        "config": c.config,
        "created_at": c.created_at,
        "updated_at": c.updated_at,
    })
}

// ---------- channels table ----------

pub fn list_channels(conn: &mut DbConnection) -> QueryResult<Vec<Channel>> {
    use crate::schema::channels::dsl::*;
    channels.order(id.asc()).load(conn)
}

/// Only channels the registry should actively run. Used at startup.
pub fn list_enabled(conn: &mut DbConnection) -> QueryResult<Vec<Channel>> {
    use crate::schema::channels::dsl::*;
    channels.filter(enabled.eq(true)).order(id.asc()).load(conn)
}

pub fn find(conn: &mut DbConnection, channel_id: i32) -> QueryResult<Channel> {
    use crate::schema::channels::dsl::*;
    channels.find(channel_id).first(conn)
}

/// Find-or-create by `provider` name. Used by the phase-1 single-mailbox
/// admin UI which upserts the one `email_imap` row; multi-mailbox UIs can
/// call `create`/`update` directly keyed on `id`.
pub fn find_by_provider(
    conn: &mut DbConnection,
    provider_name: &str,
) -> QueryResult<Option<Channel>> {
    use crate::schema::channels::dsl::*;
    channels
        .filter(provider.eq(provider_name))
        .first(conn)
        .optional()
}

pub fn create(conn: &mut DbConnection, new: NewChannel) -> QueryResult<Channel> {
    use crate::schema::channels::dsl::*;
    conn.transaction(|conn| {
        let channel: Channel = diesel::insert_into(channels)
            .values(&new)
            .get_result(conn)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Channel,
                aggregate_id: channel.id.to_string(),
                op: SyncOp::Insert,
                event_type: "channel.created",
                data: channel_sync_payload(&channel),
                groups: groups::workspace(),
                causation_id: None,
            },
        )?;
        Ok(channel)
    })
}

/// Find-or-create the workspace's single `email_managed` channel (the hosted
/// managed default address `support@<slug>.<tenant_domain>`). Called from the
/// inbound webhook on a connection elevated for the workspace: the elevated
/// role BYPASSES RLS, so the lookup filters by `workspace_id` explicitly
/// (never provider-only — that would read across tenants); the insert's
/// `workspace_id` comes from the GUC default the elevation set. At most one
/// exists per workspace — a partial unique index backs that, so a concurrent
/// webhook race surfaces as a unique violation, which re-selects instead of
/// failing.
pub fn ensure_managed_channel(
    conn: &mut DbConnection,
    for_workspace_id: i32,
) -> QueryResult<Channel> {
    use crate::schema::channels::dsl::*;
    let managed = crate::models::CHANNEL_PROVIDER_EMAIL_MANAGED;
    let found: Option<Channel> = channels
        .filter(provider.eq(managed))
        .filter(workspace_id.eq(for_workspace_id))
        .order(id.asc())
        .first(conn)
        .optional()?;
    if let Some(ch) = found {
        return Ok(ch);
    }
    match create(
        conn,
        NewChannel {
            provider: managed.into(),
            name: "Email".into(),
            enabled: true,
            config: serde_json::json!({}),
        },
    ) {
        Ok(channel) => Ok(channel),
        Err(diesel::result::Error::DatabaseError(
            diesel::result::DatabaseErrorKind::UniqueViolation,
            _,
        )) => channels
            .filter(provider.eq(managed))
            .filter(workspace_id.eq(for_workspace_id))
            .order(id.asc())
            .first(conn),
        Err(e) => Err(e),
    }
}

pub fn update(
    conn: &mut DbConnection,
    channel_id: i32,
    change: ChannelUpdate,
) -> QueryResult<Channel> {
    use crate::schema::channels::dsl::*;
    // `channel.configured` covers config / credential-pointer /
    // enabled changes uniformly; the payload carries the resulting
    // `enabled` so consumers can read the on/off state without a
    // separate enabled/disabled event variant.
    conn.transaction(|conn| {
        let channel: Channel = diesel::update(channels.find(channel_id))
            .set(&change)
            .get_result(conn)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Channel,
                aggregate_id: channel.id.to_string(),
                op: SyncOp::Update,
                event_type: "channel.configured",
                data: channel_sync_payload(&channel),
                groups: groups::workspace(),
                causation_id: None,
            },
        )?;
        Ok(channel)
    })
}

pub fn delete(conn: &mut DbConnection, channel_id: i32) -> QueryResult<usize> {
    use crate::schema::channels::dsl::*;
    conn.transaction(|conn| {
        let channel: Option<Channel> = channels
            .find(channel_id)
            .first::<Channel>(conn)
            .optional()?;
        let Some(channel) = channel else {
            return Ok(0);
        };
        let deleted = diesel::delete(channels.find(channel_id)).execute(conn)?;
        emit::record(
            conn,
            SyncEmit {
                aggregate: SyncAggregate::Channel,
                aggregate_id: channel.id.to_string(),
                op: SyncOp::Delete,
                event_type: "channel.deleted",
                data: channel_sync_payload(&channel),
                groups: groups::workspace(),
                causation_id: None,
            },
        )?;
        Ok(deleted)
    })
}

// sync-audit-only: runtime_state + last_polled_at are written on every poll tick (IMAP UID cursors, last-poll timestamps) — high-volume operational churn, not a config change. Emitting a sync event per poll would flood the stream; the user-facing config changes go through update() as channel.configured.
/// Persist the adapter's runtime state (e.g. last IMAP UID). Narrower than
/// `update()` so adapters don't accidentally touch the user-editable
/// config on every poll tick.
pub fn update_runtime_state(
    conn: &mut DbConnection,
    channel_id: i32,
    state: serde_json::Value,
) -> QueryResult<usize> {
    use crate::schema::channels::dsl::*;
    diesel::update(channels.find(channel_id))
        .set((
            runtime_state.eq(state),
            last_polled_at.eq(chrono::Utc::now().naive_utc()),
        ))
        .execute(conn)
}

// ---------- channel_credentials table ----------

/// Error returned when encryption / decryption fails. We wrap Diesel and
/// encryption errors in a single type so callers don't have to stitch
/// them together at every call site.
#[derive(Debug)]
pub enum CredentialError {
    Db(diesel::result::Error),
    Crypto(String),
}

impl std::fmt::Display for CredentialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Db(e) => write!(f, "database error: {e}"),
            Self::Crypto(m) => write!(f, "credential encryption error: {m}"),
        }
    }
}
impl std::error::Error for CredentialError {}

impl From<diesel::result::Error> for CredentialError {
    fn from(e: diesel::result::Error) -> Self {
        Self::Db(e)
    }
}

/// AAD purpose tag for channel credentials. Combined with the channel
/// id + credential type so an attacker with SQL UPDATE can't swap an
/// IMAP password ciphertext into a different channel or credential
/// slot and have it decrypt (RFC 5116 §1.2 bind-context).
const CHANNEL_CRED_AAD_TAG: &[u8] = b".nosdesk.channel.cred.v1";

pub(crate) fn channel_cred_aad(channel_id: i32, credential_type: &str) -> Vec<u8> {
    let ct = credential_type.as_bytes();
    let mut buf = Vec::with_capacity(4 + 1 + ct.len() + CHANNEL_CRED_AAD_TAG.len());
    buf.extend_from_slice(&channel_id.to_be_bytes());
    buf.push(b':');
    buf.extend_from_slice(ct);
    buf.extend_from_slice(CHANNEL_CRED_AAD_TAG);
    buf
}

// sync-audit-only: channel credential lifecycle. The encrypted value must never reach the sync stream; credential changes are observable via the channel_credentials audit trigger (W4) and the parent channel.configured event when the channel row itself changes.
/// Store (or replace) an encrypted credential for a channel. Upserts on
/// the `(channel_id, credential_type)` unique index so rotating a password
/// is a single call.
pub fn put_credential(
    conn: &mut DbConnection,
    channel_id: i32,
    credential_type: &str,
    plaintext: &str,
    expires_at: Option<chrono::NaiveDateTime>,
) -> Result<(), CredentialError> {
    use crate::schema::channel_credentials::dsl as cc;

    let kr = encryption::keyring();
    // encrypted-column: channel_credentials.encrypted_value
    let aad = channel_cred_aad(channel_id, credential_type);
    let encrypted = kr
        .encrypt(plaintext.as_bytes(), &aad)
        .map_err(|e| CredentialError::Crypto(e.to_string()))?;
    let kek_id = kr.current_version() as i16;

    let row = NewChannelCredential {
        channel_id,
        credential_type: credential_type.to_string(),
        encrypted_value: encrypted,
        encrypted_kek_id: kek_id,
        expires_at,
    };

    diesel::insert_into(cc::channel_credentials)
        .values(&row)
        .on_conflict((cc::channel_id, cc::credential_type))
        .do_update()
        .set((
            cc::encrypted_value.eq(diesel::upsert::excluded(cc::encrypted_value)),
            cc::encrypted_kek_id.eq(diesel::upsert::excluded(cc::encrypted_kek_id)),
            cc::expires_at.eq(diesel::upsert::excluded(cc::expires_at)),
        ))
        .execute(conn)?;

    Ok(())
}

/// Fetch and decrypt a credential. Returns `Ok(None)` if no row exists
/// for that `(channel_id, credential_type)`, `Err` only on DB failure or
/// a decryption error (sidecar/blob `kek_id` mismatch, wrong AAD, etc.).
pub fn get_credential(
    conn: &mut DbConnection,
    channel_id: i32,
    credential_type: &str,
) -> Result<Option<String>, CredentialError> {
    use crate::schema::channel_credentials::dsl as cc;

    let row: Option<ChannelCredential> = cc::channel_credentials
        .filter(cc::channel_id.eq(channel_id))
        .filter(cc::credential_type.eq(credential_type))
        .first(conn)
        .optional()?;

    match row {
        Some(r) => {
            // Authoritative kek_id is the one inside the blob; the
            // sidecar is an indexed mirror. Disagreement means either
            // a write skipped the sidecar update (bug) or someone
            // patched the column directly (tampering). Reject either.
            let blob_kek_id = encryption::Keyring::read_kek_id(&r.encrypted_value)
                .map_err(|e| CredentialError::Crypto(e.to_string()))?;
            if blob_kek_id as i16 != r.encrypted_kek_id {
                return Err(CredentialError::Crypto(format!(
                    "channel_credentials row #{} sidecar kek_id ({}) disagrees with blob ({})",
                    r.id, r.encrypted_kek_id, blob_kek_id
                )));
            }
            let aad = channel_cred_aad(channel_id, credential_type);
            let plaintext_bytes = encryption::keyring()
                .decrypt(&r.encrypted_value, &aad)
                .map_err(|e| CredentialError::Crypto(e.to_string()))?;
            let s = String::from_utf8(plaintext_bytes.to_vec())
                .map_err(|_| CredentialError::Crypto("credential is not valid UTF-8".into()))?;
            Ok(Some(s))
        }
        None => Ok(None),
    }
}

// sync-audit-only: channel credential lifecycle; same rationale as put_credential — never emit credential values, covered by the channel_credentials audit trigger (W4).
pub fn delete_credential(
    conn: &mut DbConnection,
    channel_id: i32,
    credential_type: &str,
) -> QueryResult<usize> {
    use crate::schema::channel_credentials::dsl as cc;
    diesel::delete(
        cc::channel_credentials
            .filter(cc::channel_id.eq(channel_id))
            .filter(cc::credential_type.eq(credential_type)),
    )
    .execute(conn)
}

// ---------- channel_messages table ----------

// sync-audit-only: channel_messages is the high-volume dedup/threading ledger (one row per inbound + outbound message). The business event is the ticket/comment the message produces, which emits via the ticket/comment aggregates; the raw message row is operational and not a tier-1 aggregate.
/// Record a message we processed (inbound or outbound). Idempotent on the
/// `(channel_id, external_id, direction)` unique index — if we somehow
/// process the same message twice we get the existing row back.
pub fn record_message(
    conn: &mut DbConnection,
    new: NewChannelMessage,
) -> QueryResult<ChannelMessage> {
    use crate::schema::channel_messages::dsl as cm;
    diesel::insert_into(cm::channel_messages)
        .values(&new)
        .on_conflict((cm::channel_id, cm::external_id, cm::direction))
        .do_update()
        .set(cm::received_at.eq(diesel::upsert::excluded(cm::received_at)))
        .get_result(conn)
}

/// Look up a single `channel_messages` row by its channel-scoped
/// external id. Used by the thread resolver to walk `In-Reply-To` /
/// `References` chains back to the ticket.
/// Whether the email behind a comment, or with no comment the first email
/// on the ticket, was sent by a machine: an `Auto-Submitted` value other than
/// `no`, `Precedence: bulk`, `list` or `junk`, a `List-Id`, or a loop marker
/// (plan 11.3). A rule doesn't answer one, so it can't start a mail loop.
/// The inbound pipeline already drops most of these; `List-Id` mail gets
/// through. False when no inbound email is on record.
pub fn automated_inbound(
    conn: &mut DbConnection,
    ticket_id: i32,
    comment_id: Option<i32>,
) -> QueryResult<bool> {
    use crate::schema::channel_messages::dsl as cm;
    let mut query = cm::channel_messages
        .filter(cm::ticket_id.eq(ticket_id))
        .filter(cm::direction.eq(crate::models::CHANNEL_DIRECTION_INBOUND))
        .into_boxed();
    if let Some(comment_id) = comment_id {
        query = query.filter(cm::comment_id.eq(comment_id));
    }
    let metadata: Option<Option<serde_json::Value>> = query
        .order(cm::id.asc())
        .select(cm::raw_metadata)
        .first(conn)
        .optional()?;
    Ok(metadata
        .flatten()
        .is_some_and(|m| headers_mark_automated(&m)))
}

/// A `channel_messages` row's `raw_metadata` without its headers, as SQL:
/// the review hold and its release stay (with no sender address), and
/// `automated: true` stands in for headers that said a machine sent it, so
/// [`automated_inbound`] and the rule clocks still know. `NULL` when nothing
/// is left. The headers retention job and an erasure write it.
pub const RAW_METADATA_WITHOUT_HEADERS: &str = "(CASE WHEN raw_metadata IS NULL THEN NULL ELSE \
    NULLIF(((raw_metadata - 'headers') #- '{held,from}') \
           || CASE WHEN EXISTS ( \
                 SELECT 1 FROM jsonb_array_elements(CASE WHEN jsonb_typeof(raw_metadata -> 'headers') = 'array' \
                                                         THEN raw_metadata -> 'headers' ELSE '[]'::jsonb END) h \
                  WHERE (lower(h ->> 0) = 'auto-submitted' AND lower(btrim(h ->> 1)) <> 'no') \
                     OR (lower(h ->> 0) = 'precedence' AND lower(btrim(h ->> 1)) IN ('bulk', 'list', 'junk')) \
                     OR lower(h ->> 0) IN ('list-id', 'x-loop', 'x-auto-response-suppress', \
                                           'x-autoreply', 'x-autorespond')) \
              THEN '{\"automated\": true}'::jsonb ELSE '{}'::jsonb END, \
           '{}'::jsonb) END)";

/// [`automated_inbound`]'s header test, over `raw_metadata.headers` as the
/// IMAP adapter stores them: `[[name, value], ..]`, or the `automated` mark
/// left when the headers went ([`RAW_METADATA_WITHOUT_HEADERS`]).
fn headers_mark_automated(raw_metadata: &serde_json::Value) -> bool {
    if raw_metadata.get("automated") == Some(&serde_json::Value::Bool(true)) {
        return true;
    }
    let headers = raw_metadata
        .get("headers")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|pair| {
            let pair = pair.as_array()?;
            Some((pair.first()?.as_str()?, pair.get(1)?.as_str()?))
        });
    headers.into_iter().any(|(name, value)| {
        let value = value.trim().to_ascii_lowercase();
        match name.to_ascii_lowercase().as_str() {
            "auto-submitted" => value != "no",
            "precedence" => matches!(value.as_str(), "bulk" | "list" | "junk"),
            "list-id" | "x-loop" | "x-auto-response-suppress" | "x-autoreply" | "x-autorespond" => {
                true
            }
            _ => false,
        }
    })
}

pub fn find_by_external_id(
    conn: &mut DbConnection,
    channel_id: i32,
    external_id_value: &str,
) -> QueryResult<Option<ChannelMessage>> {
    use crate::schema::channel_messages::dsl as cm;
    cm::channel_messages
        .filter(cm::channel_id.eq(channel_id))
        .filter(cm::external_id.eq(external_id_value))
        .first(conn)
        .optional()
}

/// The messages held on `channel_id` as our own mail come back
/// (`services::channels::own_mail`) and not yet processed anyway, newest
/// first: inbound rows with no ticket whose metadata carries a `held` record
/// and no `released` one.
pub fn list_held(conn: &mut DbConnection, channel_id: i32) -> QueryResult<Vec<ChannelMessage>> {
    use crate::schema::channel_messages::dsl as cm;
    use diesel::dsl::sql;
    use diesel::sql_types::Bool;
    cm::channel_messages
        .filter(cm::channel_id.eq(channel_id))
        .filter(cm::direction.eq(crate::models::CHANNEL_DIRECTION_INBOUND))
        .filter(cm::ticket_id.is_null())
        .filter(sql::<Bool>(
            "raw_metadata ? 'held' AND NOT (raw_metadata ? 'released')",
        ))
        .order(cm::id.desc())
        .limit(200)
        .load(conn)
}

/// One `channel_messages` row on `channel_id` by its id.
pub fn find_message(
    conn: &mut DbConnection,
    channel_id: i32,
    id: i64,
) -> QueryResult<Option<ChannelMessage>> {
    use crate::schema::channel_messages::dsl as cm;
    cm::channel_messages
        .filter(cm::channel_id.eq(channel_id))
        .filter(cm::id.eq(id))
        .first(conn)
        .optional()
}

// sync-audit-only: links a held channel_messages row (the operational dedup ledger) to the ticket and comment processing it anyway produced; those emit through their own aggregates, attributed to the admin who released it.
/// Link a held message to what processing it produced, with `raw_metadata`
/// carrying the release. Only a row still held (no ticket yet) is updated.
pub fn mark_released(
    conn: &mut DbConnection,
    id: i64,
    ticket_id: i32,
    comment_id: i32,
    author_user_uuid: uuid::Uuid,
    raw_metadata: serde_json::Value,
) -> QueryResult<usize> {
    use crate::schema::channel_messages::dsl as cm;
    diesel::update(
        cm::channel_messages
            .filter(cm::id.eq(id))
            .filter(cm::ticket_id.is_null()),
    )
    .set((
        cm::ticket_id.eq(ticket_id),
        cm::comment_id.eq(comment_id),
        cm::author_user_uuid.eq(author_user_uuid),
        cm::raw_metadata.eq(raw_metadata),
    ))
    .execute(conn)
}

/// Look up the channel-recorded `from_address` for each of the given
/// comment ids in a single query. Returned as a `HashMap` keyed by
/// `comment_id` so callers can do a cheap O(1) merge with the rest of
/// the comment payload.
///
/// Used by the comment list endpoint to surface the customer's email
/// (or future chat sender's address) on the second line of the comment
/// header — even for comments older than when the inbound pipeline
/// started stamping `from_address` into `channel_metadata` directly.
pub fn from_addresses_for_comments(
    conn: &mut DbConnection,
    comment_ids: &[i32],
) -> QueryResult<std::collections::HashMap<i32, String>> {
    use crate::schema::channel_messages::dsl as cm;
    if comment_ids.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows: Vec<(Option<i32>, Option<String>)> = cm::channel_messages
        .filter(cm::comment_id.eq_any(comment_ids))
        .filter(cm::from_address.is_not_null())
        .select((cm::comment_id, cm::from_address))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|(cid, addr)| match (cid, addr) {
            (Some(c), Some(a)) => Some((c, a)),
            _ => None,
        })
        .collect())
}

/// Walk a list of parent external IDs (In-Reply-To + References chain)
/// and return the first ticket id we find. Batched into a single SQL
/// query — this runs on every inbound message so it needs to be cheap.
pub fn find_ticket_by_reference_chain(
    conn: &mut DbConnection,
    channel_id: i32,
    external_ids: &[String],
) -> QueryResult<Option<i32>> {
    use crate::schema::channel_messages::dsl as cm;
    if external_ids.is_empty() {
        return Ok(None);
    }
    let row: Option<Option<i32>> = cm::channel_messages
        .filter(cm::channel_id.eq(channel_id))
        .filter(cm::external_id.eq_any(external_ids))
        .filter(cm::ticket_id.is_not_null())
        .select(cm::ticket_id)
        .first(conn)
        .optional()?;
    // `select(ticket_id)` yields Option<i32>; `.optional()` wraps it again.
    Ok(row.flatten())
}

/// Record the last-seen message in a thread so adapters that need a
/// parent reference (e.g. email In-Reply-To) can look it up when
/// sending a tech's reply.
pub fn latest_inbound_for_ticket(
    conn: &mut DbConnection,
    channel_id: i32,
    ticket_id: i32,
) -> QueryResult<Option<ChannelMessage>> {
    use crate::models::CHANNEL_DIRECTION_INBOUND;
    use crate::schema::channel_messages::dsl as cm;
    cm::channel_messages
        .filter(cm::channel_id.eq(channel_id))
        .filter(cm::ticket_id.eq(ticket_id))
        .filter(cm::direction.eq(CHANNEL_DIRECTION_INBOUND))
        // Rows recorded together share `received_at`; the later insert wins.
        .order((cm::received_at.desc(), cm::id.desc()))
        .first(conn)
        .optional()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CHANNEL_DIRECTION_INBOUND, CHANNEL_DIRECTION_OUTBOUND};
    use crate::test_helpers::{setup_test_connection, TestFixtures};
    use serde_json::json;

    #[test]
    fn machine_sent_mail_is_told_by_its_headers() {
        let mail = |headers: serde_json::Value| json!({ "headers": headers });
        for automated in [
            mail(json!([["Auto-Submitted", "auto-replied"]])),
            mail(json!([["auto-submitted", " Auto-Generated "]])),
            mail(json!([["Precedence", "bulk"]])),
            mail(json!([["Precedence", "List"]])),
            mail(json!([["List-Id", "<team.lists.example>"]])),
            mail(json!([["X-Auto-Response-Suppress", "All"]])),
        ] {
            assert!(headers_mark_automated(&automated), "{automated}");
        }
        for human in [
            mail(json!([["Auto-Submitted", "no"], ["Subject", "Printer"]])),
            mail(json!([["Precedence", "first-class"]])),
            mail(json!([])),
            json!({ "auto_ack": true }),
        ] {
            assert!(!headers_mark_automated(&human), "{human}");
        }
    }

    #[test]
    fn ensure_managed_channel_is_idempotent() {
        let mut conn = setup_test_connection();
        // Bootstrap workspace id=1 (the test connection's pinned workspace).
        let first = ensure_managed_channel(&mut conn, 1).unwrap();
        assert_eq!(
            first.provider,
            crate::models::CHANNEL_PROVIDER_EMAIL_MANAGED
        );
        assert!(first.enabled);

        let second = ensure_managed_channel(&mut conn, 1).unwrap();
        assert_eq!(
            second.id, first.id,
            "a second ensure must return the existing channel, not mint another"
        );

        // The partial unique index backstops the race path: a direct duplicate
        // insert must be rejected.
        let dup = create(
            &mut conn,
            NewChannel {
                provider: crate::models::CHANNEL_PROVIDER_EMAIL_MANAGED.into(),
                name: "Email".into(),
                enabled: true,
                config: json!({}),
            },
        );
        assert!(matches!(
            dup,
            Err(diesel::result::Error::DatabaseError(
                diesel::result::DatabaseErrorKind::UniqueViolation,
                _
            ))
        ));
    }

    #[test]
    fn channel_crud_roundtrip() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");
        assert_eq!(ch.provider, "email_imap");
        assert!(ch.enabled);

        let fetched = find(&mut conn, ch.id).unwrap();
        assert_eq!(fetched.id, ch.id);

        let listed = list_enabled(&mut conn).unwrap();
        assert!(listed.iter().any(|c| c.id == ch.id));

        let updated = update(
            &mut conn,
            ch.id,
            ChannelUpdate {
                enabled: Some(false),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(!updated.enabled);

        let enabled_only = list_enabled(&mut conn).unwrap();
        assert!(!enabled_only.iter().any(|c| c.id == ch.id));
    }

    #[test]
    fn find_by_provider_returns_singleton() {
        // Unique provider string so this test is independent of any
        // rows the dev DB already has (a real `email_imap` mailbox is
        // common during local development).
        let provider = format!("test-unique-{}", uuid::Uuid::new_v4());
        let mut conn = setup_test_connection();
        assert!(find_by_provider(&mut conn, &provider).unwrap().is_none());
        let ch = TestFixtures::create_channel(&mut conn, &provider);
        let found = find_by_provider(&mut conn, &provider).unwrap();
        assert_eq!(found.unwrap().id, ch.id);
    }

    #[test]
    fn runtime_state_update_persists() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");
        update_runtime_state(&mut conn, ch.id, json!({ "last_seen_uid": 42 })).unwrap();
        let fetched = find(&mut conn, ch.id).unwrap();
        assert_eq!(fetched.runtime_state["last_seen_uid"], 42);
        assert!(fetched.last_polled_at.is_some());
    }

    #[test]
    fn credential_roundtrip_encrypts_at_rest() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");

        put_credential(&mut conn, ch.id, "imap_password", "hunter2", None).unwrap();

        // Raw row has ciphertext, not plaintext.
        use crate::schema::channel_credentials::dsl as cc;
        let raw: ChannelCredential = cc::channel_credentials
            .filter(cc::channel_id.eq(ch.id))
            .filter(cc::credential_type.eq("imap_password"))
            .first(&mut conn)
            .unwrap();
        // Framed blob, not the plaintext bytes.
        assert_ne!(raw.encrypted_value.as_slice(), b"hunter2");
        assert_eq!(raw.encrypted_kek_id, 1);

        // Decrypted value round-trips.
        let decrypted = get_credential(&mut conn, ch.id, "imap_password").unwrap();
        assert_eq!(decrypted.as_deref(), Some("hunter2"));
    }

    #[test]
    fn credential_upsert_replaces_existing() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");

        put_credential(&mut conn, ch.id, "imap_password", "old", None).unwrap();
        put_credential(&mut conn, ch.id, "imap_password", "new", None).unwrap();

        assert_eq!(
            get_credential(&mut conn, ch.id, "imap_password")
                .unwrap()
                .as_deref(),
            Some("new")
        );
    }

    #[test]
    fn credential_missing_returns_none() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");
        assert!(get_credential(&mut conn, ch.id, "imap_password")
            .unwrap()
            .is_none());
    }

    #[test]
    fn record_message_is_idempotent_on_same_external_id() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");

        let msg1 = record_message(
            &mut conn,
            NewChannelMessage {
                channel_id: ch.id,
                external_id: "<abc@example.com>".to_string(),
                direction: CHANNEL_DIRECTION_INBOUND.to_string(),
                ticket_id: None,
                comment_id: None,
                in_reply_to: None,
                from_address: Some("alice@example.com".to_string()),
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();

        // Replaying the same external_id returns the same row.
        let msg2 = record_message(
            &mut conn,
            NewChannelMessage {
                channel_id: ch.id,
                external_id: "<abc@example.com>".to_string(),
                direction: CHANNEL_DIRECTION_INBOUND.to_string(),
                ticket_id: None,
                comment_id: None,
                in_reply_to: None,
                from_address: Some("alice@example.com".to_string()),
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();

        assert_eq!(msg1.id, msg2.id);
    }

    #[test]
    fn find_ticket_by_reference_chain_matches_first_hit() {
        let mut conn = setup_test_connection();
        let user = TestFixtures::create_user(&mut conn, "u", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(user.uuid), None);
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");

        record_message(
            &mut conn,
            NewChannelMessage {
                channel_id: ch.id,
                external_id: "<parent@x>".to_string(),
                direction: CHANNEL_DIRECTION_OUTBOUND.to_string(),
                ticket_id: Some(ticket.id),
                comment_id: None,
                in_reply_to: None,
                from_address: None,
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();

        // Chain includes a miss and a hit; we should find the ticket via the hit.
        let references = vec!["<unknown@somewhere>".to_string(), "<parent@x>".to_string()];
        let hit = find_ticket_by_reference_chain(&mut conn, ch.id, &references).unwrap();
        assert_eq!(hit, Some(ticket.id));

        let miss =
            find_ticket_by_reference_chain(&mut conn, ch.id, &["<nope@nope>".to_string()]).unwrap();
        assert_eq!(miss, None);
    }

    #[test]
    fn find_ticket_by_reference_chain_empty_is_none() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");
        assert_eq!(
            find_ticket_by_reference_chain(&mut conn, ch.id, &[]).unwrap(),
            None
        );
    }

    #[test]
    fn cascade_delete_on_channel_removes_credentials_and_messages() {
        let mut conn = setup_test_connection();
        let ch = TestFixtures::create_channel(&mut conn, "email_imap");
        put_credential(&mut conn, ch.id, "imap_password", "x", None).unwrap();
        record_message(
            &mut conn,
            NewChannelMessage {
                channel_id: ch.id,
                external_id: "<m@x>".to_string(),
                direction: CHANNEL_DIRECTION_INBOUND.to_string(),
                ticket_id: None,
                comment_id: None,
                in_reply_to: None,
                from_address: None,
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();

        assert_eq!(delete(&mut conn, ch.id).unwrap(), 1);

        // Credentials and messages gone too (FK CASCADE).
        use crate::schema::channel_credentials::dsl as cc;
        use crate::schema::channel_messages::dsl as cm;
        let creds_left: i64 = cc::channel_credentials
            .filter(cc::channel_id.eq(ch.id))
            .count()
            .get_result(&mut conn)
            .unwrap();
        let msgs_left: i64 = cm::channel_messages
            .filter(cm::channel_id.eq(ch.id))
            .count()
            .get_result(&mut conn)
            .unwrap();
        assert_eq!(creds_left, 0);
        assert_eq!(msgs_left, 0);
    }
}
