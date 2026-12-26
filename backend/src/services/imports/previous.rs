//! Download previous values (design r2 §9): the values an asset import's
//! updates replaced, as a file the importer reads back. One row per
//! updated asset, keyed by the field the import matched on, then every
//! field the import wrote, each holding the value before it. Name and
//! kind are there only when the import wrote them: a row that matches an
//! asset leaves out what the file doesn't give.
//!
//! A field that was blank before has an empty cell, and an empty cell
//! never changes a value, so importing the file can't blank it again;
//! [`PreviousValues::blank_before`] counts those. Groups are left out:
//! an import only adds to an asset's groups, so a file can't take the
//! added ones away.
//!
//! Restore previous values (`services::imports::restore`) reads the same
//! file through [`restorable`]: a value goes back only where the asset
//! still holds what the import wrote.
//!
//! An asset records import has the same file for the records it updated by
//! their source reference, keyed by that reference ([`Layout`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

use super::assets::TEMPLATE_CORE_HEADERS;
use super::safe_cells::csv_formula_safe;
use super::{ImportType, MatchBy, RecordId, RowOutcome, RowResult};

/// Written by an update but not offered back: an import adds groups and
/// never removes them.
const NOT_RESTORABLE: &[&str] = &["groups"];

/// An asset's status and the named status inside it (`status_label`) go
/// back together. A blank name goes back too: it is the plain category,
/// not a field that was blank.
const STATUS_FIELDS: [&str; 2] = ["status", "status_label"];

/// A field whose blank `before` is a value to put back.
fn blank_goes_back(field: &str) -> bool {
    field == "status_label"
}

/// The file's size, for the detail page's help text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct PreviousValues {
    /// Updated assets in the file.
    pub rows: usize,
    /// Cells for a field that was blank before the import wrote it.
    pub blank_before: usize,
}

/// The column the file matches on: the job's own key.
pub fn key_field(key: MatchBy) -> &'static str {
    match key {
        MatchBy::SerialNumber => "serial_number",
        MatchBy::AssetTag | MatchBy::TagThenSerial | MatchBy::None => "asset_tag",
    }
}

/// How an import type's file is laid out: the column rows are matched on,
/// and the template whose order the other columns take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub key: &'static str,
    pub order: &'static [&'static str],
    /// Fields that go back together or not at all: a cost and its
    /// currency.
    pub together: &'static [&'static str],
}

impl Layout {
    /// An asset import's, matched on its own key.
    pub fn assets(key: MatchBy) -> Self {
        Self {
            key: key_field(key),
            order: TEMPLATE_CORE_HEADERS,
            together: &STATUS_FIELDS,
        }
    }

    /// An asset records import's: records are updated by their source
    /// reference only.
    pub fn asset_records() -> Self {
        Self {
            key: "source_ref",
            order: super::asset_records::TEMPLATE_HEADERS,
            together: &super::asset_records::COST_FIELDS,
        }
    }

    /// The layout of a job of `job_type` matched on `key`, for the types
    /// whose updates are kept.
    pub fn of(job_type: ImportType, key: MatchBy) -> Option<Self> {
        match job_type {
            ImportType::Assets => Some(Self::assets(key)),
            ImportType::AssetRecords => Some(Self::asset_records()),
            ImportType::Users | ImportType::Tickets | ImportType::Sites => None,
        }
    }
}

/// The fields the file holds, in the template's order with attributes
/// after the core fields.
fn columns(rows: &[&RowResult], layout: Layout) -> Vec<String> {
    let key = layout.key;
    let written: BTreeSet<&str> = rows
        .iter()
        .flat_map(|r| r.fields_written.keys())
        .map(String::as_str)
        .filter(|f| *f != key && !NOT_RESTORABLE.contains(f))
        .collect();
    let rank = |f: &str| {
        layout
            .order
            .iter()
            .position(|h| *h == f)
            .unwrap_or(layout.order.len())
    };
    let mut out: Vec<String> = written.into_iter().map(str::to_string).collect();
    out.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
    out
}

/// The updated rows with something to put back and a key to match on.
fn updated<'a>(rows: &'a [RowResult], key: &str) -> Vec<&'a RowResult> {
    rows.iter()
        .filter(|r| r.outcome == RowOutcome::Update)
        .filter(|r| r.key.as_deref().is_some_and(|k| !k.trim().is_empty()))
        .filter(|r| {
            r.fields_written
                .keys()
                .any(|f| f.as_str() != key && !NOT_RESTORABLE.contains(&f.as_str()))
        })
        .collect()
}

/// A row's cell for `field`: the value before the import, blank for a
/// field the row didn't write.
fn before(row: &RowResult, field: &str) -> Option<String> {
    row.fields_written
        .get(field)
        .and_then(|change| change.before.clone())
}

