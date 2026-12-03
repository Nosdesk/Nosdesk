//! What of an asset reaches someone who isn't staff. A kind marks an
//! attribute `staffOnly` (a purchase cost on a workspace that shows
//! requesters its assets); every place an asset leaves the server for a
//! viewer who isn't staff passes it through [`for_viewer`]: the REST routes,
//! the sync snapshot, delta and live stream, and the export.
//!
//! The purchase cost is staff only too, and leaves with the staff-only
//! attributes.
//!
//! **Places.** An asset's place keys (`site_id` and `location_id`, where it
//! is; `home_site_id` and `home_location_id`, where it usually lives) reach a
//! viewer only when the places rule lets them see that site
//! (`repository::places::access::site_sight`, carried here as a
//! [`SiteSight`]); otherwise each pair reads null. The free-text `location`
//! reads null too when the asset is at a site the viewer can't see, so the
//! note can't name what the keys hold back (decision A18). An asset with no
//! site keeps its text as before.
//!
//! The rule is an allowlist: a viewer who isn't staff gets only the keys
//! their asset's kind declares and doesn't mark staff only. A value the kind
//! no longer declares (a field removed with its values left in place), an
//! asset whose kind is gone, and kinds that couldn't be read all give
//! nothing.
//!
//! The kinds are read per request or batch rather than cached: they are a
//! handful of rows, and a read can't go stale on another server after a kind
//! is saved.

use std::collections::{HashMap, HashSet};

use diesel::QueryResult;
use serde_json::Value;

use crate::db::DbConnection;
use crate::models::{Asset, AssetKind};
use crate::repository::asset_kinds as kind_repo;
use crate::repository::places::{access, PlaceReader, SiteSight};

/// The attribute keys a viewer gets of each kind's assets.
#[derive(Debug, Clone)]
pub enum VisibleAttributes {
    /// Every attribute: staff.
    Everything,
    /// None: the kinds couldn't be read.
    Nothing,
    /// Per kind slug, the keys it declares and doesn't mark staff only,
    /// beside every key some kind marks staff only, and the sites whose
    /// assets' places the viewer gets.
    Declared {
        by_kind: HashMap<String, HashSet<String>>,
        staff_only: HashSet<String>,
        sites: SiteSight,
    },
}

impl VisibleAttributes {
    /// Every attribute: for staff.
    pub fn everything() -> Self {
        Self::Everything
    }

    /// No attribute, for when the kinds couldn't be read.
    pub fn nothing() -> Self {
        Self::Nothing
    }

