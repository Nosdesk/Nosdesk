//! The asset export's `scope=moves`: one row per move of the exported
//! assets, oldest first within each asset, as the move ledger holds it.
//! Places read by their names when the move was written, never an address.
//! The rows a reader gets are the ones `repository::asset_places`
//! lets them see (`moves_for_export`).

use std::collections::HashMap;

use crate::models::{Asset, AssetMove};

/// The columns of the moves export.
pub const HEADERS: &[&str] = &[
    "asset_tag",
    "asset_name",
    "occurred_at",
    "from",
    "to",
    "reason",
    "sets_home",
    "note",
    "ticket_id",
    "source",
    "recorded_at",
    "recorded_by",
];

/// The headers as the cell writers take them.
pub fn headers() -> Vec<String> {
    HEADERS.iter().map(ToString::to_string).collect()
}

/// Each move as a row of [`HEADERS`], its asset's tag and name from
/// `assets`. Not yet guarded against formulas: the cell writers do that.
pub fn rows(moves: &[AssetMove], assets: &HashMap<i32, &Asset>) -> Vec<Vec<String>> {
    let text = |v: &Option<String>| v.clone().unwrap_or_default();
    moves
        .iter()
        .map(|m| {
            let asset = assets.get(&m.asset_id);
            vec![
                asset.and_then(|a| a.asset_tag.clone()).unwrap_or_default(),
                asset.map(|a| a.name.clone()).unwrap_or_default(),
                m.occurred_at.to_rfc3339(),
                text(&m.from_label),
                text(&m.to_label),
                m.reason.clone(),
                m.sets_home.to_string(),
                text(&m.note),
                m.ticket_id.map(|t| t.to_string()).unwrap_or_default(),
                m.source.clone(),
                m.recorded_at.to_rfc3339(),
                m.recorded_by.map(|u| u.to_string()).unwrap_or_default(),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_has_a_cell_for_every_header() {
        let mv = AssetMove {
            id: 1,
            workspace_id: 1,
            asset_id: 7,
            from_site_id: None,
            from_location_id: None,
            to_site_id: Some(3),
            to_location_id: None,
            from_label: None,
            to_label: Some("Head office".into()),
            occurred_at: chrono::Utc::now(),
            sets_home: true,
            reason: "move".into(),
            standin_id: None,
            ticket_id: None,
            record_id: None,
            loan_id: None,
            note: Some("=HYPERLINK()".into()),
            source: "manual".into(),
            import_job_id: None,
            rule_id: None,
            recorded_at: chrono::Utc::now(),
            recorded_by: None,
        };
        let out = rows(&[mv], &HashMap::new());
        assert_eq!(out[0].len(), HEADERS.len());
        assert_eq!(out[0][4], "Head office");
        assert_eq!(out[0][6], "true");
    }
}
