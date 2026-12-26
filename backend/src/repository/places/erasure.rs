//! What an erasure keeps of a person's home (location 1.2, decision A15).
//!
//! The link between a person and their home is what's personal. A place
//! that is a business (a ticket place linked to a site that isn't
//! residential, or an address staff marked "this is a business" that isn't
//! the person's home) is kept whole. What is tied to the erased person and
//! is someone's home is coarsened to its suburb and postcode (with its
//! region and country), its street and pin cleared:
//!
//! - **their residential sites:** the sites whose resident they are
//!   (`origin_person_uuid`), and the residential sites no one was named the
//!   resident of whose address is one of their home addresses there. Each
//!   loses its name, code, notes and outside reference as well ("Jane's
//!   home" becomes "Home #412, Richmond"), and so do the rooms inside it;
//! - **ticket places tied to them:** linked to one of those sites, copied
//!   from their home address, a residential place of theirs or an unnamed
//!   one on a ticket they requested, and any address on their tickets that is
//!   one of their home addresses, whatever it was marked.
//!
//! The names a home leaves elsewhere follow: the name paths of ticket places,
//! moves and stand-ins there, and the home's own earlier sync and audit
//! rows. They stop being anyone's contact at a site, too.
//!
//! An address is matched by its normal form ([`Homes`]), so "12 High St" and
//! "12 high street" are one home, and it is read from the text each time:
//! the stored hashes of people's addresses are filled only while the map is
//! on.
//!
//! Each coarsened address gets the hash of what is left, so the old hash no
//! longer joins to the full address anywhere, and is settled as tried, so no
//! pin comes back. A ticket place with nothing left (no site, no suburb, no
//! postcode) is taken off. Closed tickets are erased too: erasure is the one
//! writer a closed ticket's place admits.
//!
//! The ticket places' sync records name ids and flags only, before and
//! after, and the audit log records which columns changed, never their
//! values.

use std::collections::BTreeMap;

use chrono::Utc;
use diesel::prelude::*;
use diesel::sql_types::{Integer, Text};
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{contacts, locations, sites, ticket_places, PlaceError};
use crate::db::DbConnection;
use crate::models::{AddressText, Site, SiteLocation, SitePin, SyncOp, TicketPlace};
use crate::schema::sites as site_rows;
use crate::services::location::{normalise, NormalAddress};
use crate::sync::session::with_workspace_pinned;

/// What an erasure changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Erased {
    /// Residential sites coarsened and renamed.
    pub sites: usize,
    /// Ticket places coarsened or, with nothing left, taken off.
    pub ticket_places: usize,
    /// Sites the person stopped being a contact of.
    pub contacts: usize,
}

/// A person's home addresses, each in its normal form with the workspace
/// that holds it: a workspace's record of someone's home finds that home in
/// the same workspace alone.
#[derive(Debug, Default)]
pub(super) struct Homes(Vec<(i32, NormalAddress)>);

impl Homes {
    /// `person`'s home addresses the connection reads. One with no street
    /// says no more than an erasure keeps, so it finds nothing.
    fn of(conn: &mut DbConnection, person: Uuid) -> QueryResult<Self> {
        Ok(Self(
            crate::repository::user_contact::list_addresses(conn, person)?
                .iter()
                .filter(|a| a.address_type == "home")
                .map(|a| {
                    let address = normalise(&crate::repository::address_pins::fields(a));
                    (a.workspace_id, address)
                })
                .filter(|(_, a)| !a.street.is_empty())
                .collect(),
        ))
    }

    /// Whether `address`, held by `workspace_id`, is one of them.
    pub(super) fn hold<A: AddressText + ?Sized>(&self, workspace_id: i32, address: &A) -> bool {
        let address = normalise(&sites::address_fields(address));
        self.0
            .iter()
            .any(|(w, home)| *w == workspace_id && same_home(home, &address))
    }
}

/// Whether two addresses are one home: the same street, and the same
/// postcode, or the same suburb where either has no postcode. The region and
/// country are left out: people type an address without them.
fn same_home(a: &NormalAddress, b: &NormalAddress) -> bool {
    if a.street.is_empty() || a.street != b.street {
        return false;
    }
    if !a.postcode.is_empty() && !b.postcode.is_empty() {
        return a.postcode == b.postcode;
    }
    !a.locality.is_empty() && a.locality == b.locality
}