    /// From `(kind slug, attribute schema)` pairs.
    pub fn from_schemas<'a>(kinds: impl IntoIterator<Item = (&'a str, &'a Value)>) -> Self {
        let mut by_kind = HashMap::new();
        let mut staff_only = HashSet::new();
        for (slug, schema) in kinds {
            let mut shown = HashSet::new();
            if let Some(props) = schema.get("properties").and_then(Value::as_object) {
                for (key, prop) in props {
                    if is_staff_only(prop) {
                        staff_only.insert(key.clone());
                    } else {
                        shown.insert(key.clone());
                    }
                }
            }
            by_kind.insert(slug.to_string(), shown);
        }
        Self::Declared {
            by_kind,
            staff_only,
            sites: SiteSight::none(),
        }
    }

    /// The same attributes, with the places of the sites `sites` names.
    pub fn with_sites(self, sites: SiteSight) -> Self {
        match self {
            Self::Declared {
                by_kind,
                staff_only,
                ..
            } => Self::Declared {
                by_kind,
                staff_only,
                sites,
            },
            other => other,
        }
    }

    /// From a workspace's kinds.
    pub fn from_kinds(kinds: &[AssetKind]) -> Self {
        Self::from_schemas(kinds.iter().map(|k| (k.slug.as_str(), &k.attribute_schema)))
    }

    /// The pinned workspace's kinds.
    pub fn load(conn: &mut DbConnection) -> QueryResult<Self> {
        Ok(Self::from_kinds(&kind_repo::list_kinds(conn)?))
    }

    /// What a viewer gets: every attribute for staff, the declared ones that
    /// aren't staff only for anyone else, none when the kinds can't be read.
    /// No place for anyone but staff: a caller that knows its reader asks
    /// [`Self::for_reader`].
    pub fn for_viewer(conn: &mut DbConnection, is_staff: bool) -> Self {
        if is_staff {
            return Self::everything();
        }
        Self::load(conn).unwrap_or_else(|e| {
            tracing::error!(error = %e, "asset kinds unreadable; keeping every attribute back");
            Self::nothing()
        })
    }

    /// What `reader` gets: as [`Self::for_viewer`] for staff or not, with
    /// the places of the sites the places rule lets them see. A sight that
    /// can't be read gives no place.
    pub fn for_reader(conn: &mut DbConnection, reader: &PlaceReader) -> Self {
        if reader.sees_everything() {
            return Self::everything();
        }
        let sites = access::site_sight(conn, reader).unwrap_or_else(|e| {
            tracing::error!(error = %e, "sites unreadable; keeping every asset place back");
            SiteSight::none()
        });
        Self::for_viewer(conn, false).with_sites(sites)
    }

    /// Whether a viewer gets the place keys of an asset at site `site_id`.
    pub fn sees_site(&self, site_id: i32) -> bool {
        match self {
            Self::Everything => true,
            Self::Nothing => false,
            Self::Declared { sites, .. } => sites.sees(site_id),
        }
    }

    /// The sites whose assets' location text a filter may read for this
    /// viewer, beside every asset with no site: `None` for staff, every
    /// asset.
    pub fn location_text_sites(&self) -> Option<Vec<i32>> {
        match self {
            Self::Everything => None,
            Self::Nothing => Some(Vec::new()),
            Self::Declared { sites, .. } => match sites {
                SiteSight::All => None,
                SiteSight::Only(ids) => Some(ids.iter().copied().collect()),
            },
        }
    }

    /// Whether a viewer gets `key` of an asset of `kind`.
    pub fn shows(&self, kind: &str, key: &str) -> bool {
        match self {
            Self::Everything => true,
            Self::Nothing => false,
            Self::Declared { by_kind, .. } => by_kind.get(kind).is_some_and(|k| k.contains(key)),
        }
    }

    /// The kinds whose assets this viewer gets `key` of, so an order or a
    /// filter by it reads only those and says nothing of a value they don't
    /// get (a staff-only one, one a kind no longer declares, one of a kind
    /// that's gone). `None` for staff: every asset. Empty when the kinds
    /// can't be read.
    pub fn kinds_showing(&self, key: &str) -> Option<Vec<String>> {
        match self {
            Self::Everything => None,
            Self::Nothing => Some(Vec::new()),
            Self::Declared { by_kind, .. } => {
                let mut kinds: Vec<String> = by_kind
                    .iter()
                    .filter(|(_, shown)| shown.contains(key))
                    .map(|(slug, _)| slug.clone())
                    .collect();
                kinds.sort();
                Some(kinds)
            }
        }
    }

    /// Whether the viewer gets the staff-only columns (the purchase cost):
    /// staff only.
    pub fn shows_staff_fields(&self) -> bool {
        matches!(self, Self::Everything)
    }

    /// `attributes` of an asset of `kind` with only what the viewer gets.
    pub fn strip(&self, kind: &str, attributes: &mut Value) {
        let Some(map) = attributes.as_object_mut() else {
            return;
        };
        match self {
            Self::Everything => {}
            Self::Nothing => map.clear(),
            Self::Declared { by_kind, .. } => match by_kind.get(kind) {
                Some(shown) => map.retain(|key, _| shown.contains(key)),
                None => map.clear(),
            },
        }
    }
}

fn is_staff_only(prop: &Value) -> bool {
    prop.get("staffOnly").and_then(Value::as_bool) == Some(true)
}

