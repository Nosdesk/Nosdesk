//! Where someone works (location 1.2): a site on their profile here, and
//! optionally a location inside it (`user_profiles.site_id`, `location_id`).
//! A ticket's card suggests it first ([`super::ticket_suggestion`]); staff
//! set it on the person's page and the people import sets it from a file.
//!
//! What a person may work at is decided once, in [`check`]:
//!
//! - never a home: a residential site is where someone lives;
//! - with a client, only a site of that client or a site with no client;
//! - with no client, any other site.
//!
//! The location must be inside the site. Choosing takes a live site and a
//! live location, as moving an asset does. Archiving the site later keeps
//! the work site; the card's suggestion skips it while it is archived.
//!
//! A person's client is written in one place
//! (`clients::write_person_client`), which calls [`clear_unfit`] in the same
//! transaction: a work site that no longer fits the new client is cleared
//! there, whatever changed the client (staff, a domain, an import).
//!
//! A site's client and home marker are written in one place too
//! (`sites::update`), which calls [`clear_unfit_at`] in the same
//! transaction: when the site moves to another client, or becomes a home,
//! the people who no longer fit it stop working there. So [`fits`] holds
//! for every person after any write, to the person or to the site.

use std::collections::HashMap;

use diesel::prelude::*;
use diesel::QueryResult;
use serde::Serialize;
use serde_json::json;
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::{locations, sites, PlaceError};
use crate::db::DbConnection;
use crate::models::Site;
use crate::schema::sites as site_rows;
use crate::schema::user_profiles;

/// Where someone works: a site, and a location inside it. Both `None` when
/// nothing is set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct WorkSite {
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
}

impl WorkSite {
    pub fn at(site_id: i32, location_id: Option<i32>) -> Self {
        Self {
            site_id: Some(site_id),
            location_id,
        }
    }
}

/// Why a home is refused.
pub const HOME_REFUSED: &str =
    "A home can't be where someone works. Choose a site that isn't a home.";
/// Why another client's site is refused.
pub const OTHER_CLIENT_REFUSED: &str =
    "That site belongs to another client. Choose a site of this person's client, or one with no client.";

/// Whether a site whose client is `owner` fits a person whose client is
/// `theirs`: the same client, or a site with no client, or a person with
/// none. A home fits no one.
pub fn fits(owner: Option<i32>, residential: bool, theirs: Option<i32>) -> bool {
    if residential {
        return false;
    }
    match (owner, theirs) {
        (Some(owner), Some(theirs)) => owner == theirs,
        _ => true,
    }
}

/// Refuse `site` as where a person whose client is `theirs` works, saying
/// why: a home, or another client's site.
pub fn check(site: &Site, theirs: Option<i32>) -> Result<(), PlaceError> {
    if site.residential {
        return Err(PlaceError::Invalid {
            field: "site_id",
            message: HOME_REFUSED.into(),
        });
    }
    if !fits(site.client_id, false, theirs) {
        return Err(PlaceError::Invalid {
            field: "site_id",
            message: OTHER_CLIENT_REFUSED.into(),
        });
    }
    Ok(())
}

/// Where each of `people` works here, for a reader who sees everything:
/// staff and the system. Anyone else is told nothing. People with no work
/// site are left out.
pub fn of_people(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    people: &[Uuid],
) -> QueryResult<HashMap<Uuid, WorkSite>> {
    if !reader.sees_everything() || people.is_empty() {
        return Ok(HashMap::new());
    }
    Ok(user_profiles::table
        .filter(
            user_profiles::workspace_id
                .nullable()
                .eq(crate::repository::pinned_workspace().nullable()),
        )
        .filter(user_profiles::user_uuid.eq_any(people))
        .filter(user_profiles::site_id.is_not_null())
        .select((
            user_profiles::user_uuid,
            user_profiles::site_id,
            user_profiles::location_id,
        ))
        .load::<(Uuid, Option<i32>, Option<i32>)>(conn)?
        .into_iter()
        .map(|(person, site_id, location_id)| {
            (
                person,
                WorkSite {
                    site_id,
                    location_id,
                },
            )
        })
        .collect())
}

/// Where `person` works here, as [`of_people`] reads it.
pub fn of(conn: &mut DbConnection, reader: &PlaceReader, person: Uuid) -> QueryResult<WorkSite> {
    Ok(of_people(conn, reader, &[person])?
        .remove(&person)
        .unwrap_or_default())
}

