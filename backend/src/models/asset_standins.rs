//! Stand-ins (location 1.2, P9): an asset, or an item described in a line,
//! standing in for another asset while it is away. Written only by
//! `repository::asset_standins`.

use chrono::{DateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Why a stand-in span ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StandinEndReason {
    /// The original came back, or the stand-in was no longer needed.
    Returned,
    /// The stand-in became the original's replacement (R9).
    BecameReplacement,
    /// The span was started by mistake.
    Cancelled,
}

impl StandinEndReason {
    pub const ALL: [StandinEndReason; 3] =
        [Self::Returned, Self::BecameReplacement, Self::Cancelled];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Returned => "returned",
            Self::BecameReplacement => "became_replacement",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == raw)
    }
}

/// One stand-in span. Started once and ended once; only the end and the
/// notes change after the start.
#[derive(Debug, Clone, Serialize, Deserialize, Identifiable, Queryable, Selectable)]
#[diesel(table_name = crate::schema::asset_standins)]
pub struct AssetStandin {
    pub id: i32,
    pub workspace_id: i32,
    pub original_asset_id: i32,
    /// `None` for a described item, or once the stand-in asset is deleted.
    pub standin_asset_id: Option<i32>,
    /// The stand-in's name at the start, or the described item's line.
    pub standin_label: String,
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
    /// The place's name path at the start. Names only.
    pub place_label: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub end_reason: Option<String>,
    /// What ending puts back: the stand-in's status before the start moved
    /// it into service.
    pub standin_status_before: Option<String>,
    pub standin_status_id_before: Option<i32>,
    pub record_id: Option<i32>,
    pub ticket_id: Option<i32>,
    pub loan_id: Option<i32>,
    pub notes: Option<String>,
    pub source: String,
    pub started_by: Option<Uuid>,
    pub ended_by: Option<Uuid>,
    pub recorded_at: DateTime<Utc>,
}

impl AssetStandin {
    /// Still standing in.
    pub fn is_live(&self) -> bool {
        self.ended_at.is_none()
    }

    /// A described item, not an asset here (or an asset since deleted).
    pub fn is_described(&self) -> bool {
        self.standin_asset_id.is_none()
    }
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = crate::schema::asset_standins)]
pub struct NewAssetStandin {
    pub original_asset_id: i32,
    pub standin_asset_id: Option<i32>,
    pub standin_label: String,
    pub site_id: Option<i32>,
    pub location_id: Option<i32>,
    pub place_label: Option<String>,
    pub started_at: DateTime<Utc>,
    pub standin_status_before: Option<String>,
    pub standin_status_id_before: Option<i32>,
    pub record_id: Option<i32>,
    pub ticket_id: Option<i32>,
    pub loan_id: Option<i32>,
    pub notes: Option<String>,
    pub source: String,
    pub started_by: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_reasons_read_back_as_written() {
        for reason in StandinEndReason::ALL {
            assert_eq!(StandinEndReason::parse(reason.as_str()), Some(reason));
        }
        assert_eq!(StandinEndReason::parse("vanished"), None);
    }
}
