//! Who may read and write which place: the one enforcement point.
//!
//! Every function in `repository::places` takes a [`PlaceReader`], and the
//! place tables are read nowhere else (`tests/it/places_reader_lint.rs`), so
//! the REST routes, the sync snapshot, the delta and live stream, the
//! capability flags, search and the export all answer from the rule below.
//!
//! The rule (architecture section 6.3, with clients, P14):
//!
//! | Reader    | Sites and locations | Clients | Contacts, notes | Ticket places |
//! |-----------|---------------------|---------|-----------------|---------------|
//! | Staff     | every one           | every one | every one     | every one     |
//! | Requester | their client's      | their own | none          | in the portal, their own tickets' at their client's sites, as text |
//! | System    | every one           | every one | every one     | every one     |
//!
//! A requester's sites, in full:
//!
//! - a non-residential site whose client is theirs
//!   ([`own_clients`]: the client their profile here names);
//! - while the workspace has no clients at all, a non-residential site with
//!   no client, so an internal IT team's people see their own offices with
//!   nobody setting clients up. Once a client exists those sites are staff
//!   only, so a site someone forgot to assign can't reach every new contact
//!   (decision A8). Archived clients count: the workspace has started using
//!   clients;
//! - a residential site only for the person it was made from.
//!
//! The viewer's clients are read in each query rather than once per
//! request, so a change to someone's client, or the workspace's first
//! client, holds from the next read on, a live stream's included. A link
//! table that let someone belong to several clients would change
//! [`own_clients`] alone.
//!
//! What a requester sees of a site is its name, code, kind, status and
//! address (`sites::requester_json`); notes, contacts, timelines and briefs
//! stay staff only whatever the reader. A ticket's place reaches a
//! requester through the portal alone, and only as text: on a ticket they
//! requested, when it is linked to a site of theirs that isn't a home
//! ([`requester_ticket_places_query`]). The one place a requester writes is
//! the portal's Where field on their own new request, from that same set of
//! sites ([`portal_sites_query`], P16). Staff see a ticket's place as they
//! see the ticket, which for an agent is every ticket. No staff scoping by
//! client in 1.2 (decision A14).
//!
//! A place the reader can't see is "not found", never "belongs to someone
//! else": every refusal here is [`super::PlaceError::NotFound`] or an empty
//! list.

use std::collections::BTreeSet;

use diesel::dsl::{exists, not};
use diesel::pg::Pg;
use diesel::prelude::*;
use diesel::QueryResult;
use uuid::Uuid;

use super::PlaceError;
use crate::db::DbConnection;
use crate::extractors::AuthContext;
use crate::models::SyncAggregate;
use crate::schema::{
    clients, site_contacts, site_locations, sites, ticket_places, tickets, user_profiles,
};

/// Who is reading places. A required argument of every function in
/// `repository::places`: there is no unfiltered read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceReader {
    /// Anyone who can handle tickets: every place in the workspace.
    Staff,
    /// Anyone else: the places their client makes visible, and a home made
    /// from their own address.
    Requester { user: Uuid },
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
            Self::Requester { user }
        }
    }

    /// Every place, with what only staff see: notes, contacts, residential
    /// addresses and the export.
    pub fn sees_everything(&self) -> bool {
        matches!(self, Self::Staff | Self::System)
    }
}

/// The clients `user` belongs to in the pinned workspace, as a subquery: the
/// one their profile names. "The viewer's clients" is a set everywhere it is
/// read, so a link table later changes this function alone.
fn own_clients<'a>(
    user: Uuid,
) -> user_profiles::BoxedQuery<'a, Pg, diesel::sql_types::Nullable<diesel::sql_types::Integer>> {
    user_profiles::table
        .filter(user_profiles::user_uuid.eq(user))
        .filter(user_profiles::client_id.is_not_null())
        .select(user_profiles::client_id)
        .into_boxed()
}

/// The clients `reader` belongs to: `None` for staff and the system, who
/// stand for every client; a requester's own, archived ones included (an
/// archived client's people keep what it gave them). What requester asset
/// visibility's `client` setting shows a requester the assets of
/// (`repository::assets::asset_sight`).
pub fn own_client_ids(
    conn: &mut DbConnection,
    reader: &PlaceReader,
) -> QueryResult<Option<BTreeSet<i32>>> {
    let PlaceReader::Requester { user } = reader else {
        return Ok(None);
    };
    Ok(Some(
        own_clients(*user)
            .load::<Option<i32>>(conn)?
            .into_iter()
            .flatten()
            .collect(),
    ))
}

