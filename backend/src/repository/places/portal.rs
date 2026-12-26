//! What a requester sees of places in the portal (location 1.2, P16,
//! decisions A9 and E6): the Where field on a new request, and the place
//! row on their own ticket. Text only, and no map: nothing here gives a
//! pin, a precision or an address hash, so no requester's browser asks the
//! tile host for anything.
//!
//! **One set.** The Where field offers, and the ticket shows back, the same
//! places, so a place a requester chose never vanishes from their ticket:
//! the sites the places rule opens to them that aren't homes
//! (`access::portal_sites_query`), and the locations inside them. Live ones
//! are offered; a ticket keeps showing one archived since.
//!
//! **Their ticket.** A ticket they requested whose place, chosen by staff
//! or by them, is linked to a site of that set reads as its name path and
//! the address copied with it ([`ticket_place`]). An unnamed address, a
//! dropped pin, a home or a site of another client stays staff only (decided
//! 2026-11-04): it may be something the requester was never meant to learn.
//! People a request is shared with, as participants or by domain, get no
//! row.
//!
//! **Their new request.** The portal reads the choice as the requester
//! (`ticket_places::requester_copy`), asks `clients::for_new_ticket` for the
//! client with its site, opens the ticket and places it
//! (`ticket_places::place_new_request`), all in one transaction.

use std::collections::HashMap;

use diesel::dsl::sql;
use diesel::prelude::*;
use diesel::sql_types::Text;
use serde::Serialize;

use super::access::{self, PlaceReader};
use super::locations;
use crate::db::DbConnection;
use crate::models::{Site, SiteLocation, TicketPlace};
use crate::schema::{site_locations, sites, ticket_places};

/// One place a requester may choose in the Where field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub site_id: i32,
    /// A location inside the site; `None` for the site itself.
    pub location_id: Option<i32>,
    /// The name path: "Head office › Level 2 › Boardroom".
    pub label: String,
}

/// A ticket's place as its requester reads it in the portal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlaceText {
    /// The name path as it was chosen.
    pub label: String,
    /// The address copied with it, as one line; `None` with no text.
    pub address: Option<String>,
}

/// The places `reader` may choose for a new request, the one they chose
/// last first, then each site by name followed by the locations inside it in
/// outline order. Empty for anyone but a requester, and for a requester the
/// places rule opens no site to: the portal then shows no Where field.
pub fn choices(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<Vec<Choice>> {
    let Some(query) = access::portal_sites_query(reader) else {
        return Ok(Vec::new());
    };
    let found: Vec<Site> = query
        .filter(sites::archived_at.is_null())
        .order((sql::<Text>("lower(sites.name)"), sites::id))
        .select(Site::as_select())
        .load(conn)?;
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<i32> = found.iter().map(|s| s.id).collect();
    let mut inside: HashMap<i32, Vec<SiteLocation>> = HashMap::new();
    if let Some(query) = access::locations_query(reader) {
        for row in query
            .filter(site_locations::site_id.eq_any(ids))
            .filter(site_locations::archived_at.is_null())
            .select(SiteLocation::as_select())
            .load::<SiteLocation>(conn)?
        {
            inside.entry(row.site_id).or_default().push(row);
        }
    }
    let mut out = Vec::new();
    for site in &found {
        out.push(Choice {
            site_id: site.id,
            location_id: None,
            label: site.name.clone(),
        });
        let rows = locations::outline_order(inside.remove(&site.id).unwrap_or_default());
        let mut paths = locations::name_paths(&site.name, &rows);
        out.extend(rows.iter().filter_map(|row| {
            Some(Choice {
                site_id: site.id,
                location_id: Some(row.id),
                label: paths.remove(&row.id)?,
            })
        }));
    }
    // The place they chose last, first: the likeliest answer needs no
    // looking for.
    if let Some(last) = last_chosen(conn, reader)? {
        if let Some(at) = out.iter().position(|c| (c.site_id, c.location_id) == last) {
            let chosen = out.remove(at);
            out.insert(0, chosen);
        }
    }
    Ok(out)
}

/// The site and location of the newest place on `reader`'s own tickets that
/// the portal shows them.
fn last_chosen(
    conn: &mut DbConnection,
    reader: &PlaceReader,
) -> QueryResult<Option<(i32, Option<i32>)>> {
    let Some(query) = access::requester_ticket_places_query(reader) else {
        return Ok(None);
    };
    let newest: Option<(Option<i32>, Option<i32>)> = query
        .order((
            ticket_places::created_at.desc(),
            ticket_places::ticket_id.desc(),
        ))
        .select((ticket_places::site_id, ticket_places::location_id))
        .first(conn)
        .optional()?;
    Ok(newest.and_then(|(site, location)| Some((site?, location))))
}

/// Ticket `ticket_id`'s place as its requester reads it in the portal: the
/// name path and the copied address, when it is a place the portal shows
/// them; `None` otherwise, which reads the same as a ticket with no place.
/// The caller has checked the ticket is one the requester may open.
pub fn ticket_place(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> QueryResult<Option<PlaceText>> {
    let Some(query) = access::requester_ticket_places_query(reader) else {
        return Ok(None);
    };
    let place: Option<TicketPlace> = query
        .filter(ticket_places::ticket_id.eq(ticket_id))
        .select(TicketPlace::as_select())
        .first(conn)
        .optional()?;
    Ok(place.and_then(|p| {
        Some(PlaceText {
            address: p.address_line(),
            label: p.label?,
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_reads_as_its_name_path_and_address() {
        let text = PlaceText {
            label: "Head office › Boardroom".into(),
            address: Some("14 Church St, Richmond".into()),
        };
        let json = serde_json::to_value(&text).expect("json");
        assert_eq!(
            json,
            serde_json::json!({
                "label": "Head office › Boardroom",
                "address": "14 Church St, Richmond",
            })
        );
    }
}
