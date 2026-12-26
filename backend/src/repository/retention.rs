//! The retention schedules for copies of people: mail bodies and headers,
//! dead letters, archived notifications and stored originals (searches:
//! `search_query_log::prune_old_rows`).
//! Each runs across every workspace (call it elevated) and touches at most
//! `limit` rows per call, oldest first, so the scheduled job
//! (`services::scheduled_jobs`) works through a large table in short
//! transactions.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::sql_types::{Array, BigInt, Integer, Text, Timestamptz};

use crate::db::DbConnection;

/// The statuses an outbound row ends in. Mail naming an erased person in a
/// header lets go of its body only once it is one of these
/// (`person_copies::forget`): it is still someone else's mail to send.
pub const FINISHED_MAIL: &str = "('sent', 'dead', 'suppressed')";

// sync-audit-only: retention of the outbound mail queue, outside the synced pool
/// Let go of the body, headers and diagnostics of up to `limit` outbound
/// rows queued before `before`, whatever their status: mail not sent in
/// that long won't be now, so a row still queued, retrying or stuck
/// sending is marked dead and never sent. The row stays (recipient,
/// Message-ID, ticket) as the thread's record, and
/// [`crate::repository::outbound_emails::retry_now`] refuses it. Returns
/// how many.
pub fn prune_outbound_bodies(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<usize> {
    diesel::sql_query(
        "UPDATE outbound_emails \
         SET body_text = '', body_html = NULL, headers_json = '{}'::jsonb, \
             bounce_diagnostic = NULL, body_pruned_at = now(), \
             status = CASE WHEN status IN ('pending', 'failed', 'sending') THEN 'dead' \
                           ELSE status END, \
             last_error = CASE WHEN status IN ('pending', 'failed', 'sending') \
                               THEN 'not sent within the retention period' END \
         WHERE id IN (SELECT id FROM outbound_emails \
                      WHERE body_pruned_at IS NULL AND created_at < $1 \
                      ORDER BY created_at LIMIT $2 FOR UPDATE SKIP LOCKED)",
    )
    .bind::<Timestamptz, _>(before)
    .bind::<BigInt, _>(limit)
    .execute(conn)
}

// sync-audit-only: retention of inbound message headers, outside the synced pool
/// Let go of the headers of up to `limit` inbound messages received before
/// `before` (`channels::RAW_METADATA_WITHOUT_HEADERS`). A message still held
/// for review keeps them until it is released. Returns how many.
pub fn prune_channel_headers(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<usize> {
    diesel::sql_query(format!(
        "UPDATE channel_messages SET raw_metadata = {} \
         WHERE id IN (SELECT id FROM channel_messages \
                      WHERE raw_metadata ? 'headers' AND received_at < $1 \
                        AND NOT (raw_metadata ? 'held' AND NOT (raw_metadata ? 'released')) \
                      ORDER BY received_at LIMIT $2)",
        crate::repository::channels::RAW_METADATA_WITHOUT_HEADERS
    ))
    .bind::<Timestamptz, _>(before)
    .bind::<BigInt, _>(limit)
    .execute(conn)
}

// sync-audit-only: retention of the platform's dead-letter log, outside the synced pool
/// Delete up to `limit` dead letters received before `before`. Returns how
/// many.
pub fn prune_dead_letters(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<usize> {
    diesel::sql_query(
        "DELETE FROM inbound_dead_letters \
         WHERE id IN (SELECT id FROM inbound_dead_letters WHERE received_at < $1 \
                      ORDER BY received_at LIMIT $2)",
    )
    .bind::<Timestamptz, _>(before)
    .bind::<BigInt, _>(limit)
    .execute(conn)
}

// sync-audit-only: retention of archived notifications; the bell refetches and never shows archived rows
/// Delete up to `limit` notifications archived before `before`, with their
/// deliveries (which cascade). Returns how many.
pub fn prune_archived_notifications(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<usize> {
    diesel::sql_query(
        "DELETE FROM notifications \
         WHERE id IN (SELECT id FROM notifications WHERE archived_at < $1 \
                      ORDER BY archived_at LIMIT $2)",
    )
    .bind::<Timestamptz, _>(before)
    .bind::<BigInt, _>(limit)
    .execute(conn)
}

/// A comment whose stored original is due to go.
#[derive(Debug, Clone, QueryableByName)]
pub struct DueOriginal {
    #[diesel(sql_type = Integer)]
    pub id: i32,
    #[diesel(sql_type = Integer)]
    pub workspace_id: i32,
    #[diesel(sql_type = Text)]
    pub path: String,
}

// sync-audit-only: a read; the work-list for the originals job
/// Up to `limit` comments made before `before` whose original message is
/// still stored, oldest first.
pub fn originals_due(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<Vec<DueOriginal>> {
    diesel::sql_query(
        "SELECT id, workspace_id, raw_source_uri AS path FROM comments \
         WHERE raw_source_uri IS NOT NULL AND created_at < $1 \
         ORDER BY created_at LIMIT $2",
    )
    .bind::<Timestamptz, _>(before)
    .bind::<BigInt, _>(limit)
    .load(conn)
}

/// A message held for review, unreleased, whose original is due to go.
#[derive(Debug, Clone, QueryableByName)]
pub struct DueHold {
    #[diesel(sql_type = BigInt)]
    pub id: i64,
    #[diesel(sql_type = Integer)]
    pub workspace_id: i32,
    /// Empty when none was stored.
    #[diesel(sql_type = Text)]
    pub path: String,
}

// sync-audit-only: a read; the work-list for the originals job
/// Up to `limit` messages held for review before `before` and never
/// released, oldest first. Held mail is processed from its original, so
/// once that is due the hold goes whole.
pub fn holds_due(
    conn: &mut DbConnection,
    before: DateTime<Utc>,
    limit: i64,
) -> QueryResult<Vec<DueHold>> {
    diesel::sql_query(
        "SELECT id, workspace_id, COALESCE(raw_metadata -> 'held' ->> 'raw_source_uri', '') AS path \
         FROM channel_messages \
         WHERE raw_metadata ? 'held' AND NOT (raw_metadata ? 'released') AND received_at < $1 \
         ORDER BY received_at LIMIT $2",
    )
    .bind::<Timestamptz, _>(before)
    .bind::<BigInt, _>(limit)
    .load(conn)
}

// sync-audit-only: held messages are an admin review list outside the synced pool; it refetches
/// Delete the holds `ids` whose originals are gone from storage.
pub fn forget_holds(conn: &mut DbConnection, ids: &[i64]) -> QueryResult<usize> {
    if ids.is_empty() {
        return Ok(0);
    }
    diesel::sql_query(
        "DELETE FROM channel_messages \
         WHERE id = ANY($1) AND raw_metadata ? 'held' AND NOT (raw_metadata ? 'released')",
    )
    .bind::<Array<BigInt>, _>(ids)
    .execute(conn)
}
