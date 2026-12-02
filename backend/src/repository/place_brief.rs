//! A place brief: what someone on their way to a place needs, in one read
//! (location 1.2, P8). One shape for a site, a location inside one, and a
//! ticket's place, read by the Places pane, the phone and the MCP and voice
//! tools alike (`02-experience.md` 8.4):
//!
//! - **identity**: the name path, the site and location, the client (P14),
//!   and for a ticket the job itself;
//! - **where**: the address as one line and in parts, the pin, and how close
//!   the pin is as a word (exact, street, town), with whether it was set by
//!   hand;
//! - **getting in**: the notes of the site and of each location on the way
//!   in, staff only on every surface;
//! - **here now**: counts, then up to five assets (by location), open
//!   tickets and stand-ins (P9);
//! - **before**: the last visit, how many jobs there have been, and the
//!   place's last five timeline entries;
//! - **hand-off**: Apple and Google Maps links and the app's routes, for a
//!   client to send rather than speak;
//! - **gaps**: what is missing, as keys the client words.
//!
//! No part says how far away a place is or how long it takes to get there:
//! Nosdesk doesn't route (decision E15).
//!
//! **Who.** A brief is staff only. The place is resolved through the
//! viewer's [`PlaceReader`] (a requester's is "not found"), tickets through
//! their ticket visibility, and the timeline entries through
//! `place_timeline`. A ticket's place on an unnamed address (someone's home,
//! or a typed address) reads its copy, never a person's address book.

use std::collections::HashMap;

use chrono::{DateTime, NaiveTime, Utc};
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::QueryResult;
use serde::Serialize;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{SiteLocation, TicketPlace, MANUAL_PIN_SOURCE};
use crate::repository::asset_timeline::TicketState;
use crate::repository::place_timeline::{self, ResolvedPlace, Scope, TimelineFilter, Viewer};
use crate::repository::places::placing::PATH_SEPARATOR;
use crate::repository::places::ticket_places::{self, PlaceFilter, ResolvedPlaceFilter};
use crate::repository::places::{access, PlaceError};
use crate::repository::ticket_visibility::visible_tickets_query;
use crate::repository::{asset_places, asset_standins};
use crate::schema::{tickets, users};
use crate::utils::ticket_link;

/// How many of each thing "here now" lists.
pub const HERE_MAX: i64 = 5;
/// How many timeline entries "before" carries.
pub const RECENT_MAX: i64 = 5;

/// What a brief is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum Subject {
    Site(i32),
    Location(i32),
    Ticket(i32),
}

/// A place brief. `before.recent` is filled by the route, which words the
/// timeline entries as the timeline route does.
#[derive(Debug, Clone, Serialize)]
pub struct PlaceBrief {
    pub subject: Subject,
    pub identity: Identity,
    #[serde(rename = "where")]
    pub place: Where,
    pub getting_in: GettingIn,
    pub here_now: HereNow,
    pub before: Before,
    pub hand_off: HandOff,
    pub gaps: Vec<Gap>,
}

/// What the place is, and the job it was asked through.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Identity {
    /// The name path ("Head office › Level 2 › Studio B"): for a ticket, as
    /// chosen. `None` for an unnamed address.
    pub label: Option<String>,
    pub site: Option<SiteRef>,
    pub location: Option<LocationRef>,
    /// Whose place it is (P14); `None` until clients exist.
    pub client: Option<ClientRef>,
    /// The job, for a ticket's brief.
    pub ticket: Option<BriefTicket>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SiteRef {
    pub id: i32,
    pub name: String,
    pub code: Option<String>,
    pub kind: Option<String>,
    pub status: String,
    pub residential: bool,
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct LocationRef {
    pub id: i32,
    pub name: String,
    pub kind: Option<String>,
    pub archived: bool,
}

/// A client, by name (P14).
#[derive(Debug, Clone, Serialize)]
pub struct ClientRef {
    pub id: i32,
    pub name: String,
}

/// Someone, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersonRef {
    pub uuid: Uuid,
    pub name: Option<String>,
}

/// A ticket's workflow state, by name and category.
#[derive(Debug, Clone, Serialize)]
pub struct StateRef {
    pub id: i32,
    pub name: String,
    pub category: crate::models::WorkflowStateCategory,
}

impl From<&TicketState> for StateRef {
    fn from(s: &TicketState) -> Self {
        Self {
            id: s.id,
            name: s.name.clone(),
            category: s.category,
        }
    }
}

/// The job a ticket's brief is asked through. Everything but the id is
/// `None` for a credential that can't read tickets.
#[derive(Debug, Clone, Serialize)]
pub struct BriefTicket {
    pub id: i32,
    pub number: Option<i32>,
    pub title: Option<String>,
    pub state: Option<StateRef>,
    pub closed: Option<bool>,
    pub requester: Option<PersonRef>,
    pub assignee: Option<PersonRef>,
    pub start_date: Option<DateTime<Utc>>,
    pub start_time: Option<NaiveTime>,
    pub due_date: Option<DateTime<Utc>>,
    pub due_time: Option<NaiveTime>,
}

