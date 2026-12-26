//! Workspace shape: how present each switchable feature is in a workspace.
//!
//! [`Feature`] is the registry: every switchable feature, its kind, the states
//! it takes and its default. A workspace's row for a feature records an
//! admin's choice; no row means the default. Every reader goes through
//! `repository::workspace_features::resolve`, which applies that rule once.
//!
//! Two kinds of feature (decision 16):
//!
//! - an **area** is Shown or Tucked away. Tucked away changes chrome only:
//!   nothing it computes or sends changes;
//! - an **engine** is On or Off. Off stops what it does on its own. On is
//!   stored as `shown`, the table's fully present state.
//!
//! Some features exist only on a server whose operator has turned them on.
//! `maps` needs location (`LOCATION_ENABLED`): without it the map isn't
//! offered, so it isn't in the feature map, the admin view or the API, and
//! reads as withheld (an engine off, an area tucked away). `places` is
//! offered either way: places, moves and stand-ins work with no map.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::schema::workspace_features;

/// A switchable feature. The key is what the table, the sync meta and the API
/// carry; it never changes once shipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Feature {
    Sla,
    Projects,
    Assets,
    Docs,
    Sizes,
    Recurrence,
    Costs,
    /// The map: geocoding and tile requests for this workspace. Off stops
    /// both; stored pins are kept, and hidden.
    Maps,
    /// The Places area: where its link sits. Places exist either way, and
    /// the area is offered whether or not location is on.
    Places,
}

/// Whether a feature is chrome that can be put aside, or work that runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureKind {
    /// Shown or tucked away.
    Area,
    /// On (stored as `shown`) or off.
    Engine,
}

/// How present a feature is. The table's CHECK allows all three; each
/// feature takes the ones [`Feature::states`] lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureState {
    /// Fully present. For an engine, on.
    Shown,
    /// Out of the way: chrome moves, nothing else changes.
    Tucked,
    /// Stopped: an engine does nothing on its own.
    Off,
}

impl FeatureState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shown => "shown",
            Self::Tucked => "tucked",
            Self::Off => "off",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "shown" => Self::Shown,
            "tucked" => Self::Tucked,
            "off" => Self::Off,
            _ => return None,
        })
    }
}

const AREA_STATES: &[FeatureState] = &[FeatureState::Shown, FeatureState::Tucked];
const ENGINE_STATES: &[FeatureState] = &[FeatureState::Shown, FeatureState::Off];

impl Feature {
    /// Every feature, in the order the admin page lists them.
    pub const ALL: [Feature; 9] = [
        Feature::Sla,
        Feature::Projects,
        Feature::Assets,
        Feature::Docs,
        Feature::Sizes,
        Feature::Recurrence,
        Feature::Costs,
        Feature::Places,
        Feature::Maps,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Sla => "sla",
            Self::Projects => "projects",
            Self::Assets => "assets",
            Self::Docs => "docs",
            Self::Sizes => "sizes",
            Self::Recurrence => "recurrence",
            Self::Costs => "costs",
            Self::Maps => "maps",
            Self::Places => "places",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    pub fn kind(self) -> FeatureKind {
        match self {
            Self::Sla | Self::Maps => FeatureKind::Engine,
            Self::Projects
            | Self::Assets
            | Self::Docs
            | Self::Sizes
            | Self::Recurrence
            | Self::Costs
            | Self::Places => FeatureKind::Area,
        }
    }

    /// Whether the feature needs location on for the server
    /// (`LOCATION_ENABLED`): only the map, which geocodes and draws tiles.
    pub fn needs_location(self) -> bool {
        matches!(self, Self::Maps)
    }

    /// Whether this server offers the feature: always, unless it needs
    /// location and the operator hasn't turned location on.
    pub fn offered(self) -> bool {
        !self.needs_location() || crate::utils::location_gate::enabled()
    }

    /// The state of a feature the server doesn't offer: an engine is off,
    /// an area tucked away.
    pub fn withheld_state(self) -> FeatureState {
        match self.kind() {
            FeatureKind::Engine => FeatureState::Off,
            FeatureKind::Area => FeatureState::Tucked,
        }
    }

    /// The states this feature takes, most present first.
    pub fn states(self) -> &'static [FeatureState] {
        match self.kind() {
            FeatureKind::Area => AREA_STATES,
            FeatureKind::Engine => ENGINE_STATES,
        }
    }

    pub fn allows(self, state: FeatureState) -> bool {
        self.states().contains(&state)
    }