/// What one workspace's part of an erasure covers.
#[derive(Default)]
struct Tied {
    homes: Vec<Site>,
    places: Vec<TicketPlace>,
    contacts: Vec<i32>,
}

/// Erase from places what the erasure of `person` must not keep, in every
/// workspace `reader` reaches: purge's bypass connection reaches them all,
/// with [`PlaceReader::System`], and an erasure in place the one it is pinned
/// to. Run before anything clears the person from tickets, deletes their
/// addresses or deletes them: the ticket's requester, their home addresses
/// and `origin_person_uuid` (`ON DELETE SET NULL`) are the only handles. Each
/// workspace's changes go out in its own feed, pinned in turn, and the
/// caller's pin is put back. A person tied to no place changes nothing.
pub fn purge_person(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
) -> Result<Erased, PlaceError> {
    access::require_writer(reader)?;
    let addresses = Homes::of(conn, person)?;
    let homes = homes_of(conn, reader, person, &addresses)?;
    let home_ids: Vec<i32> = homes.iter().map(|s| s.id).collect();
    let places = ticket_places::tied_to(conn, reader, person, &home_ids, &addresses)?;
    let contacts = contacts::of_person(conn, reader, person)?;

    let mut by_workspace: BTreeMap<i32, Tied> = BTreeMap::new();
    for site in homes {
        by_workspace
            .entry(site.workspace_id)
            .or_default()
            .homes
            .push(site);
    }
    for place in places {
        by_workspace
            .entry(place.workspace_id)
            .or_default()
            .places
            .push(place);
    }
    for (workspace_id, contact) in contacts {
        by_workspace
            .entry(workspace_id)
            .or_default()
            .contacts
            .push(contact);
    }
    let mut erased = Erased::default();
    for (workspace_id, tied) in by_workspace {
        with_workspace_pinned(conn, workspace_id, |conn| -> Result<(), PlaceError> {
            for site in &tied.homes {
                erase_site(conn, reader, site)?;
            }
            for place in &tied.places {
                let home = place
                    .site_id
                    .and_then(|id| tied.homes.iter().find(|s| s.id == id))
                    .map(erased_name);
                ticket_places::erase(conn, reader, place, home)?;
            }
            contacts::remove(conn, reader, &tied.contacts)
        })?;
        erased.sites += tied.homes.len();
        erased.ticket_places += tied.places.len();
        erased.contacts += tied.contacts.len();
    }
    Ok(erased)
}

/// The residential sites that are `person`'s home: the ones whose resident
/// they are, and the ones with no resident at one of their home `addresses`.
fn homes_of(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
    addresses: &Homes,
) -> QueryResult<Vec<Site>> {
    let Some(query) = access::sites_query(reader) else {
        return Ok(Vec::new());
    };
    let found: Vec<Site> = query
        .filter(site_rows::residential.eq(true))
        .filter(
            site_rows::origin_person_uuid
                .eq(person)
                .or(site_rows::origin_person_uuid
                    .is_null()
                    .and(site_rows::street.is_not_null())),
        )
        .order(site_rows::id)
        .select(Site::as_select())
        .load(conn)?;
    Ok(found
        .into_iter()
        .filter(|s| s.origin_person_uuid == Some(person) || addresses.hold(s.workspace_id, s))
        .collect())
}

/// What an erased home is called: its number, and its suburb where it has
/// one. The number keeps two homes in one suburb apart, and the `#` keeps it
/// clear of names people give.
fn erased_name(site: &Site) -> String {
    match site
        .city
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        Some(suburb) => format!("Home #{}, {suburb}", site.id),
        None => format!("Home #{}", site.id),
    }
}

/// Coarsen a residential site to its suburb and postcode, clear its pin,
/// rename it and its rooms, clear what was written about them, and untie it
/// from the person. The names it left on moves, stand-ins and in its own
/// history follow. The workspace must be pinned.
fn erase_site(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site: &Site,
) -> Result<(), PlaceError> {
    let hash = sites::address_fields(&site.address_parts().coarsened()).address_hash();
    let site: Site = diesel::update(site_rows::table.find(site.id))
        .set((
            site_rows::name.eq(erased_name(site)),
            site_rows::code.eq(None::<String>),
            site_rows::notes.eq(None::<String>),
            site_rows::external_ref.eq(None::<String>),
            site_rows::street.eq(None::<String>),
            site_rows::address_hash.eq(hash.clone()),
            site_rows::origin_person_uuid.eq(None::<Uuid>),
            // Settled for what's left: never placed again.
            &SitePin {
                geocoded_at: Some(Utc::now()),
                geocoded_hash: hash,
                ..SitePin::none()
            },
        ))
        .returning(Site::as_returning())
        .get_result(conn)?;
    // emit::record fires inside emit_site.
    sites::emit_site(conn, SyncOp::Update, "site.erased", &site)?;
    let rooms = locations::erase_rooms(conn, reader, site.id)?;
    diesel::sql_query("SELECT public.place_erase_labels($1)")
        .bind::<Integer, _>(site.id)
        .execute(conn)?;
    erase_history(conn, &site, &rooms)
}