/// How close a pin is, in a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Precision {
    /// Set by hand, or a confirmed match to the house.
    Exact,
    /// Matched to the street, or to a house not confirmed in its suburb.
    Street,
    /// Matched to the town or suburb.
    Town,
    /// A pin whose precision isn't known.
    Approximate,
}

/// The word for a pin's precision: `None` with no pin. A pin set by hand is
/// exact; anything but a confirmed house match is approximate.
pub fn precision_of(
    latitude: Option<f64>,
    source: Option<&str>,
    precision: Option<&str>,
    confirmed: Option<bool>,
) -> Option<Precision> {
    latitude?;
    if source == Some(MANUAL_PIN_SOURCE) {
        return Some(Precision::Exact);
    }
    Some(match precision {
        Some("house") if confirmed == Some(true) => Precision::Exact,
        Some("house") | Some("street") => Precision::Street,
        Some("locality") => Precision::Town,
        _ => Precision::Approximate,
    })
}

/// Where the place is.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Where {
    /// The address as one line; `None` with no fixed address.
    pub address: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    /// How close the pin is; `None` with no pin.
    pub precision: Option<Precision>,
    /// The pin was set by hand.
    pub pin_by_hand: bool,
    /// The pin is anything but exact, which is said, not left to a map.
    pub approximate: bool,
    /// IANA; `None` means the workspace's.
    pub time_zone: Option<String>,
    /// Someone's home.
    pub residential: bool,
}

/// Which place a note belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotePlace {
    Site,
    Location,
}

/// A place's note about getting in.
#[derive(Debug, Clone, Serialize)]
pub struct BriefNote {
    pub place: NotePlace,
    pub id: i32,
    pub name: String,
    pub text: String,
}

/// How to get in: the site's notes, then each location's on the way in.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GettingIn {
    pub notes: Vec<BriefNote>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct HereCounts {
    pub assets: i64,
    pub open_tickets: i64,
    /// Live stand-ins (P9).
    pub standins: i64,
}

/// An asset here now. Everything but the id is `None` for a credential that
/// can't read assets.
#[derive(Debug, Clone, Serialize)]
pub struct BriefAsset {
    pub id: i32,
    pub name: Option<String>,
    pub asset_tag: Option<String>,
    /// The status category.
    pub status: Option<String>,
    pub location_id: Option<i32>,
    /// Where inside the site, by name ("Level 1 › Studio B").
    pub location: Option<String>,
}

/// An open ticket here. Everything but the id and where it is is `None` for
/// a credential that can't read tickets.
#[derive(Debug, Clone, Serialize)]
pub struct BriefTicketRow {
    pub id: i32,
    pub number: Option<i32>,
    pub title: Option<String>,
    pub state: Option<StateRef>,
    pub assignee: Option<PersonRef>,
    pub created_at: Option<DateTime<Utc>>,
    pub location_id: Option<i32>,
}

/// A live stand-in here: "Loaner camera 4 for Camera 2 · Studio B · since 3
/// Mar". Names are `None` for a credential that can't read assets, except a
/// described item's line, which names no asset.
#[derive(Debug, Clone, Serialize)]
pub struct BriefStandin {
    pub id: i32,
    pub original_asset_id: i32,
    /// The original's name and tag.
    pub original: Option<String>,
    pub original_asset_tag: Option<String>,
    pub standin_asset_id: Option<i32>,
    /// The stand-in's name, or the described item's line.
    pub label: Option<String>,
    /// A described item, not an asset here.
    pub described: bool,
    pub location_id: Option<i32>,
    /// Where inside the site, by name ("Level 1 › Studio B").
    pub location: Option<String>,
    pub since: DateTime<Utc>,
    pub ticket_id: Option<i32>,
}

/// What is here now.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HereNow {
    pub counts: HereCounts,
    pub assets: Vec<BriefAsset>,
    /// Newest first. On a ticket's brief, the others.
    pub open_tickets: Vec<BriefTicketRow>,
    pub standins: Vec<BriefStandin>,
}

/// The last job done here. Everything but the id is `None` for a credential
/// that can't read tickets.
#[derive(Debug, Clone, Serialize)]
pub struct Visit {
    pub id: i32,
    pub number: Option<i32>,
    pub title: Option<String>,
    pub state: Option<StateRef>,
    pub closed_at: Option<DateTime<Utc>>,
    /// What fixed it, as the ticket's resolution says.
    pub outcome: Option<String>,
}

/// What happened here before.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Before {
    /// The job here closed last; on a ticket's brief, another one.
    pub last_visit: Option<Visit>,
    /// Every job here, open or closed; on a ticket's brief, the others.
    pub jobs: i64,
    /// The place's last timeline entries, as the timeline route gives them.
    pub recent: Vec<serde_json::Value>,
}