    /// The state with no row. Every feature that existed before the table
    /// defaults to what workspaces already had, so an upgrade moves nothing.
    /// Costs is new and starts tucked away. The map starts off until it is
    /// generally available, so an operator turns it on workspace by
    /// workspace. New workspaces are seeded with SLA off by a row, not by
    /// this default.
    pub fn default_state(self) -> FeatureState {
        match self {
            Self::Costs => FeatureState::Tucked,
            Self::Maps => FeatureState::Off,
            Self::Sla
            | Self::Projects
            | Self::Assets
            | Self::Docs
            | Self::Sizes
            | Self::Recurrence
            | Self::Places => FeatureState::Shown,
        }
    }
}

/// A stored choice.
#[derive(Debug, Clone, Queryable, Selectable, Serialize)]
#[diesel(table_name = workspace_features)]
pub struct WorkspaceFeatureRow {
    #[serde(skip)]
    pub workspace_id: i32,
    pub feature: String,
    pub state: String,
    pub updated_at: DateTime<Utc>,
    pub updated_by: Option<Uuid>,
    /// For an engine, when it was last turned back on after being off.
    pub on_since: Option<DateTime<Utc>>,
}

#[derive(Debug, Insertable, AsChangeset)]
#[diesel(table_name = workspace_features)]
pub struct NewWorkspaceFeature<'a> {
    pub workspace_id: i32,
    pub feature: &'a str,
    pub state: &'a str,
    pub updated_at: DateTime<Utc>,
    pub updated_by: Option<Uuid>,
}

/// One workspace's effective shape: every feature the server offers, each in
/// its chosen state or its default. A feature it doesn't offer is left out,
/// and reads as withheld.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureMap {
    states: BTreeMap<Feature, FeatureState>,
}

impl FeatureMap {
    /// The defaults, before any choice, of the features this server offers.
    pub fn defaults() -> Self {
        Self::defaults_offering(Feature::offered)
    }

    /// The defaults of the features `offered` accepts.
    pub fn defaults_offering(offered: impl Fn(Feature) -> bool) -> Self {
        Self {
            states: Feature::ALL
                .into_iter()
                .filter(|f| offered(*f))
                .map(|f| (f, f.default_state()))
                .collect(),
        }
    }

    /// The defaults with the stored choices applied. A stored row naming a
    /// feature the registry no longer has, or a state the feature doesn't
    /// take, is ignored: the feature reads as its default. A row for a
    /// feature the server doesn't offer is ignored too.
    pub fn from_rows<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        Self::from_rows_offering(rows, Feature::offered)
    }

    /// [`from_rows`](Self::from_rows) for the features `offered` accepts.
    pub fn from_rows_offering<'a>(
        rows: impl IntoIterator<Item = (&'a str, &'a str)>,
        offered: impl Fn(Feature) -> bool,
    ) -> Self {
        let mut map = Self::defaults_offering(&offered);
        for (key, state) in rows {
            let (Some(feature), Some(state)) = (Feature::parse(key), FeatureState::parse(state))
            else {
                continue;
            };
            if offered(feature) && feature.allows(state) {
                map.states.insert(feature, state);
            }
        }
        map
    }

    /// Whether the map holds the feature: whether the server offers it.
    pub fn offers(&self, feature: Feature) -> bool {
        self.states.contains_key(&feature)
    }

    pub fn state(&self, feature: Feature) -> FeatureState {
        self.states
            .get(&feature)
            .copied()
            .unwrap_or_else(|| feature.withheld_state())
    }

    /// Whether an engine runs: anything but off.
    pub fn is_running(&self, feature: Feature) -> bool {
        self.state(feature) != FeatureState::Off
    }

    pub fn iter(&self) -> impl Iterator<Item = (Feature, FeatureState)> + '_ {
        self.states.iter().map(|(f, s)| (*f, *s))
    }
}

impl Default for FeatureMap {
    fn default() -> Self {
        Self::defaults()
    }
}

