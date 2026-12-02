//! Who may read and write which place: the one enforcement point.
//!
//! Every function in `repository::places` takes a [`PlaceReader`], and the
//! place tables are read nowhere else (`tests/it/places_reader_lint.rs`), so
//! the REST routes, the sync snapshot, the delta and live stream, the
//! capability flags and the export all answer from the rule below.
//!
//! The rule as 1.2.0 ships it (architecture section 6.3):
//!
//! | Reader    | Sites and locations | Contacts and notes | Ticket places |
//! |-----------|---------------------|--------------------|---------------|
//! | Staff     | every one           | every one          | every one     |
//! | Requester | none                | none               | none          |
//! | System    | every one           | every one          | every one     |
//!
//! Clients (P14) and the portal (P16) open a requester's own client's
//! non-residential sites to them; that is a change to [`sites_query`],
//! [`locations_query`] and [`sees_row`] alone, with the viewer's clients
//! resolved into the [`ClientSet`] they already carry. Contacts and notes
//! stay staff only whatever the reader. A ticket's place then reaches a
//! requester only on their own visible ticket, only when it is a site they
//! see, and as text ([`ticket_places_query`]); an unnamed address on a
//! ticket stays staff only for every requester. Staff see a ticket's place
//! as they see the ticket, which for an agent is every ticket.
//!
//! A place the reader can't see is "not found", never "belongs to someone
//! else": every refusal here is [`super::PlaceError::NotFound`] or an empty
//! list.

use std::collections::BTreeSet;

use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::QueryResult;
use uuid::Uuid;

use super::PlaceError;
use crate::db::DbConnection;
use crate::extractors::AuthContext;
use crate::models::SyncAggregate;
use crate::schema::{site_contacts, site_locations, sites, ticket_places};

/// The clients whose places a requester may see. Empty until clients exist
/// (P14); a person then belongs to at most one, but readers take a set so a
/// link table later changes one function.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientSet(BTreeSet<i32>);

impl ClientSet {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn contains(&self, client_id: i32) -> bool {
        self.0.contains(&client_id)
    }
}

/// Who is reading places. A required argument of every function in
/// `repository::places`: there is no unfiltered read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceReader {
    /// Anyone who can handle tickets: every place in the workspace.
    Staff,
    /// Anyone else: the places their clients make visible, which in 1.2.0 is
    /// none.
    Requester { user: Uuid, clients: ClientSet },
    /// Jobs, the archive and purge: every place. Named so its use shows in
    /// review.
    System,
}

impl PlaceReader {
    /// The reader a request's caller is.
    pub fn from_auth(auth: &AuthContext) -> Self {
        Self::for_person(auth.user_uuid, auth.can_handle_tickets())
    }

    /// The reader `user` is, given whether they are staff here. The sync
    /// paths, which know the viewer's tier but hold no `AuthContext`, build
    /// theirs with this.
    pub fn for_person(user: Uuid, is_staff: bool) -> Self {
        if is_staff {
            Self::Staff
        } else {
            Self::Requester {
                user,
                clients: ClientSet::default(),
            }
        }
    }

    /// Every place, with what only staff see: notes, contacts, residential
    /// addresses and the export.
    pub fn sees_everything(&self) -> bool {
        matches!(self, Self::Staff | Self::System)
    }
}

/// Refuse a write `reader` may not make, as "not found": a requester can't
/// name a site they can't see, and in 1.2.0 sees none.
pub(super) fn require_writer(reader: &PlaceReader) -> Result<(), PlaceError> {
    if reader.sees_everything() {
        Ok(())
    } else {
        Err(PlaceError::NotFound)
    }
}

/// The sites `reader` may see, as a query to narrow further. `None` when it
/// sees none, so a read returns nothing without asking the database.
pub(super) fn sites_query<'a>(reader: &PlaceReader) -> Option<sites::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => Some(sites::table.into_boxed()),
        PlaceReader::Requester { .. } => None,
    }
}

/// Whether `reader` may see any place at all. Search leaves place documents
/// out of the query of a reader who can't, so hits they could never be given
/// take none of its result slots; the hits that remain still pass
/// `search::visible`. False for a requester in 1.2.0; it follows
/// [`sites_query`] when clients open sites to requesters (P14).
pub fn sees_any_place(reader: &PlaceReader) -> bool {
    sites_query(reader).is_some()
}

/// The locations `reader` may see: those inside a site it sees.
pub(super) fn locations_query<'a>(
    reader: &PlaceReader,
) -> Option<site_locations::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => Some(site_locations::table.into_boxed()),
        PlaceReader::Requester { .. } => None,
    }
}

/// The contacts `reader` may see: staff only, whatever the site.
pub(super) fn contacts_query<'a>(
    reader: &PlaceReader,
) -> Option<site_contacts::BoxedQuery<'a, Pg>> {
    reader
        .sees_everything()
        .then(|| site_contacts::table.into_boxed())
}

/// The ticket places `reader` may see: every one for staff and the system,
/// none for a requester in 1.2.0 (unnamed addresses on tickets stay staff
/// only for every requester, and the portal shows no place until P16).
pub(super) fn ticket_places_query<'a>(
    reader: &PlaceReader,
) -> Option<ticket_places::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => Some(ticket_places::table.into_boxed()),
        PlaceReader::Requester { .. } => None,
    }
}