/// Links to send, never to read aloud.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HandOff {
    pub apple_maps: Option<String>,
    pub google_maps: Option<String>,
    /// The place's page in the app, a route from the app's root.
    pub place_page: Option<String>,
    /// The job's page, for a ticket's brief.
    pub ticket_page: Option<String>,
}

/// What a brief is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Gap {
    /// The job has no place.
    NoPlace,
    /// The place has no address (a van, a site with no fixed address).
    NoAddress,
    /// The place has an address and no pin.
    NoPin,
    /// No address pack covers the place's country, so it can't be placed.
    NoPack,
    /// The site, or the location, is archived.
    Archived,
    /// The job's site has a new address since its copy was made.
    SiteMoved,
}

impl PlaceBrief {
    /// Add `gap` once.
    pub fn add_gap(&mut self, gap: Gap) {
        if !self.gaps.contains(&gap) {
            self.gaps.push(gap);
        }
    }

    /// Keep what a credential narrowed to some scopes may read: tickets by
    /// id alone without `tickets` (and no one's name), assets by id alone
    /// without `assets`. Counts stay.
    pub fn keep_only(&mut self, tickets: bool, assets: bool) {
        if !tickets {
            if let Some(t) = &mut self.identity.ticket {
                *t = BriefTicket::bare(t.id);
            }
            for row in &mut self.here_now.open_tickets {
                *row = BriefTicketRow {
                    location_id: row.location_id,
                    ..BriefTicketRow::bare(row.id)
                };
            }
            if let Some(v) = &mut self.before.last_visit {
                *v = Visit::bare(v.id);
            }
        }
        if !assets {
            for standin in &mut self.here_now.standins {
                standin.original = None;
                standin.original_asset_tag = None;
                if !standin.described {
                    standin.label = None;
                }
            }
            for asset in &mut self.here_now.assets {
                *asset = BriefAsset {
                    id: asset.id,
                    name: None,
                    asset_tag: None,
                    status: None,
                    location_id: asset.location_id,
                    location: asset.location.clone(),
                };
            }
        }
    }
}

impl BriefTicket {
    fn bare(id: i32) -> Self {
        Self {
            id,
            number: None,
            title: None,
            state: None,
            closed: None,
            requester: None,
            assignee: None,
            start_date: None,
            start_time: None,
            due_date: None,
            due_time: None,
        }
    }
}

impl BriefTicketRow {
    fn bare(id: i32) -> Self {
        Self {
            id,
            number: None,
            title: None,
            state: None,
            assignee: None,
            created_at: None,
            location_id: None,
        }
    }
}

impl Visit {
    fn bare(id: i32) -> Self {
        Self {
            id,
            number: None,
            title: None,
            state: None,
            closed_at: None,
            outcome: None,
        }
    }
}

/// A brief as read, with the timeline entries its route words into
/// `before.recent`.
#[derive(Debug, Clone)]
pub struct Built {
    pub brief: PlaceBrief,
    pub recent: Vec<place_timeline::Entry>,
}

// ---- Hand-off ---------------------------------------------------------------

/// `text` as `encodeURIComponent` writes it, so a link built here reads the
/// same as one the app builds (`packages/core` `openInMapsUrl`).
fn uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Apple and Google Maps links for a place, as the app's Open in Maps builds
/// them: an exact pin goes as coordinates; an approximate one, or none, as
/// the address text, so the maps app does its own lookup instead of
/// inheriting a coarse pin. With neither, no links.
pub fn maps_links(
    pin: Option<(f64, f64)>,
    text: Option<&str>,
    exact: bool,
) -> (Option<String>, Option<String>) {
    let text = text.map(str::trim).filter(|t| !t.is_empty());
    match (pin, text) {
        (Some((lat, lon)), _) if exact || text.is_none() => {
            let ll = format!("{lat:.6},{lon:.6}");
            let apple = match text {
                Some(t) => format!("https://maps.apple.com/?ll={ll}&q={}", uri_component(t)),
                None => format!("https://maps.apple.com/?ll={ll}"),
            };
            (
                Some(apple),
                Some(format!(
                    "https://www.google.com/maps/search/?api=1&query={ll}"
                )),
            )
        }
        (_, Some(t)) => {
            let q = uri_component(t);
            (
                Some(format!("https://maps.apple.com/?q={q}")),
                Some(format!(
                    "https://www.google.com/maps/search/?api=1&query={q}"
                )),
            )
        }
        _ => (None, None),
    }
}

/// The app's route to a site's page, narrowed to a location when given.
/// The Places page (P11) owns the route; it is built here alone.
pub fn place_route(site_id: i32, location_id: Option<i32>) -> String {
    match location_id {
        Some(location) => format!("/places/{site_id}/{location}"),
        None => format!("/places/{site_id}"),
    }
}

// ---- Reads ------------------------------------------------------------------

