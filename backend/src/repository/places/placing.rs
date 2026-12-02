//! Putting things in places: checking a target a reader names, naming a
//! place by its path, and finding a place from what a file or a person
//! typed (location 1.2, P6).
//!
//! An asset's place is written by `repository::asset_places`, which can't
//! read the place tables; everything it needs to know about a place comes
//! from here, through the same [`PlaceReader`] rule as every other read.
//!
//! A path names a place by its names only ("Head office › Level 2 › Comms
//! room"), never its address, so it may go into a move's label, a sync row
//! or an export.

use diesel::prelude::*;
use diesel::QueryResult;

use super::access::{self, PlaceReader};
use super::{locations, sites, PlaceError};
use crate::db::DbConnection;
use crate::models::{Site, SiteLocation};

/// What a path puts between a site and each location inside it.
pub const PATH_SEPARATOR: &str = " › ";

/// A place checked for a reader: a live site and, when given, a live
/// location inside it, with its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub site_id: i32,
    pub location_id: Option<i32>,
    pub label: String,
}

/// Refuse a write `reader` may not make, as "not found": a requester puts
/// nothing anywhere.
pub fn require_placer(reader: &PlaceReader) -> Result<(), PlaceError> {
    access::require_writer(reader)
}

/// The site `site_id`, and location `location_id` inside it, as somewhere to
/// put something now: both live and seen by `reader`. A location of another
/// site reads as not found, as one that doesn't exist does.
pub fn target(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    location_id: Option<i32>,
) -> Result<Target, PlaceError> {
    let site = sites::get(conn, reader, site_id)?.ok_or(PlaceError::NotFound)?;
    if site.archived_at.is_some() {
        return Err(PlaceError::Invalid {
            field: "site_id",
            message: "the site is archived".into(),
        });
    }
    let chain = match location_id {
        Some(id) => {
            let location = locations::get(conn, reader, id)?
                .filter(|l| l.site_id == site.id)
                .ok_or(PlaceError::NotFound)?;
            if location.archived_at.is_some() {
                return Err(PlaceError::Invalid {
                    field: "location_id",
                    message: "the location is archived".into(),
                });
            }
            ancestry(conn, reader, location)?
        }
        None => Vec::new(),
    };
    Ok(Target {
        site_id: site.id,
        location_id,
        label: path_of(&site, &chain),
    })
}

/// The path of `site_id` and `location_id` as `reader` sees them, archived
/// or not: `None` when the reader sees no such site. A location that has
/// gone leaves the site's name alone.
pub fn label(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    site_id: i32,
    location_id: Option<i32>,
) -> QueryResult<Option<String>> {
    let Some(site) = sites::get(conn, reader, site_id)? else {
        return Ok(None);
    };
    let chain = match location_id {
        Some(id) => match locations::get(conn, reader, id)?.filter(|l| l.site_id == site.id) {
            Some(location) => ancestry(conn, reader, location)?,
            None => Vec::new(),
        },
        None => Vec::new(),
    };
    Ok(Some(path_of(&site, &chain)))
}

/// `location` and the locations it sits inside, outermost first.
fn ancestry(
    conn: &mut DbConnection,
    reader: &PlaceReader,
    location: SiteLocation,
) -> QueryResult<Vec<SiteLocation>> {
    let mut chain = vec![location];
    // Eight levels at most; the bound keeps a damaged tree from looping.
    for _ in 0..8 {
        let Some(parent) = chain.last().and_then(|l| l.parent_id) else {
            break;
        };
        match locations::get(conn, reader, parent)? {
            Some(p) => chain.push(p),
            None => break,
        }
    }
    chain.reverse();
    Ok(chain)
}

fn path_of(site: &Site, chain: &[SiteLocation]) -> String {
    std::iter::once(site.name.as_str())
        .chain(chain.iter().map(|l| l.name.as_str()))
        .collect::<Vec<_>>()
        .join(PATH_SEPARATOR)
}

/// Why typed text names no one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindError {
    /// Nothing the reader sees answers to it.
    NotFound,
    /// It names an archived site or location.
    Archived,
    /// More than one location answers to it; a path picks one.
    Ambiguous(Vec<String>),
}

/// Every site and location a reader sees, read once, for work over many
/// rows: finding the place a file's cell names, and naming a place in a
/// cell an import finds again.
#[derive(Debug, Clone, Default)]
pub struct PlaceDirectory {
    sites: Vec<Site>,
    locations: Vec<SiteLocation>,
}

/// The sites and locations `reader` sees, archived ones too.
pub fn directory(conn: &mut DbConnection, reader: &PlaceReader) -> QueryResult<PlaceDirectory> {
    let sites = match access::sites_query(reader) {
        Some(query) => query.select(Site::as_select()).load(conn)?,
        None => Vec::new(),
    };
    let locations = match access::locations_query(reader) {
        Some(query) => query.select(SiteLocation::as_select()).load(conn)?,
        None => Vec::new(),
    };
    Ok(PlaceDirectory { sites, locations })
}

