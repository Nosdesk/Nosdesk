//! Placing people's addresses, sites and open tickets' places on the map in
//! the background.
//!
//! Saving an address, a site or a ticket's place places it inline when the
//! geocoder answers within its budget. What that leaves is placed here:
//!
//! - text a directory sync changed: a sync never geocodes, so a sync of
//!   thousands of people costs no searches while it holds its connection;
//! - a save whose geocode ran past its budget;
//! - the backfill: every address, site and open ticket's copied address in
//!   a workspace whose map was turned on, saved while it was off or before
//!   pins existed. A closed ticket's place is left as it was: it shows what
//!   was true on the day.
//!
//! The scheduler calls [`run`] every minute, on one machine at a time. For
//! each workspace whose map is on it either walks (people's addresses in id
//! batches, then its sites, then its open tickets' places), or places only
//! what waits for the geocoder (an index finds the addresses). Tickets'
//! places come last, so a place linked to a site the walk just placed has
//! already taken the site's pin (`ticket_places::follow_site_pin`). It walks a workspace when its map came on
//! since the last walk, when this process hasn't walked it yet (location may
//! have been turned on across a restart), and once a day. A walk hashes each
//! person's address again, since nothing pin-related is written while the
//! map is off; a site's hash is always kept (`repository::places::sites`).
//!
//! What to keep of an answer is decided as on save
//! (`services::places::geocode::answer`). An answer that says nothing about
//! the address itself (several places, no country settled, past the budget)
//! records nothing; this process then leaves that text alone until the next
//! walk instead of searching it every minute.
//!
//! With location off for the server, no packs loaded, or a workspace's map
//! off, nothing is read or written. A walk checks the map is still on before
//! each batch, so turning it off stops one partway through.
//!
//! Progress shows through `GET /api/location/backfill` and Admin > Places
//! (`GET /api/admin/places`): counts read from the rows, and whether this
//! process is walking the workspace now. What the packs couldn't place is
//! recorded as tried and left alone until its text changes, or until an
//! admin asks for it to be searched again
//! (`POST /api/admin/places/backfill/retry`), as after a new pack arrives.

use std::collections::{HashMap, HashSet};
use std::ops::AddAssign;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use anyhow::anyhow;
use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::db::{DbConnection, Pool};
use crate::models::{Site, TicketPlace, UserAddress, UserAddressPin};
use crate::repository::address_pins::{self, MapWorkspace};
use crate::repository::places::sites::{self, GeocodeAnswer};
use crate::repository::places::{ticket_places, PlaceReader};
use crate::repository::{site_settings, workspace_features};
use crate::services::location::pin::{self, Next};
use crate::services::location::{AddressFields, GeocodeNow, LocationService, WorkspaceCountry};
use crate::services::places::geocode;
use crate::sync::session::{background_run, run_in_workspace};

/// Rows read, and written, at a time.
pub const BATCH: i64 = 200;

/// How long the job waits for one address. Far longer than a save's budget:
/// nobody is waiting on it.
const SEARCH_BUDGET: Duration = Duration::from_secs(10);

/// How often a workspace is walked even when nothing says it needs one.
const WALK_AGAIN_AFTER: chrono::Duration = chrono::Duration::hours(24);

const REFERENCE: &str = "background:address_pins";

/// What a pin belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Address,
    Site,
    TicketPlace,
}

/// Which workspaces this process has walked, which it is walking, and the
/// text it searched without an answer to keep.
#[derive(Debug, Default)]
pub struct PinWork {
    state: Mutex<WorkState>,
}

#[derive(Debug, Default)]
struct WorkState {
    walked: HashMap<i32, DateTime<Utc>>,
    walking: HashSet<i32>,
    /// By workspace: (kind, row id, address hash).
    unanswered: HashMap<i32, HashSet<(Kind, i32, String)>>,
}