/// The names of `people` who are people of the connection's workspace.
fn names(conn: &mut DbConnection, people: &[Uuid]) -> QueryResult<HashMap<Uuid, String>> {
    if people.is_empty() {
        return Ok(HashMap::new());
    }
    let pinned: Option<i32> =
        diesel::select(crate::repository::pinned_workspace().nullable()).get_result(conn)?;
    let Some(workspace) = pinned else {
        return Ok(HashMap::new());
    };
    let known: Vec<Uuid> = crate::repository::directory::people_among(conn, workspace, people)?
        .into_iter()
        .collect();
    Ok(users::table
        .filter(users::uuid.eq_any(&known))
        .select((users::uuid, users::name))
        .load::<(Uuid, String)>(conn)?
        .into_iter()
        .collect())
}

fn person(names: &HashMap<Uuid, String>, uuid: Option<Uuid>) -> Option<PersonRef> {
    uuid.map(|uuid| PersonRef {
        uuid,
        name: names.get(&uuid).cloned(),
    })
}

/// The tickets placed at `filter` that `viewer` sees, but `except`.
fn jobs<'a>(
    viewer: &Viewer,
    filter: &ResolvedPlaceFilter,
    except: Option<i32>,
) -> tickets::BoxedQuery<'a, Pg> {
    let mut query = ticket_places::narrow_tickets(
        visible_tickets_query(&viewer.tickets),
        &viewer.places,
        filter,
    );
    if let Some(except) = except {
        query = query.filter(tickets::id.ne(except));
    }
    query
}

/// The path of each location of `locations` below its site, by id.
fn location_paths(locations: &[&SiteLocation]) -> HashMap<i32, String> {
    let by_id: HashMap<i32, &SiteLocation> = locations.iter().map(|l| (l.id, *l)).collect();
    locations
        .iter()
        .map(|l| {
            let mut names = vec![l.name.as_str()];
            let mut at = l.parent_id;
            // Eight levels at most; the bound only guards a broken tree.
            while let Some(parent) = at.and_then(|p| by_id.get(&p)).filter(|_| names.len() < 8) {
                names.push(parent.name.as_str());
                at = parent.parent_id;
            }
            names.reverse();
            (l.id, names.join(PATH_SEPARATOR))
        })
        .collect()
}

/// What is here now at `place`, and what happened before, through
/// `filter` (the jobs here), leaving out ticket `except`.
fn here_and_before(
    conn: &mut DbConnection,
    place: Option<&ResolvedPlace>,
    filter: Option<&ResolvedPlaceFilter>,
    viewer: &Viewer,
    except: Option<i32>,
) -> QueryResult<(HereNow, Before)> {
    let mut here = HereNow::default();
    let mut before = Before::default();
    if let Some(place) = place {
        let sight = access::site_sight(conn, &viewer.places)?;
        let (count, assets) = asset_places::here(
            conn,
            &sight,
            place.site.id,
            place.location_ids.as_deref(),
            HERE_MAX,
        )?;
        let known: Vec<&SiteLocation> = place.chain.iter().chain(&place.locations).collect();
        let paths = location_paths(&known);
        let (standins, spans) = asset_standins::here(
            conn,
            &sight,
            place.site.id,
            place.location_ids.as_deref(),
            HERE_MAX,
        )?;
        let named = asset_standins::named_assets(conn, &spans)?;
        here.counts.standins = standins;
        here.standins = spans
            .into_iter()
            .map(|s| {
                let original = named.get(&s.original_asset_id);
                BriefStandin {
                    id: s.id,
                    original_asset_id: s.original_asset_id,
                    original: original.map(|a| a.name.clone()),
                    original_asset_tag: original.and_then(|a| a.asset_tag.clone()),
                    standin_asset_id: s.standin_asset_id,
                    described: s.is_described(),
                    label: Some(s.standin_label),
                    location: s.location_id.and_then(|l| paths.get(&l).cloned()),
                    location_id: s.location_id,
                    since: s.started_at,
                    ticket_id: s.ticket_id,
                }
            })
            .collect();
        here.counts.assets = count;
        here.assets = assets
            .into_iter()
            .map(|a| BriefAsset {
                id: a.id,
                name: Some(a.name),
                asset_tag: a.asset_tag,
                status: Some(a.status),
                location: a.location_id.and_then(|l| paths.get(&l).cloned()),
                location_id: a.location_id,
            })
            .collect();
    }
    let Some(filter) = filter else {
        return Ok((here, before));
    };

    let open = || jobs(viewer, filter, except).filter(tickets::closed_at.is_null());
    here.counts.open_tickets = open().count().get_result(conn)?;
    let rows: Vec<(i32, i32, String, i32, Option<Uuid>, DateTime<Utc>)> = open()
        .order((tickets::created_at.desc(), tickets::id.desc()))
        .limit(HERE_MAX)
        .select((
            tickets::id,
            tickets::number,
            tickets::title,
            tickets::workflow_state_id,
            tickets::assignee_uuid,
            tickets::created_at,
        ))
        .load(conn)?;
    before.jobs = jobs(viewer, filter, except).count().get_result(conn)?;
    let last: Option<(i32, i32, String, i32, Option<DateTime<Utc>>, Option<String>)> =
        jobs(viewer, filter, except)
            .filter(tickets::closed_at.is_not_null())
            .order((tickets::closed_at.desc(), tickets::id.desc()))
            .select((
                tickets::id,
                tickets::number,
                tickets::title,
                tickets::workflow_state_id,
                tickets::closed_at,
                tickets::resolution_notes,
            ))
            .first(conn)
            .optional()?;

    let ids: Vec<i32> = rows.iter().map(|r| r.0).collect();
    let links = ticket_places::links(conn, &viewer.places, &ids)?;
    let state_ids: Vec<i32> = rows
        .iter()
        .map(|r| r.3)
        .chain(last.as_ref().map(|l| l.3))
        .collect();
    let states = place_timeline::ticket_states(conn, &state_ids)?;
    let assignees: Vec<Uuid> = rows.iter().filter_map(|r| r.4).collect();
    let names = names(conn, &assignees)?;
    here.open_tickets = rows
        .into_iter()
        .map(
            |(id, number, title, state_id, assignee, created_at)| BriefTicketRow {
                id,
                number: Some(number),
                title: Some(title),
                state: states.get(&state_id).map(StateRef::from),
                assignee: person(&names, assignee),
                created_at: Some(created_at),
                location_id: links.get(&id).and_then(|l| l.location_id),
            },
        )
        .collect();
    before.last_visit = last.map(|(id, number, title, state_id, closed_at, outcome)| Visit {
        id,
        number: Some(number),
        title: Some(title),
        state: states.get(&state_id).map(StateRef::from),
        closed_at,
        outcome: outcome.filter(|o| !o.trim().is_empty()),
    });
    Ok((here, before))
}