impl PlaceDirectory {
    /// Whether the reader sees no live site.
    pub fn has_no_live_site(&self) -> bool {
        self.sites.iter().all(|s| s.archived_at.is_some())
    }

    /// Every site the reader sees, archived ones too: what an import plans
    /// its rows against.
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    /// Every location the reader sees, archived ones too.
    pub fn locations(&self) -> &[SiteLocation] {
        &self.locations
    }

    /// The site `text` names: by code, ignoring case, else by the name of a
    /// live site.
    pub fn find_site(&self, text: &str) -> Result<&Site, FindError> {
        let wanted = text.trim().to_lowercase();
        if wanted.is_empty() {
            return Err(FindError::NotFound);
        }
        if let Some(site) = self
            .sites
            .iter()
            .find(|s| s.code.as_deref().map(str::to_lowercase).as_deref() == Some(wanted.as_str()))
        {
            return if site.archived_at.is_some() {
                Err(FindError::Archived)
            } else {
                Ok(site)
            };
        }
        let named: Vec<&Site> = self
            .sites
            .iter()
            .filter(|s| s.name.to_lowercase() == wanted)
            .collect();
        match named.iter().find(|s| s.archived_at.is_none()) {
            Some(site) => Ok(site),
            None if named.is_empty() => Err(FindError::NotFound),
            None => Err(FindError::Archived),
        }
    }

    /// The live location of `site_id` that `text` names: a path from the top
    /// of the site ("Level 2 > Comms room", `>` or `›` between levels), or
    /// the name of the one location of the site that has it.
    pub fn find_location(&self, site_id: i32, text: &str) -> Result<&SiteLocation, FindError> {
        let parts = split_path(text);
        if parts.is_empty() {
            return Err(FindError::NotFound);
        }
        let rows: Vec<&SiteLocation> = self
            .locations
            .iter()
            .filter(|l| l.site_id == site_id)
            .collect();
        let live: Vec<&SiteLocation> = rows
            .iter()
            .copied()
            .filter(|l| l.archived_at.is_none())
            .collect();

        // The path from the top of the site.
        let mut parent: Option<i32> = None;
        let mut found: Option<&SiteLocation> = None;
        for part in &parts {
            found = live
                .iter()
                .copied()
                .find(|l| l.parent_id == parent && l.name.to_lowercase() == *part);
            match found {
                Some(l) => parent = Some(l.id),
                None => break,
            }
        }
        if let Some(location) = found {
            return Ok(location);
        }

        // One name alone: the one location anywhere in the site that has it.
        if let [only] = parts.as_slice() {
            let named: Vec<&SiteLocation> = live
                .iter()
                .copied()
                .filter(|l| l.name.to_lowercase() == *only)
                .collect();
            match named.as_slice() {
                [one] => return Ok(one),
                [] => {}
                many => {
                    let mut paths: Vec<String> = many.iter().map(|l| self.inside_path(l)).collect();
                    paths.sort();
                    return Err(FindError::Ambiguous(paths));
                }
            }
            if rows
                .iter()
                .any(|l| l.archived_at.is_some() && l.name.to_lowercase() == *only)
            {
                return Err(FindError::Archived);
            }
        }
        Err(FindError::NotFound)
    }

    /// A site as a cell names it for an import to find again: its code,
    /// else its name.
    pub fn site_cell(&self, site_id: i32) -> Option<String> {
        self.sites
            .iter()
            .find(|s| s.id == site_id)
            .map(|s| s.code.clone().unwrap_or_else(|| s.name.clone()))
    }

    /// A location as a cell names it: its path inside its site ("Level 2 ›
    /// Comms room").
    pub fn location_cell(&self, location_id: i32) -> Option<String> {
        self.locations
            .iter()
            .find(|l| l.id == location_id)
            .map(|l| self.inside_path(l))
    }

    /// A location's path inside its site.
    fn inside_path(&self, location: &SiteLocation) -> String {
        let mut names = vec![location.name.as_str()];
        let mut parent = location.parent_id;
        for _ in 0..8 {
            let Some(p) = parent.and_then(|id| self.locations.iter().find(|l| l.id == id)) else {
                break;
            };
            names.push(p.name.as_str());
            parent = p.parent_id;
        }
        names.reverse();
        names.join(PATH_SEPARATOR)
    }
}

/// Split a typed path into its names, lowercased: `>` or `›` between
/// levels.
fn split_path(text: &str) -> Vec<String> {
    path_names(text)
        .into_iter()
        .map(|part| part.to_lowercase())
        .collect()
}

/// The names of a typed path as typed, trimmed: `>` or `›` between levels
/// ("Level 2 > Comms room"). Empty levels are dropped.
pub fn path_names(text: &str) -> Vec<String> {
    text.split(['>', '›'])
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_path_splits_on_either_arrow() {
        assert_eq!(
            split_path(" Level 2 > Comms room ›Rack 3 "),
            vec!["level 2", "comms room", "rack 3"]
        );
        assert_eq!(split_path(" > "), Vec::<String>::new());
    }
}
