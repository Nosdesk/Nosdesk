//! Where an asset is, where it usually lives, and the ledger of its moves
//! (location 1.2, P6).
//!
//! `asset_moves` is append-only. Each move records the place it went to,
//! the place it came from (the ledger's answer for that moment when the move
//! was written), a date that may be backdated, why, and whether the place is
//! now the asset's usual one. `assets.site_id` and `location_id` cache the
//! `to` of the latest move, and `home_site_id` and `home_location_id` the
//! `to` of the latest move that set the usual place, as `assets.status`
//! caches the lifecycle. A backdated move fills history without moving the
//! asset today, as a backdated record does.
//!
//! [`move_asset`] is the only writer of the ledger and of the four columns
//! (`tests/it/asset_place_write_lint.rs`). It locks the asset `FOR NO KEY
//! UPDATE`, the lifecycle's lock, so a move and a status change run one
//! after the other. Every other writer goes through it: a person or a token
//! ([`move_asset`], [`move_assets`]), a status change that sends the asset
//! somewhere (`asset_lifecycle::transition`), a replacement taking over
//! (`asset_replacement::carry_over`), the asset import, and locations made
//! from the text assets carry.
//!
//! **Places through the reader.** This module never reads the place tables:
//! a target is checked, and a place named, by `repository::places::placing`
//! with the caller's [`PlaceReader`], so a requester puts nothing anywhere
//! and a site the reader can't see is "not found". Reads that leave the
//! server ([`moves_for_asset`], [`whereabouts`]) keep back every move and
//! place naming a site the reader can't see ([`SiteSight`]).
//!
//! A `from` is a snapshot: a move backdated before an existing one leaves
//! the later move's `from` as it was written.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Tz;
use diesel::prelude::*;
use diesel::result::Error;
use diesel::QueryResult;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{
    Asset, AssetMove, MoveReason, MoveSource, NewAssetMove, SyncAggregate, SyncOp,
};
use crate::repository::places::{placing, PlaceError, PlaceReader, SiteSight};
use crate::repository::{asset_lifecycle, assets as assets_repo};
use crate::schema::{asset_moves, assets};
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;
use crate::utils::locale::day_start;

/// The earliest moment a move may name, as records' earliest day.
pub fn earliest() -> DateTime<Utc> {
    DateTime::from_naive_utc_and_offset(
        NaiveDate::from_ymd_opt(1900, 1, 1)
            .and_then(|d| d.and_hms_opt(0, 0, 0))
            .unwrap_or_default(),
        Utc,
    )
}

/// How far ahead of now a move may name: a clock a little fast, or a move
/// entered in another timezone, is still today.
pub const AHEAD: Duration = Duration::days(1);

/// The longest note, in characters.
pub const NOTE_MAX: usize = 10_000;

/// The most assets one bulk move takes.
pub const BULK_MAX: usize = 500;

/// A place to be: a site and, inside it, a location. Neither is "no
/// recorded place".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize)]
pub struct Place {
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
}

impl Place {
    /// No recorded place.
    pub const NOWHERE: Place = Place {
        site_id: None,
        location_id: None,
    };

    pub fn site(site_id: i32, location_id: Option<i32>) -> Self {
        Self {
            site_id: Some(site_id),
            location_id,
        }
    }

    /// Where `asset` is now.
    pub fn current_of(asset: &Asset) -> Self {
        Self {
            site_id: asset.site_id,
            location_id: asset.location_id,
        }
    }

    /// Where `asset` usually lives.
    pub fn home_of(asset: &Asset) -> Self {
        Self {
            site_id: asset.home_site_id,
            location_id: asset.home_location_id,
        }
    }

    /// Where a move went.
    pub fn to_of(mv: &AssetMove) -> Self {
        Self {
            site_id: mv.to_site_id,
            location_id: mv.to_location_id,
        }
    }

    pub fn is_nowhere(&self) -> bool {
        self.site_id.is_none() && self.location_id.is_none()
    }
}

/// A move to write. [`MoveInput::new`] fills the rest with a person's move
/// made now.
#[derive(Debug, Clone)]
pub struct MoveInput {
    pub asset_id: i32,
    pub to: Place,
    /// When the asset moved; `None` is now, by the database's clock.
    pub occurred_at: Option<DateTime<Utc>>,
    /// The place becomes the asset's usual one.
    pub sets_home: bool,
    pub reason: MoveReason,
    pub note: Option<String>,
    /// The stand-in span the move started or ended, or the original's move
    /// made with it.
    pub standin_id: Option<i32>,
    pub ticket_id: Option<i32>,
    pub record_id: Option<i32>,
    pub loan_id: Option<i32>,
    pub source: MoveSource,
    pub import_job_id: Option<Uuid>,
    pub rule_id: Option<i32>,
    /// Who entered it; `None` for a system writer.
    pub recorded_by: Option<Uuid>,
}

