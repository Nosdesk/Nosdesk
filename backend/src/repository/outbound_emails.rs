//! Outbound email queue repository.
//!
//! The queue is the durable replacement for the fire-and-forget
//! `tokio::spawn` send path. Producers (the comment-creation handler,
//! the auto-ack flow) call [`enqueue`]; the worker in
//! `services/email_queue/worker.rs` calls [`claim_batch`] and one of
//! [`mark_sent`] / [`mark_failed`] / [`mark_dead`] / [`mark_suppressed`]
//! per row. The lease sweeper calls [`sweep_expired_leases`].
//!
//! Claim semantics use `SELECT FOR UPDATE SKIP LOCKED` inside a CTE
//! that flips status to `sending` and bumps the attempt counter in a
//! single round trip — the canonical "implicit ACK" pattern shared by
//! pgmq, pg-boss, Solid Queue, etc. Workers never double-claim a row.
//!
//! Crash recovery rests on `lease_token` + `lease_expires_at`: a worker
//! that holds a row in `sending` and dies orphans the row. The lease
//! sweeper finds rows whose lease expired and bumps them back to
//! `pending` (or `failed` for backoff). Combined with the deterministic
//! `Message-ID` persisted at enqueue, this is at-least-once delivery
//! with consumer-side dedupe (the receiving MTA / customer MUA).
//!
//! # Mail about a ticket
//!
//! Every producer of mail about a ticket asks
//! [`ticket_mail_redaction`](crate::services::ticket_mail_redaction) what the
//! recipient may see before it composes, so a ticket's text reaches someone
//! outside the team only when they have a reason to see it. The producers
//! that do:
//! notification email (`transactional_email::enqueue_notification`), the
//! participant-added notice (`transactional_email::enqueue_participant_added`),
//! the rules engine's `notify` and automated `reply` steps
//! (`repository::rules`), merge notices (`ticket_merge::enqueue_merge_notifications`)
//! and staff replies (`channels::outbound::enqueue_for_comment`: the subject,
//! and the body of a reply an API token wrote).
//! Producers that don't, and why: the email channel's auto-ack is a direct
//! send replying to a mail's own sender with its own subject; the request
//! form's confirmation is fixed text; account mail, the digest and the
//! bug-report alert carry no ticket text. A new producer of mail about a
//! ticket calls the check, or says here why not.

use crate::db::DbConnection;
use crate::models::{outbound_email_status, NewOutboundEmail, OutboundEmail};
use crate::schema::outbound_emails;
use diesel::prelude::*;
use diesel::result::Error as DieselError;
use diesel::sql_types::{BigInt, Integer, Nullable, Text, Timestamptz};

/// Batch size for the worker's claim loop. Email is high-latency I/O
/// (200ms-2s per send); 10 sends = 10-20s of work, well under the
/// 5-minute lease.
pub const DEFAULT_BATCH_SIZE: i64 = 10;

// sync-audit-only: internal worker queue; delivery state surfaced via admin queue view
/// Insert a new row in the queue. The trigger fires `pg_notify` so the
/// listener wakes immediately.
///
/// A row about a ticket must have been composed from
/// `services::ticket_mail_redaction` (see the module docs).
pub fn enqueue(
    conn: &mut DbConnection,
    new_row: NewOutboundEmail,
) -> Result<OutboundEmail, DieselError> {
    diesel::insert_into(outbound_emails::table)
        .values(&new_row)
        .get_result(conn)
}

// sync-audit-only: internal worker queue; delivery state surfaced via admin queue view
/// Enqueue a row keyed by an idempotency token. Two enqueues that
/// share the same `idempotency_key` collapse to a single queue row:
/// the first wins, the second returns the existing row without
/// firing a fresh send. Powers the "at-least-once → effectively-once"
/// semantics transactional callers (password reset, invitation,
/// notification) rely on — a network blip between the handler and
/// the DB can safely retry without delivering two copies.
///
/// The key MUST be set on `new_row.idempotency_key`. Callers that
/// don't need idempotency should use the bare `enqueue` instead;
/// the partial unique index doesn't index NULL keys, so a NULL key
/// here would degrade silently to a non-idempotent insert.
///
/// Returns the row in whichever state it ended up:
///   * Fresh insert → newly-pending row, ready for the worker.
///   * Conflict     → the previously-enqueued row, unchanged.
///
/// A row about a ticket must have been composed from
/// `services::ticket_mail_redaction` (see the module docs).
pub fn enqueue_idempotent(
    conn: &mut DbConnection,
    new_row: NewOutboundEmail,
) -> Result<OutboundEmail, DieselError> {
    debug_assert!(
        new_row.idempotency_key.is_some(),
        "enqueue_idempotent requires a non-None idempotency_key; \
         use `enqueue` for non-idempotent inserts",
    );
    let key = match new_row.idempotency_key.clone() {
        Some(k) => k,
        None => return Err(DieselError::NotFound),
    };

    let inserted = diesel::insert_into(outbound_emails::table)
        .values(&new_row)
        .on_conflict_do_nothing()
        .get_result::<OutboundEmail>(conn)
        .optional()?;

    match inserted {
        Some(row) => Ok(row),
        None => {
            // Key already used by a prior enqueue. Return that row so
            // the caller can log the queue id without distinguishing
            // first-insert from retry. Operators inspecting the admin
            // queue UI see only one row per logical send regardless.
            //
            // Scope the read to the current workspace. The unique index is
            // (workspace_id, idempotency_key), so the conflict is within this
            // workspace; the INSERT assigns workspace_id from the
            // `app.workspace_id` GUC, so the same GUC scopes the recovery. This
            // matters because the recovery may run under a BYPASSRLS connection
            // where RLS wouldn't scope it: filtering by key alone could return
            // another tenant's row if a key is ever reused across workspaces.
            // With both columns filtered the partial unique index guarantees at
            // most one match, so `.first()` is deterministic.
            outbound_emails::table
                .filter(outbound_emails::idempotency_key.eq(&key))
                .filter(outbound_emails::workspace_id.eq(diesel::dsl::sql::<
                    diesel::sql_types::Integer,
                >(
                    "current_setting('app.workspace_id')::int",
                )))
                .first(conn)
        }
    }
}