/// The properties of a schema marked `staffOnly`.
pub fn staff_only_properties(schema: &Value) -> HashSet<String> {
    schema
        .get("properties")
        .and_then(Value::as_object)
        .map(|props| {
            props
                .iter()
                .filter(|(_, prop)| is_staff_only(prop))
                .map(|(key, _)| key.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// The place key pairs of an asset: where it is, and where it usually
/// lives. The first pair's site also hides the free-text location.
const PLACE_PAIRS: [(&str, &str); 2] = [
    ("site_id", "location_id"),
    ("home_site_id", "home_location_id"),
];

/// An asset as JSON with only the place keys `visible` gives: each pair whose
/// site the viewer can't see reads null, and so does the location text when
/// it is the asset's own site.
fn places_for_viewer(asset: &mut Value, visible: &VisibleAttributes) {
    let Some(fields) = asset.as_object_mut() else {
        return;
    };
    // Whose equipment it is goes with where it is: a viewer who isn't staff
    // gets the client only of an asset at a site they see.
    let client_shown = visible.shows_staff_fields()
        || fields
            .get("site_id")
            .and_then(Value::as_i64)
            .and_then(|id| i32::try_from(id).ok())
            .is_some_and(|id| visible.sees_site(id));
    if !client_shown {
        if let Some(v) = fields.get_mut("client_id") {
            *v = Value::Null;
        }
    }
    for (i, (site, location)) in PLACE_PAIRS.iter().enumerate() {
        let site_id = fields.get(*site).and_then(Value::as_i64);
        let Some(site_id) = site_id else {
            continue;
        };
        let shown = i32::try_from(site_id).is_ok_and(|id| visible.sees_site(id));
        if !shown {
            for key in [*site, *location] {
                if let Some(v) = fields.get_mut(key) {
                    *v = Value::Null;
                }
            }
            if i == 0 {
                if let Some(text) = fields.get_mut("location") {
                    *text = Value::Null;
                }
            }
        }
    }
}

/// An asset as JSON (a REST response or a sync row, which carry `kind` and
/// `attributes`) with only the attributes and places `visible` gives, and no
/// purchase cost unless it gives the staff-only fields.
pub fn for_viewer(asset: &mut Value, visible: &VisibleAttributes) {
    if !visible.shows_staff_fields() {
        if let Some(fields) = asset.as_object_mut() {
            fields.remove(crate::services::assets::purchase_cost::FIELD);
        }
    }
    places_for_viewer(asset, visible);
    let kind = asset
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if let Some(attributes) = asset.get_mut("attributes") {
        visible.strip(&kind, attributes);
    }
}

/// Asset rows embedded in a response for `reader`, who isn't staff (a
/// ticket's devices): only the assets the workspace shows them
/// (`repository::assets::asset_sight`: every one, their client's, or none),
/// each without its notes, its purchase cost and the attributes its kind
/// keeps for staff, with the places and client of an asset at a site their
/// client opens to them, as the asset routes give them. A setting that
/// can't be read shows none.
pub fn requester_rows(conn: &mut DbConnection, reader: &PlaceReader, rows: &mut Vec<Asset>) {
    let sight = crate::repository::assets::asset_sight(conn, reader).unwrap_or_else(|e| {
        tracing::error!(error = %e, "asset visibility unreadable; showing no asset");
        crate::repository::assets::AssetSight::none()
    });
    sight.retain(rows, |a| a.client_id);
    if rows.is_empty() {
        return;
    }
    let visible = VisibleAttributes::for_reader(conn, reader);
    for row in rows.iter_mut() {
        row.notes = None;
        row_for_viewer(row, &visible);
    }
}

/// An asset row with only the attributes and places `visible` gives, and no
/// purchase cost unless it gives the staff-only fields.
pub fn row_for_viewer(asset: &mut Asset, visible: &VisibleAttributes) {
    if !visible.shows_staff_fields() {
        asset.purchase_cost_minor = None;
        asset.purchase_cost_currency = None;
        if !asset.site_id.is_some_and(|id| visible.sees_site(id)) {
            asset.client_id = None;
        }
    }
    if asset.site_id.is_some_and(|id| !visible.sees_site(id)) {
        asset.site_id = None;
        asset.location_id = None;
        asset.location = None;
    }
    if asset.home_site_id.is_some_and(|id| !visible.sees_site(id)) {
        asset.home_site_id = None;
        asset.home_location_id = None;
    }
    visible.strip(&asset.kind, &mut asset.attributes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn visible() -> VisibleAttributes {
        let laptop = json!({
            "type": "object",
            "properties": {
                "cost": { "type": "object", "format": "money", "staffOnly": true },
                "colour": { "type": "string" },
                "po": { "type": "string", "staffOnly": false }
            }
        });
        let van = json!({ "type": "object", "properties": { "rego": { "type": "string" } } });
        VisibleAttributes::from_schemas([("laptop", &laptop), ("van", &van)])
    }

    #[test]
    fn a_viewer_gets_only_what_the_kind_declares_and_shows() {
        let mut asset = json!({
            "kind": "laptop",
            "attributes": {
                "cost": { "amount": "10.00", "currency": "AUD" },
                "colour": "red",
                "po": "P1",
                "removed_field": "left behind"
            }
        });
        for_viewer(&mut asset, &visible());
        assert_eq!(asset["attributes"], json!({ "colour": "red", "po": "P1" }));

        // Another kind's key of the same name is its own.
        let mut van = json!({ "kind": "van", "attributes": { "cost": "x", "rego": "ABC" } });
        for_viewer(&mut van, &visible());
        assert_eq!(van["attributes"], json!({ "rego": "ABC" }));
        assert_eq!(visible().kinds_showing("cost"), Some(vec![]));
        assert_eq!(
            visible().kinds_showing("rego"),
            Some(vec!["van".to_string()])
        );
        assert_eq!(
            visible().kinds_showing("colour"),
            Some(vec!["laptop".to_string()])
        );
        assert_eq!(
            VisibleAttributes::everything().kinds_showing("anything"),
            None
        );
        assert!(visible().shows("laptop", "colour"));
        assert!(!visible().shows("laptop", "cost"));
    }

    #[test]
    fn the_purchase_cost_reaches_staff_only() {
        let cost = json!({ "amount": "10.00", "currency": "AUD", "amount_minor": 1000 });
        let mut asset = json!({ "kind": "van", "attributes": {}, "purchase_cost": cost });
        for_viewer(&mut asset, &VisibleAttributes::everything());
        assert_eq!(asset["purchase_cost"], cost);
        for_viewer(&mut asset, &visible());
        assert!(asset.get("purchase_cost").is_none());
        let mut again = json!({ "kind": "van", "attributes": {}, "purchase_cost": cost });
        for_viewer(&mut again, &VisibleAttributes::nothing());
        assert!(again.get("purchase_cost").is_none());
    }

    #[test]
    fn a_place_reaches_a_viewer_only_with_its_site() {
        let placed = json!({
            "kind": "van", "attributes": {}, "location": "Studio B",
            "site_id": 7, "location_id": 70, "home_site_id": 8, "home_location_id": null
        });
        // Staff get everything.
        let mut asset = placed.clone();
        for_viewer(&mut asset, &VisibleAttributes::everything());
        assert_eq!(asset, placed);
        // A requester who sees no site: every place key and the text go.
        let mut asset = placed.clone();
        for_viewer(&mut asset, &visible());
        for key in ["site_id", "location_id", "home_site_id", "location"] {
            assert_eq!(asset[key], Value::Null, "{key}");
        }
        // A sight of the home site alone keeps that pair only.
        let mut asset = placed.clone();
        let sight = SiteSight::Only([8].into_iter().collect());
        for_viewer(&mut asset, &visible().with_sites(sight));
        assert_eq!(asset["site_id"], Value::Null);
        assert_eq!(asset["location"], Value::Null);
        assert_eq!(asset["home_site_id"], json!(8));
        // An asset with no site keeps its text.
        let mut loose =
            json!({ "kind": "van", "attributes": {}, "location": "Shed", "site_id": null });
        for_viewer(&mut loose, &VisibleAttributes::nothing());
        assert_eq!(loose["location"], json!("Shed"));
        assert_eq!(visible().location_text_sites(), Some(vec![]));
        assert_eq!(VisibleAttributes::everything().location_text_sites(), None);
    }

    #[test]
    fn an_unknown_kind_or_no_kinds_give_nothing() {
        let mut gone = json!({ "kind": "deleted", "attributes": { "colour": "red" } });
        for_viewer(&mut gone, &visible());
        assert_eq!(gone["attributes"], json!({}));

        let none_read = VisibleAttributes::from_schemas([]);
        let mut asset = json!({ "kind": "laptop", "attributes": { "colour": "red" } });
        for_viewer(&mut asset, &none_read);
        assert_eq!(asset["attributes"], json!({}));
    }

    #[test]
    fn staff_get_everything_and_a_failed_read_gives_nothing() {
        let attributes = json!({ "cost": 1, "colour": "red", "stray": true });
        let mut asset = json!({ "kind": "deleted", "attributes": attributes });
        for_viewer(&mut asset, &VisibleAttributes::everything());
        assert_eq!(asset["attributes"], attributes);
        for_viewer(&mut asset, &VisibleAttributes::nothing());
        assert_eq!(asset["attributes"], json!({}));
        assert_eq!(
            VisibleAttributes::nothing().kinds_showing("colour"),
            Some(vec![])
        );
    }
}
