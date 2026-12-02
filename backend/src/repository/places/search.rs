//! What the search index reads of places, and which place hits a reader is
//! given (location 1.2, P20).
//!
//! The index holds a document for each live site and one for each live
//! location inside it, titled by its name path
//! (`services::search::indexer::index_documents_from_site` decides what each
//! carries: a residential site's address and every note stay out). The
//! index itself has no place rule: the search route asks for place
//! documents only when a search names a place kind and the caller can be
//! given one ([`super::access::sees_any_place`]), and every place hit passes
//! [`visible`] with the caller's [`PlaceReader`] before it leaves the server,
//! as ticket hits pass `visible_ticket_ids`. So a reader who can't see a
//! place never gets its hit, whatever the index holds.
//!
//! Each live client has a document of its own (its name and code, never its
//! notes), and a site's document carries its client's name, so "Acme" finds
//! Acme's sites. [`visible`] takes the client hits too: staff are given
//! every live client, a requester their own.

use std::collections::{HashMap, HashSet};

use diesel::prelude::*;
use diesel::QueryResult;

use super::access::{self, PlaceReader};
use crate::db::DbConnection;
use crate::models::{Client, Site, SiteLocation};
use crate::schema::{clients, site_locations, sites};

/// A site as the index reads it: the site, and every location inside it,
/// archived ones too, each with its name path ("Head office › Level 2 ›
/// Comms room").
#[derive(Debug, Clone)]
pub struct SearchEntry {
    pub site: Site,
    pub locations: Vec<(SiteLocation, String)>,
    /// The name of the site's client, which finds the site too.
    pub client_name: Option<String>,
}

/// The place hits a reader may be given: live sites they see, live
/// locations inside them, and live clients they see.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Visible {
    pub sites: HashSet<i32>,
    pub locations: HashSet<i32>,
    pub clients: HashSet<i32>,
}

/// `sites` with the locations inside each that `reader` sees.
fn with_locations(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    sites: Vec<Site>,
) -> QueryResult<Vec<SearchEntry>> {
    let client_ids: Vec<i32> = sites.iter().filter_map(|s| s.client_id).collect();
    let client_names: HashMap<i32, String> = match access::clients_query(reader) {
        Some(query) if !client_ids.is_empty() => query
            .filter(clients::id.eq_any(client_ids))
            .select((clients::id, clients::name))
            .load::<(i32, String)>(conn)?
            .into_iter()
            .collect(),
        _ => HashMap::new(),
    };
    let mut by_site: HashMap<i32, Vec<SiteLocation>> = HashMap::new();
    if let (Some(query), false) = (access::locations_query(reader), sites.is_empty()) {
        let ids: Vec<i32> = sites.iter().map(|s| s.id).collect();
        let rows: Vec<SiteLocation> = query
            .filter(site_locations::site_id.eq_any(ids))
            .order(site_locations::id)
            .select(SiteLocation::as_select())
            .load(conn)?;
        for row in rows {
            by_site.entry(row.site_id).or_default().push(row);
        }
    }
    Ok(sites
        .into_iter()
        .map(|site| {
            let rows = by_site.remove(&site.id).unwrap_or_default();
            let mut paths = super::locations::name_paths(&site.name, &rows);
            let locations = rows
                .into_iter()
                .map(|l| {
                    let path = paths.remove(&l.id).unwrap_or_else(|| l.name.clone());
                    (l, path)
                })
                .collect();
            let client_name = site.client_id.and_then(|c| client_names.get(&c).cloned());
            SearchEntry {
                site,
                locations,
                client_name,
            }
        })
        .collect())
}

/// The site `id` and every location in it, archived or not, when `reader`
/// sees it: what reindexing one site writes and takes out.
pub fn entry(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> QueryResult<Option<SearchEntry>> {
    let Some(site) = super::sites::get(conn, reader, id)? else {
        return Ok(None);
    };
    Ok(with_locations(conn, reader, vec![site])?.pop())
}

/// Up to `limit` of `workspace_id`'s live sites after `after`, by id, with
/// the locations inside each: a page of a workspace reindex.
pub fn live_entries_after(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    after: i32,
    limit: i64,
) -> QueryResult<Vec<SearchEntry>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    let rows: Vec<Site> = query
        .filter(sites::workspace_id.eq(workspace_id))
        .filter(sites::archived_at.is_null())
        .filter(sites::id.gt(after))
        .order(sites::id.asc())
        .limit(limit)
        .select(Site::as_select())
        .load(conn)?;
    with_locations(conn, reader, rows)
}