// sync-audit-only: internal worker queue; delivery state surfaced via admin queue view
/// Enqueue a row, but if the recipient is on the suppression list,
/// short-circuit to `suppressed` status without ever entering the
/// worker's claim set. Wrapped in a transaction so the INSERT and
/// the subsequent `mark_suppressed` either both land or neither
/// does — the LISTEN/NOTIFY trigger only fires at commit time, so
/// the worker never observes the intermediate pending state.
///
/// Returns the row in its final state (either pending or
/// suppressed) so the caller can log + report without a refetch.
///
/// A row about a ticket must have been composed from
/// `services::ticket_mail_redaction` (see the module docs).
pub fn enqueue_or_suppress(
    conn: &mut DbConnection,
    new_row: NewOutboundEmail,
) -> Result<OutboundEmail, DieselError> {
    use diesel::Connection;
    conn.transaction::<OutboundEmail, DieselError, _>(|conn| {
        // `outbound_emails.workspace_id` defaults from the `app.workspace_id`
        // GUC, so this is only ever reached on a pinned connection: an unpinned
        // one could not satisfy the NOT NULL column below. Read that same pin
        // for the suppression check rather than inventing a second source of
        // truth, and refuse outright if it is somehow absent — an unpinned
        // suppression check would report "not suppressed" and send.
        let workspace_id =
            crate::sync::session::current_workspace_id(conn)?.ok_or(DieselError::NotFound)?;
        let suppressed = crate::repository::email_suppressions::is_suppressed(
            conn,
            workspace_id,
            &new_row.recipient,
        )?;
        if suppressed {
            let row: OutboundEmail = diesel::insert_into(outbound_emails::table)
                .values(&new_row)
                .get_result(conn)?;
            mark_suppressed(conn, row.id, "recipient on suppression list")?;
            get(conn, row.id)
        } else {
            diesel::insert_into(outbound_emails::table)
                .values(&new_row)
                .get_result(conn)
        }
    })
}

/// Fetch a single row by id. Used by the admin handler.
pub fn get(conn: &mut DbConnection, id: i64) -> Result<OutboundEmail, DieselError> {
    outbound_emails::table.find(id).first(conn)
}

// sync-audit-only: worker lease acquisition on the outbound queue
/// Atomically claim up to `limit` due rows. Returns the claimed rows
/// in `sending` state with leases set; the worker dispatches each then
/// calls one of the `mark_*` functions to terminate.
///
/// Single CTE: SELECT...FOR UPDATE SKIP LOCKED inside an UPDATE that
/// flips status, increments attempts, sets the lease. One round trip,
/// no double-claim possible. Lease defaults to 5 minutes — long enough
/// to absorb SMTP slowness, bounded enough that crash recovery is
/// deterministic.
pub fn claim_batch(
    conn: &mut DbConnection,
    limit: i64,
    lease_seconds: i64,
) -> Result<Vec<OutboundEmail>, DieselError> {
    // `clock_timestamp()` rather than `now()` for the lease so that
    // crash recovery works across transactions. `now()` returns the
    // calling transaction's start time and is stable within it; the
    // sweeper running in a separate transaction would compare the
    // lease against its own (different) `now()` and the relative
    // ordering becomes brittle. `clock_timestamp()` gives wall-clock
    // semantics, which is what a lease actually needs.
    diesel::sql_query(
        r#"
        WITH claimed AS (
            SELECT id
            FROM outbound_emails
            WHERE status IN ('pending', 'failed')
              AND next_attempt_at <= now()
            ORDER BY next_attempt_at
            LIMIT $1
            FOR UPDATE SKIP LOCKED
        )
        UPDATE outbound_emails o
        SET status = 'sending',
            attempts = attempts + 1,
            lease_token = gen_random_uuid(),
            lease_expires_at = clock_timestamp() + ($2 || ' seconds')::interval
        FROM claimed
        WHERE o.id = claimed.id
        RETURNING o.*
        "#,
    )
    .bind::<BigInt, _>(limit)
    .bind::<Text, _>(lease_seconds.to_string())
    .load::<OutboundEmail>(conn)
}

// sync-audit-only: worker terminal state transition on the outbound queue
/// Mark a successful send. Terminal state.
pub fn mark_sent(
    conn: &mut DbConnection,
    id: i64,
    provider_message_id: Option<&str>,
) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'sent',
            sent_at = now(),
            lease_token = NULL,
            lease_expires_at = NULL,
            last_error = NULL,
            last_smtp_code = NULL,
            provider_message_id = COALESCE($2, provider_message_id)
        WHERE id = $1
        "#,
    )
    .bind::<BigInt, _>(id)
    .bind::<diesel::sql_types::Nullable<diesel::sql_types::Text>, _>(provider_message_id)
    .execute(conn)
}

// sync-audit-only: worker terminal state transition on the outbound queue
/// Mark a transient failure. Schedules the next retry. Caller computes
/// `next_attempt_at` per the retry policy (backoff + jitter).
pub fn mark_failed(
    conn: &mut DbConnection,
    id: i64,
    error_message: &str,
    smtp_code: Option<i32>,
    next_attempt_at: chrono::DateTime<chrono::Utc>,
) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'failed',
            last_error = $2,
            last_smtp_code = $3,
            next_attempt_at = $4,
            lease_token = NULL,
            lease_expires_at = NULL
        WHERE id = $1
        "#,
    )
    .bind::<BigInt, _>(id)
    .bind::<Text, _>(error_message)
    .bind::<Nullable<Integer>, _>(smtp_code)
    .bind::<Timestamptz, _>(next_attempt_at)
    .execute(conn)
}

// sync-audit-only: worker terminal state transition on the outbound queue
/// Mark a permanent failure. Terminal state — no further retries.
pub fn mark_dead(
    conn: &mut DbConnection,
    id: i64,
    error_message: &str,
    smtp_code: Option<i32>,
) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'dead',
            last_error = $2,
            last_smtp_code = $3,
            failed_at = now(),
            lease_token = NULL,
            lease_expires_at = NULL
        WHERE id = $1
        "#,
    )
    .bind::<BigInt, _>(id)
    .bind::<Text, _>(error_message)
    .bind::<Nullable<Integer>, _>(smtp_code)
    .execute(conn)
}

// sync-audit-only: worker terminal state transition on the outbound queue
/// Mark a row as suppressed (recipient on suppression list). Worker
/// sets this at claim time before any SMTP traffic. Terminal state.
pub fn mark_suppressed(
    conn: &mut DbConnection,
    id: i64,
    reason: &str,
) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'suppressed',
            last_error = $2,
            failed_at = now(),
            lease_token = NULL,
            lease_expires_at = NULL
        WHERE id = $1
        "#,
    )
    .bind::<BigInt, _>(id)
    .bind::<Text, _>(reason)
    .execute(conn)
}