/// Bring the home's earlier sync and audit rows to what is left of it: a
/// replayed event names it as it is now, with no address or pin from before
/// it was marked a home, and an audit row says when it changed and not what
/// it was called. Run last: the updates above write audit rows that hold the
/// old name. The workspace must be pinned.
fn erase_history(
    conn: &mut DbConnection,
    site: &Site,
    rooms: &[SiteLocation],
) -> Result<(), PlaceError> {
    history_of(conn, "site", "sites", site.id, &site.name)?;
    for room in rooms {
        history_of(conn, "site_location", "site_locations", room.id, &room.name)?;
    }
    Ok(())
}

/// One row's earlier sync rows (`aggregate`) and audit rows (`table`).
// place-reader-exempt: rewrites the history of a home its caller has just erased under its reader
fn history_of(
    conn: &mut DbConnection,
    aggregate: &str,
    table: &str,
    id: i32,
    name: &str,
) -> QueryResult<()> {
    // Only keys a row already has are written, so a delete keeps its shape.
    diesel::sql_query(
        "UPDATE public.sync_actions SET data = data || ( \
             SELECT COALESCE(jsonb_object_agg(k.key, \
                        CASE WHEN k.key = 'name' THEN to_jsonb($3::text) ELSE 'null'::jsonb END), \
                    '{}'::jsonb) \
             FROM jsonb_object_keys(data) AS k(key) \
             WHERE k.key IN ('name', 'code', 'address', 'latitude', 'longitude')) \
         WHERE workspace_id = nullif(current_setting('app.workspace_id', true), '')::integer \
           AND aggregate::text = $1 AND aggregate_id = $2 \
           AND jsonb_typeof(data) = 'object'",
    )
    .bind::<Text, _>(aggregate)
    .bind::<Text, _>(id.to_string())
    .bind::<Text, _>(name)
    .execute(conn)?;
    diesel::sql_query(
        "UPDATE public.audit_log \
         SET before_jsonb = before_jsonb - ARRAY['name', 'code', 'notes', 'external_ref'], \
             after_jsonb = after_jsonb - ARRAY['name', 'code', 'notes', 'external_ref'] \
         WHERE workspace_id = nullif(current_setting('app.workspace_id', true), '')::integer \
           AND table_name = $1 AND pk_text = $2",
    )
    .bind::<Text, _>(table)
    .bind::<Text, _>(id.to_string())
    .execute(conn)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AddressParts;

    fn address(street: &str, city: &str, postcode: &str, country: &str) -> AddressParts {
        let part = |s: &str| (!s.is_empty()).then(|| s.to_string());
        AddressParts {
            street: part(street),
            city: part(city),
            region: None,
            postal_code: part(postcode),
            country: part(country),
        }
    }

    fn homes(address: &AddressParts) -> Homes {
        Homes(vec![(1, normalise(&sites::address_fields(address)))])
    }

    #[test]
    fn a_home_is_found_however_its_address_was_typed() {
        let home = homes(&address("12 High St", "Windsor", "3181", "Australia"));
        for same in [
            address("12 high street", "WINDSOR", "3181", ""),
            // A suburb spelled another way, the postcode the same.
            address("12 High St.", "Prahran East", "3181", "AU"),
            address("12 High St", "Windsor", "", ""),
        ] {
            assert!(home.hold(1, &same), "{same:?}");
        }
        for other in [
            address("14 High St", "Windsor", "3181", "Australia"),
            address("12 High St", "Windsor", "4030", "Australia"),
            // A street alone could be anywhere.
            address("12 High St", "", "", ""),
            address("", "Windsor", "3181", "Australia"),
        ] {
            assert!(!home.hold(1, &other), "{other:?}");
        }
        assert!(
            !home.hold(2, &address("12 High St", "Windsor", "3181", "")),
            "another workspace's record of the same address isn't theirs to erase from here"
        );
    }
}
