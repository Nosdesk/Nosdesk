//! A place's timeline: what happened at a site, or at a location inside one
//! and the locations inside that, newest first (location 1.2, P8).
//!
//! It pages exactly as an asset's timeline does (`repository::asset_timeline`):
//! the same [`EntryKey`], order and cursor, so one entry grid draws both.
//! Each source is read with its own query, ordered the way the timeline
//! orders it and cut at the cursor, and the sources are merged here:
//!
//! - `move`: assets arriving and leaving (`asset_moves` by its `to` and
//!   `from` side, two queries so each reads its own index), each only to a
//!   viewer who sees every site it names (`asset_places::sees_move`). A
//!   move from one spot of the place to another is one entry, `within`.
//! - `record`: asset records whose place snapshot is here (staff only).
//! - `ticket`: tickets whose place is here, through the viewer's ticket
//!   visibility and the places rule (`ticket_places::narrow_tickets`), at
//!   the ticket's creation.
//! - `marker`: when the site, and each location in it, was added.
//! - `edit`: changes to the site's and its locations' own fields, from the
//!   audit log: which fields changed and who changed them, never a value
//!   (the log itself keeps no address or pin value). Workspace admins whose
//!   credential reads the audit log, as the asset timeline's `field`, as far
//!   back as the log keeps rows.
//! - `standin`: stand-in spans here starting and ending ("Camera 2 left for
//!   repair. Loaner camera 4 standing in"), by the place the span took at
//!   its start (staff only). Appended to [`Source`] and [`Rank`], so cursors
//!   written before it read the same.
//!
//! **Who.** A timeline is staff only in 1.2, whatever the reader (a
//! requester who sees their client's site still reads no timeline of it):
//! anyone else is answered "not found". The place is resolved through the
//! viewer's [`PlaceReader`]: a place the reader can't see is
//! [`PlaceError::NotFound`]. Timelines name places, never addresses: a move
//! carries the names-only path it was written with, a ticket its link and
//! name path, an edit the names of the fields it changed.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use diesel::dsl::sql;
use diesel::prelude::*;
use diesel::sql_types::Bool;
use diesel::QueryResult;

use crate::db::DbConnection;
use crate::models::{
    AssetMove, AssetRecord, AssetStandin, Site, SiteLocation, WorkflowStateCategory,
};
use crate::repository::asset_records::workspace_timezone;
use crate::repository::asset_timeline::{
    dated_after, timed_after, window, AssetRef, EntryKey, Rank, TicketState,
};
use crate::repository::places::ticket_places::{self, PlaceFilter, PlaceLink};
use crate::repository::places::{access, locations, sites, PlaceError, PlaceReader, SiteSight};
use crate::repository::ticket_visibility::{visible_tickets_query, VisibilityContext};
use crate::repository::{asset_places, asset_standins};
use crate::schema::{
    asset_moves, asset_records, asset_standins as standins, assets, audit_log, tickets,
    workflow_states,
};

/// Where a place's timeline entry comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    Move,
    Record,
    Ticket,
    Marker,
    /// Changes to the place's own fields, from the audit log.
    Edit,
    /// Stand-in spans here starting and ending.
    Standin,
}

impl Source {
    pub const ALL: [Source; 6] = [
        Source::Move,
        Source::Record,
        Source::Ticket,
        Source::Marker,
        Source::Edit,
        Source::Standin,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Source::Move => "move",
            Source::Record => "record",
            Source::Ticket => "ticket",
            Source::Marker => "marker",
            Source::Edit => "edit",
            Source::Standin => "standin",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == raw)
    }

    /// Sources only staff see.
    pub fn staff_only(self) -> bool {
        matches!(self, Source::Record | Source::Standin)
    }

    /// Sources only a viewer who reads the audit log sees.
    pub fn audit_only(self) -> bool {
        self == Source::Edit
    }
}

/// Which place a timeline is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// A site, and everything inside it.
    Site(i32),
    /// A location, and the locations inside it.
    Location(i32),
}