// sync-audit-only: worker terminal state transition on the outbound queue
/// Stamp bounce metadata onto an outbound row matched by its
/// deterministic Message-ID. Does NOT change `status` — a bounce
/// is delivery-result detail recorded alongside the SMTP outcome
/// rather than a fresh state. Most bounced rows sit in `sent`
/// status because the SMTP relay accepted the handoff and the
/// remote MTA only rejected later via DSN.
///
/// Returns the number of rows updated. Zero means we couldn't
/// match the DSN's original-Message-ID to any outbound row — the
/// caller logs and moves on (the inbound is still treated as a
/// bounce skip per J Pass 2.1, just unlinked).
pub fn mark_bounced(
    conn: &mut DbConnection,
    message_id: &str,
    recipient: Option<&str>,
    diagnostic: Option<&str>,
) -> Result<usize, DieselError> {
    // A report names the message and the address that bounced; only a row
    // that sent that message to that address matches.
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET bounced_at = now(),
            bounce_recipient = $2,
            bounce_diagnostic = $3
        WHERE message_id = $1
          AND ($2 IS NULL OR lower(recipient) = lower($2))
        "#,
    )
    .bind::<Text, _>(message_id)
    .bind::<Nullable<Text>, _>(recipient)
    .bind::<Nullable<Text>, _>(diagnostic)
    .execute(conn)
}

// sync-audit-only: worker terminal state transition on the outbound queue
/// Like [`mark_bounced`] but matches the row by its primary key. Used when a
/// VERP Return-Path token (B1) named the originating row directly, which is
/// more reliable than the DSN echoing the original Message-ID. Stamps the same
/// bounce metadata and likewise leaves `status` untouched.
///
/// Returns the address the row was sent to, or `None` when no row has `id`.
/// The signed token proves which message bounced, so that address is the one
/// that bounced even when the report names another (a forwarding address
/// bouncing under the mailbox it forwards to).
pub fn mark_bounced_by_id(
    conn: &mut DbConnection,
    id: i64,
    recipient: Option<&str>,
    diagnostic: Option<&str>,
) -> Result<Option<String>, DieselError> {
    #[derive(diesel::QueryableByName)]
    struct Bounced {
        #[diesel(sql_type = Text)]
        recipient: String,
    }
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET bounced_at = now(),
            bounce_recipient = $2,
            bounce_diagnostic = $3
        WHERE id = $1
        RETURNING recipient
        "#,
    )
    .bind::<BigInt, _>(id)
    .bind::<Nullable<Text>, _>(recipient)
    .bind::<Nullable<Text>, _>(diagnostic)
    .get_result::<Bounced>(conn)
    .optional()
    .map(|row| row.map(|r| r.recipient))
}

// sync-audit-only: worker lease release on the outbound queue
/// Release a claim without recording a failure — used by the circuit
/// breaker when SMTP is down and the worker shouldn't burn an attempt.
/// Sets status back to `pending` and clears the lease so another worker
/// pass can pick it up after the breaker recovers.
pub fn release_claim(conn: &mut DbConnection, id: i64) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'pending',
            attempts = attempts - 1,
            lease_token = NULL,
            lease_expires_at = NULL
        WHERE id = $1 AND status = 'sending'
        "#,
    )
    .bind::<BigInt, _>(id)
    .execute(conn)
}

// sync-audit-only: worker claim park on the outbound queue
/// Release a claim back to `pending` but push `next_attempt_at` out to
/// `next_attempt_at`, so a row that can't send *yet* (no configured sending
/// identity) drops out of the claim query instead of being re-claimed on the
/// very next drain — which would hot-loop the worker. Burns no attempt: the row
/// isn't failing, it's waiting on configuration.
pub fn park_claim(
    conn: &mut DbConnection,
    id: i64,
    next_attempt_at: chrono::DateTime<chrono::Utc>,
) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'pending',
            attempts = attempts - 1,
            lease_token = NULL,
            lease_expires_at = NULL,
            next_attempt_at = $2
        WHERE id = $1 AND status = 'sending'
        "#,
    )
    .bind::<BigInt, _>(id)
    .bind::<Timestamptz, _>(next_attempt_at)
    .execute(conn)
}

// sync-audit-only: worker recovery sweep on stalled leases
/// Periodic sweeper: rows whose lease expired (worker crashed mid-send)
/// move back to `failed` so the next claim cycle picks them up. Returns
/// the count of swept rows for the scheduler to log.
///
/// Uses `clock_timestamp()` to compare against `lease_expires_at` —
/// `now()` is the transaction-start time and would be stable inside
/// long-running maintenance transactions, defeating the sweep.
pub fn sweep_expired_leases(conn: &mut DbConnection) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'failed',
            last_error = COALESCE(last_error, 'lease expired (worker crash)'),
            next_attempt_at = clock_timestamp(),
            lease_token = NULL,
            lease_expires_at = NULL
        WHERE status = 'sending' AND lease_expires_at < clock_timestamp()
        "#,
    )
    .execute(conn)
}

// sync-audit-only: admin-triggered retry on the outbound queue
/// Operator action: bump `next_attempt_at` to now and reset attempts on
/// dead rows so the worker re-tries immediately. A row whose body the
/// retention job let go of is never sent again.
pub fn retry_now(conn: &mut DbConnection, id: i64) -> Result<usize, DieselError> {
    diesel::sql_query(
        r#"
        UPDATE outbound_emails
        SET status = 'pending',
            next_attempt_at = now(),
            attempts = CASE WHEN status = 'dead' THEN 0 ELSE attempts END,
            failed_at = NULL,
            last_error = NULL,
            last_smtp_code = NULL
        WHERE id = $1 AND status IN ('failed', 'dead', 'suppressed') AND body_pruned_at IS NULL
        "#,
    )
    .bind::<BigInt, _>(id)
    .execute(conn)
}

/// Operator action: cancel a pending or failed row. Marks as suppressed
/// with a "cancelled by admin" reason for audit clarity.
pub fn cancel(conn: &mut DbConnection, id: i64) -> Result<usize, DieselError> {
    mark_suppressed(conn, id, "cancelled by admin")
}

/// Filter set for [`list`]. All fields optional; the admin UI passes
/// the user's filter selection.
#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    pub status: Option<Vec<String>>,
    pub ticket_id: Option<i32>,
    pub recipient_domain: Option<String>,
    pub since: Option<chrono::DateTime<chrono::Utc>>,
    pub until: Option<chrono::DateTime<chrono::Utc>>,
}