/// Where a site, or a location inside one, is: the site's address, and the
/// location's own pin when it has one, else the site's, as a ticket's copy
/// takes it (decision E13).
fn where_of(place: &ResolvedPlace) -> Where {
    let site = &place.site;
    let own = place.location().and_then(|l| l.latitude.zip(l.longitude));
    let (latitude, longitude, precision) = match own {
        Some((lat, lon)) => (Some(lat), Some(lon), Some(Precision::Exact)),
        None => (
            site.latitude,
            site.longitude,
            precision_of(
                site.latitude,
                site.geocode_source.as_deref(),
                site.geocode_precision.as_deref(),
                site.geocode_place_confirmed,
            ),
        ),
    };
    Where {
        address: site.address_line(),
        street: site.street.clone(),
        city: site.city.clone(),
        region: site.region.clone(),
        postal_code: site.postal_code.clone(),
        country: site.country.clone(),
        latitude,
        longitude,
        precision,
        pin_by_hand: own.is_some() || site.geocode_source.as_deref() == Some(MANUAL_PIN_SOURCE),
        approximate: precision.is_some_and(|p| p != Precision::Exact),
        time_zone: site.time_zone.clone(),
        residential: site.residential,
    }
}

/// Where a ticket's place is, from its copy: what was true when it was
/// chosen, followed by pin corrections while the ticket is open.
fn where_of_copy(place: &TicketPlace, time_zone: Option<String>) -> Where {
    let precision = precision_of(
        place.latitude,
        place.geocode_source.as_deref(),
        place.geocode_precision.as_deref(),
        place.geocode_place_confirmed,
    );
    Where {
        address: place.address_line(),
        street: place.street.clone(),
        city: place.city.clone(),
        region: place.region.clone(),
        postal_code: place.postal_code.clone(),
        country: place.country.clone(),
        latitude: place.latitude,
        longitude: place.longitude,
        precision,
        pin_by_hand: place.geocode_source.as_deref() == Some(MANUAL_PIN_SOURCE),
        approximate: precision.is_some_and(|p| p != Precision::Exact),
        time_zone,
        residential: place.residential,
    }
}

/// The notes of the site, then of each location on the way in.
fn notes_of(place: &ResolvedPlace) -> GettingIn {
    let mut notes = Vec::new();
    fn text(t: &Option<String>) -> Option<&str> {
        t.as_deref().map(str::trim).filter(|t| !t.is_empty())
    }
    if let Some(t) = text(&place.site.notes) {
        notes.push(BriefNote {
            place: NotePlace::Site,
            id: place.site.id,
            name: place.site.name.clone(),
            text: t.to_string(),
        });
    }
    for location in &place.chain {
        if let Some(t) = text(&location.notes) {
            notes.push(BriefNote {
                place: NotePlace::Location,
                id: location.id,
                name: location.name.clone(),
                text: t.to_string(),
            });
        }
    }
    GettingIn { notes }
}

