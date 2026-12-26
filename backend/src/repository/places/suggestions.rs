//! Places from what assets already say: the free-text location strings
//! assets carry, with how many carry each, and making locations of a site
//! ([`from_text`]), or a site of its own ([`site_from_text`]), from the ones
//! someone picks, or sending a string's assets to a site that already has
//! its name ([`to_site`]).
//!
//! The text stays on each asset as its note. Moving those assets into the new
//! place is the asset move ledger's (`asset_places::place_from_text`); both
//! answer the assets that carry each string so that step can take them, in
//! the same transaction.

use std::collections::HashSet;

use diesel::QueryResult;
use uuid::Uuid;

use super::access::{self, PlaceReader};
use super::locations::{self, Placed};
use super::sites::{self, SiteInput};
use super::PlaceError;
use crate::db::DbConnection;
use crate::models::Site;

/// The most strings one call turns into locations.
pub const FROM_TEXT_MAX: usize = 200;

/// A location string assets carry, trimmed, and how many carry it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Suggestion {
    pub text: String,
    pub asset_count: i64,
}

/// A location made (or found) from a string, with the assets carrying it.
#[derive(Debug, Clone)]
pub struct FromText {
    pub text: String,
    pub placed: Placed,
    pub asset_ids: Vec<i32>,
}

/// The location strings assets carry, by name. Staff only: anyone else gets
/// none.
pub fn location_suggestions(
    conn: &mut DbConnection,
    reader: &PlaceReader,
) -> QueryResult<Vec<Suggestion>> {
    if !reader.sees_everything() {
        return Ok(Vec::new());
    }
    Ok(
        crate::repository::assets::list_asset_locations(conn, None, None)?
            .into_iter()
            .map(|s| Suggestion {
                text: s.location,
                asset_count: s.asset_count,
            })
            .collect(),
    )
}

/// Make a location of `site_id` (under `parent_id`, or at its top level)
/// for each of `texts`, reusing a live one of the same name. Strings that
/// differ only in case make one location. Answers each with the
/// assets whose location text is that string.
pub fn from_text(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    parent_id: Option<i32>,
    texts: &[String],
    created_by: Option<Uuid>,
) -> Result<Vec<FromText>, PlaceError> {
    access::require_writer(reader)?;
    if texts.len() > FROM_TEXT_MAX {
        return Err(PlaceError::Invalid {
            field: "texts",
            message: format!("at most {FROM_TEXT_MAX} strings at once"),
        });
    }
    let mut seen = HashSet::new();
    let texts: Vec<&str> = texts
        .iter()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty() && seen.insert(t.to_lowercase()))
        .collect();
    if texts.is_empty() {
        return Err(PlaceError::Required("texts"));
    }
    // One outline of top-level names under the parent: the same tree write,
    // lock and events as typing them.
    let outline: Vec<_> = texts
        .iter()
        .map(|t| crate::services::places::outline::OutlineNode {
            name: t.to_string(),
            children: Vec::new(),
        })
        .collect();
    let placed = locations::create_outline(conn, reader, site_id, parent_id, &outline, created_by)?;
    let wanted: Vec<String> = texts.iter().map(|t| t.to_string()).collect();
    let carriers = crate::repository::assets::ids_by_location_text(conn, &wanted)?;
    Ok(texts
        .into_iter()
        .zip(placed)
        .map(|(text, placed)| {
            let key = text.to_lowercase();
            FromText {
                text: text.to_string(),
                asset_ids: carriers
                    .iter()
                    .filter(|(t, _)| t.to_lowercase() == key)
                    .map(|(_, id)| *id)
                    .collect(),
                placed,
            }
        })
        .collect())
}

/// A site made from a string, with the assets carrying it.
#[derive(Debug, Clone)]
pub struct SiteFromText {
    pub text: String,
    pub site: Site,
    pub asset_ids: Vec<i32>,
}

/// Make a site from `text`, a string assets carry: `input` as given, named
/// from the text when its name is blank, with `pin` set by hand when given.
/// Answers the site with the assets whose location text is that string in
/// any case. A site of that name already live is refused (`NameTaken`), as
/// any new site of that name is.
pub fn site_from_text(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    text: &str,
    mut input: SiteInput,
    pin: Option<(f64, f64)>,
) -> Result<SiteFromText, PlaceError> {
    access::require_writer(reader)?;
    let text = text.trim();
    if text.is_empty() {
        return Err(PlaceError::Required("text"));
    }
    if input.name.trim().is_empty() {
        input.name = text.to_string();
    }
    let mut site = sites::create(conn, reader, input)?;
    if let Some((latitude, longitude)) = pin {
        site = sites::set_pin(conn, reader, site.id, latitude, longitude)?;
    }
    let asset_ids = crate::repository::assets::ids_by_location_text(conn, &[text.to_string()])?
        .into_iter()
        .map(|(_, id)| id)
        .collect();
    Ok(SiteFromText {
        text: text.to_string(),
        site,
        asset_ids,
    })
}

/// The site `site_id`, for the assets carrying `text` to move to the site
/// itself: a string that already names a site, which [`site_from_text`]
/// refuses as a taken name. Answers the site with the assets whose location
/// text is that string in any case; moving them is the caller's
/// (`asset_places::place_from_text`, with no location). Staff only: anyone
/// else, and a site the reader can't see, read as a site that doesn't
/// exist.
pub fn to_site(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    text: &str,
) -> Result<SiteFromText, PlaceError> {
    access::require_writer(reader)?;
    let site = sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
    let text = text.trim();
    if text.is_empty() {
        return Err(PlaceError::Required("text"));
    }
    let asset_ids = crate::repository::assets::ids_by_location_text(conn, &[text.to_string()])?
        .into_iter()
        .map(|(_, id)| id)
        .collect();
    Ok(SiteFromText {
        text: text.to_string(),
        site,
        asset_ids,
    })
}