/// Cursor for keyset pagination on `(created_at DESC, id DESC)`.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Cursor {
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub id: i64,
}

#[derive(Debug)]
pub struct Page {
    pub rows: Vec<OutboundEmail>,
    pub next_cursor: Option<Cursor>,
}

/// Admin list endpoint. Keyset pagination on `(created_at DESC, id DESC)`.
/// `limit` is clamped to `[1, 200]`.
pub fn list(
    conn: &mut DbConnection,
    filter: &ListFilter,
    cursor: Option<Cursor>,
    limit: i64,
) -> Result<Page, DieselError> {
    let limit = limit.clamp(1, 200);
    let mut q = outbound_emails::table.into_boxed();

    if let Some(statuses) = &filter.status {
        q = q.filter(outbound_emails::status.eq_any(statuses));
    }
    if let Some(t) = filter.ticket_id {
        q = q.filter(outbound_emails::ticket_id.eq(t));
    }
    if let Some(domain) = &filter.recipient_domain {
        // Simple suffix match. Domains live in lowercase by convention.
        let pattern = format!("%@{}", domain.to_lowercase());
        q = q.filter(outbound_emails::recipient.ilike(pattern));
    }
    if let Some(since) = filter.since {
        q = q.filter(outbound_emails::created_at.ge(since));
    }
    if let Some(until) = filter.until {
        q = q.filter(outbound_emails::created_at.lt(until));
    }
    if let Some(c) = cursor {
        // Tuple comparison spelled out so Diesel can build a single
        // index seek. Same shape as audit_log::list — keyset cursor
        // on (timestamp DESC, id DESC) avoids OFFSET on a write-heavy
        // table.
        q = q.filter(
            outbound_emails::created_at
                .lt(c.created_at)
                .or(outbound_emails::created_at
                    .eq(c.created_at)
                    .and(outbound_emails::id.lt(c.id))),
        );
    }

    let rows: Vec<OutboundEmail> = q
        .order((
            outbound_emails::created_at.desc(),
            outbound_emails::id.desc(),
        ))
        .limit(limit + 1)
        .load(conn)?;

    Ok(paginate(rows, limit))
}

/// `list` over-fetches by one row to detect "more after this page."
/// When the over-fetch row is present, drop it and emit a cursor
/// pointing at the new last row.
fn paginate(mut rows: Vec<OutboundEmail>, limit: i64) -> Page {
    if rows.len() as i64 > limit {
        rows.pop();
        let cursor = rows.last().map(|r| Cursor {
            created_at: r.created_at,
            id: r.id,
        });
        Page {
            rows,
            next_cursor: cursor,
        }
    } else {
        Page {
            rows,
            next_cursor: None,
        }
    }
}

/// Aggregate counts per status — drives the admin dashboard's top stats
/// bar. Cheap because of `outbound_emails_due_idx` + the small set of
/// distinct status values.
pub fn count_by_status(conn: &mut DbConnection) -> Result<Vec<(String, i64)>, DieselError> {
    use diesel::dsl::count_star;
    outbound_emails::table
        .group_by(outbound_emails::status)
        .select((outbound_emails::status, count_star()))
        .load::<(String, i64)>(conn)
}

// sync-audit-only: read-side health probe; counts pending rows on the outbound queue
/// Pending-row gauge: count + age of the oldest. Drives the SLA alert
/// "outbound queue is backed up." Returns `(count, oldest_age_seconds)`.
pub fn pending_health(conn: &mut DbConnection) -> Result<(i64, Option<i64>), DieselError> {
    #[derive(diesel::QueryableByName)]
    struct Row {
        #[diesel(sql_type = BigInt)]
        count: i64,
        #[diesel(sql_type = Nullable<BigInt>)]
        oldest_age_seconds: Option<i64>,
    }
    let row: Row = diesel::sql_query(
        r#"
        SELECT
            COUNT(*) AS count,
            EXTRACT(EPOCH FROM (now() - MIN(created_at)))::bigint AS oldest_age_seconds
        FROM outbound_emails
        WHERE status IN ('pending', 'failed')
        "#,
    )
    .get_result(conn)?;
    let _ = outbound_email_status::PENDING; // re-export sanity
    Ok((row.count, row.oldest_age_seconds))
}

/// How long a reply waits for someone watching the portal live.
pub const HOLD_FOR_LIVE_VIEWER: chrono::Duration = chrono::Duration::minutes(3);

// sync-audit-only: operational queue state, no tier-1 event
/// Hold a queued email for `viewer`, who has the portal open live: it goes out
/// after [`HOLD_FOR_LIVE_VIEWER`] unless they view the ticket first.
pub fn hold_for_live_viewer(
    conn: &mut DbConnection,
    id: i64,
    viewer: uuid::Uuid,
    ticket_id: i32,
) -> Result<usize, DieselError> {
    diesel::sql_query(
        "UPDATE outbound_emails SET next_attempt_at = now() + $2, skip_if_seen_by = $3, \
                ticket_id = COALESCE(ticket_id, $4) \
         WHERE id = $1 AND status = 'pending'",
    )
    .bind::<BigInt, _>(id)
    .bind::<diesel::sql_types::Interval, _>(diesel::pg::data_types::PgInterval::from_microseconds(
        HOLD_FOR_LIVE_VIEWER
            .num_microseconds()
            .unwrap_or(180_000_000),
    ))
    .bind::<diesel::sql_types::Uuid, _>(viewer)
    .bind::<Integer, _>(ticket_id)
    .execute(conn)
}

/// Whether `viewer` has viewed `ticket_id` since `since` (the email was
/// queued), so a held email can be dropped.
pub fn seen_since(
    conn: &mut DbConnection,
    viewer: uuid::Uuid,
    ticket_id: i32,
    since: chrono::DateTime<chrono::Utc>,
) -> Result<bool, DieselError> {
    use crate::schema::user_ticket_views;
    diesel::select(diesel::dsl::exists(
        user_ticket_views::table
            .filter(user_ticket_views::user_uuid.eq(viewer))
            .filter(user_ticket_views::ticket_id.eq(ticket_id))
            .filter(user_ticket_views::last_viewed_at.ge(since.naive_utc())),
    ))
    .get_result(conn)
}