fn identity_of(place: &ResolvedPlace) -> Identity {
    let site = &place.site;
    let label = std::iter::once(site.name.as_str())
        .chain(place.chain.iter().map(|l| l.name.as_str()))
        .collect::<Vec<_>>()
        .join(PATH_SEPARATOR);
    Identity {
        label: Some(label),
        site: Some(SiteRef {
            id: site.id,
            name: site.name.clone(),
            code: site.code.clone(),
            kind: site.kind.clone(),
            status: site.status.clone(),
            residential: site.residential,
            archived: site.archived_at.is_some(),
        }),
        location: place.location().map(|l| LocationRef {
            id: l.id,
            name: l.name.clone(),
            kind: l.kind.clone(),
            archived: l.archived_at.is_some(),
        }),
        client: None,
        ticket: None,
    }
}

/// The gaps of where a place is.
fn gaps_of(place: &Where) -> Vec<Gap> {
    let mut gaps = Vec::new();
    match (place.address.is_some(), place.latitude.is_some()) {
        (false, false) => gaps.push(Gap::NoAddress),
        (true, false) => gaps.push(Gap::NoPin),
        (false, true) => gaps.push(Gap::NoAddress),
        (true, true) => {}
    }
    gaps
}

/// The last timeline entries of `place`, but those of ticket `except`.
fn recent(
    conn: &mut DbConnection,
    place: &ResolvedPlace,
    viewer: &Viewer,
    except: Option<i32>,
) -> QueryResult<Vec<place_timeline::Entry>> {
    Ok(place_timeline::page_of(
        conn,
        place,
        viewer,
        &TimelineFilter::default(),
        None,
        Some(RECENT_MAX),
        except,
    )?
    .entries)
}

/// The brief of a site, or of a location inside one, as `viewer` sees it.
/// Not found when they don't see it, which a requester never does.
pub fn of_place(
    conn: &mut DbConnection,
    scope: Scope,
    viewer: &Viewer,
) -> Result<Built, PlaceError> {
    access_staff(viewer)?;
    let place = place_timeline::resolve(conn, &viewer.places, scope)?;
    let filter = ticket_places::resolve_filter(conn, &viewer.places, &place.ticket_filter())?;
    let (here_now, before) = here_and_before(conn, Some(&place), Some(&filter), viewer, None)?;
    let place_where = where_of(&place);
    let (apple_maps, google_maps) = maps_links(
        place_where.latitude.zip(place_where.longitude),
        place_where.address.as_deref(),
        place_where.precision == Some(Precision::Exact),
    );
    let mut gaps = gaps_of(&place_where);
    if place.site.archived_at.is_some() || place.chain.iter().any(|l| l.archived_at.is_some()) {
        gaps.push(Gap::Archived);
    }
    let subject = match scope {
        Scope::Site(id) => Subject::Site(id),
        Scope::Location(id) => Subject::Location(id),
    };
    let recent = recent(conn, &place, viewer, None)?;
    Ok(Built {
        brief: PlaceBrief {
            subject,
            identity: identity_of(&place),
            getting_in: notes_of(&place),
            hand_off: HandOff {
                apple_maps,
                google_maps,
                place_page: Some(place_route(place.site.id, place.location().map(|l| l.id))),
                ticket_page: None,
            },
            place: place_where,
            here_now,
            before,
            gaps,
        },
        recent,
    })
}

/// Briefs are staff only: anyone else is answered "not found".
fn access_staff(viewer: &Viewer) -> Result<(), PlaceError> {
    if viewer.staff() {
        Ok(())
    } else {
        Err(PlaceError::NotFound)
    }
}

type TicketRow = (
    i32,
    i32,
    String,
    i32,
    Option<DateTime<Utc>>,
    Option<Uuid>,
    Option<Uuid>,
    Option<DateTime<Utc>>,
    Option<NaiveTime>,
    Option<DateTime<Utc>>,
    Option<NaiveTime>,
);