/// A place resolved for a reader: the site, and the location narrowing it.
#[derive(Debug, Clone)]
pub struct ResolvedPlace {
    pub site: Site,
    /// The location and the ones it sits inside, outermost first; empty for
    /// a whole site.
    pub chain: Vec<SiteLocation>,
    /// The location and every one inside it; `None` for a whole site.
    pub location_ids: Option<Vec<i32>>,
    /// The locations the place takes in: every location of a site, or the
    /// location and those inside it. Archived ones included.
    pub locations: Vec<SiteLocation>,
}

impl ResolvedPlace {
    /// The location narrowing the place, if any.
    pub fn location(&self) -> Option<&SiteLocation> {
        self.chain.last()
    }

    /// Whether location `id` (of this place's site) is inside the place.
    pub fn holds_location(&self, id: Option<i32>) -> bool {
        match (&self.location_ids, id) {
            (None, _) => true,
            (Some(ids), Some(id)) => ids.contains(&id),
            (Some(_), None) => false,
        }
    }

    /// The ticket filter for jobs at this place.
    pub fn ticket_filter(&self) -> PlaceFilter {
        match self.location() {
            Some(location) => PlaceFilter {
                location_id: Some(location.id),
                ..PlaceFilter::default()
            },
            None => PlaceFilter {
                site_id: Some(self.site.id),
                ..PlaceFilter::default()
            },
        }
    }
}

/// The place `scope` names as `reader` sees it; not found when it doesn't.
pub fn resolve(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    scope: Scope,
) -> Result<ResolvedPlace, PlaceError> {
    match scope {
        Scope::Site(id) => {
            let site = sites::get(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
            let locations = locations::tree(conn, reader, id, true)?;
            Ok(ResolvedPlace {
                site,
                chain: Vec::new(),
                location_ids: None,
                locations,
            })
        }
        Scope::Location(id) => {
            let lineage = locations::lineage(conn, reader, id)?.ok_or(PlaceError::NotFound)?;
            let site_id = lineage
                .location()
                .map(|l| l.site_id)
                .ok_or(PlaceError::NotFound)?;
            let site = sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
            let inside: HashSet<i32> = lineage.subtree.iter().copied().collect();
            let locations = locations::tree(conn, reader, site_id, true)?
                .into_iter()
                .filter(|l| inside.contains(&l.id))
                .collect();
            Ok(ResolvedPlace {
                site,
                chain: lineage.chain,
                location_ids: Some(lineage.subtree),
                locations,
            })
        }
    }
}

/// Which way a move went for the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// It arrived.
    In,
    /// It left.
    Out,
    /// From one spot of the place to another.
    Within,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::In => "in",
            Direction::Out => "out",
            Direction::Within => "within",
        }
    }
}

/// A ticket whose place is here, as the timeline shows it.
#[derive(Debug, Clone)]
pub struct PlaceTicket {
    pub id: i32,
    pub number: i32,
    pub title: String,
    pub state: Option<TicketState>,
    pub created_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    /// Where at the place, by name.
    pub link: Option<PlaceLink>,
}

/// What an edit changed, by field. A field's values are never carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceEdit {
    /// The location edited; `None` for the site itself.
    pub location_id: Option<i32>,
    /// The fields it changed, as [`edit_changes`] names them.
    pub changes: Vec<&'static str>,
    pub actor_uuid: Option<uuid::Uuid>,
}

/// What an entry is.
#[derive(Debug, Clone)]
pub enum EntryData {
    Move {
        mv: AssetMove,
        direction: Direction,
        /// The asset; `None` once it is gone.
        asset: Option<AssetRef>,
    },
    Record {
        record: AssetRecord,
        asset: Option<AssetRef>,
    },
    Ticket(PlaceTicket),
    /// The site (`location_id` `None`) or a location in it was added.
    Marker {
        location_id: Option<i32>,
        name: String,
    },
    Edit(PlaceEdit),
    /// A stand-in span here started, or (`ended`) ended.
    Standin {
        span: AssetStandin,
        ended: bool,
        /// The original; `None` once it is gone.
        original: Option<AssetRef>,
        /// The stand-in asset; `None` for a described item, or once it is
        /// gone.
        standin: Option<AssetRef>,
    },
}