/// A workspace's walk, as this process knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WalkProgress {
    /// Walking the workspace's addresses and sites now.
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
                workspace.turned_on_at.is_some_and(|on| on > *at) || now - *at > WALK_AGAIN_AFTER
            }
        }
    }

    /// Start walking `workspace_id`, unless this process already is. A walk
    /// searches again whatever earlier runs got no answer for.
    fn begin(&self, workspace_id: i32) -> bool {
        let mut state = self.state();
        if !state.walking.insert(workspace_id) {
            return false;
        }
        state.unanswered.remove(&workspace_id);
        true
    }

    fn end(&self, workspace_id: i32, walked_at: Option<DateTime<Utc>>) {
        let mut state = self.state();
        state.walking.remove(&workspace_id);
        if let Some(at) = walked_at {
            state.walked.insert(workspace_id, at);
        }
    }

    fn unanswered(&self, workspace_id: i32, kind: Kind, id: i32, hash: &str) -> bool {
        self.state()
            .unanswered
            .get(&workspace_id)
            .is_some_and(|seen| seen.contains(&(kind, id, hash.to_string())))
    }

    fn no_answer(&self, workspace_id: i32, kind: Kind, id: i32, hash: &str) {
        self.state()
            .unanswered
            .entry(workspace_id)
            .or_default()
            .insert((kind, id, hash.to_string()));
    }

    /// Search `workspace_id`'s places again: forget what this process got
    /// no answer for, and walk it on the next run. What the packs couldn't
    /// place is forgotten in the rows themselves, so every process sees it
    /// (`POST /api/admin/places/backfill/retry`).
    pub fn retry(&self, workspace_id: i32) {
        let mut state = self.state();
        state.unanswered.remove(&workspace_id);
        state.walked.remove(&workspace_id);
    }

    pub fn progress(&self, workspace_id: i32) -> WalkProgress {
        let state = self.state();
        WalkProgress {
            walking: state.walking.contains(&workspace_id),
            walked_at: state.walked.get(&workspace_id).copied(),
        }
    }
}

/// What a run did, addresses and sites together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    /// Pins stored.
    pub placed: usize,
    /// Searched, and the packs can't place it: recorded as tried.
    pub not_found: usize,
    /// Pins dropped from addresses whose text is gone.
    pub cleared: usize,
    /// Searched with nothing to keep: several places, no country settled,
    /// or no answer in time. They wait for a person or the next walk.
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

/// Ask the geocoder about `address`, and what of its answer to keep.
async fn ask(
    location: &LocationService,
    address: AddressFields,
    country: Option<WorkspaceCountry>,
) -> Option<GeocodeAnswer> {
    match location
        .geocode_within(address, country, SEARCH_BUDGET)
        .await
    {
        Ok(GeocodeNow::Done(found)) => geocode::answer(&found),
        Ok(GeocodeNow::Pending) => None,
        Err(e) => {
            tracing::warn!(error = %e, "placing an address on the map failed");
            None
        }
    }
}