/// The site `site_id`, and location `location_id` inside it, as somewhere a
/// person whose client is `theirs` may work: live, seen by `reader`, and
/// passing [`check`]. A refusal names the field it is about.
pub fn target(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    location_id: Option<i32>,
    theirs: Option<i32>,
) -> Result<WorkSite, PlaceError> {
    let site = sites::get(conn, reader, site_id)?.ok_or_else(|| PlaceError::Invalid {
        field: "site_id",
        message: "no such site".into(),
    })?;
    if site.archived_at.is_some() {
        return Err(PlaceError::Invalid {
            field: "site_id",
            message: "the site is archived".into(),
        });
    }
    if let Some(id) = location_id {
        let location = locations::get(conn, reader, id)?
            .filter(|l| l.site_id == site.id)
            .ok_or_else(|| PlaceError::Invalid {
                field: "location_id",
                message: "that location isn't inside the site".into(),
            })?;
        if location.archived_at.is_some() {
            return Err(PlaceError::Invalid {
                field: "location_id",
                message: "the location is archived".into(),
            });
        }
    }
    check(&site, theirs)?;
    Ok(WorkSite::at(site.id, location_id))
}

/// Set where `person` works here: a site, and optionally a location inside
/// it, or nothing (`site_id` `None`). Staff and the system only; a requester
/// is answered as a place that doesn't exist. `person` must be one of the
/// workspace's people. The person's profile row is locked while their
/// client is read, so a client changing at the same moment waits and then
/// clears what no longer fits. Answers where they work now and whether it
/// changed.
pub fn set(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
    site_id: Option<i32>,
    location_id: Option<i32>,
) -> Result<(WorkSite, bool), PlaceError> {
    access::require_writer(reader)?;
    if site_id.is_none() && location_id.is_some() {
        return Err(PlaceError::Required("site_id"));
    }
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Err(PlaceError::UnknownPerson);
    };
    if !crate::repository::directory::people_among(conn, workspace_id, &[person])?.contains(&person)
    {
        return Err(PlaceError::UnknownPerson);
    }
    conn.transaction(|conn| {
        if let Some(site_id) = site_id {
            // The site before the person, as its writer takes them
            // (`sites::update`): a change to its client or marker at the
            // same moment either commits first, and is checked here, or
            // waits for this write and then clears the person if they no
            // longer fit.
            hold_site(conn, site_id)?;
            ensure_profile(conn, person)?;
        }
        let Some((client, current)) = locked_profile(conn, person)? else {
            // No profile and nothing to set.
            return Ok((WorkSite::default(), false));
        };
        let next = match site_id {
            Some(site_id) => target(conn, reader, site_id, location_id, client)?,
            None => WorkSite::default(),
        };
        let changed = write(conn, workspace_id, person, current, next)?;
        Ok((next, changed))
    })
}

/// Hold the site `site_id` still until the transaction ends, so its client
/// and marker can't change while someone is set to work there. Nothing
/// when there is no such site; [`target`] refuses it after.
fn hold_site(conn: &mut DbConnection, site_id: i32) -> QueryResult<()> {
    site_rows::table
        .find(site_id)
        .for_share()
        .select(site_rows::id)
        .first::<i32>(conn)
        .optional()?;
    Ok(())
}

/// Make `person`'s profile row here when they have none, as the client
/// writer does.
// place-reader-exempt: part of the one writer of where someone works, behind its reader check
fn ensure_profile(conn: &mut DbConnection, person: Uuid) -> QueryResult<()> {
    diesel::insert_into(user_profiles::table)
        .values((
            user_profiles::user_uuid.eq(person),
            user_profiles::custom_fields.eq(json!({})),
            user_profiles::directory_synced.eq(false),
        ))
        .on_conflict((user_profiles::workspace_id, user_profiles::user_uuid))
        .do_nothing()
        .execute(conn)?;
    Ok(())
}

/// `person`'s client and work site here, their row locked until the
/// transaction ends. `None` when they have no profile row.
// place-reader-exempt: part of the one writer of where someone works, behind its reader check
fn locked_profile(
    conn: &mut DbConnection,
    person: Uuid,
) -> QueryResult<Option<(Option<i32>, WorkSite)>> {
    let row: Option<(Option<i32>, Option<i32>, Option<i32>)> = user_profiles::table
        .filter(user_profiles::user_uuid.eq(person))
        .for_no_key_update()
        .select((
            user_profiles::client_id,
            user_profiles::site_id,
            user_profiles::location_id,
        ))
        .first(conn)
        .optional()?;
    Ok(row.map(|(client, site_id, location_id)| {
        (
            client,
            WorkSite {
                site_id,
                location_id,
            },
        )
    }))
}

/// Write `next` as where `person` works, when it differs from `current`,
/// and send their row again (`user.updated`), which carries it to staff.
// place-reader-exempt: the one writer of where someone works, reached only through functions that check their reader
fn write(
    conn: &mut DbConnection,
    workspace_id: i32,
    person: Uuid,
    current: WorkSite,
    next: WorkSite,
) -> QueryResult<bool> {
    if current == next {
        return Ok(false);
    }
    diesel::update(user_profiles::table.filter(user_profiles::user_uuid.eq(person)))
        .set((
            user_profiles::site_id.eq(next.site_id),
            user_profiles::location_id.eq(next.location_id),
        ))
        .execute(conn)?;
    crate::repository::users::emit_user_updated_in(conn, workspace_id, person)?;
    Ok(true)
}