/// Refuse a write `reader` may not make, as "not found": a requester writes
/// no place here, their client's included. Their one write, the portal's
/// Where field on a new request of their own, has its own gate
/// (`ticket_places::place_new_request`, P16).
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
        PlaceReader::Requester { user } => {
            // Row security pins every table here to the reader's workspace,
            // so "no clients" is this workspace's.
            let no_clients = not(exists(clients::table.select(clients::id)));
            let business = sites::residential.eq(false).and(
                sites::client_id
                    .eq_any(own_clients(*user))
                    .or(sites::client_id.is_null().and(no_clients)),
            );
            let their_home = sites::residential
                .eq(true)
                .and(sites::origin_person_uuid.eq(*user));
            Some(sites::table.filter(business.or(their_home)).into_boxed())
        }
    }
}

/// Whether `reader` may see any live place or client at all. Search leaves
/// place documents out of the query of a reader who can't, so hits they
/// could never be given take none of its result slots; the hits that remain
/// still pass `search::visible`.
pub fn sees_any_place(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<bool> {
    if reader.sees_everything() {
        return Ok(true);
    }
    let Some(sites) = sites_query(reader) else {
        return Ok(false);
    };
    let site = sites
        .filter(sites::archived_at.is_null())
        .select(sites::id)
        .first::<i32>(conn)
        .optional()?;
    if site.is_some() {
        return Ok(true);
    }
    let Some(clients) = clients_query(reader) else {
        return Ok(false);
    };
    Ok(clients
        .filter(clients::archived_at.is_null())
        .select(clients::id)
        .first::<i32>(conn)
        .optional()?
        .is_some())
}

/// The locations `reader` may see: those inside a site it sees.
pub(super) fn locations_query<'a>(
    reader: &PlaceReader,
) -> Option<site_locations::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => Some(site_locations::table.into_boxed()),
        PlaceReader::Requester { .. } => {
            let seen = sites_query(reader)?.select(sites::id);
            Some(
                site_locations::table
                    .filter(site_locations::site_id.eq_any(seen))
                    .into_boxed(),
            )
        }
    }
}

/// The clients `reader` may see: every one for staff and the system, their
/// own for a requester, who is given its name and code only
/// (`clients::requester_json`).
pub(super) fn clients_query<'a>(reader: &PlaceReader) -> Option<clients::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => Some(clients::table.into_boxed()),
        PlaceReader::Requester { user } => Some(
            clients::table
                .filter(clients::id.nullable().eq_any(own_clients(*user)))
                .into_boxed(),
        ),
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
/// none for a requester (unnamed addresses on tickets stay staff only for
/// every requester, and a ticket's site reaches its requester only once the
/// portal shows it, P16).
pub(super) fn ticket_places_query<'a>(
    reader: &PlaceReader,
) -> Option<ticket_places::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Staff | PlaceReader::System => Some(ticket_places::table.into_boxed()),
        PlaceReader::Requester { .. } => None,
    }
}

/// The sites a requester names in the portal (P16): those they see that
/// aren't homes, archived ones included (the caller offers only live ones,
/// and a ticket keeps showing a site archived since). Their home, the one
/// residential site they see, stays off the portal: a home on a ticket is
/// staff's to place (decision A9). `None` for staff and the system, who
/// don't read places through the portal.
pub(super) fn portal_sites_query<'a>(reader: &PlaceReader) -> Option<sites::BoxedQuery<'a, Pg>> {
    match reader {
        PlaceReader::Requester { .. } => {
            Some(sites_query(reader)?.filter(sites::residential.eq(false)))
        }
        PlaceReader::Staff | PlaceReader::System => None,
    }
}

