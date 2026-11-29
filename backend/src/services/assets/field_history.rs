//! What one write changed on an asset, field by field, for the timeline's
//! `field` source (`repository::asset_timeline`).
//!
//! The audit log keeps each update of `assets` as the whole row before and
//! after, and `changed_cols` names `attributes` rather than the key inside
//! it. This turns a row into the changes a person reads: the asset's own
//! columns in a fixed order, the purchase cost's two columns as one money
//! field, then each attribute key that changed, in its kind's field order
//! with the kind's title. Columns with a source of their own (status,
//! stock on hand) and bookkeeping (timestamps, the model link) are left
//! out, and so is the sync's `last_sync_time`.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::models::AssetKind;
use crate::services::assets::projection::VisibleAttributes;
use crate::services::assets::purchase_cost;
use crate::services::custom_fields::money::is_money;
use crate::services::custom_fields::order::{normalise_order, stored_order};

/// The asset's own columns a field change shows, in the order it lists
/// them, with how their values read. The purchase cost is its two columns.
const COLUMNS: &[(&str, Format)] = &[
    ("name", Format::Text),
    ("kind", Format::Kind),
    ("asset_tag", Format::Text),
    ("serial_number", Format::Text),
    ("manufacturer", Format::Text),
    ("model", Format::Text),
    ("location", Format::Text),
    ("primary_user_uuid", Format::User),
    ("managed_by_user_uuid", Format::User),
    ("purchase_date", Format::Date),
    (purchase_cost::FIELD, Format::Money),
    ("unit", Format::Text),
    ("low_stock_threshold", Format::Number),
    ("external_sync_source", Format::Text),
    ("notes", Format::Text),
];

/// The purchase cost's columns, which read as one field.
const COST_COLUMNS: [&str; 2] = ["purchase_cost_minor", "purchase_cost_currency"];

/// Attribute keys the Microsoft sync rewrites on every run, which say
/// nothing changed.
pub const SYNC_NOISE_KEYS: &[&str] = &["last_sync_time"];

/// Every `assets` column whose change a field entry can show: the shown
/// columns, the purchase cost's two, and `attributes`. An audit row that
/// changed none of these (only a timestamp, the status, the stock on hand)
/// is no entry.
pub fn shown_columns() -> Vec<&'static str> {
    COLUMNS
        .iter()
        .map(|(c, _)| *c)
        .filter(|c| *c != purchase_cost::FIELD)
        .chain(COST_COLUMNS)
        .chain(["attributes"])
        .collect()
}

/// How a changed value reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Text,
    Number,
    Boolean,
    Date,
    DateTime,
    /// `{ amount, currency }`.
    Money,
    /// A person's uuid, named in the entry's `names.users`.
    User,
    /// An asset id, named in `names.assets`.
    Asset,
    /// A people group id, named in `names.groups`.
    Group,
    /// An asset kind's slug, named in `names.kinds`.
    Kind,
    /// Anything else, shown as written.
    Json,
}

/// One field a write changed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FieldChange {
    /// The column (`location`, `purchase_cost`), or the attribute's key.
    pub field: String,
    /// Whether `field` is an attribute key.
    pub attribute: bool,
    /// The attribute's title in its kind, when it has one. Columns are
    /// named by the client.
    pub label: Option<String>,
    /// How the values read; a list of references reads by its items.
    pub format: Format,
    pub before: Value,
    pub after: Value,
}

/// The names an entry's references read as. A reference that names
/// nothing here was removed.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Names {
    pub users: HashMap<Uuid, String>,
    pub assets: HashMap<i32, AssetName>,
    pub groups: HashMap<i32, String>,
    pub kinds: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AssetName {
    pub name: String,
    pub asset_tag: Option<String>,
}

/// One write to an asset's fields.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldEntry {
    /// The asset's kind after the write, whose titles and order the
    /// attribute changes take.
    pub kind: String,
    pub changes: Vec<FieldChange>,
    pub names: Names,
    /// Who made the write.
    pub actor_uuid: Option<Uuid>,
}

impl FieldEntry {
    /// The entry as the timeline answers it.
    pub fn to_json(&self) -> Value {
        json!({
            "changes": self.changes,
            "names": self.names,
        })
    }