/// One run of the job: every workspace whose map is on, walked or with what
/// waits for the geocoder placed.
pub async fn run(pool: &Pool, location: &LocationService) -> anyhow::Result<Tally> {
    if !location.is_enabled() || !location.geocoder().is_on() {
        return Ok(Tally::default());
    }
    // cross-tenant: lists the workspaces whose map is on; each one's addresses and sites are then read and written pinned to it (run_in_workspace).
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

/// Walk `workspace`, `batch` at a time: every person's address (its text
/// hashed again, pins that describe other text dropped, what isn't placed
/// placed), then every site waiting for the geocoder, then every open
/// ticket's place. Skipped while this process is already walking it.
pub async fn walk(
    pool: &Pool,
    location: &LocationService,
    workspace: MapWorkspace,
    batch: i64,
) -> anyhow::Result<Tally> {
    let work = location.pin_work();
    let ws = workspace.workspace_id;
    if !work.begin(ws) {
        return Ok(Tally::default());
    }
    let started = Utc::now();
    let result = async {
        let (mut tally, on) = addresses(pool, location, ws, batch, false).await?;
        if !on {
            return Ok((tally, false));
        }
        let (sites, on) = waiting_sites(pool, location, ws, batch, false).await?;
        tally += sites;
        if !on {
            return Ok((tally, false));
        }
        let (places, on) = waiting_ticket_places(pool, location, ws, batch, false).await?;
        tally += places;
        Ok::<_, anyhow::Error>((tally, on))
    }
    .await;
    work.end(ws, matches!(result, Ok((_, true))).then_some(started));
    result.map(|(tally, _)| tally)
}

/// Place what waits for the geocoder in `workspace_id`, `batch` at a time,
/// each once: addresses a save or a sync left, sites, and open tickets'
/// places. Text this process got no answer for is left for the next walk.
pub async fn place_waiting(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    batch: i64,
) -> anyhow::Result<Tally> {
    let (mut tally, on) = addresses(pool, location, workspace_id, batch, true).await?;
    if !on {
        return Ok(tally);
    }
    let (sites, on) = waiting_sites(pool, location, workspace_id, batch, true).await?;
    tally += sites;
    if on {
        tally += waiting_ticket_places(pool, location, workspace_id, batch, true)
            .await?
            .0;
    }
    Ok(tally)
}

/// The workspace's country and `read`'s rows, or `None` once its map is off.
fn read_batch<T>(
    conn: &mut DbConnection,
    workspace_id: i32,
    read: impl FnOnce(&mut DbConnection) -> diesel::QueryResult<Vec<T>>,
) -> diesel::QueryResult<Option<(Vec<T>, Option<WorkspaceCountry>)>> {
    if !workspace_features::maps_on(conn, workspace_id)? {
        return Ok(None);
    }
    let rows = read(conn)?;
    let country = site_settings::workspace_country(conn)?;
    Ok(Some((rows, country)))
}

/// People's addresses: every one (`waiting_only` false, a walk) or those
/// waiting for the geocoder. True in the answer when it reached the end with
/// the map on.
async fn addresses(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    batch: i64,
    waiting_only: bool,
) -> anyhow::Result<(Tally, bool)> {
    let mut after = 0;
    let mut tally = Tally::default();
    loop {
        let read = in_workspace(pool, workspace_id, |conn| {
            read_batch(conn, workspace_id, |c| {
                if waiting_only {
                    address_pins::waiting_after(c, after, batch)
                } else {
                    address_pins::batch_after(c, after, batch)
                }
            })
        })?;
        let Some((rows, country)) = read else {
            return Ok((tally, false));
        };
        let Some(last) = rows.last() else {
            return Ok((tally, true));
        };
        after = last.id;
        tally += place_addresses(pool, location, workspace_id, rows, country, waiting_only).await?;
    }
}

/// Settle a batch of addresses: drop the pins that describe other text,
/// then geocode what needs it and store the answers. Writes only rows still
/// holding what was read, and nothing once the workspace's map is off.
async fn place_addresses(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    rows: Vec<UserAddress>,
    country: Option<WorkspaceCountry>,
    skip_unanswered: bool,
) -> anyhow::Result<Tally> {
    let work = location.pin_work();
    let mut tally = Tally::default();
    let mut marks: Vec<(UserAddress, UserAddressPin)> = Vec::new();
    let mut asks: Vec<(UserAddress, String)> = Vec::new();
    for row in rows {
        let hash = address_pins::hash_of(&row);
        let next = pin::next(&address_pins::state(&row, hash.as_deref()));
        let columns = address_pins::columns_after(Some(&row), hash.clone(), next);
        if next == Next::Clear && row.latitude.is_some() {
            tally.cleared += 1;
        }
        match (next, hash) {
            (Next::Geocode, Some(hash)) => {
                if skip_unanswered && work.unanswered(workspace_id, Kind::Address, row.id, &hash) {
                    continue;
                }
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

    let mut answers: Vec<(UserAddress, String, GeocodeAnswer)> = Vec::new();
    for (row, hash) in asks {
        match ask(location, address_pins::fields(&row), country.clone()).await {
            Some(answer) => answers.push((row, hash, answer)),
            None => {
                work.no_answer(workspace_id, Kind::Address, row.id, &hash);
                tally.left_waiting += 1;
            }
        }
    }
    in_workspace(pool, workspace_id, |conn| {
        if !workspace_features::maps_on(conn, workspace_id)? {
            return Ok(());
        }
        for (row, hash, answer) in &answers {
            if address_pins::record(conn, row, hash, answer)? {
                count(&mut tally, answer);
            }
        }
        Ok(())
    })?;
    Ok(tally)
}

/// Sites waiting for the geocoder, `batch` at a time. True in the answer
/// when it reached the end with the map on.
async fn waiting_sites(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    batch: i64,
    skip_unanswered: bool,
) -> anyhow::Result<(Tally, bool)> {
    let work = location.pin_work();
    let mut after = 0;
    let mut tally = Tally::default();
    loop {
        let read = in_workspace(pool, workspace_id, |conn| {
            read_batch(conn, workspace_id, |c| {
                sites::waiting_for_geocoder(c, &PlaceReader::System, after, batch)
            })
        })?;
        let Some((rows, country)) = read else {
            return Ok((tally, false));
        };
        let Some(last) = rows.last() else {
            return Ok((tally, true));
        };
        after = last.id;
        let mut answers: Vec<(Site, String, GeocodeAnswer)> = Vec::new();
        for site in rows {
            let Some(hash) = site.address_hash.clone() else {
                continue;
            };
            if skip_unanswered && work.unanswered(workspace_id, Kind::Site, site.id, &hash) {
                continue;
            }
            match ask(location, sites::address_fields(&site), country.clone()).await {
                Some(answer) => answers.push((site, hash, answer)),
                None => {
                    work.no_answer(workspace_id, Kind::Site, site.id, &hash);
                    tally.left_waiting += 1;
                }
            }
        }
        in_workspace(pool, workspace_id, |conn| {
            if !workspace_features::maps_on(conn, workspace_id)? {
                return Ok(());
            }
            for (site, hash, answer) in answers {
                // `record_geocode` writes only while the site still has this
                // address and no pin set by hand, and sends the site's sync
                // record as a save does.
                let counted = answer.clone();
                match sites::record_geocode(conn, &PlaceReader::System, site.id, &hash, answer) {
                    Ok(Some(_)) => count(&mut tally, &counted),
                    Ok(None) => {}
                    Err(e) => tracing::warn!(
                        workspace_id,
                        error = ?e,
                        "recording a site's place failed"
                    ),
                }
            }
            Ok(())
        })?;
    }
}

/// Open tickets' places whose copied address waits for the geocoder,
/// `batch` at a time. A place that took a pin since it was read (from its
/// site, or by hand), or whose ticket closed, is left as it is
/// (`ticket_places::record_geocode`). True in the answer when it reached the
/// end with the map on.
async fn waiting_ticket_places(
    pool: &Pool,
    location: &LocationService,
    workspace_id: i32,
    batch: i64,
    skip_unanswered: bool,
) -> anyhow::Result<(Tally, bool)> {
    let work = location.pin_work();
    let mut after = 0;
    let mut tally = Tally::default();
    loop {
        let read = in_workspace(pool, workspace_id, |conn| {
            read_batch(conn, workspace_id, |c| {
                ticket_places::waiting_for_geocoder(c, &PlaceReader::System, after, batch)
            })
        })?;
        let Some((rows, country)) = read else {
            return Ok((tally, false));
        };
        let Some(last) = rows.last() else {
            return Ok((tally, true));
        };
        after = last.ticket_id;
        let mut answers: Vec<(TicketPlace, String, GeocodeAnswer)> = Vec::new();
        for place in rows {
            let Some(hash) = place.address_hash.clone() else {
                continue;
            };
            if skip_unanswered
                && work.unanswered(workspace_id, Kind::TicketPlace, place.ticket_id, &hash)
            {
                continue;
            }
            match ask(location, sites::address_fields(&place), country.clone()).await {
                Some(answer) => answers.push((place, hash, answer)),
                None => {
                    work.no_answer(workspace_id, Kind::TicketPlace, place.ticket_id, &hash);
                    tally.left_waiting += 1;
                }
            }
        }
        in_workspace(pool, workspace_id, |conn| {
            if !workspace_features::maps_on(conn, workspace_id)? {
                return Ok(());
            }
            for (place, hash, answer) in &answers {
                match ticket_places::record_geocode(
                    conn,
                    &PlaceReader::System,
                    place.ticket_id,
                    hash,
                    answer,
                ) {
                    Ok(Some(_)) => count(&mut tally, answer),
                    Ok(None) => {}
                    Err(e) => tracing::warn!(
                        workspace_id,
                        error = ?e,
                        "recording a ticket's place failed"
                    ),
                }
            }
            Ok(())
        })?;
    }
}

fn count(tally: &mut Tally, answer: &GeocodeAnswer) {
    match answer {
        GeocodeAnswer::Pin { .. } => tally.placed += 1,
        GeocodeAnswer::NothingFound => tally.not_found += 1,
    }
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
            turned_on_at: Some(at("2026-12-01T00:00:00Z")),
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
            turned_on_at: Some(at("2026-12-02T00:30:00Z")),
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

    #[test]
    fn text_with_no_answer_waits_for_the_next_walk() {
        let work = PinWork::default();
        work.no_answer(4, Kind::Site, 9, "v1:a");
        assert!(work.unanswered(4, Kind::Site, 9, "v1:a"));
        assert!(!work.unanswered(4, Kind::Site, 9, "v1:b"), "new text");
        assert!(
            !work.unanswered(4, Kind::Address, 9, "v1:a"),
            "another table"
        );
        assert!(work.begin(4));
        assert!(
            !work.unanswered(4, Kind::Site, 9, "v1:a"),
            "a walk asks again"
        );
    }
}