impl MoveInput {
    pub fn new(asset_id: i32, to: Place, reason: MoveReason) -> Self {
        Self {
            asset_id,
            to,
            occurred_at: None,
            sets_home: false,
            reason,
            note: None,
            standin_id: None,
            ticket_id: None,
            record_id: None,
            loan_id: None,
            source: MoveSource::Manual,
            import_job_id: None,
            rule_id: None,
            recorded_by: None,
        }
    }
}

/// What a move did: the asset as it stands after it, and the move written,
/// `None` when the asset was already there (and, for a move that sets the
/// usual place, already lived there).
#[derive(Debug, Clone)]
pub struct Moved {
    pub asset: Asset,
    pub written: Option<AssetMove>,
}

/// Why a move was refused.
#[derive(Debug)]
pub enum MoveError {
    AssetNotFound,
    /// The target, as the places rule answers it: not found (or not the
    /// reader's to see), or archived. A requester's move is not found.
    Place(PlaceError),
    /// A location was named without its site.
    LocationWithoutSite,
    /// Before 1900.
    TooEarly,
    /// More than a day ahead of now.
    InFuture,
    NoteTooLong,
    /// More assets than one bulk move takes, or none.
    BulkSize,
    Db(Error),
}

impl From<Error> for MoveError {
    fn from(e: Error) -> Self {
        MoveError::Db(e)
    }
}

impl From<PlaceError> for MoveError {
    fn from(e: PlaceError) -> Self {
        match e {
            PlaceError::Db(e) => MoveError::Db(e),
            e => MoveError::Place(e),
        }
    }
}

fn move_sync_payload(mv: &AssetMove) -> serde_json::Value {
    json!({
        "id": mv.id,
        "asset_id": mv.asset_id,
        "from_site_id": mv.from_site_id,
        "from_location_id": mv.from_location_id,
        "to_site_id": mv.to_site_id,
        "to_location_id": mv.to_location_id,
        "occurred_at": mv.occurred_at,
        "sets_home": mv.sets_home,
        "reason": mv.reason,
        "standin_id": mv.standin_id,
    })
}

/// Move `id` of `workspace_id`, the workspace named outright for a reader
/// row security doesn't narrow (the webhook outbox drain). `None` once it is
/// gone: an import's Remove or an admin's correction.
pub fn move_in_workspace(
    conn: &mut DbConnection,
    workspace_id: i32,
    id: i32,
) -> QueryResult<Option<AssetMove>> {
    asset_moves::table
        .filter(asset_moves::workspace_id.eq(workspace_id))
        .filter(asset_moves::id.eq(id))
        .select(AssetMove::as_select())
        .first(conn)
        .optional()
}

/// The latest move of `asset_id` at or before `at`: where the ledger has it
/// at that moment. Moves at the same moment order by id.
pub fn move_at(
    conn: &mut DbConnection,
    asset_id: i32,
    at: DateTime<Utc>,
) -> QueryResult<Option<AssetMove>> {
    asset_moves::table
        .filter(asset_moves::asset_id.eq(asset_id))
        .filter(asset_moves::occurred_at.le(at))
        .order((asset_moves::occurred_at.desc(), asset_moves::id.desc()))
        .select(AssetMove::as_select())
        .first(conn)
        .optional()
}

/// Where the ledger has `asset_id` by the end of `day` in `tz`, and whether
/// the ledger reaches back that far at all: `None` when no move of the asset
/// is that old, so the ledger can't say.
pub fn place_by_end_of(
    conn: &mut DbConnection,
    asset_id: i32,
    day: NaiveDate,
    tz: Tz,
) -> QueryResult<Option<Place>> {
    let end = match day.succ_opt() {
        Some(next) => day_start(next, tz) - Duration::microseconds(1),
        None => Utc::now(),
    };
    Ok(move_at(conn, asset_id, end)?.map(|m| Place::to_of(&m)))
}

/// Where the ledger has `asset_id` at `at`, when it reaches back that far.
pub fn place_at(
    conn: &mut DbConnection,
    asset_id: i32,
    at: DateTime<Utc>,
) -> QueryResult<Option<Place>> {
    Ok(move_at(conn, asset_id, at)?.map(|m| Place::to_of(&m)))
}

