//! What purge keeps of a person's home (location 1.2, decision A15).
//!
//! The link between a person and their home is what's personal. A place
//! that is a business (a ticket place linked to a site that isn't
//! residential, or one staff marked "this is a business") is kept whole.
//! What is tied to the purged person and is someone's home is coarsened to
//! its suburb and postcode (with its region and country), its street and
//! pin cleared:
//!
//! - **their residential sites:** the sites made from their home address
//!   (`origin_person_uuid`), and the own pins of the rooms inside them;
//! - **residential ticket places tied to them:** copied from their address
//!   (`origin_person_uuid`), linked to one of their residential sites, or an
//!   unnamed address on a ticket they requested.
//!
//! Each coarsened address gets the hash of what is left, so the old hash no
//! longer joins to the full address anywhere, and is settled as tried, so no
//! pin comes back. A ticket place with nothing left (no site, no suburb, no
//! postcode) is taken off. Closed tickets are erased too: erasure is the one
//! writer a closed ticket's place admits.
//!
//! The sync records name ids and flags only, before and after, and the audit
//! log records which columns changed, never their values, so nothing of the
//! address outlives the purge in either.

use std::collections::BTreeMap;

use chrono::Utc;
use diesel::prelude::*;
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{sites, ticket_places, PlaceError};
use crate::db::DbConnection;
use crate::models::{AddressText, Site, SitePin, SyncOp, TicketPlace};
use crate::schema::sites as site_rows;
use crate::sync::session::with_workspace_pinned;

/// What an erasure changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Erased {
    /// Residential sites coarsened.
    pub sites: usize,
    /// Ticket places coarsened or, with nothing left, taken off.
    pub ticket_places: usize,
}

/// Coarsen what the erasure of `person` must not keep, in every workspace
/// `reader` reaches: purge's bypass connection reaches them all, with
/// [`PlaceReader::System`]. Run first in `purge_user`, before anything clears
/// the person from tickets or deletes them: the ticket's requester and
/// `origin_person_uuid` (`ON DELETE SET NULL`) are the only handles. Each
/// workspace's changes go out in its own feed, pinned in turn, and the
/// caller's pin is put back. A person tied to no place changes nothing.
pub fn purge_person(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
) -> Result<Erased, PlaceError> {
    access::require_writer(reader)?;
    let Some(query) = access::sites_query(reader) else {
        return Ok(Erased::default());
    };
    let homes: Vec<Site> = query
        .filter(site_rows::residential.eq(true))
        .filter(site_rows::origin_person_uuid.eq(person))
        .order(site_rows::id)
        .select(Site::as_select())
        .load(conn)?;
    let home_ids: Vec<i32> = homes.iter().map(|s| s.id).collect();
    let places = ticket_places::tied_to(conn, reader, person, &home_ids)?;
    if homes.is_empty() && places.is_empty() {
        return Ok(Erased::default());
    }

    let mut by_workspace: BTreeMap<i32, (Vec<Site>, Vec<TicketPlace>)> = BTreeMap::new();
    for site in homes {
        by_workspace
            .entry(site.workspace_id)
            .or_default()
            .0
            .push(site);
    }
    for place in places {
        by_workspace
            .entry(place.workspace_id)
            .or_default()
            .1
            .push(place);
    }
    let mut erased = Erased::default();
    for (workspace_id, (homes, places)) in by_workspace {
        with_workspace_pinned(conn, workspace_id, |conn| -> Result<(), PlaceError> {
            for site in &homes {
                erase_site(conn, reader, site)?;
            }
            for place in &places {
                ticket_places::erase(conn, reader, place)?;
            }
            Ok(())
        })?;
        erased.sites += homes.len();
        erased.ticket_places += places.len();
    }
    Ok(erased)
}

/// Coarsen a residential site to its suburb and postcode, clear its pin and
/// its rooms' pins, and untie it from the person. Its name stays. The
/// workspace must be pinned.
fn erase_site(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site: &Site,
) -> Result<(), PlaceError> {
    let hash = sites::address_fields(&site.address_parts().coarsened()).address_hash();
    let site: Site = diesel::update(site_rows::table.find(site.id))
        .set((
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
    super::locations::erase_pins(conn, reader, site.id)?;
    Ok(())
}
