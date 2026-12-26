//! The asset export's `scope=standins`: the swap history, one row per
//! stand-in span with one of the exported assets on either side, by
//! original and then oldest first. Places read by their names when the span
//! started, never an address. Staff only: anyone else gets the columns and
//! no rows.

use std::collections::HashMap;

use chrono::{DateTime, Utc};

use crate::models::AssetStandin;
use crate::repository::asset_standins;
use crate::repository::asset_timeline::AssetRef;

/// The columns of the stand-ins export.
pub const HEADERS: &[&str] = &[
    "original_asset_tag",
    "original_asset_name",
    "standin_asset_tag",
    "standin",
    "described",
    "place",
    "started_at",
    "ended_at",
    "days",
    "end_reason",
    "ticket_id",
    "record_id",
    "loan_id",
    "notes",
    "source",
    "started_by",
    "ended_by",
];

/// The headers as the cell writers take them.
pub fn headers() -> Vec<String> {
    HEADERS.iter().map(ToString::to_string).collect()
}

/// Each span as a row of [`HEADERS`], its assets' tags and names from
/// `named`, its days counted to `now` while it is live. Not yet guarded
/// against formulas: the cell writers do that.
pub fn rows(
    spans: &[AssetStandin],
    named: &HashMap<i32, AssetRef>,
    now: DateTime<Utc>,
) -> Vec<Vec<String>> {
    let text = |v: &Option<String>| v.clone().unwrap_or_default();
    let id = |v: Option<i32>| v.map(|i| i.to_string()).unwrap_or_default();
    spans
        .iter()
        .map(|s| {
            let original = named.get(&s.original_asset_id);
            let standin = s.standin_asset_id.and_then(|i| named.get(&i));
            vec![
                original
                    .and_then(|a| a.asset_tag.clone())
                    .unwrap_or_default(),
                original.map(|a| a.name.clone()).unwrap_or_default(),
                standin
                    .and_then(|a| a.asset_tag.clone())
                    .unwrap_or_default(),
                // The stand-in's name now, else as the span named it.
                standin
                    .map(|a| a.name.clone())
                    .unwrap_or_else(|| s.standin_label.clone()),
                s.is_described().to_string(),
                text(&s.place_label),
                s.started_at.to_rfc3339(),
                s.ended_at.map(|t| t.to_rfc3339()).unwrap_or_default(),
                asset_standins::days(s, now).to_string(),
                text(&s.end_reason),
                id(s.ticket_id),
                id(s.record_id),
                id(s.loan_id),
                text(&s.notes),
                s.source.clone(),
                s.started_by.map(|u| u.to_string()).unwrap_or_default(),
                s.ended_by.map(|u| u.to_string()).unwrap_or_default(),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_has_a_cell_for_every_header() {
        let start: DateTime<Utc> = "2026-03-03T09:00:00Z".parse().unwrap();
        let span = AssetStandin {
            id: 1,
            workspace_id: 1,
            original_asset_id: 2,
            standin_asset_id: None,
            standin_label: "Rental from Videocraft".into(),
            site_id: Some(3),
            location_id: None,
            place_label: Some("Head office › Studio B".into()),
            started_at: start,
            ended_at: Some("2026-03-17T09:00:00Z".parse().unwrap()),
            end_reason: Some("returned".into()),
            standin_status_before: None,
            standin_status_id_before: None,
            record_id: None,
            ticket_id: Some(412),
            loan_id: None,
            notes: Some("=HYPERLINK()".into()),
            source: "manual".into(),
            started_by: None,
            ended_by: None,
            recorded_at: start,
        };
        let named = HashMap::from([(
            2,
            AssetRef {
                id: 2,
                name: "Camera 2".into(),
                asset_tag: Some("CAM-002".into()),
            },
        )]);
        let out = rows(&[span], &named, Utc::now());
        assert_eq!(out[0].len(), HEADERS.len());
        assert_eq!(out[0][1], "Camera 2");
        assert_eq!(out[0][3], "Rental from Videocraft");
        assert_eq!(out[0][4], "true");
        assert_eq!(out[0][8], "14");
        assert_eq!(out[0][10], "412");
    }
}