/// The database's moment, which a move made now takes: the clock the
/// lifecycle events and every `recorded_at` read, so a move made now and a
/// status change made after it can't swap order on a server whose clock
/// differs from the database's. Inside a transaction, its start.
fn db_now(conn: &mut DbConnection) -> QueryResult<DateTime<Utc>> {
    diesel::select(diesel::dsl::sql::<diesel::sql_types::Timestamptz>("now()")).get_result(conn)
}

/// Check what a move can be checked for before anything is read: the
/// target's shape, the moment and the note.
fn check_input(input: &MoveInput, now: DateTime<Utc>) -> Result<(), MoveError> {
    if input.to.location_id.is_some() && input.to.site_id.is_none() {
        return Err(MoveError::LocationWithoutSite);
    }
    if let Some(at) = input.occurred_at {
        if at < earliest() {
            return Err(MoveError::TooEarly);
        }
        if at > now + AHEAD {
            return Err(MoveError::InFuture);
        }
    }
    if input
        .note
        .as_deref()
        .is_some_and(|n| n.chars().count() > NOTE_MAX)
    {
        return Err(MoveError::NoteTooLong);
    }
    Ok(())
}

/// Move an asset, as `reader`: write the move and, when it is now the
/// latest, the place the asset is (and, when it sets it, usually lives).
/// A move to where the ledger already has the asset at that moment writes
/// nothing; so does one that sets the usual place when it is already that.
/// The target must be a live site (and location inside it) the reader sees.
pub fn move_asset(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    input: MoveInput,
) -> Result<Moved, MoveError> {
    check_input(&input, Utc::now())?;
    placing::require_placer(reader)?;
    conn.transaction(|conn| {
        let now = db_now(conn)?;
        let target = match input.to.site_id {
            Some(site_id) => Some(placing::target(
                conn,
                reader,
                site_id,
                input.to.location_id,
            )?),
            None => None,
        };
        let asset = match asset_lifecycle::lock(conn, input.asset_id) {
            Ok(a) => a,
            Err(Error::NotFound) => return Err(MoveError::AssetNotFound),
            Err(e) => return Err(e.into()),
        };
        write_move(conn, reader, asset, input, target, now)
    })
}

/// [`move_asset`] once the asset is locked and the target checked.
fn write_move(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    asset: Asset,
    input: MoveInput,
    target: Option<placing::Target>,
    now: DateTime<Utc>,
) -> Result<Moved, MoveError> {
    let occurred_at = input.occurred_at.unwrap_or(now);
    let before = move_at(conn, asset.id, occurred_at)?;
    let from = before.as_ref().map(Place::to_of).unwrap_or_default();
    let home = Place::home_of(&asset);
    if from == input.to && (!input.sets_home || home == input.to) {
        return Ok(Moved {
            asset,
            written: None,
        });
    }
    // The place it came from by its name now, else as the move that took
    // it there named it.
    let from_label = match from.site_id {
        Some(site_id) => placing::label(conn, reader, site_id, from.location_id)?
            .or_else(|| before.as_ref().and_then(|m| m.to_label.clone())),
        None => None,
    };
    let note = input
        .note
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());
    let written: AssetMove = diesel::insert_into(asset_moves::table)
        .values(&NewAssetMove {
            asset_id: asset.id,
            from_site_id: from.site_id,
            from_location_id: from.location_id,
            to_site_id: input.to.site_id,
            to_location_id: input.to.location_id,
            from_label,
            to_label: target.map(|t| t.label),
            occurred_at,
            sets_home: input.sets_home,
            reason: input.reason.as_str().to_string(),
            standin_id: input.standin_id,
            ticket_id: input.ticket_id,
            record_id: input.record_id,
            loan_id: input.loan_id,
            note,
            source: input.source.as_str().to_string(),
            import_job_id: input.import_job_id,
            rule_id: input.rule_id,
            recorded_by: input.recorded_by,
        })
        .returning(AssetMove::as_returning())
        .get_result(conn)?;
    emit::record(
        conn,
        SyncEmit {
            aggregate: SyncAggregate::AssetMove,
            aggregate_id: written.id.to_string(),
            op: SyncOp::Insert,
            event_type: "asset_move.created",
            data: move_sync_payload(&written),
            groups: groups::workspace(),
            causation_id: None,
        },
    )?;

    // The cache follows the latest move, and the usual place the latest
    // move that set it. A move at the same moment as another is the later
    // one: its id is larger.
    let later = |sets_home_only: bool| {
        let mut q = asset_moves::table
            .filter(asset_moves::asset_id.eq(asset.id))
            .filter(asset_moves::occurred_at.gt(occurred_at))
            .into_boxed();
        if sets_home_only {
            q = q.filter(asset_moves::sets_home.eq(true));
        }
        diesel::select(diesel::dsl::exists(q.select(asset_moves::id)))
    };
    let is_latest = !later(false).get_result::<bool>(conn)?;
    let sets_usual = input.sets_home && !later(true).get_result::<bool>(conn)?;
    let current = if is_latest {
        input.to
    } else {
        Place::current_of(&asset)
    };
    let usual = if sets_usual { input.to } else { home };
    let asset = if current != Place::current_of(&asset) || usual != home {
        let updated: Asset = diesel::update(assets::table.find(asset.id))
            .set((
                assets::site_id.eq(current.site_id),
                assets::location_id.eq(current.location_id),
                assets::home_site_id.eq(usual.site_id),
                assets::home_location_id.eq(usual.location_id),
            ))
            .get_result(conn)?;
        // emit::record fires inside emit_asset_event.
        assets_repo::emit_asset_event(conn, &updated, SyncOp::Update, "asset.updated")?;
        updated
    } else {
        asset
    };
    Ok(Moved {
        asset,
        written: Some(written),
    })
}