impl EntryData {
    pub fn source(&self) -> Source {
        match self {
            EntryData::Move { .. } => Source::Move,
            EntryData::Record { .. } => Source::Record,
            EntryData::Ticket(_) => Source::Ticket,
            EntryData::Marker { .. } => Source::Marker,
            EntryData::Edit(_) => Source::Edit,
            EntryData::Standin { .. } => Source::Standin,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub key: EntryKey,
    pub data: EntryData,
}

/// Who reads a place's timeline.
#[derive(Clone)]
pub struct Viewer {
    /// Which places they see: the timeline's own place, and every site a
    /// move names.
    pub places: PlaceReader,
    /// Which tickets they see.
    pub tickets: VisibilityContext,
    /// Whether they read the audit log, and so the `edit` source.
    pub edits: bool,
}

impl Viewer {
    /// Staff see records.
    pub fn staff(&self) -> bool {
        self.places.sees_everything()
    }

    fn wants(&self, filter: &TimelineFilter, source: Source) -> bool {
        filter.sources.contains(&source)
            && (self.staff() || !source.staff_only())
            && (self.edits || !source.audit_only())
    }
}

/// Which entries a timeline lists.
#[derive(Debug, Clone)]
pub struct TimelineFilter {
    pub sources: HashSet<Source>,
    /// Entries on or after this day.
    pub from: Option<NaiveDate>,
    /// Entries on or before this day.
    pub to: Option<NaiveDate>,
}

impl Default for TimelineFilter {
    fn default() -> Self {
        Self {
            sources: Source::ALL.into_iter().collect(),
            from: None,
            to: None,
        }
    }
}

/// A page of a place's timeline, and where the next one starts.
#[derive(Debug, Clone)]
pub struct Page {
    pub entries: Vec<Entry>,
    pub next: Option<EntryKey>,
}

/// A page of the timeline of `scope` as `viewer` sees it: the entries after
/// `after` (the cursor of the page before), at most `limit` of them, or
/// every one when `limit` is `None`. Not found when the viewer doesn't see
/// the place.
pub fn page(
    conn: &mut DbConnection,
    scope: Scope,
    viewer: &Viewer,
    filter: &TimelineFilter,
    after: Option<EntryKey>,
    limit: Option<i64>,
) -> Result<Page, PlaceError> {
    if !viewer.staff() {
        return Err(PlaceError::NotFound);
    }
    let place = resolve(conn, &viewer.places, scope)?;
    Ok(page_of(conn, &place, viewer, filter, after, limit, None)?)
}

/// [`page`] of a place already resolved for `viewer.places`, leaving out the
/// ticket `except` (a ticket's own brief doesn't list the ticket).
pub fn page_of(
    conn: &mut DbConnection,
    place: &ResolvedPlace,
    viewer: &Viewer,
    filter: &TimelineFilter,
    after: Option<EntryKey>,
    limit: Option<i64>,
    except: Option<i32>,
) -> QueryResult<Page> {
    let tz = workspace_timezone(conn)?;
    let sight = access::site_sight(conn, &viewer.places)?;
    let read = Read {
        place,
        filter,
        after: after.as_ref(),
        // One past the page tells whether a source has more.
        fetch: limit.map(|l| l.max(1) + 1),
        tz,
    };

    let mut entries: Vec<Entry> = Vec::new();
    let mut more = false;
    let mut add = |(found, has_more): (Vec<Entry>, bool)| {
        entries.extend(found);
        more |= has_more;
    };
    // A move always names a site, so a viewer who sees none is spared it.
    if viewer.wants(filter, Source::Move) && sight != SiteSight::none() {
        add(read.moves(conn, &sight, true)?);
        add(read.moves(conn, &sight, false)?);
    }
    if viewer.wants(filter, Source::Record) {
        add(read.records(conn)?);
    }
    if viewer.wants(filter, Source::Ticket) {
        add(read.tickets(conn, viewer, except)?);
    }
    if viewer.wants(filter, Source::Marker) {
        add(read.markers());
    }
    if viewer.wants(filter, Source::Edit) {
        add(read.edits(conn)?);
    }
    if viewer.wants(filter, Source::Standin) {
        add(read.standins(conn, &sight, false)?);
        add(read.standins(conn, &sight, true)?);
    }

    // A source's query admits the cursor's own ties; drop them here.
    if let Some(after) = after {
        entries.retain(|e| e.key < after);
    }
    entries.sort_by_key(|e| std::cmp::Reverse(e.key));
    let mut next = None;
    if let Some(limit) = limit {
        let limit = limit.max(1) as usize;
        if entries.len() > limit {
            entries.truncate(limit);
            more = true;
        }
        if more {
            next = entries.last().map(|e| e.key);
        }
    }
    attach_assets(conn, &mut entries)?;
    Ok(Page { entries, next })
}

/// One read of a place's timeline.
struct Read<'a> {
    place: &'a ResolvedPlace,
    filter: &'a TimelineFilter,
    after: Option<&'a EntryKey>,
    fetch: Option<i64>,
    tz: Tz,
}

/// A site's own fields an edit shows, as the audit log names their columns,
/// and the name each change reads as. A column left out (the geocoder's
/// bookkeeping, hashes, timestamps) changes nothing a person sees.
const SITE_FIELDS: &[(&str, &str)] = &[
    ("name", "name"),
    ("code", "code"),
    ("kind", "kind"),
    ("status", "status"),
    ("street", "address"),
    ("city", "address"),
    ("region", "address"),
    ("postal_code", "address"),
    ("country", "address"),
    ("latitude", "pin"),
    ("longitude", "pin"),
    ("time_zone", "time_zone"),
    ("notes", "notes"),
    ("residential", "residential"),
    ("external_ref", "external_ref"),
    ("archived_at", "archived"),
];

/// A location's own fields an edit shows, likewise.
const LOCATION_FIELDS: &[(&str, &str)] = &[
    ("name", "name"),
    ("kind", "kind"),
    ("parent_id", "parent"),
    ("latitude", "pin"),
    ("longitude", "pin"),
    ("notes", "notes"),
    ("archived_at", "archived"),
];

/// The audit log's name for the sites table.
const SITES_LOG: &str = "sites";
/// The audit log's name for the locations table.
const LOCATIONS_LOG: &str = "site_locations";

/// The changes an edit of `table` that changed `columns` reads as, each
/// once, in the order the fields list them. `archived` reads `restored`
/// when the row came back (`archived_after` false).
pub fn edit_changes(table: &str, columns: &[String], archived_after: bool) -> Vec<&'static str> {
    let fields = if table == SITES_LOG {
        SITE_FIELDS
    } else {
        LOCATION_FIELDS
    };
    let mut out: Vec<&'static str> = Vec::new();
    for (column, change) in fields {
        if !columns.iter().any(|c| c == column) {
            continue;
        }
        let change = if *change == "archived" && !archived_after {
            "restored"
        } else {
            change
        };
        if !out.contains(&change) {
            out.push(change);
        }
    }
    out
}