    /// The references the changes hold, for naming them.
    pub fn references(&self) -> References {
        let mut out = References::default();
        for change in &self.changes {
            for value in [&change.before, &change.after] {
                for item in items(value) {
                    match change.format {
                        Format::User => {
                            if let Some(uuid) = item.as_str().and_then(|s| Uuid::parse_str(s).ok())
                            {
                                out.users.insert(uuid);
                            }
                        }
                        Format::Asset => out.assets.extend(id_of(item)),
                        Format::Group => out.groups.extend(id_of(item)),
                        Format::Kind => {
                            if let Some(slug) = item.as_str() {
                                out.kinds.insert(slug.to_string());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        out
    }
}

/// The ids and slugs an entry names.
#[derive(Debug, Default)]
pub struct References {
    pub users: HashSet<Uuid>,
    pub assets: HashSet<i32>,
    pub groups: HashSet<i32>,
    pub kinds: HashSet<String>,
}

fn items(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(list) => list.iter().collect(),
        Value::Null => Vec::new(),
        other => vec![other],
    }
}

fn id_of(value: &Value) -> Option<i32> {
    match value {
        Value::String(s) => s.trim().parse().ok(),
        Value::Number(n) => n.as_i64().and_then(|n| i32::try_from(n).ok()),
        _ => None,
    }
}

/// Each kind's attribute schema and field order, by slug.
pub struct KindSchemas {
    by_slug: HashMap<String, (Value, Vec<String>)>,
}

impl KindSchemas {
    pub fn from_kinds(kinds: &[AssetKind]) -> Self {
        Self {
            by_slug: kinds
                .iter()
                .map(|k| {
                    let order = normalise_order(&k.attribute_schema, &stored_order(&k.field_order));
                    (k.slug.clone(), (k.attribute_schema.clone(), order))
                })
                .collect(),
        }
    }

    fn prop(&self, kind: &str, key: &str) -> Option<&Value> {
        self.by_slug
            .get(kind)
            .and_then(|(schema, _)| schema.pointer(&format!("/properties/{}", pointer_escape(key))))
    }

    fn order(&self, kind: &str) -> &[String] {
        self.by_slug
            .get(kind)
            .map(|(_, order)| order.as_slice())
            .unwrap_or_default()
    }
}

fn pointer_escape(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

/// How an attribute's values read, from its property in the kind.
fn attribute_format(prop: Option<&Value>, value: &Value) -> Format {
    let Some(prop) = prop else {
        return match value {
            Value::Bool(_) => Format::Boolean,
            Value::Number(_) => Format::Number,
            Value::String(_) | Value::Null => Format::Text,
            _ => Format::Json,
        };
    };
    if is_money(prop) {
        return Format::Money;
    }
    let typed = if prop.get("type").and_then(Value::as_str) == Some("array") {
        prop.get("items").unwrap_or(&Value::Null)
    } else {
        prop
    };
    match typed.get("format").and_then(Value::as_str) {
        Some("date") => return Format::Date,
        Some("date-time") => return Format::DateTime,
        Some("user-uuid") => return Format::User,
        Some("asset-ref") => return Format::Asset,
        Some("group-ref") => return Format::Group,
        _ => {}
    }
    match typed.get("type").and_then(Value::as_str) {
        Some("boolean") => Format::Boolean,
        Some("number" | "integer") => Format::Number,
        Some("string") => Format::Text,
        _ => Format::Json,
    }
}

/// The purchase cost a row holds, as `{ amount, currency }`, else null.
fn cost_of(row: &Value) -> Value {
    match (
        row.get(COST_COLUMNS[0]).and_then(Value::as_i64),
        row.get(COST_COLUMNS[1]).and_then(Value::as_str),
    ) {
        (Some(minor), Some(code)) => {
            let code = code.trim();
            json!({
                "amount": crate::utils::money::format_minor(minor, code).ok(),
                "currency": code,
            })
        }
        _ => Value::Null,
    }
}

/// What an update of an asset changed, from the row `before` and `after` it
/// (an audit row's `before_jsonb` and `after_jsonb`): the shown columns in
/// their order, then the attributes in the kind's field order and any the
/// kind doesn't declare by key. A value the same on both sides is no
/// change.
pub fn changes(before: &Value, after: &Value, kinds: &KindSchemas) -> Vec<FieldChange> {
    let mut out = Vec::new();
    for (column, format) in COLUMNS {
        let (was, now) = if *column == purchase_cost::FIELD {
            (cost_of(before), cost_of(after))
        } else {
            (
                before.get(*column).cloned().unwrap_or(Value::Null),
                after.get(*column).cloned().unwrap_or(Value::Null),
            )
        };
        if was != now {
            out.push(FieldChange {
                field: column.to_string(),
                attribute: false,
                label: None,
                format: *format,
                before: was,
                after: now,
            });
        }
    }

    let kind = after
        .get("kind")
        .or_else(|| before.get("kind"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let empty = Map::new();
    let was = before
        .get("attributes")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let now = after
        .get("attributes")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let mut keys: Vec<&String> = was
        .keys()
        .chain(now.keys())
        .filter(|k| !SYNC_NOISE_KEYS.contains(&k.as_str()))
        .collect::<HashSet<_>>()
        .into_iter()
        .filter(|k| was.get(*k) != now.get(*k))
        .collect();
    let order = kinds.order(kind);
    keys.sort_by_key(|k| {
        (
            order.iter().position(|o| o == *k).unwrap_or(usize::MAX),
            (*k).clone(),
        )
    });
    for key in keys {
        let before = was.get(key).cloned().unwrap_or(Value::Null);
        let after = now.get(key).cloned().unwrap_or(Value::Null);
        let prop = kinds.prop(kind, key);
        let sample = if after.is_null() { &before } else { &after };
        out.push(FieldChange {
            field: key.clone(),
            attribute: true,
            label: prop
                .and_then(|p| p.get("title"))
                .and_then(Value::as_str)
                .map(str::to_string),
            format: attribute_format(prop, sample),
            before,
            after,
        });
    }
    out
}

/// The changes `visible` lets a viewer see of an asset of `kind`: no
/// attribute the kind keeps for staff or no longer declares, and no
/// purchase cost or notes, for anyone but staff.
pub fn for_viewer(changes: &mut Vec<FieldChange>, kind: &str, visible: &VisibleAttributes) {
    let staff = visible.shows_staff_fields();
    changes.retain(|c| {
        if c.attribute {
            visible.shows(kind, &c.field)
        } else {
            staff || !matches!(c.field.as_str(), "notes" | purchase_cost::FIELD)
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds() -> KindSchemas {
        let schema = json!({
            "type": "object",
            "properties": {
                "cost": { "type": "object", "format": "money", "staffOnly": true, "title": "Cost" },
                "owner": { "type": "string", "format": "user-uuid", "title": "Owner" },
                "spares": { "type": "array", "items": { "type": "string", "format": "asset-ref" } },
                "colour": { "type": "string" }
            }
        });
        KindSchemas {
            by_slug: HashMap::from([(
                "dock".to_string(),
                (
                    schema,
                    vec![
                        "colour".into(),
                        "owner".into(),
                        "spares".into(),
                        "cost".into(),
                    ],
                ),
            )]),
        }
    }

    #[test]
    fn a_write_reads_as_its_columns_then_its_attributes_in_field_order() {
        let before = json!({
            "kind": "dock", "location": "Studio A", "updated_at": "x", "status": "in_stock",
            "purchase_cost_minor": null, "purchase_cost_currency": null,
            "attributes": { "colour": "red", "owner": "u1", "last_sync_time": "1", "gone": 1 }
        });
        let after = json!({
            "kind": "dock", "location": "Studio B", "updated_at": "y", "status": "in_service",
            "purchase_cost_minor": 125050, "purchase_cost_currency": "AUD",
            "attributes": { "colour": "blue", "owner": "u1", "last_sync_time": "2", "spares": ["4"] }
        });
        let found = changes(&before, &after, &kinds());
        let fields: Vec<&str> = found.iter().map(|c| c.field.as_str()).collect();
        // No status, no timestamp, no sync time; the cost as one field.
        assert_eq!(
            fields,
            ["location", "purchase_cost", "colour", "spares", "gone"]
        );
        let cost = &found[1];
        assert_eq!(cost.format, Format::Money);
        assert_eq!(cost.before, Value::Null);
        assert_eq!(
            cost.after,
            json!({ "amount": "1250.50", "currency": "AUD" })
        );
        assert_eq!(found[3].format, Format::Asset);
        assert!(found[2].attribute && found[2].label.is_none());
        // A key the kind no longer declares reads by its value.
        assert_eq!(found[4].format, Format::Number);
        assert_eq!(found[4].after, Value::Null);
    }

    #[test]
    fn only_a_sync_time_is_no_change() {
        let before = json!({ "kind": "dock", "attributes": { "last_sync_time": "1" } });
        let after = json!({ "kind": "dock", "attributes": { "last_sync_time": "2" } });
        assert!(changes(&before, &after, &kinds()).is_empty());
    }

    #[test]
    fn references_name_their_ids_and_viewers_lose_what_is_staffs() {
        let before = json!({
            "kind": "dock", "notes": "n1", "primary_user_uuid": null,
            "attributes": { "cost": { "amount": "1.00", "currency": "AUD" }, "owner": null }
        });
        let user = Uuid::now_v7();
        let after = json!({
            "kind": "dock", "notes": "n2", "primary_user_uuid": user,
            "purchase_cost_minor": 100, "purchase_cost_currency": "AUD",
            "attributes": { "cost": { "amount": "2.00", "currency": "AUD" }, "owner": user, "spares": ["7", "x"] }
        });
        let found = changes(&before, &after, &kinds());
        let entry = FieldEntry {
            kind: "dock".into(),
            changes: found.clone(),
            names: Names::default(),
            actor_uuid: None,
        };
        let refs = entry.references();
        assert_eq!(refs.users, HashSet::from([user]));
        assert_eq!(refs.assets, HashSet::from([7]));
        assert_eq!(
            found
                .iter()
                .find(|c| c.field == "owner")
                .map(|c| c.label.clone()),
            Some(Some("Owner".into()))
        );

        let schema = json!({ "type": "object", "properties": {
            "cost": { "type": "object", "format": "money", "staffOnly": true },
            "owner": { "type": "string", "format": "user-uuid" },
            "spares": { "type": "array", "items": { "type": "string" } }
        }});
        let requester = VisibleAttributes::from_schemas([("dock", &schema)]);
        let mut seen = found.clone();
        for_viewer(&mut seen, "dock", &requester);
        let fields: Vec<&str> = seen.iter().map(|c| c.field.as_str()).collect();
        assert_eq!(fields, ["primary_user_uuid", "owner", "spares"]);

        let mut all = found.clone();
        for_viewer(&mut all, "dock", &VisibleAttributes::everything());
        assert_eq!(all, found);
    }
}
