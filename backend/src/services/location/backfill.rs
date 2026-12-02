//! Placing people's addresses on the map in the background.
//!
//! Saving an address places it inline when the geocoder answers within its
//! budget (`pin::geocode_now`). What that leaves is placed here:
//!
//! - text a directory sync changed: a sync never geocodes, so a sync of
//!   thousands of people costs no searches while it holds its connection;
//! - a save whose geocode ran past its budget;
//! - the backfill: every address in a workspace whose map was turned on,
//!   saved while it was off (when nothing pin-related is written) or before
//!   pins existed.
//!
//! The scheduler calls [`run`] every minute, on one machine at a time. For
//! each workspace whose map is on it either walks every address in id
//! batches, or places only the rows waiting for the geocoder (an index
//! finds them). It walks a workspace when its map came on since the last
//! walk, when this process hasn't walked it yet (location may have been
//! turned on across a restart), and once a day. A walk hashes each row's
//! text again, so it catches text edited while the map was off.
//!
//! With location off for the server, no packs loaded, or a workspace's map
//! off, nothing is read or written. A walk checks the map is still on before
//! each batch, so turning it off stops one partway through.
//!
//! Progress shows through `GET /api/location/backfill`: counts read from
//! the rows, and whether this process is walking the workspace now.

use std::collections::{HashMap, HashSet};
use std::ops::AddAssign;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use anyhow::anyhow;
use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::db::{DbConnection, Pool};
use crate::models::{UserAddress, UserAddressPin};
use crate::repository::address_pins::{self, MapWorkspace};
use crate::repository::{site_settings, workspace_features};
use crate::services::location::pin::{self, Next, Settled};
use crate::services::location::LocationService;
use crate::sync::session::{background_run, run_in_workspace};

/// Addresses read, and written, at a time.
pub const BATCH: i64 = 200;

/// How long the job waits for one address. Far longer than a save's budget:
/// nobody is waiting on it.
const SEARCH_BUDGET: Duration = Duration::from_secs(10);

/// How often a workspace is walked even when nothing says it needs one.
const WALK_AGAIN_AFTER: chrono::Duration = chrono::Duration::hours(24);

const REFERENCE: &str = "background:address_pins";

/// Which workspaces this process has walked, and which it is walking.
#[derive(Debug, Default)]
pub struct PinWork {
    state: Mutex<WorkState>,
}

#[derive(Debug, Default)]
struct WorkState {
    walked: HashMap<i32, DateTime<Utc>>,
    walking: HashSet<i32>,
}

/// A workspace's walk, as this process knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WalkProgress {
    /// Walking the workspace's addresses now.
    pub walking: bool,
    /// When the last finished walk started.
    pub walked_at: Option<DateTime<Utc>>,
}

impl PinWork {
    fn state(&self) -> MutexGuard<'_, WorkState> {
        // Nothing here can leave the state half-written, so a panic elsewhere
        // while it was held doesn't spoil it.
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether `workspace` needs a walk at `now`.
    pub fn walk_due(&self, workspace: &MapWorkspace, now: DateTime<Utc>) -> bool {
        match self.state().walked.get(&workspace.workspace_id) {
            None => true,
            Some(at) => {
                workspace.on_since.is_some_and(|on| on > *at) || now - *at > WALK_AGAIN_AFTER
            }
        }
    }

    fn begin(&self, workspace_id: i32) -> bool {
        self.state().walking.insert(workspace_id)
    }

    fn end(&self, workspace_id: i32, walked_at: Option<DateTime<Utc>>) {
        let mut state = self.state();
        state.walking.remove(&workspace_id);
        if let Some(at) = walked_at {
            state.walked.insert(workspace_id, at);
        }
    }

    pub fn progress(&self, workspace_id: i32) -> WalkProgress {
        let state = self.state();
        WalkProgress {
            walking: state.walking.contains(&workspace_id),
            walked_at: state.walked.get(&workspace_id).copied(),
        }
    }
}

/// What a run did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Pins stored.
    pub placed: usize,
    /// Addresses searched with nothing to pin.
    pub not_found: usize,
    /// Pins dropped from addresses whose text is gone.
    pub cleared: usize,
    /// Addresses the geocoder didn't answer for; they wait for the next run.
    pub left_waiting: usize,
}

impl AddAssign for Tally {
    fn add_assign(&mut self, other: Self) {
        self.placed += other.placed;
        self.not_found += other.not_found;
        self.cleared += other.cleared;
        self.left_waiting += other.left_waiting;
    }
}