impl Read<'_> {
    fn day_of(&self, at: DateTime<Utc>) -> NaiveDate {
        at.with_timezone(&self.tz).date_naive()
    }

    /// Whether a query that returned `n` rows left some behind.
    fn more(&self, n: usize) -> bool {
        self.fetch.is_some_and(|f| n as i64 >= f)
    }

    /// Moves arriving (`arriving`) or leaving, each only when `sight` sees
    /// every site it names. A move inside the place is read once, as
    /// arriving. Whether the source has more is read before any move is
    /// held back.
    fn moves(
        &self,
        conn: &mut DbConnection,
        sight: &SiteSight,
        arriving: bool,
    ) -> QueryResult<(Vec<Entry>, bool)> {
        const AT: &str = "asset_moves.occurred_at";
        const REC: &str = "asset_moves.recorded_at";
        const ID: &str = "asset_moves.id";
        let site_id = self.place.site.id;
        let mut query = asset_moves::table
            .filter(window(AT, self.filter.from, self.filter.to, self.tz))
            .into_boxed();
        query = match (&self.place.location_ids, arriving) {
            (None, true) => query.filter(asset_moves::to_site_id.eq(site_id)),
            (None, false) => query
                .filter(asset_moves::from_site_id.eq(site_id))
                .filter(asset_moves::to_site_id.is_distinct_from(site_id)),
            (Some(ids), true) => query.filter(asset_moves::to_location_id.eq_any(ids.clone())),
            (Some(ids), false) => query
                .filter(asset_moves::from_location_id.eq_any(ids.clone()))
                .filter(
                    asset_moves::to_location_id
                        .is_null()
                        .or(asset_moves::to_location_id.ne_all(ids.clone())),
                ),
        };
        if let Some(c) = self.after {
            query = query.filter(timed_after(AT, REC, ID, Rank::Move, c, self.tz, false));
        }
        query = query.order((
            asset_moves::occurred_at.desc(),
            asset_moves::recorded_at.desc(),
            asset_moves::id.desc(),
        ));
        if let Some(fetch) = self.fetch {
            query = query.limit(fetch);
        }
        let rows: Vec<AssetMove> = query.select(AssetMove::as_select()).load(conn)?;
        let more = self.more(rows.len());
        let entries = rows
            .into_iter()
            .filter(|mv| asset_places::sees_move(sight, mv))
            .map(|mv| {
                let from_here = match &self.place.location_ids {
                    None => mv.from_site_id == Some(site_id),
                    Some(ids) => mv.from_location_id.is_some_and(|l| ids.contains(&l)),
                };
                let direction = match (arriving, from_here) {
                    (true, true) => Direction::Within,
                    (true, false) => Direction::In,
                    (false, _) => Direction::Out,
                };
                Entry {
                    key: EntryKey {
                        day: self.day_of(mv.occurred_at),
                        at: Some(mv.occurred_at),
                        recorded_at: mv.recorded_at,
                        rank: Rank::Move,
                        id: i64::from(mv.id),
                        asset_id: mv.asset_id,
                    },
                    data: EntryData::Move {
                        mv,
                        direction,
                        asset: None,
                    },
                }
            })
            .collect();
        Ok((entries, more))
    }

    /// Stand-in spans that took this place at their start: their starts, or
    /// (`ended`) their ends, each only when `sight` sees the site.
    fn standins(
        &self,
        conn: &mut DbConnection,
        sight: &SiteSight,
        ended: bool,
    ) -> QueryResult<(Vec<Entry>, bool)> {
        const STARTED: &str = "asset_standins.started_at";
        const ENDED: &str = "asset_standins.ended_at";
        const REC: &str = "asset_standins.recorded_at";
        const ID: &str = "asset_standins.id";
        let (at, rec, rank) = if ended {
            (ENDED, ENDED, Rank::StandinEnded)
        } else {
            (STARTED, REC, Rank::StandinStarted)
        };
        let mut query = standins::table
            .filter(window(at, self.filter.from, self.filter.to, self.tz))
            .into_boxed();
        query = match &self.place.location_ids {
            None => query.filter(standins::site_id.eq(self.place.site.id)),
            Some(ids) => query.filter(standins::location_id.eq_any(ids.clone())),
        };
        if ended {
            query = query.filter(standins::ended_at.is_not_null());
        }
        if let Some(c) = self.after {
            query = query.filter(timed_after(at, rec, ID, rank, c, self.tz, false));
        }
        query = if ended {
            query.order((standins::ended_at.desc(), standins::id.desc()))
        } else {
            query.order((
                standins::started_at.desc(),
                standins::recorded_at.desc(),
                standins::id.desc(),
            ))
        };
        if let Some(fetch) = self.fetch {
            query = query.limit(fetch);
        }
        let rows: Vec<AssetStandin> = query.select(AssetStandin::as_select()).load(conn)?;
        let more = self.more(rows.len());
        let entries = rows
            .into_iter()
            .filter(|span| asset_standins::sees_span(sight, span))
            .filter_map(|span| {
                let (moment, recorded_at) = if ended {
                    let end = span.ended_at?;
                    (end, end)
                } else {
                    (span.started_at, span.recorded_at)
                };
                Some(Entry {
                    key: EntryKey {
                        day: self.day_of(moment),
                        at: Some(moment),
                        recorded_at,
                        rank,
                        id: i64::from(span.id),
                        asset_id: span.original_asset_id,
                    },
                    data: EntryData::Standin {
                        span,
                        ended,
                        original: None,
                        standin: None,
                    },
                })
            })
            .collect();
        Ok((entries, more))
    }

    /// Records whose place snapshot is here.
    fn records(&self, conn: &mut DbConnection) -> QueryResult<(Vec<Entry>, bool)> {
        let mut query = asset_records::table.into_boxed();
        query = match &self.place.location_ids {
            None => query.filter(asset_records::site_id.eq(self.place.site.id)),
            Some(ids) => query.filter(asset_records::location_id.eq_any(ids.clone())),
        };
        if let Some(from) = self.filter.from {
            query = query.filter(asset_records::occurred_on.ge(from));
        }
        if let Some(to) = self.filter.to {
            query = query.filter(asset_records::occurred_on.le(to));
        }
        if let Some(c) = self.after {
            query = query.filter(dated_after(Rank::Record, c));
        }
        query = query.order((
            asset_records::occurred_on.desc(),
            asset_records::occurred_at.desc().nulls_last(),
            asset_records::recorded_at.desc(),
            asset_records::id.desc(),
        ));
        if let Some(fetch) = self.fetch {
            query = query.limit(fetch);
        }
        let rows: Vec<AssetRecord> = query.load(conn)?;
        let more = self.more(rows.len());
        let entries = rows
            .into_iter()
            .map(|record| Entry {
                key: EntryKey {
                    day: record.occurred_on,
                    at: record.occurred_at,
                    recorded_at: record.recorded_at,
                    rank: Rank::Record,
                    id: i64::from(record.id),
                    asset_id: record.asset_id,
                },
                data: EntryData::Record {
                    record,
                    asset: None,
                },
            })
            .collect();
        Ok((entries, more))
    }

    /// Tickets whose place is here that the viewer sees, at their creation.
    fn tickets(
        &self,
        conn: &mut DbConnection,
        viewer: &Viewer,
        except: Option<i32>,
    ) -> QueryResult<(Vec<Entry>, bool)> {
        const AT: &str = "tickets.created_at";
        const ID: &str = "tickets.id";
        let filter =
            ticket_places::resolve_filter(conn, &viewer.places, &self.place.ticket_filter())?;
        let mut query = ticket_places::narrow_tickets(
            visible_tickets_query(&viewer.tickets),
            &viewer.places,
            &filter,
        )
        .filter(window(AT, self.filter.from, self.filter.to, self.tz));
        if let Some(except) = except {
            query = query.filter(tickets::id.ne(except));
        }
        if let Some(c) = self.after {
            query = query.filter(timed_after(AT, AT, ID, Rank::Ticket, c, self.tz, false));
        }
        query = query.order((tickets::created_at.desc(), tickets::id.desc()));
        if let Some(fetch) = self.fetch {
            query = query.limit(fetch);
        }
        let rows: Vec<(i32, i32, String, i32, DateTime<Utc>, Option<DateTime<Utc>>)> = query
            .select((
                tickets::id,
                tickets::number,
                tickets::title,
                tickets::workflow_state_id,
                tickets::created_at,
                tickets::closed_at,
            ))
            .load(conn)?;
        let more = self.more(rows.len());
        if rows.is_empty() {
            return Ok((Vec::new(), more));
        }
        let ids: Vec<i32> = rows.iter().map(|r| r.0).collect();
        let links = ticket_places::links(conn, &viewer.places, &ids)?;
        let state_ids: Vec<i32> = rows.iter().map(|r| r.3).collect();
        let states = ticket_states(conn, &state_ids)?;
        let entries = rows
            .into_iter()
            .map(
                |(id, number, title, state_id, created_at, closed_at)| Entry {
                    key: EntryKey {
                        day: self.day_of(created_at),
                        at: Some(created_at),
                        recorded_at: created_at,
                        rank: Rank::Ticket,
                        id: i64::from(id),
                        asset_id: 0,
                    },
                    data: EntryData::Ticket(PlaceTicket {
                        id,
                        number,
                        title,
                        state: states.get(&state_id).cloned(),
                        created_at,
                        closed_at,
                        link: links.get(&id).cloned(),
                    }),
                },
            )
            .collect();
        Ok((entries, more))
    }

    /// When the site (for a whole site) and each location in the place was
    /// added, as they fall in the window and after the cursor.
    fn markers(&self) -> (Vec<Entry>, bool) {
        let mut entries = Vec::new();
        let site = &self.place.site;
        if self.place.location_ids.is_none() {
            entries.push(Entry {
                key: EntryKey {
                    day: self.day_of(site.created_at),
                    at: Some(site.created_at),
                    recorded_at: site.created_at,
                    rank: Rank::Marker,
                    id: 0,
                    asset_id: 0,
                },
                data: EntryData::Marker {
                    location_id: None,
                    name: site.name.clone(),
                },
            });
        }
        for location in &self.place.locations {
            entries.push(Entry {
                key: EntryKey {
                    day: self.day_of(location.created_at),
                    at: Some(location.created_at),
                    recorded_at: location.created_at,
                    rank: Rank::Marker,
                    id: i64::from(location.id),
                    asset_id: 0,
                },
                data: EntryData::Marker {
                    location_id: Some(location.id),
                    name: location.name.clone(),
                },
            });
        }
        entries.retain(|e| {
            self.filter.from.is_none_or(|from| e.key.day >= from)
                && self.filter.to.is_none_or(|to| e.key.day <= to)
                && self.after.is_none_or(|c| e.key < *c)
        });
        (entries, false)
    }

    /// Updates of the site's and its locations' own fields (a whole site),
    /// or of the location's and those inside it, from `audit_log`, as far
    /// back as it keeps rows. A write that changed no field a person sees
    /// (the geocoder recording that it tried, a hash) is left out by the
    /// query, so a page never fills with bookkeeping. Each row reads through
    /// the `(table_name, pk_text, occurred_at)` index.
    fn edits(&self, conn: &mut DbConnection) -> QueryResult<(Vec<Entry>, bool)> {
        const AT: &str = "audit_log.occurred_at";
        const ID: &str = "audit_log.id";
        let shown = |fields: &[(&str, &str)]| {
            fields
                .iter()
                .map(|(column, _)| format!("'{column}'"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        // The column names are this module's constants, never input.
        let site_changed = format!(
            "audit_log.changed_cols && ARRAY[{}]::text[]",
            shown(SITE_FIELDS)
        );
        let location_changed = format!(
            "audit_log.changed_cols && ARRAY[{}]::text[]",
            shown(LOCATION_FIELDS)
        );
        let location_pks: Vec<String> = self
            .place
            .locations
            .iter()
            .map(|l| l.id.to_string())
            .collect();
        let site_rows = audit_log::table_name
            .eq(SITES_LOG)
            .and(audit_log::pk_text.eq(self.place.site.id.to_string()))
            .and(sql::<Bool>(&site_changed));
        let location_rows = audit_log::table_name
            .eq(LOCATIONS_LOG)
            .and(audit_log::pk_text.eq_any(location_pks))
            .and(sql::<Bool>(&location_changed));
        let mut query = audit_log::table
            .filter(audit_log::op.eq("U"))
            .filter(audit_log::occurred_at.ge(crate::repository::audit_log::horizon()))
            .filter(window(AT, self.filter.from, self.filter.to, self.tz))
            .into_boxed();
        query = if self.place.location_ids.is_none() {
            query.filter(site_rows.or(location_rows))
        } else {
            query.filter(location_rows)
        };
        if let Some(c) = self.after {
            query = query.filter(timed_after(AT, AT, ID, Rank::Field, c, self.tz, false));
        }
        query = query.order((audit_log::occurred_at.desc(), audit_log::id.desc()));
        if let Some(fetch) = self.fetch {
            query = query.limit(fetch);
        }
        let rows: Vec<crate::models::AuditLogRow> = query.load(conn)?;
        // Before any row is dropped below: the page's length says whether
        // the source has more.
        let more = self.more(rows.len());
        let entries = rows
            .into_iter()
            .filter_map(|row| {
                let columns: Vec<String> = row
                    .changed_cols
                    .clone()
                    .unwrap_or_default()
                    .into_iter()
                    .flatten()
                    .collect();
                let archived_after = row
                    .after_jsonb
                    .as_ref()
                    .and_then(|a| a.get("archived_at"))
                    .is_some_and(|v| !v.is_null());
                let changes = edit_changes(&row.table_name, &columns, archived_after);
                if changes.is_empty() {
                    return None;
                }
                let location_id = if row.table_name == SITES_LOG {
                    None
                } else {
                    Some(row.pk_text.parse::<i32>().ok()?)
                };
                Some(Entry {
                    key: EntryKey {
                        day: self.day_of(row.occurred_at),
                        at: Some(row.occurred_at),
                        recorded_at: row.occurred_at,
                        rank: Rank::Field,
                        id: row.id,
                        asset_id: 0,
                    },
                    data: EntryData::Edit(PlaceEdit {
                        location_id,
                        changes,
                        actor_uuid: row.actor_uuid,
                    }),
                })
            })
            .collect();
        Ok((entries, more))
    }
}

/// Workflow states by id, as a ticket entry shows its state.
pub(crate) fn ticket_states(
    conn: &mut DbConnection,
    ids: &[i32],
) -> QueryResult<HashMap<i32, TicketState>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(workflow_states::table
        .filter(workflow_states::id.eq_any(ids))
        .select((
            workflow_states::id,
            workflow_states::name,
            workflow_states::category,
        ))
        .load::<(i32, String, WorkflowStateCategory)>(conn)?
        .into_iter()
        .map(|(id, name, category)| (id, TicketState { id, name, category }))
        .collect())
}

/// Name the asset each move and record entry is about, and both assets of
/// each stand-in entry, with one read.
fn attach_assets(conn: &mut DbConnection, entries: &mut [Entry]) -> QueryResult<()> {
    let ids: Vec<i32> = entries
        .iter()
        .flat_map(|e| match &e.data {
            EntryData::Move { mv, .. } => vec![mv.asset_id],
            EntryData::Record { record, .. } => vec![record.asset_id],
            EntryData::Standin { span, .. } => {
                [Some(span.original_asset_id), span.standin_asset_id]
                    .into_iter()
                    .flatten()
                    .collect()
            }
            _ => Vec::new(),
        })
        .collect();
    if ids.is_empty() {
        return Ok(());
    }
    let named: HashMap<i32, AssetRef> = assets::table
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
        .collect();
    for entry in entries.iter_mut() {
        match &mut entry.data {
            EntryData::Move { mv, asset, .. } => *asset = named.get(&mv.asset_id).cloned(),
            EntryData::Record { record, asset } => *asset = named.get(&record.asset_id).cloned(),
            EntryData::Standin {
                span,
                original,
                standin,
                ..
            } => {
                *original = named.get(&span.original_asset_id).cloned();
                *standin = span.standin_asset_id.and_then(|id| named.get(&id).cloned());
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_read_back_and_only_admins_read_edits() {
        for s in Source::ALL {
            assert_eq!(Source::parse(s.as_str()), Some(s));
        }
        assert_eq!(Source::parse("standin"), Some(Source::Standin));
        assert_eq!(Source::ALL.last(), Some(&Source::Standin), "appended");
        assert!(Source::Edit.audit_only() && !Source::Edit.staff_only());
        assert!(Source::Record.staff_only() && Source::Standin.staff_only());
    }

    #[test]
    fn an_edit_names_its_fields_never_their_values() {
        let cols = |c: &[&str]| c.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            edit_changes(
                SITES_LOG,
                &cols(&["street", "city", "address_hash", "updated_at", "latitude"]),
                false
            ),
            vec!["address", "pin"]
        );
        assert_eq!(
            edit_changes(SITES_LOG, &cols(&["geocoded_at", "geocoded_hash"]), false),
            Vec::<&str>::new(),
            "the geocoder's bookkeeping is no edit"
        );
        assert_eq!(
            edit_changes(SITES_LOG, &cols(&["archived_at"]), true),
            vec!["archived"]
        );
        assert_eq!(
            edit_changes(SITES_LOG, &cols(&["archived_at"]), false),
            vec!["restored"]
        );
        assert_eq!(
            edit_changes(
                LOCATIONS_LOG,
                &cols(&["parent_id", "sort_order", "name"]),
                false
            ),
            vec!["name", "parent"]
        );
    }
}