/// How many assets the file has and how many of their fields were blank.
pub fn counts(rows: &[RowResult], layout: Layout) -> PreviousValues {
    let rows = updated(rows, layout.key);
    let columns = columns(&rows, layout);
    let blank_before = rows
        .iter()
        .map(|r| {
            columns
                .iter()
                .filter(|c| !blank_goes_back(c))
                .filter_map(|c| r.fields_written.get(c))
                .filter(|change| change.before.as_deref().is_none_or(|v| v.trim().is_empty()))
                .count()
        })
        .sum();
    PreviousValues {
        rows: rows.len(),
        blank_before,
    }
}

/// An asset's fields as text by field id, blank as `None`, as the commit
/// records them (`assets::current_field_values`).
pub type CurrentValues = HashMap<i32, BTreeMap<String, Option<String>>>;

/// What Restore previous values puts back.
#[derive(Debug, Clone, Default)]
pub struct Restorable {
    /// The updated rows, each with only the fields it puts back.
    pub rows: Vec<RowResult>,
    /// Values left as they are because the asset's field no longer holds
    /// what the import wrote: someone changed it since. An asset gone, or
    /// whose key no longer reads as the row's, counts each of its values.
    pub changed_since: usize,
}

/// Text as values compare: trimmed, blank as none.
fn same(a: Option<&str>, b: Option<&str>) -> bool {
    fn norm(v: Option<&str>) -> Option<&str> {
        v.map(str::trim).filter(|v| !v.is_empty())
    }
    norm(a) == norm(b)
}

/// The rows of the previous values file that Restore puts back, against
/// each asset's fields now (`current`, by asset id): a value goes back only
/// where the field still holds the import's `after`. A field that was
/// blank before has nothing to put back and isn't counted here
/// ([`PreviousValues::blank_before`] counts it), and nor is a field
/// `importable` refuses (an attribute removed since).
pub fn restorable(
    rows: &[RowResult],
    layout: Layout,
    current: &CurrentValues,
    importable: impl Fn(&str) -> bool,
) -> Restorable {
    let key = layout.key;
    let mut out = Restorable::default();
    for row in updated(rows, key) {
        let candidates: Vec<(&String, &super::FieldChange)> = row
            .fields_written
            .iter()
            .filter(|(f, _)| f.as_str() != key && !NOT_RESTORABLE.contains(&f.as_str()))
            .filter(|(f, c)| {
                blank_goes_back(f) || c.before.as_deref().is_some_and(|v| !v.trim().is_empty())
            })
            .filter(|(f, _)| importable(f))
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let now = match row.record_id {
            Some(RecordId::Int(id)) => current.get(&id),
            _ => None,
        };
        let Some(now) =
            now.filter(|now| same(now.get(key).and_then(Option::as_deref), row.key.as_deref()))
        else {
            out.changed_since += candidates.len();
            continue;
        };
        let (mut keep, mut changed): (Vec<_>, Vec<_>) =
            candidates.into_iter().partition(|(f, c)| {
                same(
                    now.get(f.as_str()).and_then(Option::as_deref),
                    c.after.as_deref(),
                )
            });
        // A field that goes back with another stays when that one changed
        // since: a cost put back in a currency someone has changed would be
        // a different amount.
        if changed
            .iter()
            .any(|(f, _)| layout.together.contains(&f.as_str()))
        {
            let (moved, kept): (Vec<_>, Vec<_>) = keep
                .into_iter()
                .partition(|(f, _)| layout.together.contains(&f.as_str()));
            keep = kept;
            changed.extend(moved);
        }
        out.changed_since += changed.len();
        if keep.is_empty() {
            continue;
        }
        let mut restored = row.clone();
        restored.fields_written = keep
            .into_iter()
            .map(|(f, c)| (f.clone(), c.clone()))
            .collect();
        out.rows.push(restored);
    }
    out
}