fn in_workspace<T>(
    pool: &Pool,
    workspace_id: i32,
    f: impl FnOnce(&mut DbConnection) -> diesel::QueryResult<T>,
) -> anyhow::Result<T> {
    run_in_workspace(pool, REFERENCE, workspace_id, f).map_err(|e| anyhow!("{e}"))
}

/// One run of the job: every workspace whose map is on, walked or with its
/// waiting addresses placed.
pub async fn run(pool: &Pool, location: &LocationService) -> anyhow::Result<Tally> {
    if !location.is_enabled() || !location.geocoder().is_on() {
        return Ok(Tally::default());
    }
    // cross-tenant: lists the workspaces whose map is on; each one's addresses are then read and written pinned to it (run_in_workspace).
    let workspaces = background_run(
        pool,
        "background:address_pins_scan",
        address_pins::workspaces_with_map_on,
    )
    .map_err(|e| anyhow!("list the workspaces with a map on: {e}"))?;
    let now = Utc::now();
    let mut tally = Tally::default();
    for workspace in workspaces {
        let done = if location.pin_work().walk_due(&workspace, now) {
            walk(pool, location, workspace, BATCH).await
        } else {
            place_waiting(pool, location, workspace.workspace_id, BATCH).await
        };
        match done {
            Ok(done) => tally += done,
            Err(e) => tracing::warn!(
                workspace_id = workspace.workspace_id,
                error = %e,
                "placing addresses on the map failed"
            ),
        }
    }
    Ok(tally)
}

/// Walk every address in `workspace`, `batch` at a time: hash its text
/// again, drop pins that describe other text, and place what isn't placed.
/// Addresses that found nothing before the map was last turned on are
/// searched again. Skipped while this process is already walking it.
pub async fn walk(
    pool: &Pool,
    location: &LocationService,
    workspace: MapWorkspace,
    batch: i64,
) -> anyhow::Result<Tally> {
    let work = location.pin_work();
    if !work.begin(workspace.workspace_id) {
        return Ok(Tally::default());
    }
    let started = Utc::now();
    let result = walk_batches(pool, location, workspace, batch).await;
    work.end(
        workspace.workspace_id,
        matches!(result, Ok((_, true))).then_some(started),
    );
    result.map(|(tally, _)| tally)
}

/// The walk; true in the answer when it reached the end with the map on.
async fn walk_batches(
    pool: &Pool,
    location: &LocationService,
    workspace: MapWorkspace,
    batch: i64,
) -> anyhow::Result<(Tally, bool)> {
    let ws = workspace.workspace_id;
    let mut after = 0;
    let mut tally = Tally::default();
    loop {
        let Some((rows, locale)) = in_workspace(pool, ws, |conn| {
            next_batch(conn, ws, |c| address_pins::batch_after(c, after, batch))
        })?
        else {
            return Ok((tally, false));
        };
        let Some(last) = rows.last() else {
            return Ok((tally, true));
        };
        after = last.id;
        tally += place(pool, location, ws, rows, workspace.on_since, locale).await?;
    }
}

/// Place the addresses in `workspace_id` waiting for the geocoder, `batch`
/// at a time, each once.
pub async fn place_waiting(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    batch: i64,
) -> anyhow::Result<Tally> {
    let mut after = 0;
    let mut tally = Tally::default();
    loop {
        let Some((rows, locale)) = in_workspace(pool, workspace_id, |conn| {
            next_batch(conn, workspace_id, |c| {
                address_pins::waiting_after(c, after, batch)
            })
        })?
        else {
            return Ok(tally);
        };
        let Some(last) = rows.last() else {
            return Ok(tally);
        };
        after = last.id;
        tally += place(pool, location, workspace_id, rows, None, locale).await?;
    }
}

/// The next batch and the workspace's locale, or `None` once its map is off.
fn next_batch(
    conn: &mut DbConnection,
    workspace_id: i32,
    read: impl FnOnce(&mut DbConnection) -> diesel::QueryResult<Vec<UserAddress>>,
) -> diesel::QueryResult<Option<(Vec<UserAddress>, Option<String>)>> {
    if !workspace_features::maps_on(conn, workspace_id)? {
        return Ok(None);
    }
    let rows = read(conn)?;
    let locale = site_settings::workspace_default_locale(conn)?;
    Ok(Some((rows, locale)))
}