/// `{ "sla": "shown", "projects": "tucked", ... }`, the shape the sync meta
/// and `GET /api/workspace/features` carry.
impl Serialize for FeatureMap {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.states.len()))?;
        for (feature, state) in &self.states {
            map.serialize_entry(feature.key(), state.as_str())?;
        }
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_and_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for feature in Feature::ALL {
            assert_eq!(Feature::parse(feature.key()), Some(feature));
            assert!(seen.insert(feature.key()), "{} twice", feature.key());
            assert!(feature.allows(feature.default_state()), "{feature:?}");
        }
        assert_eq!(Feature::parse("nope"), None);
    }

    #[test]
    fn areas_tuck_and_engines_turn_off() {
        assert!(Feature::Sla.allows(FeatureState::Off));
        assert!(!Feature::Sla.allows(FeatureState::Tucked));
        for area in [Feature::Projects, Feature::Costs] {
            assert!(area.allows(FeatureState::Tucked));
            assert!(!area.allows(FeatureState::Off), "{area:?} has no off");
        }
    }

    #[test]
    fn no_row_is_the_default_and_costs_starts_tucked() {
        let map = FeatureMap::from_rows([]);
        assert_eq!(map.state(Feature::Sla), FeatureState::Shown);
        assert!(map.is_running(Feature::Sla));
        assert_eq!(map.state(Feature::Projects), FeatureState::Shown);
        assert_eq!(map.state(Feature::Costs), FeatureState::Tucked);
    }

    #[test]
    fn a_row_wins_unless_the_feature_doesnt_take_its_state() {
        let map = FeatureMap::from_rows([
            ("sla", "off"),
            ("projects", "tucked"),
            ("assets", "off"),
            ("docs", "sideways"),
            ("gone", "off"),
        ]);
        assert_eq!(map.state(Feature::Sla), FeatureState::Off);
        assert!(!map.is_running(Feature::Sla));
        assert_eq!(map.state(Feature::Projects), FeatureState::Tucked);
        assert_eq!(
            map.state(Feature::Assets),
            FeatureState::Shown,
            "areas have no off"
        );
        assert_eq!(map.state(Feature::Docs), FeatureState::Shown);
    }

    #[test]
    fn serializes_as_a_key_to_state_map() {
        let map = FeatureMap::from_rows_offering([("sla", "off")], |_| true);
        let json = serde_json::to_value(&map).expect("json");
        assert_eq!(json["sla"], "off");
        assert_eq!(json["costs"], "tucked");
        assert_eq!(json.as_object().map(|o| o.len()), Some(Feature::ALL.len()));
    }

    /// Without location on, the map and its stored choice are absent, and
    /// the map reads off. Places are offered either way.
    #[test]
    fn the_map_is_withheld_while_location_is_off() {
        assert!(Feature::Maps.needs_location());
        let without = |f: Feature| !f.needs_location();
        let map = FeatureMap::from_rows_offering([("maps", "shown")], without);
        assert!(!map.offers(Feature::Maps));
        assert_eq!(map.state(Feature::Maps), FeatureState::Off);
        assert!(!map.is_running(Feature::Maps));
        let json = serde_json::to_value(&map).expect("json");
        let keys: Vec<&String> = json.as_object().expect("object").keys().collect();
        assert_eq!(
            keys,
            [
                "assets",
                "costs",
                "docs",
                "places",
                "projects",
                "recurrence",
                "sizes",
                "sla"
            ]
        );
    }

    /// Places ship with no map (decision G4): with location off the area is
    /// offered, starts shown, and an admin's choice applies.
    #[test]
    fn places_are_offered_and_shown_while_location_is_off() {
        assert!(!Feature::Places.needs_location());
        let without = |f: Feature| !f.needs_location();
        let map = FeatureMap::from_rows_offering([], without);
        assert!(map.offers(Feature::Places));
        assert_eq!(map.state(Feature::Places), FeatureState::Shown);
        let json = serde_json::to_value(&map).expect("json");
        assert_eq!(json["places"], "shown");

        let map = FeatureMap::from_rows_offering([("places", "tucked")], without);
        assert_eq!(map.state(Feature::Places), FeatureState::Tucked);
    }

    /// With location on, the map starts off and places shown, and an admin's
    /// choice applies.
    #[test]
    fn with_location_on_the_map_starts_off() {
        let map = FeatureMap::from_rows_offering([], |_| true);
        assert_eq!(map.state(Feature::Maps), FeatureState::Off);
        assert_eq!(map.state(Feature::Places), FeatureState::Shown);
        assert_eq!(Feature::Maps.kind(), FeatureKind::Engine);
        assert_eq!(Feature::Places.kind(), FeatureKind::Area);

        let map =
            FeatureMap::from_rows_offering([("maps", "shown"), ("places", "tucked")], |_| true);
        assert!(map.is_running(Feature::Maps));
        assert_eq!(map.state(Feature::Places), FeatureState::Tucked);
        assert!(!Feature::Maps.allows(FeatureState::Tucked));
        assert!(!Feature::Places.allows(FeatureState::Off));
    }
}