/// A bulk move's refusal: the error, and the asset it came from when it
/// came from one.
#[derive(Debug)]
pub struct BulkRefusal {
    pub asset_id: Option<i32>,
    pub error: MoveError,
}

impl BulkRefusal {
    fn of(asset_id: Option<i32>, error: impl Into<MoveError>) -> Self {
        Self {
            asset_id,
            error: error.into(),
        }
    }
}

impl From<Error> for BulkRefusal {
    fn from(e: Error) -> Self {
        Self::of(None, e)
    }
}

/// Move each of `asset_ids` to the place `template` names, in one
/// transaction: every asset moves or none does. Assets are locked in id
/// order, so two bulk moves over the same assets can't deadlock. The
/// refusal names the asset it came from.
pub fn move_assets(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    asset_ids: &[i32],
    template: &MoveInput,
) -> Result<Vec<Moved>, BulkRefusal> {
    let mut ids: Vec<i32> = asset_ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() || ids.len() > BULK_MAX {
        return Err(BulkRefusal::of(None, MoveError::BulkSize));
    }
    check_input(template, Utc::now()).map_err(|e| BulkRefusal::of(None, e))?;
    placing::require_placer(reader).map_err(|e| BulkRefusal::of(None, e))?;
    conn.transaction(|conn| {
        let now = db_now(conn)?;
        let target = match template.to.site_id {
            Some(site_id) => Some(
                placing::target(conn, reader, site_id, template.to.location_id)
                    .map_err(|e| BulkRefusal::of(None, e))?,
            ),
            None => None,
        };
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let asset = match asset_lifecycle::lock(conn, id) {
                Ok(a) => a,
                Err(Error::NotFound) => {
                    return Err(BulkRefusal::of(Some(id), MoveError::AssetNotFound))
                }
                Err(e) => return Err(BulkRefusal::of(Some(id), e)),
            };
            let input = MoveInput {
                asset_id: id,
                ..template.clone()
            };
            out.push(
                write_move(conn, reader, asset, input, target.clone(), now)
                    .map_err(|e| BulkRefusal::of(Some(id), e))?,
            );
        }
        Ok(out)
    })
}

/// Move each of `asset_ids` that is at no site yet into `location_id` of
/// `site_id`, the location made from the text it carries, which becomes its
/// usual place too (reason `from_text`). An asset already placed keeps its
/// place: the ledger, not the old text, says where it is. Answers the assets
/// moved. Locks in id order, as [`move_assets`].
pub fn place_from_text(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    location_id: i32,
    asset_ids: &[i32],
    recorded_by: Option<Uuid>,
) -> Result<Vec<i32>, MoveError> {
    let mut ids: Vec<i32> = asset_ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    placing::require_placer(reader)?;
    conn.transaction(|conn| {
        let now = db_now(conn)?;
        let target = placing::target(conn, reader, site_id, Some(location_id))?;
        let mut moved = Vec::new();
        for id in ids {
            let asset = match asset_lifecycle::lock(conn, id) {
                Ok(a) => a,
                // Deleted since the strings were read: nothing to move.
                Err(Error::NotFound) => continue,
                Err(e) => return Err(e.into()),
            };
            if asset.site_id.is_some() {
                continue;
            }
            let input = MoveInput {
                sets_home: true,
                recorded_by,
                ..MoveInput::new(
                    id,
                    Place::site(site_id, Some(location_id)),
                    MoveReason::FromText,
                )
            };
            if write_move(conn, reader, asset, input, Some(target.clone()), now)?
                .written
                .is_some()
            {
                moved.push(id);
            }
        }
        Ok(moved)
    })
}