/// The places of a requester's own tickets that the portal shows them, as
/// text (P16, decision A9): on a ticket they requested, linked to a site of
/// [`portal_sites_query`], with a copy not marked a home. An unnamed
/// address, a dropped pin, a home and a site they can't see stay staff
/// only, whoever placed them, as do the places of tickets they only take
/// part in or see through their domain. `None` for staff and the system,
/// who read every ticket's place through [`ticket_places_query`].
pub(super) fn requester_ticket_places_query<'a>(
    reader: &PlaceReader,
) -> Option<ticket_places::BoxedQuery<'a, Pg>> {
    let PlaceReader::Requester { user } = reader else {
        return None;
    };
    let seen = portal_sites_query(reader)?.select(sites::id.nullable());
    let theirs = tickets::table
        .filter(tickets::requester_uuid.eq(*user))
        .select(tickets::id);
    Some(
        ticket_places::table
            .filter(ticket_places::site_id.eq_any(seen))
            .filter(ticket_places::residential.eq(false))
            .filter(ticket_places::ticket_id.eq_any(theirs))
            .into_boxed(),
    )
}

/// Which sites a reader sees, for rows elsewhere that name one: an asset's
/// place, a move, a record's snapshot, a sync record. Built once per request
/// or batch with [`site_sight`], so projecting many rows asks the database
/// once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SiteSight {
    /// Every site: staff and the system.
    All,
    /// These sites only: a requester's, archived ones included.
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
/// the system see every site without a query; a requester's are read once.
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

/// Which places a sync viewer may be sent: the sites and clients they see.
/// Resolved once per batch, so each record's decision asks nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceSight {
    pub sites: SiteSight,
    /// The clients they see; `None` for every one.
    pub clients: Option<BTreeSet<i32>>,
    /// Staff: contacts and ticket places too.
    pub staff: bool,
}

impl PlaceSight {
    /// Nothing: what a viewer gets when their sight couldn't be read.
    pub fn none() -> Self {
        Self {
            sites: SiteSight::none(),
            clients: Some(BTreeSet::new()),
            staff: false,
        }
    }

    /// Everything: staff and the system.
    pub fn all() -> Self {
        Self {
            sites: SiteSight::All,
            clients: None,
            staff: true,
        }
    }

    /// Whether client `id` is one this viewer sees.
    pub fn sees_client(&self, id: i32) -> bool {
        self.clients.as_ref().is_none_or(|ids| ids.contains(&id))
    }
}

/// What `reader` may be sent of places, read once for a batch of sync
/// records.
pub fn place_sight(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<PlaceSight> {
    if reader.sees_everything() {
        return Ok(PlaceSight::all());
    }
    let sites = site_sight(conn, reader)?;
    let clients = match clients_query(reader) {
        Some(query) => query
            .select(clients::id)
            .load::<i32>(conn)?
            .into_iter()
            .collect(),
        None => BTreeSet::new(),
    };
    Ok(PlaceSight {
        sites,
        clients: Some(clients),
        staff: false,
    })
}

/// One place record as sync decides it: its kind, its id, and the site a
/// location is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceRecord {
    pub aggregate: SyncAggregate,
    pub id: Option<i32>,
    /// `site_id` of a `site_location` record.
    pub site_id: Option<i32>,
}

/// Whether a viewer with `sight` receives `record`: the bootstrap, the delta
/// and the live stream ask this for each place row. A site, a location in it
/// and a client go to whoever sees them; contacts and ticket places to staff
/// alone (a ticket place names ids only, but even that says where a
/// requester's job is). Not a place record: false.
pub fn sees_row(sight: &PlaceSight, record: PlaceRecord) -> bool {
    match record.aggregate {
        SyncAggregate::Site
        | SyncAggregate::SiteLocation
        | SyncAggregate::Client
        | SyncAggregate::SiteContact
        | SyncAggregate::TicketPlace
            if sight.staff =>
        {
            true
        }
        SyncAggregate::Site => record.id.is_some_and(|id| sight.sites.sees(id)),
        SyncAggregate::SiteLocation => record.site_id.is_some_and(|id| sight.sites.sees(id)),
        SyncAggregate::Client => record.id.is_some_and(|id| sight.sees_client(id)),
        SyncAggregate::SiteContact | SyncAggregate::TicketPlace => sight.staff,
        _ => false,
    }
}

