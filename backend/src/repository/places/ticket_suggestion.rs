//! The place a ticket's card suggests while the ticket has none
//! (`02-experience.md` 6.1, decided in the first end-to-end pass).
//!
//! In order, for the ticket's requester:
//!
//! 1. **where they work**, the site (and location) on their profile
//!    (`user_profiles.site_id`, `location_id`);
//! 2. else **their client's only site**, when the client has exactly one
//!    active site;
//! 3. else **their own address**, only when they have no client. The caller
//!    reads it under the contact rule, as the card always has.
//!
//! A client with several sites and no work site gives no suggestion: a wrong
//! map with Open in Maps beside it is worse than none, and the picker lists
//! the client's sites.
//!
//! A site is suggested only while it is active: live, and its status
//! `active`. An archived site, or a planned or closed one, falls through to
//! the next rule; so does a work location that is archived, to its site.
//! The preview is the copy choosing the site would make
//! ([`ticket_places::resolve`]), so the card shows exactly what "Use for this
//! job" stores. Nothing is written: the suggestion is read live, every time.
//!
//! Staff only, as the card is: anyone else is suggested nothing.

use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::ticket_places::{self, PlaceInput, PlaceSource};
use super::{clients, PlaceError};
use crate::db::DbConnection;
use crate::models::{Client, SiteStatus, TicketPlaceCopy};
use crate::schema::sites as site_rows;
use crate::schema::{tickets, user_profiles};

/// Why a site is suggested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteReason {
    /// Where the requester works.
    WorkSite,
    /// Their client's only active site.
    ClientSite,
}

impl SiteReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WorkSite => "work_site",
            Self::ClientSite => "client_site",
        }
    }
}

/// What the card suggests for a ticket with no place.
#[derive(Debug, Clone)]
pub enum Suggestion {
    /// A site, or a location inside one, as choosing it would copy it.
    Site {
        reason: SiteReason,
        copy: TicketPlaceCopy,
        /// The site's client, to say whose site it is.
        client: Option<Client>,
    },
    /// The requester's own address: they have no client and no work site.
    OwnAddress { person: Uuid },
    /// Nothing to suggest.
    Nothing,
}

/// What the requester's profile says: where they work and their client.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Profile {
    site_id: Option<i32>,
    location_id: Option<i32>,
    client_id: Option<i32>,
}

fn profile_of(conn: &mut DbConnection, person: Uuid) -> QueryResult<Profile> {
    let row: Option<(Option<i32>, Option<i32>, Option<i32>)> = user_profiles::table
        .filter(user_profiles::user_uuid.eq(person))
        .select((
            user_profiles::site_id,
            user_profiles::location_id,
            user_profiles::client_id,
        ))
        .first(conn)
        .optional()?;
    Ok(row
        .map(|(site_id, location_id, client_id)| Profile {
            site_id,
            location_id,
            client_id,
        })
        .unwrap_or_default())
}

/// The copy choosing `site_id` (and `location_id`) would make, while the site
/// is active and the reader sees it. An archived location falls back to the
/// site alone; anything else that can't be chosen is no suggestion.
fn active_site_copy(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    location_id: Option<i32>,
) -> Result<Option<TicketPlaceCopy>, PlaceError> {
    let Some(site) = super::sites::get(conn, reader, site_id)? else {
        return Ok(None);
    };
    if site.archived_at.is_some() || site.status != SiteStatus::Active.as_str() {
        return Ok(None);
    }
    let attempts = match location_id {
        Some(location) => vec![Some(location), None],
        None => vec![None],
    };
    for location_id in attempts {
        let input = PlaceInput {
            source: PlaceSource::Site {
                site_id: Some(site_id),
                location_id,
            },
            residential: None,
        };
        match ticket_places::resolve(conn, reader, &input) {
            Ok(copy) => return Ok(Some(copy)),
            Err(PlaceError::Db(e)) => return Err(PlaceError::Db(e)),
            Err(_) => continue,
        }
    }
    Ok(None)
}

/// The client's active sites, up to two: one is a suggestion, two are a
/// choice the picker offers.
fn active_sites_of_client(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    client_id: i32,
) -> QueryResult<Vec<i32>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    query
        .filter(site_rows::client_id.eq(client_id))
        .filter(site_rows::archived_at.is_null())
        .filter(site_rows::status.eq(SiteStatus::Active.as_str()))
        .order(site_rows::id)
        .limit(2)
        .select(site_rows::id)
        .load(conn)
}

/// What the card suggests for ticket `ticket_id`, read as `reader`. Nothing
/// for anyone but staff, for a ticket that is closed, has a place already or
/// has no requester, and in the cases the order above leaves out.
pub fn for_ticket(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    ticket_id: i32,
) -> Result<Suggestion, PlaceError> {
    if !reader.sees_everything() {
        return Ok(Suggestion::Nothing);
    }
    let ticket: Option<(Option<Uuid>, bool)> = tickets::table
        .find(ticket_id)
        .select((tickets::requester_uuid, tickets::closed_at.is_not_null()))
        .first(conn)
        .optional()?;
    let Some((Some(person), false)) = ticket else {
        return Ok(Suggestion::Nothing);
    };
    if ticket_places::get(conn, reader, ticket_id)?.is_some() {
        return Ok(Suggestion::Nothing);
    }
    let profile = profile_of(conn, person)?;

    if let Some(site_id) = profile.site_id {
        if let Some(copy) = active_site_copy(conn, reader, site_id, profile.location_id)? {
            return site(conn, reader, SiteReason::WorkSite, copy);
        }
    }
    let Some(client_id) = profile.client_id else {
        return Ok(Suggestion::OwnAddress { person });
    };
    if let [only] = active_sites_of_client(conn, reader, client_id)?[..] {
        if let Some(copy) = active_site_copy(conn, reader, only, None)? {
            return site(conn, reader, SiteReason::ClientSite, copy);
        }
    }
    Ok(Suggestion::Nothing)
}

fn site(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    reason: SiteReason,
    copy: TicketPlaceCopy,
) -> Result<Suggestion, PlaceError> {
    let client = match copy.site_id {
        Some(site_id) => {
            match super::sites::get(conn, reader, site_id)?.and_then(|s| s.client_id) {
                Some(id) => clients::get(conn, reader, id)?,
                None => None,
            }
        }
        None => None,
    };
    Ok(Suggestion::Site {
        reason,
        copy,
        client,
    })
}

/// The suggestion as the REST route gives it to staff. A site carries what
/// its copy would: the link, the name path, the address and the pin.
pub fn rest_json(suggestion: &Suggestion) -> Value {
    match suggestion {
        Suggestion::Site {
            reason,
            copy,
            client,
        } => json!({
            "kind": reason.as_str(),
            "site_id": copy.site_id,
            "location_id": copy.location_id,
            "label": copy.label,
            "street": copy.street,
            "city": copy.city,
            "region": copy.region,
            "postal_code": copy.postal_code,
            "country": copy.country,
            "address": crate::models::AddressText::address_parts(copy).line(),
            "latitude": copy.latitude,
            "longitude": copy.longitude,
            "has_point": copy.latitude.is_some(),
            "precision": copy.precision(),
            "place_confirmed": copy.geocode_place_confirmed,
            "residential": copy.residential,
            "client": client.as_ref().map(|c| json!({ "id": c.id, "name": c.name })),
        }),
        Suggestion::OwnAddress { person } => json!({
            "kind": "own_address",
            "person_uuid": person,
        }),
        Suggestion::Nothing => json!({ "kind": "none" }),
    }
}
