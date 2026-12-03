//! What a map of the workspace draws, and what is near a point (location
//! 1.2, P12).
//!
//! Three layers:
//! - **sites**: each live site with a pin;
//! - **locations**: each live location with a pin of its own (one without
//!   reads as its site's);
//! - **jobs**: the open tickets that have a place, grouped by where they
//!   are. Jobs at one site share the site's pin. Jobs at one unnamed address
//!   share a pin too, grouped by the copy's `address_hash`; a pin dropped
//!   with no address stands alone. A job whose site has moved since its copy
//!   (the address hashes differ) stands at its copy until someone chooses
//!   Update, whether the move is unanswered or was answered Keep (A7).
//!
//! **Who.** Staff and the system only. A requester is answered with nothing
//! from every layer, their own client's sites included: no requester's
//! browser draws a map (decision A9), and an unnamed address on a ticket is
//! staff only for everyone else. Sites are still read through
//! [`access::sites_query`] and ticket places through
//! [`access::ticket_places_query`], so the one rule holds here as it does
//! everywhere, and jobs pass the caller's ticket visibility.
//!
//! **Personal location.** A home's pin and a ticket's copied address are in
//! no sync row (decision A16), so the map reads them here, over REST. No
//! layer reads a person's own addresses: nobody finds a colleague's home by
//! panning.
//!
//! **Text without a pin.** With no box, the jobs layer answers every open
//! job's place, pinned or not, so a list reads its towns and streets from
//! one request with the map off, or before the geocoder has placed an
//! address. With a box, only what has a pin inside it.

use std::collections::{BTreeMap, HashMap};

use diesel::prelude::*;
use diesel::QueryResult;
use serde::Serialize;

use super::access::{self, PlaceReader};
use super::sites::BoundingBox;
use crate::db::DbConnection;
use crate::models::{AddressText, Site, TicketPlace};
use crate::repository::ticket_visibility::{visible_tickets_query, VisibilityContext};
use crate::schema::{site_locations, sites, ticket_places, tickets};

/// The most sites, locations or open jobs' places one answer reads. Past
/// it the answer says `truncated`, and the map asks again for a smaller box.
pub const LAYER_MAX: i64 = 2000;
/// The most places `nearby` answers of each kind; 10 when not asked.
pub const NEARBY_MAX: usize = 50;

/// What a map asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PinFilter {
    /// Only what has a pin inside this box. `None`: everything, and jobs
    /// with no pin too.
    pub bbox: Option<BoundingBox>,
    pub sites: bool,
    pub locations: bool,
    pub jobs: bool,
    /// One client's places and tickets (`Some(Some(id))`), or the
    /// workspace's own (`Some(None)`).
    pub client: Option<Option<i32>>,
}

impl Default for PinFilter {
    fn default() -> Self {
        Self {
            bbox: None,
            sites: true,
            locations: false,
            jobs: true,
            client: None,
        }
    }
}

/// A point, in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    pub latitude: f64,
    pub longitude: f64,
}

/// A site's pin.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SitePin {
    pub id: i32,
    pub name: String,
    pub client_id: Option<i32>,
    pub latitude: f64,
    pub longitude: f64,
    /// `manual`, `house`, `street` or `locality`.
    pub precision: Option<String>,
    pub place_confirmed: Option<bool>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub residential: bool,
    /// Metres from the point asked about; `nearby` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_m: Option<i64>,
}

/// A location's own pin.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LocationPin {
    pub id: i32,
    pub site_id: i32,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// One job at a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobAt {
    pub ticket_id: i32,
    /// Where inside the site, when the place names a location.
    pub location_id: Option<i32>,
}

/// The open jobs at one place: a site, an unnamed address, or a dropped pin.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JobPin {
    /// `site:{id}`, `address:{hash}` or `ticket:{id}`: one per place.
    pub key: String,
    pub site_id: Option<i32>,
    /// The copied address's hash, for "jobs at this address".
    pub address_hash: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub precision: Option<String>,
    pub place_confirmed: Option<bool>,
    /// The address as one line, its street and its town: the site's for a
    /// job at a site, else the copy's.
    pub address: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub residential: bool,
    /// The jobs here, lowest ticket first.
    pub jobs: Vec<JobAt>,
    /// Metres from the point asked about; `nearby` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_m: Option<i64>,
}