/// Whether a place record a viewer may not see is sent to them as a delete
/// naming only its id, so a client that held it drops it: a site moved to
/// another client, or no longer the workspace's own once it has clients.
/// Records only staff ever receive are never retracted.
pub fn retracts(aggregate: SyncAggregate) -> bool {
    matches!(
        aggregate,
        SyncAggregate::Site | SyncAggregate::SiteLocation | SyncAggregate::Client
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requester() -> PlaceReader {
        PlaceReader::for_person(Uuid::nil(), false)
    }

    #[test]
    fn staff_and_system_see_every_place() {
        for reader in [PlaceReader::Staff, PlaceReader::System] {
            assert!(reader.sees_everything());
            assert!(sites_query(&reader).is_some());
            assert!(locations_query(&reader).is_some());
            assert!(clients_query(&reader).is_some());
            assert!(contacts_query(&reader).is_some());
            assert!(ticket_places_query(&reader).is_some());
            assert!(require_writer(&reader).is_ok());
            // The portal's queries are a requester's alone.
            assert!(portal_sites_query(&reader).is_none());
            assert!(requester_ticket_places_query(&reader).is_none());
        }
    }

    #[test]
    fn a_requester_reads_through_the_client_rule_and_writes_nothing() {
        let r = requester();
        assert!(!r.sees_everything());
        assert!(sites_query(&r).is_some(), "their client's sites");
        assert!(locations_query(&r).is_some(), "inside those sites");
        assert!(clients_query(&r).is_some(), "their own client");
        assert!(contacts_query(&r).is_none());
        assert!(ticket_places_query(&r).is_none());
        assert!(matches!(require_writer(&r), Err(PlaceError::NotFound)));
        // In the portal: their client's sites, and their own tickets' places
        // at them.
        assert!(portal_sites_query(&r).is_some());
        assert!(requester_ticket_places_query(&r).is_some());
    }

    #[test]
    fn sync_sends_what_the_sight_holds() {
        let all = PlaceSight::all();
        let record = |aggregate, id, site_id| PlaceRecord {
            aggregate,
            id,
            site_id,
        };
        for agg in [
            SyncAggregate::Site,
            SyncAggregate::SiteLocation,
            SyncAggregate::SiteContact,
            SyncAggregate::TicketPlace,
            SyncAggregate::Client,
        ] {
            assert!(sees_row(&all, record(agg, Some(1), Some(1))), "{agg:?}");
        }
        let acme = PlaceSight {
            sites: SiteSight::Only(BTreeSet::from([7])),
            clients: Some(BTreeSet::from([3])),
            staff: false,
        };
        assert!(sees_row(&acme, record(SyncAggregate::Site, Some(7), None)));
        assert!(!sees_row(&acme, record(SyncAggregate::Site, Some(8), None)));
        assert!(sees_row(
            &acme,
            record(SyncAggregate::SiteLocation, Some(70), Some(7))
        ));
        assert!(!sees_row(
            &acme,
            record(SyncAggregate::SiteLocation, Some(80), Some(8))
        ));
        assert!(!sees_row(
            &acme,
            record(SyncAggregate::SiteLocation, Some(80), None)
        ));
        assert!(sees_row(
            &acme,
            record(SyncAggregate::Client, Some(3), None)
        ));
        assert!(!sees_row(
            &acme,
            record(SyncAggregate::Client, Some(4), None)
        ));
        for agg in [SyncAggregate::SiteContact, SyncAggregate::TicketPlace] {
            assert!(!sees_row(&acme, record(agg, Some(1), Some(7))), "{agg:?}");
        }
        let none = PlaceSight::none();
        assert!(!sees_row(&none, record(SyncAggregate::Site, Some(7), None)));
        assert!(!sees_row(
            &none,
            record(SyncAggregate::Client, Some(3), None)
        ));
    }

    #[test]
    fn only_records_a_requester_can_hold_are_retracted() {
        assert!(retracts(SyncAggregate::Site));
        assert!(retracts(SyncAggregate::SiteLocation));
        assert!(retracts(SyncAggregate::Client));
        assert!(!retracts(SyncAggregate::SiteContact));
        assert!(!retracts(SyncAggregate::TicketPlace));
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
        let record = PlaceRecord {
            aggregate: SyncAggregate::Ticket,
            id: Some(1),
            site_id: None,
        };
        assert!(!sees_row(&PlaceSight::all(), record));
    }

    #[test]
    fn the_caller_is_staff_when_they_handle_tickets() {
        let me = Uuid::now_v7();
        let agent = AuthContext::test_context(me, "technician", vec![]);
        assert_eq!(PlaceReader::from_auth(&agent), PlaceReader::Staff);
        let member = AuthContext::test_context(me, "member", vec![]);
        assert_eq!(
            PlaceReader::from_auth(&member),
            PlaceReader::Requester { user: me }
        );
    }
}
