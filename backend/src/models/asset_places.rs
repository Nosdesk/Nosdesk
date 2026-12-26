//! Asset places: the move ledger (location 1.2, P6). Written only by
//! `repository::asset_places`.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Why an asset moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveReason {
    /// Someone moved it.
    Move,
    /// It went to stand in for another asset (P9).
    StandinStart,
    /// Its stand-in span ended (P9).
    StandinEnd,
    /// It took over from an asset it replaces.
    Replacement,
    /// It went for repair.
    Repair,
    /// A CSV import placed it.
    Import,
    /// It went into a location made from the text it carried.
    FromText,
}

impl MoveReason {
    pub const ALL: [MoveReason; 7] = [
        Self::Move,
        Self::StandinStart,
        Self::StandinEnd,
        Self::Replacement,
        Self::Repair,
        Self::Import,
        Self::FromText,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::StandinStart => "standin_start",
            Self::StandinEnd => "standin_end",
            Self::Replacement => "replacement",
            Self::Repair => "repair",
            Self::Import => "import",
            Self::FromText => "from_text",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == raw)
    }
}

/// What wrote a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveSource {
    /// A person, in the app.
    Manual,
    /// An API token.
    Api,
    /// A CSV import.
    Import,
    /// A rule.
    Rule,
    /// A status change that moved the asset too.
    Transition,
}

impl MoveSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Api => "api",
            Self::Import => "import",
            Self::Rule => "rule",
            Self::Transition => "transition",
        }
    }
}

/// One move of an asset between places. Append-only: only `note` changes.
/// A `to` with neither a site nor a location is "no recorded place".
#[derive(Debug, Clone, Serialize, Deserialize, Identifiable, Queryable, Selectable)]
#[diesel(table_name = crate::schema::asset_moves)]
pub struct AssetMove {
    pub id: i32,
    pub workspace_id: i32,
    pub asset_id: i32,
    pub from_site_id: Option<i32>,
    pub from_location_id: Option<i32>,
    pub to_site_id: Option<i32>,
    pub to_location_id: Option<i32>,
    /// The places' name paths when the move was written. Names only.
    pub from_label: Option<String>,
    pub to_label: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub sets_home: bool,
    pub reason: String,
    pub standin_id: Option<i32>,
    pub ticket_id: Option<i32>,
    pub record_id: Option<i32>,
    pub loan_id: Option<i32>,
    pub note: Option<String>,
    pub source: String,
    pub import_job_id: Option<Uuid>,
    pub rule_id: Option<i32>,
    pub recorded_at: DateTime<Utc>,
    pub recorded_by: Option<Uuid>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = crate::schema::asset_moves)]
pub struct NewAssetMove {
    pub asset_id: i32,
    pub from_site_id: Option<i32>,
    pub from_location_id: Option<i32>,
    pub to_site_id: Option<i32>,
    pub to_location_id: Option<i32>,
    pub from_label: Option<String>,
    pub to_label: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub sets_home: bool,
    pub reason: String,
    pub standin_id: Option<i32>,
    pub ticket_id: Option<i32>,
    pub record_id: Option<i32>,
    pub loan_id: Option<i32>,
    pub note: Option<String>,
    pub source: String,
    pub import_job_id: Option<Uuid>,
    pub rule_id: Option<i32>,
    pub recorded_by: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_read_back_as_written() {
        for reason in MoveReason::ALL {
            assert_eq!(MoveReason::parse(reason.as_str()), Some(reason));
        }
        assert_eq!(MoveReason::parse("teleport"), None);
    }
}
