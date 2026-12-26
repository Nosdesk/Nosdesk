//! Sync-action outbox listener.
//!
//! Single background task that broadcasts every committed
//! `sync_actions` row to SSE subscribers. The flow:
//!
//!   1. The DB trigger `sync_actions_notify_trigger` (see migration
//!      `2026-05-11-100000_sync_actions_notify_trigger`) fires
//!      `pg_notify('sync_actions_new', '')` after every insert. The
//!      `NOTIFY` is buffered by Postgres until the writer's
//!      transaction commits, so listeners only ever see post-commit
//!      events.
//!
//!   2. This service holds a dedicated async Postgres connection
//!      (`tokio_postgres`, *outside* the r2d2 pool — Diesel's libpq
//!      client is synchronous and doesn't expose notifications
//!      cleanly) and `LISTEN`s for the `sync_actions_new` channel.
//!
//!   3. On each notification, drain `sync_actions WHERE sync_id >
//!      watermark` via the existing Diesel pool, broadcast the rows
//!      as `SseEvent::SyncActions`, advance the watermark.
//!
//! Why drain-since-watermark instead of "fetch the row whose id is
//! in the notification payload": the trigger sends an empty payload
//! so multi-row commits dedupe to a single wakeup; the watermark
//! query then catches every row that committed since last drain.
//! Robust to dropped notifications, debounced bursts, and concurrent
//! writers (a NOTIFY handler that only knew about its own row would
//! miss any rows committed concurrently from other writers).
//!
//! Recovery: on disconnect, the loop reconnects with backoff and
//! immediately drains since the watermark. Anything that committed
//! during the gap is broadcast on reconnect. For longer gaps —
//! backend restart, network partition that exceeded our retention —
//! the frontend's existing `/api/sync/delta?from=N` catch-up
//! endpoint covers the gap on client reconnection. The watermark
//! is in-memory by design: persisting it would only matter if SSE
//! were the *only* delivery path, which it isn't.

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use diesel::prelude::*;
use futures::FutureExt;
use serde::Serialize;
use tokio::sync::mpsc;
use tokio_postgres::AsyncMessage;
use tracing::{debug, error, info, warn};

use crate::db::Pool;
use crate::handlers::sse::{SseEvent, SseState};
use crate::schema::sync_actions;

/// Page size for the drain query. Multi-row commits dedupe to a
/// single notification, so a single drain might cover many writes.
/// 1000 is the same cap the `/api/sync/delta` endpoint uses; the
/// listener loops if it hits the cap so larger bursts get drained
/// over multiple iterations rather than a single oversized payload.
const DRAIN_PAGE_SIZE: i64 = 1000;

/// Reconnect backoff. Capped — we want quick recovery from a
/// Postgres restart, not silent data loss from runaway retries.
const RECONNECT_BACKOFF_MS: u64 = 500;
const RECONNECT_BACKOFF_MAX_MS: u64 = 5_000;

/// Wire shape for `sync_actions` rows. Mirrors
/// `handlers::sync::delta::ActionRow` exactly — frontend already
/// has typed handling for this shape via the existing `SyncActions`
/// SSE event. Defined here too rather than crossing the
/// `handlers::sync` module boundary, since the listener belongs in
/// `services::` and the row shape is small + stable.
#[derive(Debug, Serialize, Queryable)]
struct ActionRow {
    sync_id: i64,
    aggregate: crate::models::SyncAggregate,
    aggregate_id: String,
    op: crate::models::SyncOp,
    event_type: String,
    schema_version: i16,
    data: serde_json::Value,
    groups: Vec<Option<String>>,
    actor_uuid: Option<uuid::Uuid>,
    actor_kind: String,
    actor_ref: Option<String>,
    correlation_id: Option<uuid::Uuid>,
    causation_id: Option<uuid::Uuid>,
    occurred_at: chrono::DateTime<chrono::Utc>,
    /// Routing only — each row is published to its workspace's SSE
    /// topic. Not serialized: the wire shape stays identical to the
    /// delta endpoint's `ActionRow`.
    #[serde(skip)]
    workspace_id: i32,
    /// Transaction id for the commit-safe cursor; not sent per-row
    /// (the batch-level `last_xid8` carries the cursor). See
    /// `crate::sync::feed`.
    #[serde(skip)]
    xid8: i64,
}