/// The brief of ticket `ticket_id`'s place, as `viewer` sees it: the job,
/// where its place is (its copy), and what is at the site it is linked to,
/// or the other jobs at the same address when it is an unnamed one. A
/// ticket with no place is a brief with the `no_place` gap. Not found when
/// the viewer doesn't see the ticket, or isn't staff.
pub fn of_ticket(
    conn: &mut DbConnection,
    ticket_id: i32,
    viewer: &Viewer,
) -> Result<Built, PlaceError> {
    access_staff(viewer)?;
    let row: TicketRow = visible_tickets_query(&viewer.tickets)
        .filter(tickets::id.eq(ticket_id))
        .select((
            tickets::id,
            tickets::number,
            tickets::title,
            tickets::workflow_state_id,
            tickets::closed_at,
            tickets::requester_uuid,
            tickets::assignee_uuid,
            tickets::start_date,
            tickets::start_time,
            tickets::due_date,
            tickets::due_time,
        ))
        .first(conn)
        .optional()?
        .ok_or(PlaceError::NotFound)?;
    let (
        id,
        number,
        title,
        state_id,
        closed_at,
        requester,
        assignee,
        start_date,
        start_time,
        due_date,
        due_time,
    ) = row;
    let states = place_timeline::ticket_states(conn, &[state_id])?;
    let people: Vec<Uuid> = requester.into_iter().chain(assignee).collect();
    let names = names(conn, &people)?;
    let job = BriefTicket {
        id,
        number: Some(number),
        title: Some(title),
        state: states.get(&state_id).map(StateRef::from),
        closed: Some(closed_at.is_some()),
        requester: person(&names, requester),
        assignee: person(&names, assignee),
        start_date,
        start_time,
        due_date,
        due_time,
    };
    let ticket_page = Some(ticket_link::ticket_route(number));

    let Some(view) = ticket_places::get(conn, &viewer.places, ticket_id)? else {
        return Ok(Built {
            brief: PlaceBrief {
                subject: Subject::Ticket(ticket_id),
                identity: Identity {
                    ticket: Some(job),
                    ..Identity::default()
                },
                place: Where::default(),
                getting_in: GettingIn::default(),
                here_now: HereNow::default(),
                before: Before::default(),
                hand_off: HandOff {
                    ticket_page,
                    ..HandOff::default()
                },
                gaps: vec![Gap::NoPlace],
            },
            recent: Vec::new(),
        });
    };
    let copy = &view.place;

    // The place it is linked to, as the viewer sees it now: a site, or the
    // location inside one. A site gone or out of sight leaves the copy.
    let linked = match (copy.site_id, copy.location_id) {
        (Some(_), Some(location)) => Some(Scope::Location(location)),
        (Some(site), None) => Some(Scope::Site(site)),
        _ => None,
    };
    let linked = match linked {
        Some(scope) => match place_timeline::resolve(conn, &viewer.places, scope) {
            Ok(place) => Some(place),
            Err(PlaceError::NotFound) => None,
            Err(e) => return Err(e),
        },
        None => None,
    };
    // What is here: the whole site's line (`02-experience.md` 8.2), or the
    // jobs at the same address.
    let site_wide = match &linked {
        Some(place) => Some(place_timeline::resolve(
            conn,
            &viewer.places,
            Scope::Site(place.site.id),
        )?),
        None => None,
    };
    let filter = match (&site_wide, &copy.address_hash) {
        (Some(site), _) => Some(ticket_places::resolve_filter(
            conn,
            &viewer.places,
            &site.ticket_filter(),
        )?),
        (None, Some(hash)) => Some(ticket_places::resolve_filter(
            conn,
            &viewer.places,
            &PlaceFilter {
                address_hash: Some(hash.clone()),
                ..PlaceFilter::default()
            },
        )?),
        (None, None) => None,
    };
    let (here_now, before) = here_and_before(
        conn,
        site_wide.as_ref(),
        filter.as_ref(),
        viewer,
        Some(ticket_id),
    )?;
    let recent = match &site_wide {
        Some(site) => recent(conn, site, viewer, Some(ticket_id))?,
        None => Vec::new(),
    };

    let place_where = where_of_copy(copy, linked.as_ref().and_then(|p| p.site.time_zone.clone()));
    let (apple_maps, google_maps) = maps_links(
        place_where.latitude.zip(place_where.longitude),
        place_where.address.as_deref(),
        place_where.precision == Some(Precision::Exact),
    );
    let mut gaps = gaps_of(&place_where);
    if linked.as_ref().is_some_and(|p| {
        p.site.archived_at.is_some() || p.chain.iter().any(|l| l.archived_at.is_some())
    }) {
        gaps.push(Gap::Archived);
    }
    if view.site_moved_at.is_some() {
        gaps.push(Gap::SiteMoved);
    }
    let mut identity = match &linked {
        Some(place) => identity_of(place),
        None => Identity::default(),
    };
    // The path as chosen: a site renamed since still reads as the job did.
    identity.label = copy.label.clone();
    identity.ticket = Some(job);
    Ok(Built {
        brief: PlaceBrief {
            subject: Subject::Ticket(ticket_id),
            identity,
            getting_in: linked.as_ref().map(notes_of).unwrap_or_default(),
            hand_off: HandOff {
                apple_maps,
                google_maps,
                place_page: linked
                    .as_ref()
                    .map(|p| place_route(p.site.id, p.location().map(|l| l.id))),
                ticket_page,
            },
            place: place_where,
            here_now,
            before,
            gaps,
        },
        recent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precision_reads_as_a_word() {
        assert_eq!(precision_of(None, None, Some("house"), Some(true)), None);
        assert_eq!(
            precision_of(Some(1.0), Some("manual"), None, None),
            Some(Precision::Exact)
        );
        assert_eq!(
            precision_of(Some(1.0), Some("G-NAF"), Some("house"), Some(true)),
            Some(Precision::Exact)
        );
        assert_eq!(
            precision_of(Some(1.0), Some("G-NAF"), Some("house"), Some(false)),
            Some(Precision::Street)
        );
        assert_eq!(
            precision_of(Some(1.0), Some("G-NAF"), Some("street"), Some(true)),
            Some(Precision::Street)
        );
        assert_eq!(
            precision_of(Some(1.0), Some("G-NAF"), Some("locality"), None),
            Some(Precision::Town)
        );
        assert_eq!(
            precision_of(Some(1.0), None, None, None),
            Some(Precision::Approximate)
        );
    }

    /// The cases `packages/core/src/utils/mapTiles.spec.ts` pins for
    /// `openInMapsUrl`.
    #[test]
    fn maps_links_read_as_the_apps() {
        let melbourne = Some((-37.8136, 144.9631));
        assert_eq!(
            maps_links(melbourne, Some("2 Swanston St"), true),
            (
                Some("https://maps.apple.com/?ll=-37.813600,144.963100&q=2%20Swanston%20St".into()),
                Some(
                    "https://www.google.com/maps/search/?api=1&query=-37.813600,144.963100".into()
                )
            )
        );
        assert_eq!(
            maps_links(melbourne, Some("High St, Windsor"), false),
            (
                Some("https://maps.apple.com/?q=High%20St%2C%20Windsor".into()),
                Some(
                    "https://www.google.com/maps/search/?api=1&query=High%20St%2C%20Windsor".into()
                )
            )
        );
        // An approximate pin with no text: the coordinates are all there is.
        assert_eq!(
            maps_links(melbourne, Some("  "), false).1,
            Some("https://www.google.com/maps/search/?api=1&query=-37.813600,144.963100".into())
        );
        // No pin: the text.
        assert_eq!(
            maps_links(None, Some("Unit 3/12 O'Brien St"), true).0,
            Some("https://maps.apple.com/?q=Unit%203%2F12%20O'Brien%20St".into())
        );
        assert_eq!(maps_links(None, None, true), (None, None));
    }

    #[test]
    fn a_brief_says_what_is_missing() {
        let mut place = Where::default();
        assert_eq!(gaps_of(&place), vec![Gap::NoAddress]);
        place.address = Some("14 Church St".into());
        assert_eq!(gaps_of(&place), vec![Gap::NoPin]);
        place.latitude = Some(-37.8);
        assert_eq!(gaps_of(&place), Vec::<Gap>::new());
    }

    #[test]
    fn a_narrowed_credential_reads_ids_alone() {
        let mut brief = PlaceBrief {
            subject: Subject::Ticket(7),
            identity: Identity {
                ticket: Some(BriefTicket {
                    number: Some(412),
                    title: Some("Leaking tap".into()),
                    ..BriefTicket::bare(7)
                }),
                ..Identity::default()
            },
            place: Where::default(),
            getting_in: GettingIn::default(),
            here_now: HereNow {
                assets: vec![BriefAsset {
                    id: 3,
                    name: Some("Camera 2".into()),
                    asset_tag: Some("CAM-002".into()),
                    status: Some("in_service".into()),
                    location_id: Some(9),
                    location: Some("Studio B".into()),
                }],
                open_tickets: vec![BriefTicketRow {
                    title: Some("Projector".into()),
                    location_id: Some(9),
                    ..BriefTicketRow::bare(8)
                }],
                standins: vec![
                    BriefStandin {
                        id: 1,
                        original_asset_id: 3,
                        original: Some("Camera 2".into()),
                        original_asset_tag: Some("CAM-002".into()),
                        standin_asset_id: Some(4),
                        label: Some("Loaner camera 4".into()),
                        described: false,
                        location_id: Some(9),
                        location: Some("Studio B".into()),
                        since: Utc::now(),
                        ticket_id: None,
                    },
                    BriefStandin {
                        id: 2,
                        original_asset_id: 5,
                        original: Some("Camera 5".into()),
                        original_asset_tag: None,
                        standin_asset_id: None,
                        label: Some("Rental from Videocraft".into()),
                        described: true,
                        location_id: Some(9),
                        location: Some("Studio B".into()),
                        since: Utc::now(),
                        ticket_id: None,
                    },
                ],
                ..HereNow::default()
            },
            before: Before::default(),
            hand_off: HandOff::default(),
            gaps: Vec::new(),
        };
        brief.keep_only(false, false);
        let text = serde_json::to_string(&brief).expect("json");
        for word in [
            "Leaking tap",
            "412",
            "Camera 2",
            "CAM-002",
            "Projector",
            "Loaner camera 4",
            "Camera 5",
        ] {
            assert!(!text.contains(word), "{word}: {text}");
        }
        assert!(
            text.contains("Rental from Videocraft"),
            "a described item names no asset: {text}"
        );
        assert!(text.contains("Studio B"), "where it is stays: {text}");
        let json = serde_json::to_value(&brief).expect("json");
        assert_eq!(
            json["subject"],
            serde_json::json!({ "kind": "ticket", "id": 7 })
        );
        assert!(json.get("where").is_some());
    }
}