/// A map's answer.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Pins {
    pub sites: Vec<SitePin>,
    pub locations: Vec<LocationPin>,
    pub jobs: Vec<JobPin>,
    /// A layer held more than [`LAYER_MAX`]: ask for a smaller box.
    pub truncated: bool,
}

/// What is near a point, nearest first.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Nearby {
    pub sites: Vec<SitePin>,
    pub jobs: Vec<JobPin>,
}

fn inside(bbox: &BoundingBox, latitude: f64, longitude: f64) -> bool {
    if latitude < bbox.south || latitude > bbox.north {
        return false;
    }
    if bbox.west <= bbox.east {
        longitude >= bbox.west && longitude <= bbox.east
    } else {
        // Across the antimeridian.
        longitude >= bbox.west || longitude <= bbox.east
    }
}

/// Metres between two points on a sphere the size of the Earth.
pub fn haversine_m(a: Point, b: Point) -> f64 {
    const EARTH_RADIUS_M: f64 = 6_371_008.8;
    let (lat1, lat2) = (a.latitude.to_radians(), b.latitude.to_radians());
    let dlat = lat2 - lat1;
    let dlon = (b.longitude - a.longitude).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

fn site_pin(site: &Site) -> Option<SitePin> {
    Some(SitePin {
        id: site.id,
        name: site.name.clone(),
        client_id: site.client_id,
        latitude: site.latitude?,
        longitude: site.longitude?,
        precision: site.precision().map(str::to_string),
        place_confirmed: site.geocode_place_confirmed,
        address: site.address_line(),
        city: site.city.clone(),
        residential: site.residential,
        distance_m: None,
    })
}

/// The live, pinned sites `reader` sees, by id, and whether there were more
/// than [`LAYER_MAX`].
fn site_layer(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    filter: &PinFilter,
) -> QueryResult<(Vec<SitePin>, bool)> {
    let Some(mut query) = access::sites_query(reader) else {
        return Ok((Vec::new(), false));
    };
    query = query
        .filter(sites::archived_at.is_null())
        .filter(sites::latitude.is_not_null());
    match filter.client {
        Some(Some(client)) => query = query.filter(sites::client_id.eq(client)),
        Some(None) => query = query.filter(sites::client_id.is_null()),
        None => {}
    }
    if let Some(b) = filter.bbox {
        query = query
            .filter(sites::latitude.ge(b.south))
            .filter(sites::latitude.le(b.north));
        query = if b.west <= b.east {
            query
                .filter(sites::longitude.ge(b.west))
                .filter(sites::longitude.le(b.east))
        } else {
            query.filter(sites::longitude.ge(b.west).or(sites::longitude.le(b.east)))
        };
    }
    let mut rows: Vec<Site> = query
        .order(sites::id)
        .limit(LAYER_MAX + 1)
        .select(Site::as_select())
        .load(conn)?;
    let more = rows.len() as i64 > LAYER_MAX;
    rows.truncate(LAYER_MAX as usize);
    Ok((rows.iter().filter_map(site_pin).collect(), more))
}

/// The live locations with a pin of their own that `reader` sees, inside
/// live sites.
fn location_layer(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    filter: &PinFilter,
) -> QueryResult<(Vec<LocationPin>, bool)> {
    let (Some(query), Some(live_sites)) =
        (access::locations_query(reader), access::sites_query(reader))
    else {
        return Ok((Vec::new(), false));
    };
    let mut live_sites = live_sites.filter(sites::archived_at.is_null());
    match filter.client {
        Some(Some(client)) => live_sites = live_sites.filter(sites::client_id.eq(client)),
        Some(None) => live_sites = live_sites.filter(sites::client_id.is_null()),
        None => {}
    }
    let rows: Vec<(i32, i32, String, Option<f64>, Option<f64>)> = query
        .filter(site_locations::archived_at.is_null())
        .filter(site_locations::latitude.is_not_null())
        .filter(site_locations::site_id.eq_any(live_sites.select(sites::id)))
        .order(site_locations::id)
        .limit(LAYER_MAX + 1)
        .select((
            site_locations::id,
            site_locations::site_id,
            site_locations::name,
            site_locations::latitude,
            site_locations::longitude,
        ))
        .load(conn)?;
    let more = rows.len() as i64 > LAYER_MAX;
    let pins = rows
        .into_iter()
        .take(LAYER_MAX as usize)
        .filter_map(|(id, site_id, name, latitude, longitude)| {
            Some(LocationPin {
                id,
                site_id,
                name,
                latitude: latitude?,
                longitude: longitude?,
            })
        })
        .filter(|pin| {
            filter
                .bbox
                .is_none_or(|b| inside(&b, pin.latitude, pin.longitude))
        })
        .collect();
    Ok((pins, more))
}

/// The site a job stands at: its site while the copy still matches it. A
/// site that has moved since the copy (another address hash) leaves the job
/// at its copy until someone chooses Update (A7), as the ticket's place card
/// reads it (`ticket_places::site_move_date`).
fn standing_site<'a>(place: &TicketPlace, sites: &'a HashMap<i32, Site>) -> Option<&'a Site> {
    let site = sites.get(&place.site_id?)?;
    (site.address_hash == place.address_hash).then_some(site)
}