/// The file: a UTF-8 BOM so Excel reads it as UTF-8, the key column, then
/// each field's value before the import; a field the row didn't write is
/// blank and so left as it is.
pub fn csv(rows: &[RowResult], layout: Layout) -> Result<Vec<u8>, csv::Error> {
    let key = layout.key;
    let rows = updated(rows, key);
    let columns = columns(&rows, layout);
    let mut buf = "\u{FEFF}".as_bytes().to_vec();
    {
        let mut wtr = csv::Writer::from_writer(&mut buf);
        wtr.write_record(
            std::iter::once(key.to_string())
                .chain(columns.iter().cloned())
                .map(csv_formula_safe),
        )?;
        for row in rows {
            let cells = columns.iter().map(|c| before(row, c).unwrap_or_default());
            wtr.write_record(
                std::iter::once(row.key.clone().unwrap_or_default())
                    .chain(cells)
                    .map(csv_formula_safe),
            )?;
        }
        wtr.flush()?;
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::imports::FieldChange;

    fn update(row: usize, tag: &str, changes: &[(&str, Option<&str>, Option<&str>)]) -> RowResult {
        let mut r = RowResult::planned(row, RowOutcome::Update)
            .with_record(RecordId::Int(row as i32))
            .with_key(Some(tag.to_string()))
            .with_label(format!("Cam {row}"));
        r.kind = Some("camera".to_string());
        for (field, before, after) in changes {
            r.fields_written.insert(
                field.to_string(),
                FieldChange {
                    before: before.map(str::to_string),
                    after: after.map(str::to_string),
                },
            );
        }
        r
    }

    fn lines(bytes: &[u8]) -> Vec<String> {
        String::from_utf8(bytes.to_vec())
            .unwrap()
            .trim_start_matches('\u{FEFF}')
            .lines()
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn one_row_per_update_with_the_values_before() {
        let rows = vec![
            update(
                2,
                "T-1",
                &[("location", Some("Studio A"), Some("Field kit 2"))],
            ),
            update(
                3,
                "T-2",
                &[
                    ("notes", None, Some("new")),
                    ("status", Some("in_repair"), Some("in_service")),
                    ("groups", Some("A"), Some("A, B")),
                ],
            ),
            RowResult::planned(4, RowOutcome::Create).with_key(Some("T-3".to_string())),
            update(5, "T-4", &[("groups", None, Some("B"))]),
        ];
        let file = csv(&rows, Layout::assets(MatchBy::AssetTag)).unwrap();
        assert_eq!(
            lines(&file),
            vec![
                "asset_tag,status,location,notes".to_string(),
                "T-1,,Studio A,".to_string(),
                "T-2,in_repair,,".to_string(),
            ]
        );
        assert_eq!(
            counts(&rows, Layout::assets(MatchBy::AssetTag)),
            PreviousValues {
                rows: 2,
                blank_before: 1
            }
        );
    }

    #[test]
    fn a_serial_matched_import_keys_the_file_by_serial() {
        let rows = vec![update(
            2,
            "SN-1",
            &[
                ("asset_tag", Some("OLD-1"), Some("NEW-1")),
                ("name", Some("Old name"), Some("New name")),
                ("attr:mount", Some("=EF"), Some("PL")),
            ],
        )];
        let file = csv(&rows, Layout::assets(MatchBy::SerialNumber)).unwrap();
        assert_eq!(
            lines(&file),
            vec![
                "serial_number,name,asset_tag,attr:mount".to_string(),
                "SN-1,Old name,OLD-1,'=EF".to_string(),
            ]
        );
    }

    fn now(id: i32, fields: &[(&str, Option<&str>)]) -> (i32, BTreeMap<String, Option<String>>) {
        (
            id,
            fields
                .iter()
                .map(|(f, v)| (f.to_string(), v.map(str::to_string)))
                .collect(),
        )
    }

    #[test]
    fn restore_puts_back_only_the_values_still_as_the_import_left_them() {
        let rows = vec![
            update(
                2,
                "T-1",
                &[
                    ("location", Some("Studio A"), Some("Field kit 2")),
                    ("notes", Some("Old"), Some("New")),
                    ("status", None, Some("in_repair")),
                ],
            ),
            update(
                3,
                "T-2",
                &[("location", Some("Studio B"), Some("Field kit 2"))],
            ),
            update(4, "T-3", &[("location", Some("Desk"), Some("Field kit 2"))]),
            update(5, "T-4", &[("attr:gone", Some("x"), Some("y"))]),
        ];
        let current: CurrentValues = [
            // Notes changed since; location reads as the import left it,
            // spaced differently.
            now(
                2,
                &[
                    ("asset_tag", Some("T-1")),
                    ("location", Some(" Field kit 2 ")),
                    ("notes", Some("Edited")),
                    ("status", Some("in_repair")),
                ],
            ),
            // Retagged since: the file's key would miss it.
            now(
                3,
                &[
                    ("asset_tag", Some("T-2b")),
                    ("location", Some("Field kit 2")),
                ],
            ),
            // Asset 4 is gone.
        ]
        .into_iter()
        .collect();
        let restore = restorable(&rows, Layout::assets(MatchBy::AssetTag), &current, |f| {
            f != "attr:gone"
        });
        assert_eq!(restore.changed_since, 3);
        assert_eq!(restore.rows.len(), 1);
        assert_eq!(
            restore.rows[0].fields_written.keys().collect::<Vec<_>>(),
            vec!["location"]
        );
        assert_eq!(
            lines(&csv(&restore.rows, Layout::assets(MatchBy::AssetTag)).unwrap()),
            vec!["asset_tag,location".to_string(), "T-1,Studio A".to_string()]
        );
    }

    #[test]
    fn nothing_updated_is_a_header_only_file() {
        let rows = vec![RowResult::planned(2, RowOutcome::Unchanged)];
        assert_eq!(
            lines(&csv(&rows, Layout::assets(MatchBy::AssetTag)).unwrap()),
            vec!["asset_tag"]
        );
        assert_eq!(
            counts(&rows, Layout::assets(MatchBy::AssetTag)),
            PreviousValues::default()
        );
    }
}