/// Spawn the outbox listener. Returns immediately; the task runs
/// for the lifetime of the process. Errors inside the task are
/// logged and the listener reconnects — there's no recoverable
/// "the task failed" state for the caller to act on.
pub fn spawn(
    database_url: String,
    pool: Pool,
    sse: Arc<SseState>,
    shutdown: tokio_util::sync::CancellationToken,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        tokio::select! {
            _ = shutdown.cancelled() => info!("sync outbox listener: shutting down"),
            _ = run(database_url, pool, sse) => {}
        }
    })
}

async fn run(database_url: String, pool: Pool, sse: Arc<SseState>) {
    // Initial watermark = the latest *settled* (xid8, sync_id). Anything
    // written before this moment is "history" — clients fetch it via
    // bootstrap or the delta endpoint, not via our live broadcast. Rows
    // in-flight right now carry a higher xid8 and are delivered once they
    // settle, so the watermark can't strand them.
    let mut watermark = match initial_watermark(&pool) {
        Ok(w) => w,
        Err(e) => {
            error!(error = %e, "outbox listener: failed to read initial watermark; defaulting to 0");
            crate::sync::feed::FeedCursor::default()
        }
    };
    info!(
        initial_xid8 = watermark.xid8,
        initial_sync_id = watermark.sync_id,
        "sync outbox listener starting"
    );

    let mut backoff_ms = RECONNECT_BACKOFF_MS;
    loop {
        match listen_loop(&database_url, &pool, &sse, &mut watermark).await {
            Ok(()) => {
                // listen_loop only returns Ok if the notification
                // channel closed normally — treat as needing to
                // reconnect.
                warn!("sync outbox listener exited cleanly; reconnecting");
                backoff_ms = RECONNECT_BACKOFF_MS;
            }
            Err(e) => {
                warn!(
                    error = %e,
                    backoff_ms,
                    "sync outbox listener disconnected; reconnecting"
                );
                tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
                backoff_ms = (backoff_ms * 2).min(RECONNECT_BACKOFF_MAX_MS);
            }
        }
    }
}

fn initial_watermark(pool: &Pool) -> Result<crate::sync::feed::FeedCursor, anyhow::Error> {
    use crate::sync::feed::FeedCursor;
    // sync_actions is RLS-enabled (Phase 3c.2); the outbox SSE
    // broadcaster is a platform-level reader fanning out across
    // every workspace, so it bypasses via background_run. Take the
    // latest *settled* row by commit order; in-flight rows have a
    // higher xid8 and are delivered once they settle.
    let row: Option<(i64, i64)> =
        // cross-tenant: watermark over the cross-tenant sync_actions outbox.
        crate::sync::session::background_run(pool, "background:sync_outbox_watermark", |conn| {
            sync_actions::table
                .filter(crate::sync::feed::below_horizon())
                .order((sync_actions::xid8.desc(), sync_actions::sync_id.desc()))
                .select((sync_actions::xid8, sync_actions::sync_id))
                .first(conn)
                .optional()
        })?;
    Ok(row
        .map(|(xid8, sync_id)| FeedCursor { xid8, sync_id })
        .unwrap_or_default())
}

