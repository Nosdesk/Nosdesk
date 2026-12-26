//! Stand-ins (location 1.2, P9, #736): an asset, or an item described in a
//! line ("Rental from Videocraft, serial 88214"), standing in for another
//! asset while it is away, at the original's place, from a start to an end.
//!
//! `asset_standins` holds one span per stand-in. This module is its only
//! writer, and it writes each part of a start or an end through the writer
//! that already owns it, in one transaction:
//!
//! - **Place.** The stand-in always goes to the original's place
//!   ([`asset_places::move_asset`], reason `standin_start`), because that is
//!   where it physically is (decision A12). From the original's status
//!   change, that is where the original is as it leaves; started on its own,
//!   where it lives (its usual place), as R9's carry-over reads it, so a
//!   stand-in started once the original is already in the workshop still
//!   goes to the studio.
//! - **Status.** Ticked by default: a stand-in in stock moves into service
//!   ([`asset_lifecycle::transition`]), and the span records what it was, so
//!   ending puts it back.
//! - **Holder and groups.** Unticked by default: copied from the original
//!   ([`assets::update_device`], [`asset_groups::add_groups_to_asset`]).
//!   Ending leaves them as they are.
//! - **A loan** to the original's holder. Unticked by default: an ordinary
//!   [`asset_loans::issue`], linked to the span; ending returns it.
//!
//! Ending offers the original back to its usual place, the stand-in back to
//! its usual place (else to where its start move took it from), and its
//! status back. A stand-in that becomes the original's replacement (R9)
//! ends as `became_replacement` ([`end_for_replacement`]) and keeps its
//! place, status, holder and loan: it is staying.
//!
//! Records never move a status or a place, and moves never move a status.
//! The span's moves name it (`asset_moves.standin_id`), and so do the
//! stand-in's status changes (`metadata.standin_id`).
//!
//! **Who.** Starting and ending are staff's, through a [`PlaceReader`] that
//! checks the place as every move does. Reads that leave the server keep
//! back a span naming a site the reader can't see ([`SiteSight`]); in 1.2.0
//! every read of a span is staff only.

use std::collections::{BTreeSet, HashMap};

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::result::{DatabaseErrorKind, Error};
use diesel::QueryResult;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{
    Asset, AssetMove, AssetStandin, AssetStatus, AssetUpdate, MoveReason, MoveSource,
    NewAssetStandin, StandinEndReason, SyncAggregate, SyncOp,
};
use crate::repository::asset_lifecycle::{self, TransitionError, TransitionInput};
use crate::repository::asset_loans::{self, IssueLoan, LoanError};
use crate::repository::asset_places::{self, MoveError, MoveInput, Place};
use crate::repository::asset_timeline::AssetRef;
use crate::repository::places::{placing, PlaceReader, SiteSight};
use crate::repository::{asset_groups, assets as assets_repo};
use crate::schema::{asset_moves, asset_standins, assets};
use crate::sync::emit::{self, SyncEmit};
use crate::sync::groups;

/// The longest described item, or stand-in name, in characters.
pub const LABEL_MAX: usize = 255;
/// The longest note, in characters.
pub const NOTES_MAX: usize = 10_000;
/// The most spans one list read returns.
pub const LIST_MAX: i64 = 500;

/// What stands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// One of the workspace's assets.
    Asset(i32),
    /// Something that isn't an asset here, in a line.
    Described(String),
}

/// A stand-in to start. [`StartInput::new`] sets the defaults of decision
/// A12: the place always, the status ticked, holder, groups and a loan
/// unticked.
#[derive(Debug, Clone)]
pub struct StartInput {
    pub original_asset_id: i32,
    pub item: Item,
    /// When it started; `None` is now, by the database's clock.
    pub started_at: Option<DateTime<Utc>>,
    /// Move a stand-in asset in stock into service.
    pub set_status: bool,
    /// Copy the original's holder and groups to the stand-in asset.
    pub copy_assignment: bool,
    /// Lend the stand-in asset to the original's holder.
    pub lend_to_holder: bool,
    pub ticket_id: Option<i32>,
    pub record_id: Option<i32>,
    pub notes: Option<String>,
    pub source: MoveSource,
    pub started_by: Option<Uuid>,
}

impl StartInput {
    pub fn new(original_asset_id: i32, item: Item) -> Self {
        Self {
            original_asset_id,
            item,
            started_at: None,
            set_status: true,
            copy_assignment: false,
            lend_to_holder: false,
            ticket_id: None,
            record_id: None,
            notes: None,
            source: MoveSource::Manual,
            started_by: None,
        }
    }
}