/// Emails queued to `recipient` since `since` whose idempotency key starts
/// with `key_prefix` (one kind of transactional mail). Case-insensitive on the
/// address. Counts every status, so a suppressed or failed send still uses up
/// the allowance.
pub fn count_recent_to(
    conn: &mut DbConnection,
    recipient: &str,
    key_prefix: &str,
    since: chrono::DateTime<chrono::Utc>,
) -> QueryResult<i64> {
    use crate::schema::outbound_emails::dsl as o;
    o::outbound_emails
        .filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("lower(recipient) = ")
                .bind::<diesel::sql_types::Text, _>(recipient.trim().to_lowercase()),
        )
        .filter(o::idempotency_key.like(format!("{key_prefix}%")))
        .filter(o::created_at.ge(since))
        .count()
        .get_result(conn)
}

/// Emails queued to `recipient` since `since` whose idempotency key starts
/// with `key_prefix`, in every workspace on the deployment. A cap on one kind
/// of mail to one address has to count all of them, or each workspace adds
/// its own allowance. Case-insensitive on the address; every status counts.
///
/// Reads through the bypass role inside a savepoint that is then rolled back
/// (as `user_helpers::is_staff_anywhere` does), so the caller's transaction
/// carries on with its own role, actor and pin. Returns only a count.
pub fn count_recent_to_anywhere(
    conn: &mut DbConnection,
    recipient: &str,
    key_prefix: &str,
    since: chrono::DateTime<chrono::Utc>,
) -> QueryResult<i64> {
    use diesel::Connection;
    let mut count = None;
    let outcome = conn.transaction::<(), DieselError, _>(|conn| {
        let actor = crate::sync::actor::ActorContext::system("repository:count_recent_to_anywhere");
        // cross-tenant: how many of one kind of mail one address got from every workspace, for a cap that must hold across them; a count only, and rolled back with the savepoint.
        let n = crate::sync::session::with_actor_bypass_context(conn, &actor, |conn| {
            count_recent_to(conn, recipient, key_prefix, since)
        })?;
        count = Some(n);
        Err(DieselError::RollbackTransaction)
    });
    match (count, outcome) {
        (Some(n), _) => Ok(n),
        (None, Err(e)) => Err(e),
        (None, Ok(())) => Err(DieselError::NotFound),
    }
}

// sync-audit-only: takes a lock and writes nothing
/// Hold, to the end of the transaction, the lock on the request form's
/// confirmation allowance for `recipient` (case-insensitive), or with
/// `workspace_id` the one on that workspace's ceiling. The allowances are a
/// count then an insert, so two requests at the limit would both pass without
/// it. The order is fixed on every path, so two requests can't wait on each
/// other: the request form's per-address submission lock
/// (`tickets::lock_guest_submissions_for`) first, then this address lock,
/// then the workspace's. Nothing takes the workspace's before an address's.
pub fn lock_confirmation_allowance(
    conn: &mut DbConnection,
    recipient: &str,
    workspace_id: Option<i32>,
) -> QueryResult<()> {
    let key = match workspace_id {
        None => format!(
            "guest-confirmation:address:{}",
            recipient.trim().to_lowercase()
        ),
        Some(ws) => format!("guest-confirmation:workspace:{ws}"),
    };
    diesel::sql_query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind::<Text, _>(key)
        .execute(conn)
        .map(|_| ())
}

/// Whether this workspace has queued any mail to `recipient`, in any status.
/// Case-insensitive. `conn` must be pinned: row security scopes it.
pub fn has_mailed(conn: &mut DbConnection, recipient: &str) -> QueryResult<bool> {
    use crate::schema::outbound_emails::dsl as o;
    diesel::select(diesel::dsl::exists(
        o::outbound_emails.filter(
            diesel::dsl::sql::<diesel::sql_types::Bool>("lower(recipient) = ")
                .bind::<Text, _>(recipient.trim().to_lowercase()),
        ),
    ))
    .get_result(conn)
}

// sync-audit-only: a read-only scan (raw SELECT), no write
/// The request form's confirmations queued since `since` that were this
/// workspace's first mail to their address: how many addresses it began
/// mailing that way. The key prefix is written into the query, not bound, so
/// the partial index on confirmations (`outbound_emails_guest_confirmation_idx`)
/// serves it. `conn` must be pinned: row security scopes both reads to the
/// workspace.
pub fn count_first_contact_confirmations_since(
    conn: &mut DbConnection,
    since: chrono::DateTime<chrono::Utc>,
) -> QueryResult<i64> {
    #[derive(QueryableByName)]
    struct Count {
        #[diesel(sql_type = BigInt)]
        n: i64,
    }
    diesel::sql_query(
        "SELECT count(*) AS n FROM outbound_emails o \
         WHERE o.idempotency_key LIKE 'guest-confirmation:%' AND o.created_at >= $1 \
           AND o.workspace_id = NULLIF(current_setting('app.workspace_id', true), '')::int \
           AND NOT EXISTS (SELECT 1 FROM outbound_emails p \
                           WHERE p.workspace_id = o.workspace_id \
                             AND lower(p.recipient) = lower(o.recipient) \
                             AND (p.created_at, p.id) < (o.created_at, o.id))",
    )
    .bind::<Timestamptz, _>(since)
    .get_result::<Count>(conn)
    .map(|c| c.n)
}

/// The Message-IDs of the latest `limit` emails in `recipient`'s thread about
/// `ticket_id`, oldest first: the ones queued to them and the ones the ticket
/// received. A new email to them continues it. Case-insensitive on the
/// address. Mail that was never going to arrive (suppressed or dead) is left
/// out.
// sync-audit-only: a read-only scan (raw SELECT), no write
pub fn thread_message_ids(
    conn: &mut DbConnection,
    ticket_id: i32,
    recipient: &str,
    limit: i64,
) -> QueryResult<Vec<String>> {
    use crate::models::outbound_email_status::{DEAD, SUPPRESSED};
    use crate::models::CHANNEL_DIRECTION_INBOUND;

    #[derive(diesel::QueryableByName)]
    struct Id {
        #[diesel(sql_type = Text)]
        id: String,
    }
    // At the same instant, the email received comes before the one replying.
    let mut ids: Vec<String> = diesel::sql_query(
        "SELECT id FROM ( \
             SELECT COALESCE(provider_message_id, message_id) AS id, created_at AS at, 1 AS sent, id AS seq \
             FROM outbound_emails \
             WHERE ticket_id = $1 AND lower(recipient) = $2 AND status NOT IN ($3, $4) \
             UNION ALL \
             SELECT external_id, received_at, 0, id \
             FROM channel_messages \
             WHERE ticket_id = $1 AND direction = $5 \
         ) thread \
         ORDER BY at DESC, sent DESC, seq DESC \
         LIMIT $6",
    )
    .bind::<Integer, _>(ticket_id)
    .bind::<Text, _>(recipient.trim().to_lowercase())
    .bind::<Text, _>(DEAD)
    .bind::<Text, _>(SUPPRESSED)
    .bind::<Text, _>(CHANNEL_DIRECTION_INBOUND)
    .bind::<BigInt, _>(limit)
    .load::<Id>(conn)?
    .into_iter()
    .map(|r| r.id)
    .collect();
    ids.reverse();
    Ok(ids)
}

