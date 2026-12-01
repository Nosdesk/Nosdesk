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
    pub const ALL: [Feature; 8] = [
        Feature::Sla,
        Feature::Projects,
        Feature::Assets,
        Feature::Docs,
        Feature::Sizes,
        Feature::Recurrence,
        Feature::Costs,
        Feature::Places,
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
            Self::Places => "places",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == key)
    }

    pub fn kind(self) -> FeatureKind {
        match self {
            Self::Sla => FeatureKind::Engine,
            Self::Projects
            | Self::Assets
            | Self::Docs
            | Self::Sizes
            | Self::Recurrence
            | Self::Costs
            | Self::Places => FeatureKind::Area,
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
    /// Costs is new and starts tucked away. Places is new and starts shown:
    /// what it puts in view appears from data (a place on a job, a named
    /// site), so a workspace with no places sees no new chrome. New
    /// workspaces are seeded with SLA off by a row, not by this default.
    pub fn default_state(self) -> FeatureState {
        match self {
            Self::Costs => FeatureState::Tucked,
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

/// One workspace's effective shape: every feature in the registry, each in
/// its chosen state or its default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureMap {
    states: BTreeMap<Feature, FeatureState>,
}

impl FeatureMap {
    /// The defaults, before any choice.
    pub fn defaults() -> Self {
        Self {
            states: Feature::ALL
                .into_iter()
                .map(|f| (f, f.default_state()))
                .collect(),
        }
    }

    /// The defaults with the stored choices applied. A stored row naming a
    /// feature the registry no longer has, or a state the feature doesn't
    /// take, is ignored: the feature reads as its default.
    pub fn from_rows<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut map = Self::defaults();
        for (key, state) in rows {
            let (Some(feature), Some(state)) = (Feature::parse(key), FeatureState::parse(state))
            else {
                continue;
            };
            if feature.allows(state) {
                map.states.insert(feature, state);
            }
        }
        map
    }

    pub fn state(&self, feature: Feature) -> FeatureState {
        self.states
            .get(&feature)
            .copied()
            .unwrap_or_else(|| feature.default_state())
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
        for area in [Feature::Projects, Feature::Costs, Feature::Places] {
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
        assert_eq!(map.state(Feature::Places), FeatureState::Shown);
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
        let map = FeatureMap::from_rows([("sla", "off")]);
        let json = serde_json::to_value(&map).expect("json");
        assert_eq!(json["sla"], "off");
        assert_eq!(json["costs"], "tucked");
        assert_eq!(json.as_object().map(|o| o.len()), Some(Feature::ALL.len()));
    }
}