/// How to end a span. [`EndInput::new`] ticks every part, as the dialog
/// does.
#[derive(Debug, Clone)]
pub struct EndInput {
    /// When it ended; `None` is now, by the database's clock.
    pub ended_at: Option<DateTime<Utc>>,
    /// `returned` or `cancelled`; `became_replacement` is R9's alone.
    pub reason: StandinEndReason,
    /// The original back to its usual place.
    pub return_original: bool,
    /// The stand-in asset back to its usual place, else to where its start
    /// move took it from.
    pub return_standin: bool,
    /// The stand-in asset's status back to what it was before the start.
    pub restore_status: bool,
    pub source: MoveSource,
    pub ended_by: Option<Uuid>,
}

impl EndInput {
    pub fn new(reason: StandinEndReason) -> Self {
        Self {
            ended_at: None,
            reason,
            return_original: true,
            return_standin: true,
            restore_status: true,
            source: MoveSource::Manual,
            ended_by: None,
        }
    }
}

/// The part of a start that copied the original's assignment.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AssignmentCopied {
    /// `holder` when the stand-in took the original's holder.
    pub copied: Vec<&'static str>,
    /// `holder` when a synced stand-in couldn't take it here.
    pub skipped: Vec<&'static str>,
    pub groups_added: Vec<i32>,
}

/// What a start did.
#[derive(Debug, Clone)]
pub struct Started {
    pub standin: AssetStandin,
    /// The stand-in's move to the place; `None` for a described item, when
    /// the original has no place, or when the stand-in was already there.
    pub moved: Option<AssetMove>,
    /// The stand-in moved into service.
    pub status_changed: bool,
    pub assignment: Option<AssignmentCopied>,
}

/// What an end did.
#[derive(Debug, Clone)]
pub struct Ended {
    pub standin: AssetStandin,
    /// The original's move back to its usual place.
    pub original_returned: Option<AssetMove>,
    /// The stand-in's move back.
    pub standin_returned: Option<AssetMove>,
    /// The stand-in's status went back to what it was.
    pub status_restored: bool,
    /// The linked loan, returned.
    pub loan_returned: Option<i32>,
}

/// Why a start or an end was refused.
#[derive(Debug)]
pub enum StandinError {
    /// The original asset doesn't exist.
    OriginalNotFound,
    /// The stand-in asset doesn't exist.
    StandinAssetNotFound,
    /// No such span.
    NotFound,
    /// A transition asked to end its asset's stand-in, and none is live.
    NoneLive,
    /// An asset can't stand in for itself.
    SameAsset,
    /// The stand-in asset is disposed or lost.
    StandinUnavailable {
        status: String,
    },
    /// The original already has a live stand-in.
    OriginalHasStandin,
    /// The stand-in asset is already standing in elsewhere.
    StandinBusy,
    /// The described item, or the stand-in's name, is empty or too long.
    LabelInvalid,
    NotesTooLong,
    /// Before 1900.
    TooEarly,
    /// More than a day ahead of now.
    InFuture,
    /// An end before the span's start.
    EndBeforeStart,
    AlreadyEnded,
    /// A loan to the original's holder, when it has none.
    NoHolder,
    /// A loan or a copied assignment for a described item.
    NotAnAsset,
    /// An end reason only R9 writes.
    ReasonNotAllowed,
    /// The loan to the original's holder was refused.
    Loan(LoanError),
    /// The stand-in's status change was refused.
    Status(Box<TransitionError>),
    /// A move the span makes was refused.
    Move(MoveError),
    Db(Error),
}

impl From<Error> for StandinError {
    fn from(e: Error) -> Self {
        StandinError::Db(e)
    }
}

impl From<MoveError> for StandinError {
    fn from(e: MoveError) -> Self {
        match e {
            MoveError::Db(e) => StandinError::Db(e),
            e => StandinError::Move(e),
        }
    }
}

impl From<TransitionError> for StandinError {
    fn from(e: TransitionError) -> Self {
        match e {
            TransitionError::Db(e) => StandinError::Db(e),
            e => StandinError::Status(Box::new(e)),
        }
    }
}

impl From<LoanError> for StandinError {
    fn from(e: LoanError) -> Self {
        match e {
            LoanError::Db(e) => StandinError::Db(e),
            e => StandinError::Loan(e),
        }
    }
}

/// The span as its sync record carries it: ids, the place's ids, the dates
/// and why it ended. No free text: the stand-in's name or the described
/// item's line and the notes stay over REST, since purge can't reach a sync
/// row.
pub fn sync_payload(s: &AssetStandin) -> serde_json::Value {
    json!({
        "id": s.id,
        "original_asset_id": s.original_asset_id,
        "standin_asset_id": s.standin_asset_id,
        "site_id": s.site_id,
        "location_id": s.location_id,
        "started_at": s.started_at,
        "ended_at": s.ended_at,
        "end_reason": s.end_reason,
        "ticket_id": s.ticket_id,
    })
}