/// Every live site `reader` sees, with the locations inside each: a full
/// rebuild's, on a connection that sees every workspace.
pub fn all_live_entries(
    conn: &mut DbConnection,
    reader: &PlaceReader,
) -> QueryResult<Vec<SearchEntry>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    let rows: Vec<Site> = query
        .filter(sites::archived_at.is_null())
        .order(sites::id.asc())
        .select(Site::as_select())
        .load(conn)?;
    with_locations(conn, reader, rows)
}

/// The client `id`, when `reader` sees it, archived or not: what
/// reindexing one client writes or takes out.
pub fn client(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> QueryResult<Option<Client>> {
    super::clients::get(conn, reader, id)
}

/// The live sites of client `id`, with the locations inside each: what a
/// renamed client's sites are reindexed with.
pub fn client_entries(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    id: i32,
) -> QueryResult<Vec<SearchEntry>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    let rows: Vec<Site> = query
        .filter(sites::client_id.eq(id))
        .order(sites::id.asc())
        .select(Site::as_select())
        .load(conn)?;
    with_locations(conn, reader, rows)
}

/// Up to `limit` of `workspace_id`'s live clients after `after`, by id: a
/// page of a workspace reindex.
pub fn live_clients_after(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    workspace_id: i32,
    after: i32,
    limit: i64,
) -> QueryResult<Vec<Client>> {
    let Some(query) = access::clients_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(clients::workspace_id.eq(workspace_id))
        .filter(clients::archived_at.is_null())
        .filter(clients::id.gt(after))
        .order(clients::id.asc())
        .limit(limit)
        .select(Client::as_select())
        .load(conn)
}

/// Every live client `reader` sees: a full rebuild's, on a connection that
/// sees every workspace.
pub fn all_live_clients(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Client>> {
    let Some(query) = access::clients_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(clients::archived_at.is_null())
        .order(clients::id.asc())
        .select(Client::as_select())
        .load(conn)
}

/// Which of the place hits `site_ids`, `location_ids` and `client_ids`
/// `reader` may be given: a site they see that is live, a live location
/// inside one, and a live client they see. An archived site or client is
/// no hit even for staff, since the index on this machine can hold one
/// another machine has archived.
pub fn visible(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_ids: &[i32],
    location_ids: &[i32],
    client_ids: &[i32],
) -> QueryResult<Visible> {
    let mut out = Visible::default();
    if let (Some(query), false) = (access::clients_query(reader), client_ids.is_empty()) {
        out.clients = query
            .filter(clients::id.eq_any(client_ids.to_vec()))
            .filter(clients::archived_at.is_null())
            .select(clients::id)
            .load::<i32>(conn)?
            .into_iter()
            .collect();
    }
    if site_ids.is_empty() && location_ids.is_empty() {
        return Ok(out);
    }
    let located: Vec<(i32, i32)> = match access::locations_query(reader) {
        Some(query) if !location_ids.is_empty() => query
            .filter(site_locations::id.eq_any(location_ids.to_vec()))
            .filter(site_locations::archived_at.is_null())
            .select((site_locations::id, site_locations::site_id))
            .load(conn)?,
        _ => Vec::new(),
    };
    let Some(query) = access::sites_query(reader) else {
        return Ok(out);
    };
    let wanted: Vec<i32> = site_ids
        .iter()
        .copied()
        .chain(located.iter().map(|(_, site)| *site))
        .collect();
    let live: HashSet<i32> = query
        .filter(sites::id.eq_any(wanted))
        .filter(sites::archived_at.is_null())
        .select(sites::id)
        .load::<i32>(conn)?
        .into_iter()
        .collect();
    out.sites = site_ids
        .iter()
        .copied()
        .filter(|id| live.contains(id))
        .collect();
    out.locations = located
        .into_iter()
        .filter(|(_, site)| live.contains(site))
        .map(|(id, _)| id)
        .collect();
    Ok(out)
}