/// Whether a work site whose client is `owner` stays when a person's
/// client changes from `before` to `after`: not when it was the old
/// client's site, and not when it doesn't [`fit`](fits) the new client. A
/// site with no client stays.
pub fn stays(
    owner: Option<i32>,
    residential: bool,
    before: Option<i32>,
    after: Option<i32>,
) -> bool {
    let was_the_old_clients = owner.is_some() && owner == before && before != after;
    !was_the_old_clients && fits(owner, residential, after)
}

/// After `person`'s client here changed from `before` to `after`: clear
/// where they work unless it [`stays`]. Runs in the client writer's
/// transaction, before it sends the person's row, so that one
/// `user.updated` carries both changes. Staff and the system only. Answers
/// whether it cleared anything.
// sync-audit-only: the client writer that calls it sends the person's user.updated in the same transaction
pub(super) fn clear_unfit(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    person: Uuid,
    before: Option<i32>,
    after: Option<i32>,
) -> QueryResult<bool> {
    if !reader.sees_everything() {
        return Ok(false);
    }
    let site_id: Option<i32> = user_profiles::table
        .filter(user_profiles::user_uuid.eq(person))
        .select(user_profiles::site_id)
        .first::<Option<i32>>(conn)
        .optional()?
        .flatten();
    let Some(site_id) = site_id else {
        return Ok(false);
    };
    let site: Option<(Option<i32>, bool)> = site_rows::table
        .find(site_id)
        .select((site_rows::client_id, site_rows::residential))
        .first(conn)
        .optional()?;
    if site.is_some_and(|(owner, residential)| stays(owner, residential, before, after)) {
        return Ok(false);
    }
    diesel::update(user_profiles::table.filter(user_profiles::user_uuid.eq(person)))
        .set((
            user_profiles::site_id.eq(None::<i32>),
            user_profiles::location_id.eq(None::<i32>),
        ))
        .execute(conn)?;
    Ok(true)
}

/// After `site`'s client or home marker changed, as saved: clear where
/// anyone works there who no longer [fits](fits) it, and send each one's
/// row again (`user.updated`). Runs in the site writer's transaction
/// (`sites::update`), with the site locked; each person's row is locked
/// before it is read, so a client changing at the same moment is read as
/// it commits. Staff and the system only. Answers the people cleared.
// sync-audit-only: each person cleared goes out through users::emit_user_updated_in, which records their user.updated
pub(super) fn clear_unfit_at(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site: &Site,
) -> QueryResult<Vec<Uuid>> {
    if !reader.sees_everything() {
        return Ok(Vec::new());
    }
    let Some(workspace_id) = crate::sync::session::current_workspace_id(conn)? else {
        return Ok(Vec::new());
    };
    let people: Vec<(Uuid, Option<i32>)> = user_profiles::table
        .filter(user_profiles::site_id.eq(site.id))
        .for_no_key_update()
        .select((user_profiles::user_uuid, user_profiles::client_id))
        .load(conn)?;
    let unfit: Vec<Uuid> = people
        .into_iter()
        .filter(|(_, theirs)| !fits(site.client_id, site.residential, *theirs))
        .map(|(person, _)| person)
        .collect();
    if unfit.is_empty() {
        return Ok(unfit);
    }
    diesel::update(
        user_profiles::table
            .filter(user_profiles::user_uuid.eq_any(&unfit))
            .filter(user_profiles::site_id.eq(site.id)),
    )
    .set((
        user_profiles::site_id.eq(None::<i32>),
        user_profiles::location_id.eq(None::<i32>),
    ))
    .execute(conn)?;
    for person in &unfit {
        crate::repository::users::emit_user_updated_in(conn, workspace_id, *person)?;
    }
    Ok(unfit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_fits_its_own_clients_people_and_anyone_without_a_client() {
        // Their client's site, and a site with no client.
        assert!(fits(Some(1), false, Some(1)));
        assert!(fits(None, false, Some(1)));
        // Someone with no client may work at any site but a home.
        assert!(fits(Some(2), false, None));
        assert!(fits(None, false, None));
        // Another client's site, and a home, fit no one.
        assert!(!fits(Some(2), false, Some(1)));
        assert!(!fits(None, true, None));
        assert!(!fits(Some(1), true, Some(1)));
    }

    #[test]
    fn a_client_change_takes_the_old_clients_site_and_what_no_longer_fits() {
        // The old client's site goes, to another client or to none.
        assert!(!stays(Some(1), false, Some(1), Some(2)));
        assert!(!stays(Some(1), false, Some(1), None));
        // Another client's site goes once the person has a client.
        assert!(!stays(Some(2), false, None, Some(1)));
        // A site with no client stays; so does the new client's own site.
        assert!(stays(None, false, Some(1), Some(2)));
        assert!(stays(Some(2), false, Some(1), Some(2)));
        // A home never stays.
        assert!(!stays(None, true, None, Some(1)));
    }
}