/// A page of `asset_id`'s moves that `sight` lets name every site, newest
/// first, before move `before` when given.
pub fn moves_for_asset(
    conn: &mut DbConnection,
    sight: &SiteSight,
    asset_id: i32,
    before: Option<i32>,
    limit: i64,
) -> QueryResult<Vec<AssetMove>> {
    if *sight == SiteSight::none() {
        // A move always names a site on one side or the other.
        return Ok(Vec::new());
    }
    let mut query = asset_moves::table
        .filter(asset_moves::asset_id.eq(asset_id))
        .into_boxed();
    if let Some(before) = before {
        let anchor: Option<(DateTime<Utc>, i32)> = asset_moves::table
            .filter(asset_moves::id.eq(before))
            .filter(asset_moves::asset_id.eq(asset_id))
            .select((asset_moves::occurred_at, asset_moves::id))
            .first(conn)
            .optional()?;
        if let Some((at, id)) = anchor {
            query = query.filter(
                asset_moves::occurred_at
                    .lt(at)
                    .or(asset_moves::occurred_at.eq(at).and(asset_moves::id.lt(id))),
            );
        }
    }
    let rows: Vec<AssetMove> = query
        .order((asset_moves::occurred_at.desc(), asset_moves::id.desc()))
        .limit(limit.clamp(1, 500))
        .select(AssetMove::as_select())
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|m| move_for(sight, m))
        .collect())
}

/// Every move of `asset_ids` that `sight` lets name every site, by asset and
/// then oldest first, for the moves export.
pub fn moves_for_export(
    conn: &mut DbConnection,
    sight: &SiteSight,
    asset_ids: &[i32],
) -> QueryResult<Vec<AssetMove>> {
    if asset_ids.is_empty() || *sight == SiteSight::none() {
        return Ok(Vec::new());
    }
    let rows: Vec<AssetMove> = asset_moves::table
        .filter(asset_moves::asset_id.eq_any(asset_ids))
        .order((
            asset_moves::asset_id.asc(),
            asset_moves::occurred_at.asc(),
            asset_moves::id.asc(),
        ))
        .select(AssetMove::as_select())
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|m| move_for(sight, m))
        .collect())
}

/// Whether a move may reach a reader with `sight`: every site it names is
/// one they see.
pub fn sees_move(sight: &SiteSight, mv: &AssetMove) -> bool {
    sight.sees_all_of(&[mv.from_site_id, mv.to_site_id])
}

/// A move as a reader with `sight` is given it: `None` when it names a site
/// they can't see, and for anyone but staff (who see every site) without
/// its note, staff's words, and without the stand-in, ticket, record, loan
/// and rule it links, which are staff's or the ticket's to show.
pub fn move_for(sight: &SiteSight, mut mv: AssetMove) -> Option<AssetMove> {
    if !sees_move(sight, &mv) {
        return None;
    }
    if *sight != SiteSight::All {
        mv.note = None;
        mv.standin_id = None;
        mv.ticket_id = None;
        mv.record_id = None;
        mv.loan_id = None;
        mv.rule_id = None;
    }
    Some(mv)
}

/// An asset at a place now, as a place's brief lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Queryable)]
pub struct AssetHere {
    pub id: i32,
    pub name: String,
    pub asset_tag: Option<String>,
    pub kind: String,
    /// The status category.
    pub status: String,
    pub location_id: Option<i32>,
}