/// Which sites a reader sees, for rows elsewhere that name one: an asset's
/// place, a move, a record's snapshot. Built once per request or batch with
/// [`site_sight`], so projecting many rows asks the database once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SiteSight {
    /// Every site: staff and the system.
    All,
    /// These sites only. Empty for a requester in 1.2.0.
    Only(BTreeSet<i32>),
}

impl SiteSight {
    /// No site at all: what a viewer gets when their reader couldn't be
    /// resolved.
    pub fn none() -> Self {
        Self::Only(BTreeSet::new())
    }

    /// Whether a row naming site `site_id` may name it to this reader.
    pub fn sees(&self, site_id: i32) -> bool {
        match self {
            Self::All => true,
            Self::Only(ids) => ids.contains(&site_id),
        }
    }

    /// Whether a row naming the sites in `site_ids` (each optional) may name
    /// all of them.
    pub fn sees_all_of(&self, site_ids: &[Option<i32>]) -> bool {
        site_ids.iter().flatten().all(|id| self.sees(*id))
    }
}

/// The sites `reader` sees, for projecting rows that name them. Staff and
/// the system see every site without a query; a requester sees none in
/// 1.2.0, also without one.
pub fn site_sight(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<SiteSight> {
    if reader.sees_everything() {
        return Ok(SiteSight::All);
    }
    let Some(query) = sites_query(reader) else {
        return Ok(SiteSight::none());
    };
    Ok(SiteSight::Only(
        query
            .select(sites::id)
            .load::<i32>(conn)?
            .into_iter()
            .collect(),
    ))
}

/// Whether `reader` receives a sync record of `aggregate`: the bootstrap, the
/// delta and the live stream ask this for each place row. Not a place
/// aggregate: false.
pub fn sees_row(reader: &PlaceReader, aggregate: SyncAggregate) -> bool {
    match aggregate {
        SyncAggregate::Site | SyncAggregate::SiteLocation => match reader {
            PlaceReader::Staff | PlaceReader::System => true,
            PlaceReader::Requester { .. } => false,
        },
        SyncAggregate::SiteContact => reader.sees_everything(),
        // The record names ids only, but even that says where a requester's
        // job is: staff only until the portal shows places.
        SyncAggregate::TicketPlace => match reader {
            PlaceReader::Staff | PlaceReader::System => true,
            PlaceReader::Requester { .. } => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requester() -> PlaceReader {
        PlaceReader::for_person(Uuid::nil(), false)
    }

    #[test]
    fn staff_and_system_see_every_place_and_requesters_none() {
        for reader in [PlaceReader::Staff, PlaceReader::System] {
            assert!(reader.sees_everything());
            assert!(sites_query(&reader).is_some());
            assert!(locations_query(&reader).is_some());
            assert!(contacts_query(&reader).is_some());
            assert!(ticket_places_query(&reader).is_some());
            assert!(require_writer(&reader).is_ok());
            for agg in [
                SyncAggregate::Site,
                SyncAggregate::SiteLocation,
                SyncAggregate::SiteContact,
                SyncAggregate::TicketPlace,
            ] {
                assert!(sees_row(&reader, agg), "{agg:?}");
            }
        }
        let r = requester();
        assert!(!r.sees_everything());
        assert!(!sees_any_place(&r));
        assert!(sees_any_place(&PlaceReader::Staff));
        assert!(sites_query(&r).is_none());
        assert!(locations_query(&r).is_none());
        assert!(contacts_query(&r).is_none());
        assert!(ticket_places_query(&r).is_none());
        assert!(matches!(require_writer(&r), Err(PlaceError::NotFound)));
        for agg in [
            SyncAggregate::Site,
            SyncAggregate::SiteLocation,
            SyncAggregate::SiteContact,
            SyncAggregate::TicketPlace,
        ] {
            assert!(!sees_row(&r, agg), "{agg:?}");
        }
    }

    #[test]
    fn a_sight_names_the_sites_it_holds() {
        assert!(SiteSight::All.sees(7));
        assert!(!SiteSight::none().sees(7));
        let some = SiteSight::Only(BTreeSet::from([7]));
        assert!(some.sees_all_of(&[Some(7), None]));
        assert!(!some.sees_all_of(&[Some(7), Some(8)]));
        assert!(SiteSight::none().sees_all_of(&[None, None]));
    }

    #[test]
    fn a_record_that_isnt_a_place_is_no_place_readers_business() {
        assert!(!sees_row(&PlaceReader::Staff, SyncAggregate::Ticket));
    }

    #[test]
    fn the_caller_is_staff_when_they_handle_tickets() {
        let me = Uuid::now_v7();
        let agent = AuthContext::test_context(me, "technician", vec![]);
        assert_eq!(PlaceReader::from_auth(&agent), PlaceReader::Staff);
        let member = AuthContext::test_context(me, "member", vec![]);
        assert_eq!(
            PlaceReader::from_auth(&member),
            PlaceReader::Requester {
                user: me,
                clients: ClientSet::default()
            }
        );
    }
}