/// The key of the place a ticket's job stands at: its site's, else its
/// copy's address, else its own.
fn job_key(place: &TicketPlace, site: Option<&Site>) -> String {
    match (site, place.address_hash.as_deref()) {
        (Some(site), _) => format!("site:{}", site.id),
        (None, Some(hash)) => format!("address:{hash}"),
        (None, None) => format!("ticket:{}", place.ticket_id),
    }
}

/// The open jobs' places `reader` sees, among the tickets `viewer` sees,
/// grouped by place, and whether there were more than [`LAYER_MAX`] jobs.
/// The box isn't applied here: [`pins`] and [`nearby`] narrow the groups.
fn job_groups(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    viewer: &VisibilityContext,
    client: Option<Option<i32>>,
) -> QueryResult<(Vec<JobPin>, bool)> {
    let Some(query) = access::ticket_places_query(reader) else {
        return Ok((Vec::new(), false));
    };
    let mut open = visible_tickets_query(viewer).filter(tickets::closed_at.is_null());
    match client {
        Some(Some(client)) => open = open.filter(tickets::client_id.eq(client)),
        Some(None) => open = open.filter(tickets::client_id.is_null()),
        None => {}
    }
    // Newest first, so a workspace past the cap keeps its latest jobs.
    let mut places: Vec<TicketPlace> = query
        .filter(ticket_places::ticket_id.eq_any(open.select(tickets::id)))
        .order(ticket_places::ticket_id.desc())
        .limit(LAYER_MAX + 1)
        .select(TicketPlace::as_select())
        .load(conn)?;
    let more = places.len() as i64 > LAYER_MAX;
    places.truncate(LAYER_MAX as usize);
    places.sort_by_key(|p| p.ticket_id);

    let site_ids: Vec<i32> = places.iter().filter_map(|p| p.site_id).collect();
    let site_rows: HashMap<i32, Site> = match access::sites_query(reader) {
        Some(query) if !site_ids.is_empty() => query
            .filter(sites::id.eq_any(site_ids))
            .select(Site::as_select())
            .load::<Site>(conn)?
            .into_iter()
            .map(|s| (s.id, s))
            .collect(),
        _ => HashMap::new(),
    };

    // By key, in the order of each place's first ticket.
    let mut order: Vec<String> = Vec::new();
    let mut groups: BTreeMap<String, JobPin> = BTreeMap::new();
    for place in &places {
        let site = standing_site(place, &site_rows);
        let key = job_key(place, site);
        let job = JobAt {
            ticket_id: place.ticket_id,
            location_id: place.location_id,
        };
        if let Some(group) = groups.get_mut(&key) {
            // Jobs at one address share the first pin found among them.
            if group.latitude.is_none() && !group.key.starts_with("site:") {
                group.latitude = place.latitude;
                group.longitude = place.longitude;
                group.precision = place.precision().map(str::to_string);
                group.place_confirmed = place.geocode_place_confirmed;
            }
            group.jobs.push(job);
            continue;
        }
        // A job at a site is drawn where the site is now; one whose site
        // has moved since, or has gone from the reader, keeps what it copied.
        let pin = match site {
            Some(site) => JobPin {
                key: key.clone(),
                site_id: Some(site.id),
                address_hash: None,
                latitude: site.latitude,
                longitude: site.longitude,
                precision: site.precision().map(str::to_string),
                place_confirmed: site.geocode_place_confirmed,
                address: site.address_line(),
                street: site.street.clone(),
                city: site.city.clone(),
                residential: site.residential,
                jobs: vec![job],
                distance_m: None,
            },
            None => JobPin {
                key: key.clone(),
                site_id: place.site_id,
                address_hash: place.address_hash.clone(),
                latitude: place.latitude,
                longitude: place.longitude,
                precision: place.precision().map(str::to_string),
                place_confirmed: place.geocode_place_confirmed,
                address: place.address_parts().line(),
                street: place.street.clone(),
                city: place.city.clone(),
                residential: place.residential,
                jobs: vec![job],
                distance_m: None,
            },
        };
        order.push(key.clone());
        groups.insert(key, pin);
    }
    let pins = order
        .into_iter()
        .filter_map(|key| groups.remove(&key))
        .collect();
    Ok((pins, more))
}

