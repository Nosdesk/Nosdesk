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
//! [`choices`] is that rule, for one person or many: the card asks it for its
//! requester, and My day and the jobs map for each open job with no place
//! (`pins`), so they never disagree.
//!
//! The preview is the copy choosing the site would make
//! ([`ticket_places::resolve`]), so the card shows exactly what "Use for this
//! job" stores. Nothing is written: the suggestion is read live, every time.
//!
//! Staff only, as the card is: anyone else is suggested nothing.

use std::collections::HashMap;

use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::ticket_places::{self, PlaceInput, PlaceSource};
use super::{clients, PlaceError};
use crate::db::DbConnection;
use crate::models::{Client, SiteStatus, TicketPlaceCopy};
use crate::schema::sites as site_rows;
use crate::schema::{site_locations, tickets, user_profiles};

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

/// The place the order above picks for a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Site {
        reason: SiteReason,
        site_id: i32,
        location_id: Option<i32>,
    },
    OwnAddress,
    Nothing,
}

/// The order, for one profile. `active` holds each active site the profile
/// could mean and its client; `locations` each live location and its site.
fn choose(
    profile: Profile,
    active: &HashMap<i32, Option<i32>>,
    locations: &HashMap<i32, i32>,
) -> Choice {
    if let Some(site_id) = profile.site_id.filter(|id| active.contains_key(id)) {
        return Choice::Site {
            reason: SiteReason::WorkSite,
            site_id,
            location_id: profile
                .location_id
                .filter(|id| locations.get(id) == Some(&site_id)),
        };
    }
    let Some(client_id) = profile.client_id else {
        return Choice::OwnAddress;
    };
    let mut theirs = active
        .iter()
        .filter(|(_, client)| **client == Some(client_id))
        .map(|(id, _)| *id);
    match (theirs.next(), theirs.next()) {
        (Some(site_id), None) => Choice::Site {
            reason: SiteReason::ClientSite,
            site_id,
            location_id: None,
        },
        _ => Choice::Nothing,
    }
}

/// What is suggested for a job each of `people` asks for, read as `reader`.
/// Staff only: anyone else's answer is empty.
pub(super) fn choices(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, Choice>> {
    let (Some(site_query), Some(location_query)) =
        (access::sites_query(reader), access::locations_query(reader))
    else {
        return Ok(HashMap::new());
    };
    if !reader.sees_everything() || people.is_empty() {
        return Ok(HashMap::new());
    }
    type Row = (Uuid, Option<i32>, Option<i32>, Option<i32>);
    let rows: Vec<Row> = user_profiles::table
        .filter(user_profiles::user_uuid.eq_any(people))
        .filter(user_profiles::workspace_id.eq(crate::repository::pinned_workspace()))
        .select((
            user_profiles::user_uuid,
            user_profiles::site_id,
            user_profiles::location_id,
            user_profiles::client_id,
        ))
        .load(conn)?;
    let profiles: HashMap<Uuid, Profile> = rows
        .into_iter()
        .map(|(person, site_id, location_id, client_id)| {
            (
                person,
                Profile {
                    site_id,
                    location_id,
                    client_id,
                },
            )
        })
        .collect();
    let work_sites: Vec<i32> = profiles.values().filter_map(|p| p.site_id).collect();
    let work_locations: Vec<i32> = profiles.values().filter_map(|p| p.location_id).collect();
    let clients: Vec<i32> = profiles.values().filter_map(|p| p.client_id).collect();
    let active: HashMap<i32, Option<i32>> = site_query
        .filter(site_rows::archived_at.is_null())
        .filter(site_rows::status.eq(SiteStatus::Active.as_str()))
        .filter(site_rows::id.eq_any(work_sites).or(
            site_rows::client_id.is_not_null().and(
                site_rows::client_id.eq_any(clients.into_iter().map(Some).collect::<Vec<_>>()),
            ),
        ))
        .select((site_rows::id, site_rows::client_id))
        .load::<(i32, Option<i32>)>(conn)?
        .into_iter()
        .collect();
    let locations: HashMap<i32, i32> = location_query
        .filter(site_locations::archived_at.is_null())
        .filter(site_locations::id.eq_any(work_locations))
        .select((site_locations::id, site_locations::site_id))
        .load::<(i32, i32)>(conn)?
        .into_iter()
        .collect();
    Ok(people
        .iter()
        .map(|person| {
            let profile = profiles.get(person).copied().unwrap_or_default();
            (*person, choose(profile, &active, &locations))
        })
        .collect())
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
    match choices(conn, reader, &[person])?.get(&person) {
        Some(Choice::Site {
            reason,
            site_id,
            location_id,
        }) => {
            let input = PlaceInput {
                source: PlaceSource::Site {
                    site_id: Some(*site_id),
                    location_id: *location_id,
                },
                residential: None,
            };
            match ticket_places::resolve(conn, reader, &input) {
                Ok(copy) => site(conn, reader, *reason, copy),
                Err(PlaceError::Db(e)) => Err(PlaceError::Db(e)),
                // Archived or gone since the rule read it.
                Err(_) => Ok(Suggestion::Nothing),
            }
        }
        Some(Choice::OwnAddress) => Ok(Suggestion::OwnAddress { person }),
        Some(Choice::Nothing) | None => Ok(Suggestion::Nothing),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_they_work_then_their_clients_only_site_then_their_address() {
        let profile = |site_id, location_id, client_id| Profile {
            site_id,
            location_id,
            client_id,
        };
        // Sites 1 (no client), 2 (client 7), 3 and 4 (client 8).
        let active = HashMap::from([(1, None), (2, Some(7)), (3, Some(8)), (4, Some(8))]);
        let locations = HashMap::from([(10, 1), (20, 2)]);
        let pick = |p| choose(p, &active, &locations);
        let site = |reason, site_id, location_id| Choice::Site {
            reason,
            site_id,
            location_id,
        };
        use SiteReason::{ClientSite, WorkSite};
        assert_eq!(
            pick(profile(Some(1), Some(10), Some(7))),
            site(WorkSite, 1, Some(10))
        );
        // A location that is archived, or inside another site, is left off.
        assert_eq!(
            pick(profile(Some(1), Some(20), None)),
            site(WorkSite, 1, None)
        );
        // A work site that isn't active falls through.
        assert_eq!(
            pick(profile(Some(9), None, Some(7))),
            site(ClientSite, 2, None)
        );
        assert_eq!(pick(profile(Some(9), None, None)), Choice::OwnAddress);
        assert_eq!(pick(Profile::default()), Choice::OwnAddress);
        // Several sites, or none, are for the picker, never their home.
        assert_eq!(pick(profile(None, None, Some(8))), Choice::Nothing);
        assert_eq!(pick(profile(None, None, Some(99))), Choice::Nothing);
    }
}