/// The Message-IDs our earlier mail was delivered under, keyed by the ones we
/// stamped, for those whose relay replaced them (SES). A reply queued before
/// the mail it follows went out names our id; the worker swaps in the
/// delivered one at send time.
pub fn delivered_message_ids(
    conn: &mut DbConnection,
    ids: &[String],
) -> QueryResult<std::collections::HashMap<String, String>> {
    use crate::schema::outbound_emails::dsl as oe;
    if ids.is_empty() {
        return Ok(Default::default());
    }
    oe::outbound_emails
        .filter(oe::message_id.eq_any(ids))
        .filter(oe::provider_message_id.is_not_null())
        .select((oe::message_id, oe::provider_message_id.assume_not_null()))
        .load::<(String, String)>(conn)
        .map(|rows| rows.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::NewOutboundEmail;
    use crate::test_helpers::{setup_test_connection, TestFixtures};
    use chrono::Utc;

    fn seed_channel(conn: &mut DbConnection) -> i32 {
        TestFixtures::create_channel(conn, "email_imap").id
    }

    fn fresh_row(channel_id: i32, suffix: &str) -> NewOutboundEmail {
        NewOutboundEmail {
            channel_id: Some(channel_id),
            ticket_id: None,
            comment_id: None,
            recipient: format!("test-{suffix}@example.com"),
            subject: format!("test {suffix}"),
            body_text: format!("body {suffix}"),
            body_html: None,
            message_id: format!("test-{suffix}-{}@example.com", uuid::Uuid::now_v7()),
            in_reply_to: None,
            references_list: vec![],
            headers_json: serde_json::json!({}),
            correlation_id: None,
            idempotency_key: None,
            sender_identity: crate::models::outbound_email_sender_identity::WORKSPACE.to_string(),
            mail_class: crate::models::outbound_email_mail_class::TRANSACTIONAL.to_string(),
        }
    }

    #[test]
    fn recent_mail_to_an_address_is_counted_per_kind() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let since = Utc::now() - chrono::Duration::hours(24);
        let keyed = |n: &str| NewOutboundEmail {
            recipient: "Victim@Example.com".into(),
            idempotency_key: Some(format!("guest-confirmation:{n}")),
            ..fresh_row(ch, n)
        };
        for n in ["a", "b"] {
            enqueue_idempotent(&mut conn, keyed(n)).unwrap();
        }
        // Other mail to the same address doesn't count.
        enqueue_idempotent(
            &mut conn,
            NewOutboundEmail {
                recipient: "victim@example.com".into(),
                idempotency_key: Some("invitation:x".into()),
                ..fresh_row(ch, "c")
            },
        )
        .unwrap();
        assert_eq!(
            count_recent_to(
                &mut conn,
                "victim@example.COM",
                "guest-confirmation:",
                since
            )
            .unwrap(),
            2,
            "case-insensitive, this kind only"
        );
        assert_eq!(
            count_recent_to(&mut conn, "other@example.com", "guest-confirmation:", since).unwrap(),
            0
        );
    }

    #[test]
    fn a_recipients_thread_is_their_mail_about_the_ticket_oldest_first() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let ticket = TestFixtures::create_ticket(&mut conn, "Thread", None, None);
        let other = TestFixtures::create_ticket(&mut conn, "Other", None, None);
        let row = |n: &str, ticket_id: i32, to: &str| NewOutboundEmail {
            ticket_id: Some(ticket_id),
            recipient: to.into(),
            message_id: format!("m-{n}@desk.test"),
            ..fresh_row(ch, n)
        };
        enqueue(&mut conn, row("1", ticket.id, "Req@Example.com")).unwrap();
        enqueue(&mut conn, row("2", ticket.id, "agent@example.com")).unwrap();
        enqueue(&mut conn, row("3", other.id, "req@example.com")).unwrap();
        let suppressed = enqueue(&mut conn, row("4", ticket.id, "req@example.com")).unwrap();
        mark_suppressed(&mut conn, suppressed.id, "test").unwrap();
        enqueue(&mut conn, row("5", ticket.id, "req@example.com")).unwrap();
        enqueue(&mut conn, row("6", ticket.id, "req@example.com")).unwrap();

        assert_eq!(
            thread_message_ids(&mut conn, ticket.id, "REQ@example.com", 20).unwrap(),
            vec!["m-1@desk.test", "m-5@desk.test", "m-6@desk.test"]
        );
        assert_eq!(
            thread_message_ids(&mut conn, ticket.id, "req@example.com", 2).unwrap(),
            vec!["m-5@desk.test", "m-6@desk.test"],
            "the latest, still oldest first"
        );
    }

    /// `minutes` before now: each test runs in one transaction, where now()
    /// doesn't move.
    fn sent_at(conn: &mut DbConnection, id: i64, minutes: i32) {
        diesel::sql_query(
            "UPDATE outbound_emails SET created_at = now() - make_interval(mins => $2) WHERE id = $1",
        )
        .bind::<BigInt, _>(id)
        .bind::<Integer, _>(minutes)
        .execute(conn)
        .unwrap();
    }

    fn received(conn: &mut DbConnection, channel_id: i32, ticket_id: i32, id: &str, minutes: i32) {
        let row = crate::repository::channels::record_message(
            conn,
            crate::models::NewChannelMessage {
                channel_id,
                external_id: id.into(),
                direction: crate::models::CHANNEL_DIRECTION_INBOUND.into(),
                ticket_id: Some(ticket_id),
                comment_id: None,
                in_reply_to: None,
                from_address: Some("req@example.com".into()),
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();
        diesel::sql_query(
            "UPDATE channel_messages SET received_at = now() - make_interval(mins => $2) WHERE id = $1",
        )
        .bind::<BigInt, _>(row.id)
        .bind::<Integer, _>(minutes)
        .execute(conn)
        .unwrap();
    }

    #[test]
    fn a_recipients_thread_takes_in_the_mail_the_ticket_received() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let ticket = TestFixtures::create_ticket(&mut conn, "Thread", None, None);
        let other = TestFixtures::create_ticket(&mut conn, "Other", None, None);
        let mut sent = |n: &str, minutes: i32| {
            let row = enqueue(
                &mut conn,
                NewOutboundEmail {
                    ticket_id: Some(ticket.id),
                    recipient: "req@example.com".into(),
                    message_id: format!("m-{n}@desk.test"),
                    ..fresh_row(ch, n)
                },
            )
            .unwrap();
            sent_at(&mut conn, row.id, minutes);
        };
        sent("ack", 50);
        sent("reply-1", 30);
        sent("reply-2", 10);
        received(&mut conn, ch, ticket.id, "<first@customer.test>", 60);
        received(&mut conn, ch, ticket.id, "<second@customer.test>", 20);
        received(&mut conn, ch, other.id, "<elsewhere@customer.test>", 15);
        // Our own sent copy, as the worker records it: already in the list as
        // the queued email, so not twice.
        crate::repository::channels::record_message(
            &mut conn,
            crate::models::NewChannelMessage {
                channel_id: ch,
                external_id: "<m-reply-2@desk.test>".into(),
                direction: crate::models::CHANNEL_DIRECTION_OUTBOUND.into(),
                ticket_id: Some(ticket.id),
                comment_id: None,
                in_reply_to: None,
                from_address: None,
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();

        assert_eq!(
            thread_message_ids(&mut conn, ticket.id, "req@example.com", 20).unwrap(),
            vec![
                "<first@customer.test>",
                "m-ack@desk.test",
                "m-reply-1@desk.test",
                "<second@customer.test>",
                "m-reply-2@desk.test",
            ]
        );
        assert_eq!(
            thread_message_ids(&mut conn, ticket.id, "req@example.com", 2).unwrap(),
            vec!["<second@customer.test>", "m-reply-2@desk.test"],
            "the latest across both, still oldest first"
        );
    }

    #[test]
    fn a_thread_names_mail_by_the_message_id_it_was_delivered_under() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let ticket = TestFixtures::create_ticket(&mut conn, "Thread", None, None);
        let row = |n: &str| NewOutboundEmail {
            ticket_id: Some(ticket.id),
            recipient: "req@example.com".into(),
            message_id: format!("m-{n}@desk.test"),
            ..fresh_row(ch, n)
        };
        // SES delivered the first under its own id; the second is still queued.
        let first = enqueue(&mut conn, row("1")).unwrap();
        mark_sent(
            &mut conn,
            first.id,
            Some("0108-1@ap-southeast-2.amazonses.com"),
        )
        .unwrap();
        enqueue(&mut conn, row("2")).unwrap();

        assert_eq!(
            thread_message_ids(&mut conn, ticket.id, "req@example.com", 20).unwrap(),
            vec!["0108-1@ap-southeast-2.amazonses.com", "m-2@desk.test"]
        );
        let ids = ["m-1@desk.test", "m-2@desk.test", "elsewhere@desk.test"].map(String::from);
        assert_eq!(
            delivered_message_ids(&mut conn, &ids).unwrap(),
            [(
                "m-1@desk.test".to_string(),
                "0108-1@ap-southeast-2.amazonses.com".to_string()
            )]
            .into_iter()
            .collect()
        );
    }

    #[test]
    fn enqueue_and_get_round_trip() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let row = enqueue(&mut conn, fresh_row(ch, "rt")).expect("enqueue");
        let fetched = get(&mut conn, row.id).expect("get");
        assert_eq!(fetched.recipient, row.recipient);
        assert_eq!(fetched.status, outbound_email_status::PENDING);
        assert_eq!(fetched.attempts, 0);
    }

    #[test]
    fn mark_bounced_by_id_stamps_only_that_row() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let row = enqueue(&mut conn, fresh_row(ch, "verp")).unwrap();
        assert!(row.bounced_at.is_none());

        // The report names the mailbox the row's address forwarded to.
        let sent_to = mark_bounced_by_id(
            &mut conn,
            row.id,
            Some("forwarded@elsewhere.example"),
            Some("550 mailbox unavailable"),
        )
        .unwrap();
        assert_eq!(
            sent_to.as_deref(),
            Some("test-verp@example.com"),
            "returns the address the row was sent to"
        );

        let refreshed = get(&mut conn, row.id).unwrap();
        assert!(refreshed.bounced_at.is_some());
        assert_eq!(
            refreshed.bounce_recipient.as_deref(),
            Some("forwarded@elsewhere.example")
        );
        assert_eq!(
            refreshed.bounce_diagnostic.as_deref(),
            Some("550 mailbox unavailable")
        );
        // A bounce is delivery detail, not a fresh state: status is untouched.
        assert_eq!(refreshed.status, outbound_email_status::PENDING);

        // A non-existent id matches nothing.
        assert_eq!(
            mark_bounced_by_id(&mut conn, row.id + 99_999, None, None).unwrap(),
            None
        );
    }

    #[test]
    fn a_bounce_by_message_id_must_name_the_rows_recipient() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let row = enqueue(&mut conn, fresh_row(ch, "owner")).unwrap();
        let other = Some("someone-else@example.com");

        assert_eq!(
            mark_bounced(&mut conn, &row.message_id, other, None).unwrap(),
            0
        );
        assert!(get(&mut conn, row.id).unwrap().bounced_at.is_none());

        // The address is compared without regard to case.
        assert_eq!(
            mark_bounced(
                &mut conn,
                &row.message_id,
                Some("TEST-owner@Example.com"),
                None
            )
            .unwrap(),
            1
        );
    }

    #[test]
    fn claim_batch_picks_pending_rows_and_sets_lease() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r1 = enqueue(&mut conn, fresh_row(ch, "c1")).unwrap();
        let r2 = enqueue(&mut conn, fresh_row(ch, "c2")).unwrap();

        let claimed = claim_batch(&mut conn, 5, 300).expect("claim");
        let claimed_ids: Vec<i64> = claimed.iter().map(|r| r.id).collect();
        assert!(claimed_ids.contains(&r1.id));
        assert!(claimed_ids.contains(&r2.id));
        for row in &claimed {
            assert_eq!(row.status, outbound_email_status::SENDING);
            assert_eq!(row.attempts, 1);
            assert!(row.lease_token.is_some());
            assert!(row.lease_expires_at.is_some());
        }
    }

    #[test]
    fn claim_batch_skips_future_next_attempt() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        // Enqueue then push next_attempt_at into the future via mark_failed.
        let r = enqueue(&mut conn, fresh_row(ch, "future")).unwrap();
        mark_failed(
            &mut conn,
            r.id,
            "transient",
            Some(421),
            Utc::now() + chrono::Duration::hours(1),
        )
        .unwrap();

        let claimed = claim_batch(&mut conn, 5, 300).expect("claim");
        let claimed_ids: Vec<i64> = claimed.iter().map(|r| r.id).collect();
        assert!(
            !claimed_ids.contains(&r.id),
            "row scheduled in the future should not be claimed"
        );
    }

    #[test]
    fn mark_sent_clears_lease_and_sets_terminal_state() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r = enqueue(&mut conn, fresh_row(ch, "sent")).unwrap();
        let _ = claim_batch(&mut conn, 5, 300).unwrap();
        mark_sent(&mut conn, r.id, None).expect("mark_sent");
        let fetched = get(&mut conn, r.id).unwrap();
        assert_eq!(fetched.status, outbound_email_status::SENT);
        assert!(fetched.sent_at.is_some());
        assert!(fetched.lease_token.is_none());
        assert!(fetched.lease_expires_at.is_none());
    }

    #[test]
    fn mark_failed_reschedules_and_clears_lease() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r = enqueue(&mut conn, fresh_row(ch, "f")).unwrap();
        let _ = claim_batch(&mut conn, 5, 300).unwrap();
        let next = Utc::now() + chrono::Duration::minutes(2);
        mark_failed(&mut conn, r.id, "boom", Some(450), next).expect("mark_failed");
        let fetched = get(&mut conn, r.id).unwrap();
        assert_eq!(fetched.status, outbound_email_status::FAILED);
        assert_eq!(fetched.last_error.as_deref(), Some("boom"));
        assert_eq!(fetched.last_smtp_code, Some(450));
        assert!(fetched.lease_token.is_none());
    }

    #[test]
    fn mark_dead_is_terminal() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r = enqueue(&mut conn, fresh_row(ch, "d")).unwrap();
        let _ = claim_batch(&mut conn, 5, 300).unwrap();
        mark_dead(&mut conn, r.id, "permanent", Some(550)).expect("mark_dead");
        let fetched = get(&mut conn, r.id).unwrap();
        assert_eq!(fetched.status, outbound_email_status::DEAD);
        assert!(fetched.failed_at.is_some());

        // A subsequent claim cycle MUST NOT pick this up — the partial
        // index excludes 'dead' specifically.
        let claimed = claim_batch(&mut conn, 5, 300).expect("claim");
        let ids: Vec<i64> = claimed.iter().map(|r| r.id).collect();
        assert!(!ids.contains(&r.id));
    }

    #[test]
    fn release_claim_returns_to_pending_and_decrements_attempts() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r = enqueue(&mut conn, fresh_row(ch, "rel")).unwrap();
        let _ = claim_batch(&mut conn, 5, 300).unwrap();
        // After claim: status=sending, attempts=1.
        release_claim(&mut conn, r.id).expect("release");
        let fetched = get(&mut conn, r.id).unwrap();
        assert_eq!(fetched.status, outbound_email_status::PENDING);
        assert_eq!(
            fetched.attempts, 0,
            "release_claim decrements the attempt the worker speculatively bumped"
        );
        assert!(fetched.lease_token.is_none());
    }

    #[test]
    fn sweep_expired_leases_recovers_orphaned_rows() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r = enqueue(&mut conn, fresh_row(ch, "orphan")).unwrap();
        // Claim with a 0-second lease so it's instantly expired.
        let _ = claim_batch(&mut conn, 5, 0).unwrap();
        // Wait one tick so now() definitely exceeds lease_expires_at.
        std::thread::sleep(std::time::Duration::from_millis(50));
        let swept = sweep_expired_leases(&mut conn).expect("sweep");
        assert!(swept >= 1, "should have swept at least our orphan");
        let fetched = get(&mut conn, r.id).unwrap();
        assert_eq!(fetched.status, outbound_email_status::FAILED);
        assert!(fetched.lease_token.is_none());
    }

    #[test]
    fn retry_now_resets_dead_row() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let r = enqueue(&mut conn, fresh_row(ch, "retry")).unwrap();
        let _ = claim_batch(&mut conn, 5, 300).unwrap();
        mark_dead(&mut conn, r.id, "test", None).unwrap();

        retry_now(&mut conn, r.id).expect("retry_now");
        let fetched = get(&mut conn, r.id).unwrap();
        assert_eq!(fetched.status, outbound_email_status::PENDING);
        assert_eq!(fetched.attempts, 0);
        assert!(fetched.failed_at.is_none());
    }

    #[test]
    fn list_with_status_filter() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let pending = enqueue(&mut conn, fresh_row(ch, "p1")).unwrap();
        let _ = enqueue(&mut conn, fresh_row(ch, "p2")).unwrap();
        let r3 = enqueue(&mut conn, fresh_row(ch, "p3")).unwrap();
        let _ = claim_batch(&mut conn, 5, 300).unwrap();
        mark_sent(&mut conn, r3.id, None).unwrap();

        let page = list(
            &mut conn,
            &ListFilter {
                status: Some(vec![outbound_email_status::SENT.to_string()]),
                ..Default::default()
            },
            None,
            10,
        )
        .expect("list");
        let ids: Vec<i64> = page.rows.iter().map(|r| r.id).collect();
        assert!(ids.contains(&r3.id), "sent row should be in filter");
        assert!(!ids.contains(&pending.id), "pending row should be excluded");
    }

    #[test]
    fn a_held_email_is_dropped_once_its_viewer_looks() {
        let mut conn = setup_test_connection();
        let ch = seed_channel(&mut conn);
        let requester = TestFixtures::create_user(&mut conn, "held_viewer", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(requester.uuid), None);
        let row = enqueue(&mut conn, fresh_row(ch, "held")).unwrap();

        assert_eq!(
            hold_for_live_viewer(&mut conn, row.id, requester.uuid, ticket.id).unwrap(),
            1
        );
        let held = get(&mut conn, row.id).unwrap();
        assert_eq!(held.skip_if_seen_by, Some(requester.uuid));
        assert_eq!(held.ticket_id, Some(ticket.id));
        assert!(held.next_attempt_at > Utc::now(), "sends later");

        assert!(!seen_since(&mut conn, requester.uuid, ticket.id, held.created_at).unwrap());
        crate::repository::user_ticket_views::record_view(&mut conn, requester.uuid, ticket.id)
            .unwrap();
        assert!(seen_since(&mut conn, requester.uuid, ticket.id, held.created_at).unwrap());
    }
}