/// Settle one batch: drop the pins that describe other text, then geocode
/// what needs it and store the answers. Writes only rows still holding what
/// was read, and nothing once the workspace's map is off.
async fn place(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    rows: Vec<UserAddress>,
    retry_before: Option<DateTime<Utc>>,
    locale: Option<String>,
) -> anyhow::Result<Tally> {
    let mut tally = Tally::default();
    let mut marks: Vec<(UserAddress, UserAddressPin)> = Vec::new();
    let mut asks: Vec<(UserAddress, String)> = Vec::new();
    for row in rows {
        let hash = address_pins::hash_of(&row);
        let next = pin::next(&address_pins::state(&row, hash.as_deref()), retry_before);
        let columns = address_pins::columns_after(Some(&row), hash.clone(), next);
        if next == Next::Clear && row.latitude.is_some() {
            tally.cleared += 1;
        }
        match (next, hash) {
            (Next::Geocode, Some(hash)) => {
                // What the row holds once marked: no pin, waiting.
                let mut marked = row.clone();
                set_columns(&mut marked, &columns);
                marks.push((row, columns));
                asks.push((marked, hash));
            }
            _ => marks.push((row, columns)),
        }
    }

    let on = in_workspace(pool, workspace_id, |conn| {
        if !workspace_features::maps_on(conn, workspace_id)? {
            return Ok(false);
        }
        for (row, columns) in &marks {
            address_pins::apply(conn, row, columns)?;
        }
        Ok(true)
    })?;
    if !on || asks.is_empty() {
        return Ok(tally);
    }

    let mut answers: Vec<(UserAddress, String, Settled)> = Vec::new();
    for (row, hash) in asks {
        match pin::geocode_within(
            location,
            address_pins::fields(&row),
            locale.clone(),
            SEARCH_BUDGET,
        )
        .await
        {
            Some(settled) => answers.push((row, hash, settled)),
            None => tally.left_waiting += 1,
        }
    }
    in_workspace(pool, workspace_id, |conn| {
        if !workspace_features::maps_on(conn, workspace_id)? {
            return Ok(());
        }
        for (row, hash, settled) in &answers {
            if address_pins::record(conn, row, hash, settled)? {
                match settled {
                    Settled::Placed(_) => tally.placed += 1,
                    Settled::NotFound => tally.not_found += 1,
                }
            }
        }
        Ok(())
    })?;
    Ok(tally)
}

/// `row` as it reads once `columns` are written.
fn set_columns(row: &mut UserAddress, columns: &UserAddressPin) {
    row.latitude = columns.latitude;
    row.longitude = columns.longitude;
    row.geocode_precision.clone_from(&columns.geocode_precision);
    row.geocode_source.clone_from(&columns.geocode_source);
    row.geocode_place_confirmed = columns.geocode_place_confirmed;
    row.geocoded_at = columns.geocoded_at;
    row.geocoded_hash.clone_from(&columns.geocoded_hash);
    row.address_hash.clone_from(&columns.address_hash);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(rfc3339: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(rfc3339)
            .expect("a time")
            .with_timezone(&Utc)
    }

    #[test]
    fn a_workspace_is_walked_first_after_its_map_comes_on_and_daily() {
        let work = PinWork::default();
        let ws = MapWorkspace {
            workspace_id: 7,
            on_since: Some(at("2026-12-01T00:00:00Z")),
        };
        let now = at("2026-12-02T00:00:00Z");
        assert!(work.walk_due(&ws, now), "never walked by this process");

        assert!(work.begin(7));
        assert!(!work.begin(7), "one walk of a workspace at a time");
        assert!(work.progress(7).walking);
        work.end(7, Some(now));
        assert_eq!(
            work.progress(7),
            WalkProgress {
                walking: false,
                walked_at: Some(now)
            }
        );

        assert!(!work.walk_due(&ws, at("2026-12-02T01:00:00Z")));
        let turned_on_again = MapWorkspace {
            on_since: Some(at("2026-12-02T00:30:00Z")),
            ..ws
        };
        assert!(work.walk_due(&turned_on_again, at("2026-12-02T01:00:00Z")));
        assert!(work.walk_due(&ws, at("2026-12-03T00:00:01Z")), "a day on");
    }

    #[test]
    fn an_unfinished_walk_is_not_counted() {
        let work = PinWork::default();
        assert!(work.begin(3));
        work.end(3, None);
        assert_eq!(work.progress(3).walked_at, None);
    }
}