/// The sync record of a span's start or end.
fn span_emit(s: &AssetStandin, op: SyncOp, event_type: &'static str) -> SyncEmit<'static> {
    SyncEmit {
        aggregate: SyncAggregate::AssetStandin,
        aggregate_id: s.id.to_string(),
        op,
        event_type,
        data: sync_payload(s),
        groups: groups::workspace(),
        causation_id: None,
    }
}

/// The database's moment, which a span started or ended now takes, as
/// moves and lifecycle events do. Inside a transaction, its start.
fn db_now(conn: &mut DbConnection) -> QueryResult<DateTime<Utc>> {
    diesel::select(diesel::dsl::sql::<diesel::sql_types::Timestamptz>("now()")).get_result(conn)
}

/// A moment a span may name: from 1900, at most a day ahead of `now`.
fn check_moment(at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> Result<(), StandinError> {
    if let Some(at) = at {
        if at < asset_places::earliest() {
            return Err(StandinError::TooEarly);
        }
        if at > now + asset_places::AHEAD {
            return Err(StandinError::InFuture);
        }
    }
    Ok(())
}

/// A described item's line, trimmed, or the refusal.
pub fn described_label(raw: &str) -> Result<String, StandinError> {
    let label = raw.trim();
    if label.is_empty() || label.chars().count() > LABEL_MAX {
        return Err(StandinError::LabelInvalid);
    }
    Ok(label.to_string())
}

/// An asset's name as a span's label: trimmed, and cut to [`LABEL_MAX`].
fn asset_label(asset: &Asset) -> Result<String, StandinError> {
    let name: String = asset.name.trim().chars().take(LABEL_MAX).collect();
    if name.trim().is_empty() {
        return Err(StandinError::LabelInvalid);
    }
    Ok(name)
}

fn notes_of(notes: Option<String>) -> Result<Option<String>, StandinError> {
    let notes = notes
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());
    if notes
        .as_deref()
        .is_some_and(|n| n.chars().count() > NOTES_MAX)
    {
        return Err(StandinError::NotesTooLong);
    }
    Ok(notes)
}

/// Where a stand-in started on its own goes: where the original lives (its
/// usual place), else where it is, as R9's replacement reads it. Started on
/// its own, the original may already be in the workshop.
pub fn place_of_original(original: &Asset) -> Place {
    match Place::home_of(original) {
        home if !home.is_nowhere() => home,
        _ => Place::current_of(original),
    }
}

/// Where a stand-in started by the original's status change goes: where the
/// original is as it leaves (read before it moves), else where it lives. A
/// camera that fails on a shoot in another studio is stood in for there.
pub fn place_leaving(original: &Asset) -> Place {
    match Place::current_of(original) {
        here if !here.is_nowhere() => here,
        _ => Place::home_of(original),
    }
}

/// The span, by id.
pub fn get(conn: &mut DbConnection, id: i32) -> QueryResult<Option<AssetStandin>> {
    asset_standins::table
        .find(id)
        .select(AssetStandin::as_select())
        .first(conn)
        .optional()
}

/// Span `id` of `workspace_id`, the workspace named outright for a reader
/// row security doesn't narrow (the webhook outbox drain).
pub fn get_in_workspace(
    conn: &mut DbConnection,
    workspace_id: i32,
    id: i32,
) -> QueryResult<Option<AssetStandin>> {
    asset_standins::table
        .filter(asset_standins::workspace_id.eq(workspace_id))
        .filter(asset_standins::id.eq(id))
        .select(AssetStandin::as_select())
        .first(conn)
        .optional()
}

/// The live span standing in for `asset_id`, if any.
pub fn live_for_original(
    conn: &mut DbConnection,
    asset_id: i32,
) -> QueryResult<Option<AssetStandin>> {
    asset_standins::table
        .filter(asset_standins::original_asset_id.eq(asset_id))
        .filter(asset_standins::ended_at.is_null())
        .select(AssetStandin::as_select())
        .first(conn)
        .optional()
}

/// The live span `asset_id` is standing in on, if any.
pub fn live_for_standin(
    conn: &mut DbConnection,
    asset_id: i32,
) -> QueryResult<Option<AssetStandin>> {
    asset_standins::table
        .filter(asset_standins::standin_asset_id.eq(asset_id))
        .filter(asset_standins::ended_at.is_null())
        .select(AssetStandin::as_select())
        .first(conn)
        .optional()
}

/// The span locked `FOR NO KEY UPDATE` until the transaction ends, so two
/// ends of one span run one after the other.
fn lock_span(conn: &mut DbConnection, id: i32) -> QueryResult<Option<AssetStandin>> {
    asset_standins::table
        .find(id)
        .for_no_key_update()
        .select(AssetStandin::as_select())
        .first(conn)
        .optional()
}

/// The live-span unique indexes, the backstop behind the checks a start
/// makes under its locks.
fn live_conflict(e: Error) -> StandinError {
    if let Error::DatabaseError(DatabaseErrorKind::UniqueViolation, info) = &e {
        match info.constraint_name().unwrap_or_default() {
            "asset_standins_live_original_key" => return StandinError::OriginalHasStandin,
            "asset_standins_live_standin_key" => return StandinError::StandinBusy,
            _ => {}
        }
    }
    StandinError::Db(e)
}

/// Start a stand-in, as `reader`: write the span and run each part it asks
/// for, through the writers that own them. The original, then the stand-in
/// asset, is locked as a transition locks an asset, so a status change, a
/// loan or a move of either waits.
pub fn start(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    input: StartInput,
) -> Result<Started, StandinError> {
    check_moment(input.started_at, Utc::now())?;
    check_start(reader, &input)?;
    conn.transaction(|conn| {
        let original = match asset_lifecycle::lock(conn, input.original_asset_id) {
            Ok(a) => a,
            Err(Error::NotFound) => return Err(StandinError::OriginalNotFound),
            Err(e) => return Err(e.into()),
        };
        let started_at = match input.started_at {
            Some(at) => at,
            None => db_now(conn)?,
        };
        let place = place_of_original(&original);
        start_locked(conn, reader, &original, place, input, started_at)
    })
}

/// What a start can be checked for before anything is read.
fn check_start(reader: &PlaceReader, input: &StartInput) -> Result<(), StandinError> {
    placing::require_placer(reader).map_err(MoveError::from)?;
    notes_of(input.notes.clone())?;
    if let Item::Described(line) = &input.item {
        described_label(line)?;
        if input.copy_assignment || input.lend_to_holder {
            return Err(StandinError::NotAnAsset);
        }
    }
    if input.item == Item::Asset(input.original_asset_id) {
        return Err(StandinError::SameAsset);
    }
    Ok(())
}

/// [`start`] once the original is locked, at `place`: a transition starting
/// a stand-in holds the lock already, and starts at its own moment and the
/// place the asset is leaving ([`place_leaving`]).
pub(crate) fn start_locked(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    original: &Asset,
    place: Place,
    input: StartInput,
    started_at: DateTime<Utc>,
) -> Result<Started, StandinError> {
    check_start(reader, &input)?;
    let notes = notes_of(input.notes.clone())?;
    if live_for_original(conn, original.id)?.is_some() {
        return Err(StandinError::OriginalHasStandin);
    }
    let standin = match &input.item {
        Item::Asset(id) => {
            let asset = match asset_lifecycle::lock(conn, *id) {
                Ok(a) => a,
                Err(Error::NotFound) => return Err(StandinError::StandinAssetNotFound),
                Err(e) => return Err(e.into()),
            };
            if matches!(
                AssetStatus::from_str_opt(&asset.status),
                Some(AssetStatus::Disposed | AssetStatus::Lost)
            ) {
                return Err(StandinError::StandinUnavailable {
                    status: asset.status.clone(),
                });
            }
            if live_for_standin(conn, asset.id)?.is_some() {
                return Err(StandinError::StandinBusy);
            }
            Some(asset)
        }
        Item::Described(_) => None,
    };
    let label = match (&input.item, &standin) {
        (Item::Described(line), _) => described_label(line)?,
        (Item::Asset(_), Some(asset)) => asset_label(asset)?,
        (Item::Asset(_), None) => return Err(StandinError::StandinAssetNotFound),
    };
    let place_label = match place.site_id {
        Some(site_id) => placing::label(conn, reader, site_id, place.location_id)?,
        None => None,
    };

    // A loan to the original's holder takes the stand-in from its own
    // status, and its return puts that back; the status part then has
    // nothing to do.
    let mut loan_id = None;
    let mut status_before = None;
    if let Some(asset) = &standin {
        if input.lend_to_holder {
            let holder = original.primary_user_uuid.ok_or(StandinError::NoHolder)?;
            let loan = asset_loans::issue(
                conn,
                IssueLoan {
                    asset_id: asset.id,
                    borrower_user_uuid: holder,
                    loaned_at: None,
                    due_back: None,
                    ticket_id: input.ticket_id,
                    notes: None,
                    actor_uuid: input.started_by,
                },
            )?;
            loan_id = Some(loan.id);
        } else if input.set_status && asset.status == AssetStatus::InStock.as_str() {
            status_before = Some((asset.status.clone(), asset.status_id));
        }
    }

    let span: AssetStandin = diesel::insert_into(asset_standins::table)
        .values(&NewAssetStandin {
            original_asset_id: original.id,
            standin_asset_id: standin.as_ref().map(|a| a.id),
            standin_label: label,
            site_id: place.site_id,
            location_id: place.location_id,
            place_label,
            started_at,
            standin_status_before: status_before.as_ref().map(|(s, _)| s.clone()),
            standin_status_id_before: status_before.as_ref().and_then(|(_, id)| *id),
            record_id: input.record_id,
            ticket_id: input.ticket_id,
            loan_id,
            notes,
            source: input.source.as_str().to_string(),
            started_by: input.started_by,
        })
        .returning(AssetStandin::as_returning())
        .get_result(conn)
        .map_err(live_conflict)?;
    emit::record(
        conn,
        span_emit(&span, SyncOp::Insert, "asset_standin.started"),
    )?;

    let mut status_changed = false;
    let mut assignment = None;
    let mut moved = None;
    if let Some(asset) = &standin {
        if status_before.is_some() {
            asset_lifecycle::transition(
                conn,
                TransitionInput {
                    asset_id: asset.id,
                    to_status: AssetStatus::InService.as_str().to_string(),
                    to_status_id: None,
                    reason: None,
                    ticket_id: span.ticket_id,
                    metadata: json!({ "standin_id": span.id }),
                    actor_uuid: input.started_by,
                    disposal: None,
                    record: None,
                    complete_record: None,
                    places: None,
                },
            )?;
            status_changed = true;
        }
        if input.copy_assignment {
            assignment = Some(copy_assignment(conn, original, asset, input.started_by)?);
        }
        if !place.is_nowhere() {
            moved = asset_places::move_asset(
                conn,
                reader,
                MoveInput {
                    occurred_at: Some(started_at),
                    standin_id: Some(span.id),
                    ticket_id: span.ticket_id,
                    record_id: span.record_id,
                    loan_id: span.loan_id,
                    source: input.source,
                    recorded_by: input.started_by,
                    ..MoveInput::new(asset.id, place, MoveReason::StandinStart)
                },
            )?
            .written;
        }
    }
    Ok(Started {
        standin: span,
        moved,
        status_changed,
        assignment,
    })
}

/// Copy the original's holder and groups to the stand-in: a field the
/// original leaves empty clears nothing, and a group the stand-in is in
/// stays. A synced stand-in's holder is the sync's, as R9 finds it.
fn copy_assignment(
    conn: &mut DbConnection,
    original: &Asset,
    standin: &Asset,
    actor: Option<Uuid>,
) -> QueryResult<AssignmentCopied> {
    let mut out = AssignmentCopied::default();
    if let Some(holder) = original.primary_user_uuid {
        if standin.external_sync_source.is_some() {
            out.skipped.push("holder");
        } else if standin.primary_user_uuid != Some(holder) {
            assets_repo::update_device(
                conn,
                standin.id,
                AssetUpdate {
                    primary_user_uuid: Some(Some(holder)),
                    ..Default::default()
                },
            )?;
            out.copied.push("holder");
        }
    }
    let theirs: BTreeSet<i32> = asset_groups::groups_for_asset(conn, original.id)?
        .into_iter()
        .map(|g| g.id)
        .collect();
    let ours: BTreeSet<i32> = asset_groups::groups_for_asset(conn, standin.id)?
        .into_iter()
        .map(|g| g.id)
        .collect();
    let missing: Vec<i32> = theirs.difference(&ours).copied().collect();
    if !missing.is_empty() {
        out.groups_added = asset_groups::add_groups_to_asset(conn, standin.id, &missing, actor)?;
    }
    Ok(out)
}

/// End span `id`, as `reader`, running each part `input` asks for. The
/// original, then the stand-in asset, is locked before the span, as a start
/// and a transition lock them.
pub fn end(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    input: EndInput,
) -> Result<Ended, StandinError> {
    if input.reason == StandinEndReason::BecameReplacement {
        return Err(StandinError::ReasonNotAllowed);
    }
    check_moment(input.ended_at, Utc::now())?;
    placing::require_placer(reader).map_err(MoveError::from)?;
    conn.transaction(|conn| {
        let Some(span) = get(conn, id)? else {
            return Err(StandinError::NotFound);
        };
        match asset_lifecycle::lock(conn, span.original_asset_id) {
            Ok(_) => {}
            Err(Error::NotFound) => return Err(StandinError::NotFound),
            Err(e) => return Err(e.into()),
        }
        let ended_at = match input.ended_at {
            Some(at) => at,
            None => db_now(conn)?,
        };
        end_locked(conn, reader, id, input, ended_at)
    })
}

/// [`end`] once the original is locked: a transition ending its asset's
/// stand-in holds the lock already, and ends it at its own moment.
pub(crate) fn end_locked(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
    input: EndInput,
    ended_at: DateTime<Utc>,
) -> Result<Ended, StandinError> {
    if let Some(standin_id) = get(conn, id)?.and_then(|s| s.standin_asset_id) {
        match asset_lifecycle::lock(conn, standin_id) {
            Ok(_) | Err(Error::NotFound) => {}
            Err(e) => return Err(e.into()),
        }
    }
    let span = lock_span(conn, id)?.ok_or(StandinError::NotFound)?;
    if !span.is_live() {
        return Err(StandinError::AlreadyEnded);
    }
    if ended_at < span.started_at {
        return Err(StandinError::EndBeforeStart);
    }
    let span = write_end(conn, &span, input.reason, ended_at, input.ended_by)?;

    // The loan first: its return puts back the status it took.
    let mut loan_returned = None;
    if let (Some(loan_id), Some(standin_id)) = (span.loan_id, span.standin_asset_id) {
        let open = asset_loans::active_for_asset(conn, standin_id)?.filter(|l| l.id == loan_id);
        if open.is_some() {
            asset_loans::return_loan(conn, standin_id, loan_id, ended_at, input.ended_by, None)?;
            loan_returned = Some(loan_id);
        }
    }
    let status_restored = if input.restore_status {
        restore_status(conn, &span, input.ended_by)?
    } else {
        false
    };
    let standin_returned = match span.standin_asset_id {
        Some(standin_id) if input.return_standin => {
            let back = standin_return_place(conn, &span, standin_id)?;
            match back {
                Some(place) => {
                    asset_places::move_asset(
                        conn,
                        reader,
                        MoveInput {
                            occurred_at: Some(ended_at),
                            standin_id: Some(span.id),
                            ticket_id: span.ticket_id,
                            source: input.source,
                            recorded_by: input.ended_by,
                            ..MoveInput::new(standin_id, place, MoveReason::StandinEnd)
                        },
                    )?
                    .written
                }
                None => None,
            }
        }
        _ => None,
    };
    let original_returned = if input.return_original {
        return_to_usual(
            conn,
            reader,
            span.original_asset_id,
            ended_at,
            Some(span.id),
            span.ticket_id,
            input.source,
            input.ended_by,
        )?
    } else {
        None
    };
    Ok(Ended {
        standin: span,
        original_returned,
        standin_returned,
        status_restored,
        loan_returned,
    })
}

/// Stamp the end on `span` and send `asset_standin.ended`.
fn write_end(
    conn: &mut DbConnection,
    span: &AssetStandin,
    reason: StandinEndReason,
    ended_at: DateTime<Utc>,
    ended_by: Option<Uuid>,
) -> QueryResult<AssetStandin> {
    let ended: AssetStandin = diesel::update(asset_standins::table.find(span.id))
        .set((
            asset_standins::ended_at.eq(Some(ended_at)),
            asset_standins::end_reason.eq(Some(reason.as_str())),
            asset_standins::ended_by.eq(ended_by),
        ))
        .returning(AssetStandin::as_returning())
        .get_result(conn)?;
    emit::record(
        conn,
        span_emit(&ended, SyncOp::Update, "asset_standin.ended"),
    )?;
    Ok(ended)
}

/// Put the stand-in's status back to what the start moved it from, when
/// it is still in the service the start put it in. A stand-in moved on
/// since (to repair, say) keeps where it went, and so does one the status
/// rules won't move back. Whether it moved.
fn restore_status(
    conn: &mut DbConnection,
    span: &AssetStandin,
    actor: Option<Uuid>,
) -> Result<bool, StandinError> {
    let (Some(standin_id), Some(before)) = (span.standin_asset_id, &span.standin_status_before)
    else {
        return Ok(false);
    };
    if AssetStatus::from_str_opt(before).is_none() {
        return Ok(false);
    }
    let current = match assets_repo::get_device_by_id(conn, standin_id) {
        Ok(a) => a,
        Err(Error::NotFound) => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    if current.status != AssetStatus::InService.as_str() {
        return Ok(false);
    }
    match asset_lifecycle::transition(
        conn,
        TransitionInput {
            asset_id: standin_id,
            to_status: before.clone(),
            to_status_id: span.standin_status_id_before,
            reason: None,
            ticket_id: span.ticket_id,
            metadata: json!({ "standin_id": span.id }),
            actor_uuid: actor,
            disposal: None,
            record: None,
            complete_record: None,
            places: None,
        },
    ) {
        Ok(_) => Ok(true),
        Err(TransitionError::Db(e)) => Err(e.into()),
        // Refused by the status rules (an archived named status, say):
        // the stand-in keeps its status, as a loan's return does.
        Err(_) => Ok(false),
    }
}

/// Where the stand-in goes back to: its usual place, else where its start
/// move took it from. `None` when neither is known.
fn standin_return_place(
    conn: &mut DbConnection,
    span: &AssetStandin,
    standin_id: i32,
) -> QueryResult<Option<Place>> {
    let asset = match assets_repo::get_device_by_id(conn, standin_id) {
        Ok(a) => a,
        Err(Error::NotFound) => return Ok(None),
        Err(e) => return Err(e),
    };
    let home = Place::home_of(&asset);
    if !home.is_nowhere() {
        return Ok(Some(home));
    }
    let start_move: Option<AssetMove> = asset_moves::table
        .filter(asset_moves::standin_id.eq(span.id))
        .filter(asset_moves::asset_id.eq(standin_id))
        .filter(asset_moves::reason.eq(MoveReason::StandinStart.as_str()))
        .order(asset_moves::id.asc())
        .select(AssetMove::as_select())
        .first(conn)
        .optional()?;
    Ok(start_move
        .map(|m| Place {
            site_id: m.from_site_id,
            location_id: m.from_location_id,
        })
        .filter(|p| !p.is_nowhere()))
}

/// Move `asset_id` back to its usual place at `at`, naming the span it
/// ended. Nothing when it has no usual place or is already there.
#[allow(clippy::too_many_arguments)]
pub(crate) fn return_to_usual(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    asset_id: i32,
    at: DateTime<Utc>,
    standin_id: Option<i32>,
    ticket_id: Option<i32>,
    source: MoveSource,
    recorded_by: Option<Uuid>,
) -> Result<Option<AssetMove>, StandinError> {
    let asset = match assets_repo::get_device_by_id(conn, asset_id) {
        Ok(a) => a,
        Err(Error::NotFound) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let home = Place::home_of(&asset);
    if home.is_nowhere() {
        return Ok(None);
    }
    Ok(asset_places::move_asset(
        conn,
        reader,
        MoveInput {
            occurred_at: Some(at),
            standin_id,
            ticket_id,
            source,
            recorded_by,
            ..MoveInput::new(asset_id, home, MoveReason::Move)
        },
    )?
    .written)
}

/// End the live span in which `replacement_id` stands in for `original_id`,
/// because it has become the original's replacement (R9): the stand-in is
/// staying, so nothing moves back, no status is put back and a linked loan
/// stays as it is. The span ended, or `None` when no such span is live (a
/// retry, or a replacement that wasn't the stand-in). The caller holds the
/// original's lock.
pub fn end_for_replacement(
    conn: &mut DbConnection,
    original_id: i32,
    replacement_id: i32,
    ended_by: Option<Uuid>,
) -> QueryResult<Option<AssetStandin>> {
    let Some(live) = live_for_original(conn, original_id)? else {
        return Ok(None);
    };
    if live.standin_asset_id != Some(replacement_id) {
        return Ok(None);
    }
    let Some(span) = lock_span(conn, live.id)?.filter(AssetStandin::is_live) else {
        return Ok(None);
    };
    let now = db_now(conn)?.max(span.started_at);
    Ok(Some(write_end(
        conn,
        &span,
        StandinEndReason::BecameReplacement,
        now,
        ended_by,
    )?))
}

/// Whether a reader with `sight` may see `span`: every site it names is one
/// they see. A span at no place reaches whoever sees spans.
pub fn sees_span(sight: &SiteSight, span: &AssetStandin) -> bool {
    sight.sees_all_of(&[span.site_id])
}

/// Which spans a list reads.
#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    /// Live (`Some(true)`) or ended (`Some(false)`) only.
    pub active: Option<bool>,
    /// At this site.
    pub site_id: Option<i32>,
    /// With this asset on either side.
    pub asset_id: Option<i32>,
}

/// Spans `sight` may see, newest first: the swap history.
pub fn list(
    conn: &mut DbConnection,
    sight: &SiteSight,
    filter: &ListFilter,
    limit: i64,
) -> QueryResult<Vec<AssetStandin>> {
    let mut query = asset_standins::table.into_boxed();
    match filter.active {
        Some(true) => query = query.filter(asset_standins::ended_at.is_null()),
        Some(false) => query = query.filter(asset_standins::ended_at.is_not_null()),
        None => {}
    }
    if let Some(site_id) = filter.site_id {
        query = query.filter(asset_standins::site_id.eq(site_id));
    }
    if let Some(asset_id) = filter.asset_id {
        query = query.filter(
            asset_standins::original_asset_id
                .eq(asset_id)
                .or(asset_standins::standin_asset_id.eq(asset_id)),
        );
    }
    let rows: Vec<AssetStandin> = query
        .order((asset_standins::started_at.desc(), asset_standins::id.desc()))
        .limit(limit.clamp(1, LIST_MAX))
        .select(AssetStandin::as_select())
        .load(conn)?;
    Ok(rows.into_iter().filter(|s| sees_span(sight, s)).collect())
}

/// Every span with one of `asset_ids` on either side that `sight` may see,
/// by original and then oldest first, for the stand-ins export.
pub fn for_export(
    conn: &mut DbConnection,
    sight: &SiteSight,
    asset_ids: &[i32],
) -> QueryResult<Vec<AssetStandin>> {
    if asset_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<AssetStandin> = asset_standins::table
        .filter(
            asset_standins::original_asset_id
                .eq_any(asset_ids)
                .or(asset_standins::standin_asset_id.eq_any(asset_ids)),
        )
        .order((
            asset_standins::original_asset_id.asc(),
            asset_standins::started_at.asc(),
            asset_standins::id.asc(),
        ))
        .select(AssetStandin::as_select())
        .load(conn)?;
    Ok(rows.into_iter().filter(|s| sees_span(sight, s)).collect())
}

/// The live spans at site `site_id`, inside `location_ids` when given, when
/// `sight` sees the site: how many, and the newest `limit` of them.
pub fn here(
    conn: &mut DbConnection,
    sight: &SiteSight,
    site_id: i32,
    location_ids: Option<&[i32]>,
    limit: i64,
) -> QueryResult<(i64, Vec<AssetStandin>)> {
    if !sight.sees(site_id) {
        return Ok((0, Vec::new()));
    }
    let at = || {
        let mut query = asset_standins::table
            .filter(asset_standins::site_id.eq(site_id))
            .filter(asset_standins::ended_at.is_null())
            .into_boxed();
        if let Some(ids) = location_ids {
            query = query.filter(asset_standins::location_id.eq_any(ids.to_vec()));
        }
        query
    };
    let count: i64 = at().count().get_result(conn)?;
    let rows: Vec<AssetStandin> = at()
        .order((asset_standins::started_at.desc(), asset_standins::id.desc()))
        .limit(limit.clamp(0, LIST_MAX))
        .select(AssetStandin::as_select())
        .load(conn)?;
    Ok((count, rows))
}

/// The live spans as the bootstrap carries them, for a reader who receives
/// stand-ins (staff in 1.2): the payload of their live records.
pub fn snapshot_rows(
    conn: &mut DbConnection,
    reader: &PlaceReader,
) -> QueryResult<Vec<serde_json::Value>> {
    if !reader.sees_everything() {
        return Ok(Vec::new());
    }
    let rows: Vec<AssetStandin> = asset_standins::table
        .filter(asset_standins::ended_at.is_null())
        .order(asset_standins::id.asc())
        .select(AssetStandin::as_select())
        .load(conn)?;
    Ok(rows.iter().map(sync_payload).collect())
}

/// Whether `reader` sees any stand-in, live or ended: the `has_standins`
/// capability flag, which shows the Stand-ins chip on timelines.
pub fn has_standins(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<bool> {
    if !reader.sees_everything() {
        return Ok(false);
    }
    diesel::select(diesel::dsl::exists(
        asset_standins::table.select(asset_standins::id),
    ))
    .get_result(conn)
}

/// The assets `spans` name on either side, by id, as a timeline names them.
pub fn named_assets(
    conn: &mut DbConnection,
    spans: &[AssetStandin],
) -> QueryResult<HashMap<i32, AssetRef>> {
    let ids: Vec<i32> = spans
        .iter()
        .flat_map(|s| [Some(s.original_asset_id), s.standin_asset_id])
        .flatten()
        .collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(assets::table
        .filter(assets::id.eq_any(&ids))
        .select((assets::id, assets::name, assets::asset_tag))
        .load::<(i32, String, Option<String>)>(conn)?
        .into_iter()
        .map(|(id, name, asset_tag)| {
            (
                id,
                AssetRef {
                    id,
                    name,
                    asset_tag,
                },
            )
        })
        .collect())
}

/// Whole days from the start to the end, or to `now` while live.
pub fn days(span: &AssetStandin, now: DateTime<Utc>) -> i64 {
    (span.ended_at.unwrap_or(now) - span.started_at)
        .num_days()
        .max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_described_item_needs_a_line_of_at_most_255_characters() {
        assert!(matches!(
            described_label("   "),
            Err(StandinError::LabelInvalid)
        ));
        assert!(matches!(
            described_label(&"x".repeat(LABEL_MAX + 1)),
            Err(StandinError::LabelInvalid)
        ));
        assert_eq!(
            described_label("  Rental from Videocraft ").unwrap(),
            "Rental from Videocraft"
        );
    }

    #[test]
    fn a_moment_falls_between_1900_and_a_day_ahead() {
        let now = Utc::now();
        assert!(check_moment(None, now).is_ok());
        assert!(matches!(
            check_moment(
                Some(asset_places::earliest() - chrono::Duration::seconds(1)),
                now
            ),
            Err(StandinError::TooEarly)
        ));
        assert!(matches!(
            check_moment(
                Some(now + asset_places::AHEAD + chrono::Duration::seconds(1)),
                now
            ),
            Err(StandinError::InFuture)
        ));
    }
}