/// What a map of the workspace draws for `reader`, whose tickets are
/// `viewer`'s. Nothing for anyone but staff and the system.
pub fn pins(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    viewer: &VisibilityContext,
    filter: &PinFilter,
) -> QueryResult<Pins> {
    if !reader.sees_everything() {
        return Ok(Pins::default());
    }
    let mut out = Pins::default();
    if filter.sites {
        let (sites, more) = site_layer(conn, reader, filter)?;
        out.sites = sites;
        out.truncated |= more;
    }
    if filter.locations {
        let (locations, more) = location_layer(conn, reader, filter)?;
        out.locations = locations;
        out.truncated |= more;
    }
    if filter.jobs {
        let (jobs, more) = job_groups(conn, reader, viewer, filter.client)?;
        out.jobs = match filter.bbox {
            None => jobs,
            Some(b) => jobs
                .into_iter()
                .filter(|j| match (j.latitude, j.longitude) {
                    (Some(lat), Some(lon)) => inside(&b, lat, lon),
                    _ => false,
                })
                .collect(),
        };
        out.truncated |= more;
    }
    Ok(out)
}

/// The pinned sites and open jobs' places nearest `point`, nearest first,
/// at most `limit` of each (10 when `None`, [`NEARBY_MAX`] at most). A job
/// at a site is found through the site, so `jobs` holds the unnamed places.
/// Nothing for anyone but staff and the system.
pub fn nearby(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    viewer: &VisibilityContext,
    point: Point,
    limit: Option<usize>,
) -> QueryResult<Nearby> {
    if !reader.sees_everything() {
        return Ok(Nearby::default());
    }
    let limit = limit.unwrap_or(10).clamp(1, NEARBY_MAX);
    let all = PinFilter::default();
    let (mut sites, _) = site_layer(conn, reader, &all)?;
    for site in &mut sites {
        let at = Point {
            latitude: site.latitude,
            longitude: site.longitude,
        };
        site.distance_m = Some(haversine_m(point, at).round() as i64);
    }
    sites.sort_by_key(|s| (s.distance_m, s.id));
    sites.truncate(limit);

    let (groups, _) = job_groups(conn, reader, viewer, None)?;
    let mut jobs: Vec<JobPin> = groups
        .into_iter()
        .filter(|j| j.site_id.is_none())
        .filter_map(|mut j| {
            let at = Point {
                latitude: j.latitude?,
                longitude: j.longitude?,
            };
            j.distance_m = Some(haversine_m(point, at).round() as i64);
            Some(j)
        })
        .collect();
    jobs.sort_by(|a, b| (a.distance_m, &a.key).cmp(&(b.distance_m, &b.key)));
    jobs.truncate(limit);
    Ok(Nearby { sites, jobs })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_holds_its_edges_and_crosses_the_antimeridian() {
        let melbourne = BoundingBox {
            west: 144.0,
            south: -38.5,
            east: 146.0,
            north: -37.0,
        };
        assert!(inside(&melbourne, -37.81, 144.96));
        assert!(inside(&melbourne, -37.0, 146.0));
        assert!(!inside(&melbourne, -36.9, 145.0));
        assert!(!inside(&melbourne, -37.8, 151.2));
        let pacific = BoundingBox {
            west: 170.0,
            south: -50.0,
            east: -170.0,
            north: -30.0,
        };
        assert!(inside(&pacific, -41.3, 174.8));
        assert!(inside(&pacific, -41.3, -175.0));
        assert!(!inside(&pacific, -41.3, 0.0));
    }

    #[test]
    fn distance_is_a_great_circle() {
        let melbourne = Point {
            latitude: -37.8136,
            longitude: 144.9631,
        };
        let sydney = Point {
            latitude: -33.8688,
            longitude: 151.2093,
        };
        let km = haversine_m(melbourne, sydney) / 1000.0;
        assert!((km - 713.4).abs() < 2.0, "{km}");
        assert_eq!(haversine_m(melbourne, melbourne), 0.0);
    }
}