/// The assets at site `site_id` now, and inside `location_ids` when given,
/// when `sight` sees the site: how many, and the first `limit` of them by
/// location and then name. An asset somewhere else (away for repair) isn't
/// here, and a disposed asset is nowhere.
pub fn here(
    conn: &mut DbConnection,
    sight: &SiteSight,
    site_id: i32,
    location_ids: Option<&[i32]>,
    limit: i64,
) -> QueryResult<(i64, Vec<AssetHere>)> {
    if !sight.sees(site_id) {
        return Ok((0, Vec::new()));
    }
    let at = || {
        let mut query = assets::table
            .filter(assets::site_id.eq(site_id))
            .filter(assets::status.ne(crate::models::AssetStatus::Disposed.as_str()))
            .into_boxed();
        if let Some(ids) = location_ids {
            query = query.filter(assets::location_id.eq_any(ids.to_vec()));
        }
        query
    };
    let count: i64 = at().count().get_result(conn)?;
    let rows: Vec<AssetHere> = at()
        .order((
            assets::location_id.asc().nulls_first(),
            assets::name.asc(),
            assets::id.asc(),
        ))
        .limit(limit.clamp(0, 500))
        .select((
            assets::id,
            assets::name,
            assets::asset_tag,
            assets::kind,
            assets::status,
            assets::location_id,
        ))
        .load(conn)?;
    Ok((count, rows))
}

/// A place as a reader sees it: its ids and its path now.
#[derive(Debug, Clone, Serialize)]
pub struct PlaceView {
    pub site_id: i32,
    pub location_id: Option<i32>,
    pub label: String,
}

/// Where an asset is and usually lives, for `GET /api/assets/{id}/place`.
#[derive(Debug, Clone, Serialize)]
pub struct Whereabouts {
    pub asset_id: i32,
    /// Where it is; `None` when nowhere is recorded or the reader can't see
    /// the site.
    pub current: Option<PlaceView>,
    /// Where it usually lives, likewise.
    pub usual: Option<PlaceView>,
    /// It has a usual place and is somewhere else.
    pub away: bool,
    /// When it reached where it is, by the latest move.
    pub since: Option<DateTime<Utc>>,
    /// Its latest moves, newest first.
    pub moves: Vec<AssetMove>,
}

/// How many moves [`whereabouts`] lists.
pub const WHEREABOUTS_MOVES: i64 = 5;

/// [`Whereabouts`] of `asset` as `reader` sees them.
pub fn whereabouts(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    asset: &Asset,
) -> QueryResult<Whereabouts> {
    let sight = crate::repository::places::access::site_sight(conn, reader)?;
    let view = |conn: &mut DbConnection, place: Place| -> QueryResult<Option<PlaceView>> {
        let Some(site_id) = place.site_id.filter(|id| sight.sees(*id)) else {
            return Ok(None);
        };
        Ok(
            placing::label(conn, reader, site_id, place.location_id)?.map(|label| PlaceView {
                site_id,
                location_id: place.location_id,
                label,
            }),
        )
    };
    let current_place = Place::current_of(asset);
    let usual_place = Place::home_of(asset);
    let current = view(conn, current_place)?;
    let usual = view(conn, usual_place)?;
    let moves = moves_for_asset(conn, &sight, asset.id, None, WHEREABOUTS_MOVES)?;
    let since = moves
        .iter()
        .find(|m| Place::to_of(m) == current_place)
        .map(|m| m.occurred_at)
        .filter(|_| current.is_some());
    Ok(Whereabouts {
        asset_id: asset.id,
        away: current.is_some() && usual.is_some() && current_place != usual_place,
        current,
        usual,
        since,
        moves,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(to: Place) -> MoveInput {
        MoveInput::new(1, to, MoveReason::Move)
    }

    #[test]
    fn a_location_needs_its_site_and_a_moment_its_range() {
        let now = Utc::now();
        let mut bad = input(Place {
            site_id: None,
            location_id: Some(3),
        });
        assert!(matches!(
            check_input(&bad, now),
            Err(MoveError::LocationWithoutSite)
        ));
        bad.to = Place::site(1, Some(3));
        assert!(check_input(&bad, now).is_ok());
        bad.occurred_at = Some(earliest() - Duration::seconds(1));
        assert!(matches!(check_input(&bad, now), Err(MoveError::TooEarly)));
        bad.occurred_at = Some(now + AHEAD + Duration::seconds(1));
        assert!(matches!(check_input(&bad, now), Err(MoveError::InFuture)));
        bad.occurred_at = Some(now + Duration::hours(12));
        assert!(check_input(&bad, now).is_ok());
        bad.note = Some("x".repeat(NOTE_MAX + 1));
        assert!(matches!(
            check_input(&bad, now),
            Err(MoveError::NoteTooLong)
        ));
    }

    #[test]
    fn nowhere_is_no_site_and_no_location() {
        assert!(Place::NOWHERE.is_nowhere());
        assert!(!Place::site(1, None).is_nowhere());
        assert_eq!(Place::default(), Place::NOWHERE);
    }
}