async fn listen_loop(
    database_url: &str,
    pool: &Pool,
    sse: &SseState,
    watermark: &mut crate::sync::feed::FeedCursor,
) -> Result<(), anyhow::Error> {
    // tokio-postgres needs a separate connection from r2d2's pool.
    // Diesel's libpq client doesn't expose async LISTEN cleanly.
    let (client, mut messages) = crate::db::listen::connect(database_url).await?;

    // Drive the protocol on a dedicated task. The message stream yields
    // async notifications and notices; we forward notifications via
    // channel and discard everything else.
    let (notif_tx, mut notif_rx) = mpsc::channel::<()>(64);
    let driver = tokio::spawn(async move {
        use futures::StreamExt;
        while let Some(msg) = messages.next().await {
            match msg {
                Ok(AsyncMessage::Notification(_)) => {
                    // Empty payload — the listener doesn't care
                    // which sync_id triggered it, only that
                    // *something* committed. The drain query finds
                    // everything since the watermark.
                    if notif_tx.send(()).await.is_err() {
                        break;
                    }
                }
                Ok(AsyncMessage::Notice(n)) => {
                    debug!(message = %n.message(), "postgres notice");
                }
                Ok(_) => {}
                Err(e) => {
                    warn!(error = %e, "postgres connection error");
                    break;
                }
            }
        }
    });

    client.batch_execute("LISTEN sync_actions_new").await?;
    info!("sync outbox listening on `sync_actions_new`");

    // Catch-up on connect: anything written between our last drain
    // and this LISTEN was missed. Drain it now before tailing.
    drain_since(pool, sse, watermark).await?;

    while notif_rx.recv().await.is_some() {
        if let Err(e) = drain_since(pool, sse, watermark).await {
            warn!(error = %e, "sync outbox drain failed; will retry on next notification");
        }
    }

    // Notification channel closed → driver task ended → connection
    // is dead. Bail so the outer `run` loop reconnects.
    let _ = driver.now_or_never();
    Err(anyhow::anyhow!("notification stream closed"))
}

/// The access change a row records, if any: a change to a page's or
/// collection's rules, a page moving between collections, or a change in what
/// one person may see.
fn doc_access_change(row: &ActionRow) -> Option<crate::handlers::sse::DocAccessChange> {
    use crate::handlers::sse::DocAccessChange;
    use crate::models::{SyncAggregate, SyncOp};
    if row.aggregate == SyncAggregate::User
        && row.event_type == crate::repository::documentation::ACCESS_CHANGED
    {
        return Some(DocAccessChange::Person {
            workspace_id: row.workspace_id,
            user_uuid: row.aggregate_id.parse().ok()?,
        });
    }
    let changes_access = row.event_type.ends_with(".visibility_changed")
        || row.event_type == "documentation_page.metadata_changed";
    if row.op == SyncOp::Delete || !changes_access {
        return None;
    }
    let id: i32 = row.aggregate_id.parse().ok()?;
    let workspace_id = row.workspace_id;
    match row.aggregate {
        SyncAggregate::DocumentationPage => Some(DocAccessChange::Page {
            workspace_id,
            page_id: id,
        }),
        SyncAggregate::DocumentationCollection => Some(DocAccessChange::Collection {
            workspace_id,
            collection_id: id,
        }),
        _ => None,
    }
}

async fn drain_since(
    pool: &Pool,
    sse: &SseState,
    watermark: &mut crate::sync::feed::FeedCursor,
) -> Result<(), anyhow::Error> {
    use crate::sync::feed::FeedCursor;
    // Loop in case a single notification covered more than the page
    // cap (large multi-row commit, or many concurrent writers).
    loop {
        let cursor = *watermark;
        let pool = pool.clone();
        let rows = tokio::task::spawn_blocking(move || -> Result<Vec<ActionRow>, anyhow::Error> {
            // Same bypass story: outbox drain reads across every
            // workspace's sync_actions. Commit-safe cursor: only settled
            // rows (xid8 below the horizon), ordered by (xid8, sync_id),
            // strictly after the cursor — see `crate::sync::feed`.
            // cross-tenant: drains the cross-tenant sync_actions outbox.
            let rows = crate::sync::session::background_run(
                &pool,
                "background:sync_outbox_drain",
                |conn| {
                    sync_actions::table
                        .filter(crate::sync::feed::below_horizon())
                        .filter(
                            sync_actions::xid8.gt(cursor.xid8).or(sync_actions::xid8
                                .eq(cursor.xid8)
                                .and(sync_actions::sync_id.gt(cursor.sync_id))),
                        )
                        .order((sync_actions::xid8.asc(), sync_actions::sync_id.asc()))
                        .limit(DRAIN_PAGE_SIZE)
                        .select((
                            sync_actions::sync_id,
                            sync_actions::aggregate,
                            sync_actions::aggregate_id,
                            sync_actions::op,
                            sync_actions::event_type,
                            sync_actions::schema_version,
                            sync_actions::data,
                            sync_actions::groups,
                            sync_actions::actor_uuid,
                            sync_actions::actor_kind,
                            sync_actions::actor_ref,
                            sync_actions::correlation_id,
                            sync_actions::causation_id,
                            sync_actions::occurred_at,
                            sync_actions::workspace_id,
                            sync_actions::xid8,
                        ))
                        .load::<ActionRow>(conn)
                        .and_then(|mut rows| {
                            // Stored `user.*` events name the person by key;
                            // the stream sends their row now, in the terms of
                            // each row's workspace (`sync::user_rows`).
                            crate::sync::user_rows::hydrate(
                                conn,
                                rows.iter_mut()
                                    .map(|r| crate::sync::user_rows::Stored {
                                        workspace_id: r.workspace_id,
                                        aggregate: r.aggregate,
                                        event_type: &r.event_type,
                                        data: &mut r.data,
                                    })
                                    .collect(),
                            )?;
                            Ok(rows)
                        })
                },
            )?;
            Ok(rows)
        })
        .await??;

        if rows.is_empty() {
            return Ok(());
        }

        let last = rows.last().unwrap();
        let last_cursor = FeedCursor {
            xid8: last.xid8,
            sync_id: last.sync_id,
        };
        let count = rows.len();

        // Partition the page by tenant and publish each sub-batch to
        // its own workspace topic — the drain reads across every
        // workspace (BYPASSRLS), so this split is what keeps one
        // tenant's rows off another tenant's wire. Rows stay in
        // (xid8, sync_id) order within each sub-batch. Each batch
        // carries its own last row as the cursor; that can trail the
        // global watermark, which is harmless — the delta endpoint
        // fills any gap on reconnect and clients dedupe by sync_id.
        let mut by_workspace: std::collections::BTreeMap<i32, Vec<&ActionRow>> =
            std::collections::BTreeMap::new();
        for row in &rows {
            by_workspace.entry(row.workspace_id).or_default().push(row);
        }
        // Changes that can withdraw someone's access to a documentation
        // page or collection: the collab editor on this machine re-checks
        // the sessions it holds open on it.
        for row in &rows {
            if let Some(change) = doc_access_change(row) {
                sse.signal_doc_access(change);
            }
        }
        for (workspace_id, batch) in &by_workspace {
            let batch_last = batch.last().unwrap();
            sse.broadcast_event_to(
                crate::handlers::sse::TopicKey::Workspace(*workspace_id),
                SseEvent::SyncActions {
                    actions: serde_json::to_value(batch)?,
                    last_xid8: batch_last.xid8,
                    last_sync_id: batch_last.sync_id,
                    timestamp: Utc::now(),
                },
            )
            .await;
        }

        debug!(
            from_xid8 = cursor.xid8,
            from_sync_id = cursor.sync_id,
            to_xid8 = last_cursor.xid8,
            to_sync_id = last_cursor.sync_id,
            count,
            workspaces = by_workspace.len(),
            "broadcast sync_actions batch"
        );
        *watermark = last_cursor;

        // If we hit the page cap, there might be more — loop again
        // immediately to drain the rest before going back to wait.
        if (count as i64) < DRAIN_PAGE_SIZE {
            return Ok(());
        }
    }
}
