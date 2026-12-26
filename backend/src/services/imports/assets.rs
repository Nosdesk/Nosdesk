//! Asset CSV importer.
//!
//! Natural key: `asset_tag` by default, or `serial_number`, as the
//! admin picks at the Map step (`ImportOptions::match_by`). Rows whose
//! key matches an existing asset upsert (UPDATE); rows with no key, or a
//! key that doesn't match, INSERT. The empty-key case is the "first day,
//! importing from a spreadsheet" path. A tag more than one asset holds is
//! a row error, and so is a tag or serial that more than one row of the
//! file holds: every such row is skipped, so the admin picks the right
//! one. Matched by serial, a tag another asset holds is an error, so an
//! import never leaves two assets sharing a tag. The mode
//! (`ImportOptions::mode`) narrows which rows write: only new ones skip a
//! matched row as already there, only existing ones skip an unmatched row
//! as not found. A blank cell never clears a column on update; a
//! blank kind keeps the asset's kind, and on a new asset takes the default
//! kind when one is set. A matched row is compared field by field with its
//! asset (columns, attributes, model link, groups added, status): one that
//! changes nothing is unchanged, and the commit writes nothing for it.
//!
//! Kind attributes are fields of their own ([`attribute_defs`]): each key
//! a kind's schema defines, less the keys a directory sync owns. A row's
//! attribute cells are read as its kind's schema types them and merged
//! into the asset's attributes, a blank cell leaving the stored value;
//! the result is checked against the kind's schema once per row. A new
//! asset must carry its kind's required attributes. An existing one is
//! checked as `PUT /assets/{id}` checks it: when the row writes an
//! attribute or changes the kind. A value for an attribute the row's kind
//! doesn't have is left out and counted ([`RowResult::dropped`]), not an
//! error.
//!
//! An update writes only what `PUT /assets/{id}` and the asset page would.
//! An asset synced from Microsoft takes its attributes from the file and
//! no other column: the rest of its row must match what's stored. An
//! asset linked to a model keeps its kind, since the model sets it. A kind
//! change never leaves the asset holding attributes the new kind doesn't
//! define. Any other row is an error that points to the asset page.
//!
//! Status follows the status rules ([`status_rules`]). A new asset is
//! created in the row's status with one Imported event
//! ([`asset_lifecycle_repo::create`]); a blank cell starts it in service. An
//! existing asset moves through [`asset_lifecycle_repo::transition`]
//! (reason Imported, naming the job) after its own write; a blank cell
//! leaves the status. Disposed and on loan come from a disposal or a loan,
//! a disposed asset keeps its status, one out on loan leaves it only by its
//! return, and nothing moves back to on order; the dry run asks the same
//! rules the write does and refuses each such row in their words. A synced
//! asset's status moves too, as on the asset page.
//!
//! Where an asset is and usually lives (location 1.2): a site, by its code
//! or else its name, and a location inside it, by its path ("Level 2 >
//! Comms room") or a name only one of its locations has ([`SITE`] and the
//! three beside it). A whole path in a site column ("Head office › Level 2
//! › Comms room") names both while its location column is blank. The
//! fields are offered once the workspace has a live site. The commit moves
//! the asset through the move ledger
//! ([`asset_places::move_asset`], reason `import`, naming the job); a
//! usual site alone puts the asset there too, since a move to the usual
//! place is how the ledger records one. A blank cell leaves the place.

use bigdecimal::{BigDecimal, ToPrimitive};
use chrono::NaiveDate;
use diesel::prelude::*;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

use crate::db::DbConnection;
use crate::models::{
    Asset, AssetGroup, AssetKind, AssetLifecycleEvent, AssetModel, AssetNamedStatus, AssetStatus,
    AssetUpdate, Manufacturer, MoveReason, MoveSource, NewAsset, NewAssetGroup, NewAssetModel,
    NewManufacturer,
};
use crate::repository::asset_groups as group_repo;
use crate::repository::asset_kinds as kind_repo;
use crate::repository::asset_lifecycle::{
    self as asset_lifecycle_repo, FirstEvent, MoveError, TransitionError,
};
use crate::repository::asset_loans as asset_loans_repo;
use crate::repository::asset_models as model_repo;
use crate::repository::asset_places::{self, MoveInput, Place};
use crate::repository::asset_statuses as named_status_repo;
use crate::repository::assets as asset_repo;
use crate::repository::manufacturers as manufacturer_repo;
use crate::repository::places::placing::{FindError, PlaceDirectory};
use crate::repository::places::{placing, sites as sites_repo, PlaceError, PlaceReader};
use crate::repository::workspaces as workspace_repo;
use crate::services::assets::kinds::{validate_attributes, AttributeError};
use crate::services::assets::model_stamp::stamp_default_attributes;
use crate::services::assets::purchase_cost::{self, PurchaseCost};
use crate::services::assets::status_rules::{self, MoveFacts, MoveRefused, Named};
use crate::services::assets::SYNC_OWNED_ATTRIBUTE_KEYS;
use crate::services::custom_fields::order::{normalise_order, stored_order};
use crate::services::custom_fields::references;

use super::catalog::Catalog;
use super::csv_parser::ParsedCsv;
use super::safe_cells::csv_formula_safe;
use super::types::{
    duplicate_in_file, CatalogKind, CatalogPlan, CatalogRef, CommitError, Committed, CreatedLink,
    DateOrder, DecimalMark, DroppedCell, FieldChange, FieldGroup, FieldSpec, ImportContext,
    ImportMode, ImportOptions, ImportType, ImportedRecords, Importer, MatchBy, Notice,
    PlannedModel, RecordId, RowOutcome, RowPlan, RowResult, ValueAnswer, ValueType,
};
use super::values::{self, normalize_value, Choice, LookupKind, ValueContext};

/// Universal CSV columns the importer accepts. Export writes
/// these first (same order/names) so a round-trip upserts on
/// `asset_tag` without column drift.
pub const IMPORT_HEADERS: &[&str] = &[
    "name",
    "kind",
    "asset_tag",
    "serial_number",
    "manufacturer",
    "model",
    "location",
    "notes",
    "quantity",
    "unit",
    "low_stock_threshold",
];

/// Columns appended on export only. The importer ignores `attributes`, and
/// an unchanged `status` writes nothing, so re-importing an unmodified
/// export is a no-op upsert on the shared columns. `status_label` names the
/// asset's named status (blank for the plain category), which the importer
/// reads beside `status`.
///
/// The purchase cost (one unit's, on a stock-tracked asset) follows, blank
/// for anyone but staff, under the headers [`cost_headers`] gives; the
/// importer reads them back.
pub const EXPORT_EXTRA_HEADERS: &[&str] = &["status", "attributes", "status_label"];

/// The field ids of the asset's purchase cost and its currency, in a
/// namespace no attribute key takes (keys are `^[a-z][a-z0-9_]*$`). The
/// cost arrived after kinds could already hold an attribute keyed
/// `purchase_cost`; that attribute keeps its bare id, so a saved column
/// choice, a template or a restore file that named it still means it, and
/// the core column never takes its place.
pub const PURCHASE_COST: &str = "asset:purchase_cost";
pub const PURCHASE_CURRENCY: &str = "asset:purchase_currency";

/// The plain headers a template or export writes for [`PURCHASE_COST`] and
/// [`PURCHASE_CURRENCY`], which name them when no attribute of the
/// workspace has that key (`types::field_for_header`).
pub const PURCHASE_COST_HEADER: &str = "purchase_cost";
pub const PURCHASE_CURRENCY_HEADER: &str = "purchase_currency";

/// The headers a template or export writes for the purchase cost and its
/// currency, given the workspace's kinds: the plain names, except where an
/// attribute has that key (the plain header names the attribute), where
/// the field's id, which can't be misread.
pub fn cost_headers(kinds: &[AssetKind]) -> [String; 2] {
    let defs = attribute_defs(kinds);
    let header = |plain: &str, id: &str| {
        if defs.iter().any(|d| d.id == plain) {
            id.to_string()
        } else {
            plain.to_string()
        }
    };
    [
        header(PURCHASE_COST_HEADER, PURCHASE_COST),
        header(PURCHASE_CURRENCY_HEADER, PURCHASE_CURRENCY),
    ]
}

/// [`cost_headers`] for the pinned workspace.
pub fn workspace_cost_headers(
    conn: &mut DbConnection,
) -> Result<[String; 2], diesel::result::Error> {
    Ok(cost_headers(&kind_repo::list_kinds(conn)?))
}

/// The field ids of where an asset is and usually lives: a site and a
/// location inside it, each. Namespaced as the purchase cost is, so an
/// attribute keyed `site` keeps its bare id.
pub const SITE: &str = "asset:site";
pub const SITE_LOCATION: &str = "asset:site_location";
pub const USUAL_SITE: &str = "asset:usual_site";
pub const USUAL_SITE_LOCATION: &str = "asset:usual_site_location";

/// Each place field with the plain header a file writes for it, its label
/// and its catalogue key.
const PLACE_FIELDS: [(&str, &str, &str, &str); 4] = [
    (SITE, "site", "Site", "import-field-assets-site"),
    (
        SITE_LOCATION,
        "site_location",
        "Location in site",
        "import-field-assets-site-location",
    ),
    (
        USUAL_SITE,
        "usual_site",
        "Usual site",
        "import-field-assets-usual-site",
    ),
    (
        USUAL_SITE_LOCATION,
        "usual_site_location",
        "Usual location in site",
        "import-field-assets-usual-site-location",
    ),
];

/// The headers the snapshot export writes for the place fields, after the
/// purchase cost: the plain names, except where an attribute has that key,
/// where the field's id, as [`cost_headers`] does.
pub fn place_headers(kinds: &[AssetKind]) -> [String; 4] {
    let defs = attribute_defs(kinds);
    PLACE_FIELDS.map(|(id, plain, _, _)| {
        if defs.iter().any(|d| d.id == plain) {
            id.to_string()
        } else {
            plain.to_string()
        }
    })
}

/// [`place_headers`] for the pinned workspace.
pub fn workspace_place_headers(
    conn: &mut DbConnection,
) -> Result<[String; 4], diesel::result::Error> {
    Ok(place_headers(&kind_repo::list_kinds(conn)?))
}

/// Every status in picker order, with its label.
const STATUSES: &[(AssetStatus, &str)] = &[
    (AssetStatus::InService, "In service"),
    (AssetStatus::InStock, "In stock"),
    (AssetStatus::OnOrder, "On order"),
    (AssetStatus::InTransit, "In transit"),
    (AssetStatus::InRepair, "In repair"),
    (AssetStatus::OnLoan, "On loan"),
    (AssetStatus::Retired, "Retired"),
    (AssetStatus::Lost, "Lost"),
    (AssetStatus::Disposed, "Disposed"),
];

/// Why disposed and on loan can't be picked for the Status column: the
/// asset page sets them, with the disposal record or the loan.
pub const STATUS_SET_AFTER_IMPORT: &str = "Set by a disposal or a loan after import";

/// Whether only a disposal or a loan sets `status`, never an import: a
/// status no asset starts in.
fn set_after_import(status: AssetStatus) -> bool {
    !status_rules::flags(status).start
}

/// A status cell as the status it names, by key or label, ignoring case,
/// spacing, `_` and `-`.
fn read_status(cell: &str) -> Option<AssetStatus> {
    let wanted = values::loose(cell);
    STATUSES
        .iter()
        .find(|(status, label)| {
            values::loose(status.as_str()) == wanted || values::loose(label) == wanted
        })
        .map(|(status, _)| *status)
}

/// Where a status cell puts an asset: a category, and the workspace's named
/// status inside it (`None`: the plain category).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct StatusTo {
    category: AssetStatus,
    named: Option<i32>,
}

/// A status cell as the status it names: a category by its exact key or
/// name (ignoring case), else a live named status by label or slug, or a
/// category, ignoring case, spacing, `_` and `-`. A cell that names two (a
/// named status and another category, or two named statuses) is refused,
/// naming both.
fn read_status_cell(cell: &str, named: &[AssetNamedStatus]) -> Result<StatusTo, String> {
    // A category's own key or name, as an export or a template writes it,
    // is that category, whatever a named status answers to.
    if let Some((category, _)) = STATUSES.iter().find(|(status, label)| {
        cell.trim().eq_ignore_ascii_case(status.as_str()) || cell.trim().eq_ignore_ascii_case(label)
    }) {
        return Ok(StatusTo {
            category: *category,
            named: None,
        });
    }
    let wanted = values::loose(cell);
    let category = read_status(cell);
    let hits: Vec<(&AssetNamedStatus, AssetStatus)> = named
        .iter()
        .filter(|s| s.archived_at.is_none())
        .filter(|s| values::loose(&s.label) == wanted || values::loose(&s.slug) == wanted)
        .filter_map(|s| s.category().map(|c| (s, c)))
        .collect();
    match (hits.as_slice(), category) {
        ([], Some(category)) => Ok(StatusTo {
            category,
            named: None,
        }),
        ([], None) => Err(format!("'{cell}' isn't a status")),
        // A named status of the category the cell also names is that one.
        ([(one, of)], category) if category.is_none_or(|c| c == *of) => Ok(StatusTo {
            category: *of,
            named: Some(one.id),
        }),
        (many, category) => {
            let mut names: Vec<String> = many
                .iter()
                .map(|(s, of)| format!("{} (in {})", s.label, status_label(of.as_str())))
                .collect();
            names.extend(
                category
                    .filter(|c| many.iter().all(|(_, of)| of != c))
                    .map(|c| status_label(c.as_str()).to_string()),
            );
            Err(format!(
                "'{cell}' names more than one status: {}",
                names.join(", ")
            ))
        }
    }
}

/// A category's name as the importer lists it, or the key itself for one
/// outside the nine.
fn status_label(key: &str) -> &str {
    STATUSES
        .iter()
        .find(|(status, _)| status.as_str() == key)
        .map_or(key, |(_, label)| *label)
}

/// The template's columns before a kind's attributes, in order. An
/// attribute whose key is one of these is named `attr:<key>`.
pub const TEMPLATE_CORE_HEADERS: &[&str] = &[
    "name",
    "kind",
    "asset_tag",
    "serial_number",
    "status",
    "manufacturer",
    "model",
    "location",
    "primary_user",
    "purchase_date",
    PURCHASE_COST,
    PURCHASE_CURRENCY,
    "groups",
    "notes",
    "quantity",
    "unit",
    "low_stock_threshold",
];

/// What an attribute's field id starts with when its key is a core column,
/// as the asset list names attribute columns.
pub const ATTRIBUTE_PREFIX: &str = "attr:";

/// One attribute key a column can feed, across the kinds that define it.
#[derive(Debug, Clone)]
pub struct AttributeDef {
    pub key: String,
    /// Field id: the key, or `attr:<key>` when the key is a core column.
    pub id: String,
    /// The title the first kind defining it gives it, else the key in words.
    pub title: String,
    /// Each kind that defines it, in kind order: slug, label and the
    /// property's schema.
    pub kinds: Vec<(String, String, Value)>,
    /// Kinds whose schema requires it.
    pub required_for: Vec<String>,
}

impl AttributeDef {
    fn prop(&self, kind: &str) -> Option<&Value> {
        self.kinds
            .iter()
            .find(|(slug, _, _)| slug == kind)
            .map(|(_, _, prop)| prop)
    }

    /// The field a column maps to: typed as the first kind defining it
    /// types it, with every kind's enum options.
    fn field_spec(&self) -> FieldSpec {
        let first = self.kinds.first().map(|(_, _, prop)| prop);
        let mut options: Vec<String> = Vec::new();
        for (_, _, prop) in &self.kinds {
            for option in enum_options(prop) {
                if !options.contains(&option) {
                    options.push(option);
                }
            }
        }
        let value_type = first.map_or(ValueType::Text, value_type_of);
        let mut spec = attribute_spec(&self.id, &self.title, value_type);
        spec.kinds = Some(self.kinds.iter().map(|(slug, _, _)| slug.clone()).collect());
        if value_type == ValueType::Enum {
            spec.enum_values = Some(options);
        }
        if !self.required_for.is_empty() {
            spec.required_for = Some(self.required_for.clone());
        }
        spec
    }
}

/// An attribute field, never required at the Map step.
fn attribute_spec(id: &str, title: &str, value_type: ValueType) -> FieldSpec {
    let mut spec = FieldSpec::fixed(
        ImportType::Assets,
        id,
        title,
        FieldGroup::Attribute,
        value_type,
        false,
    );
    spec.label_key = None;
    if value_type == ValueType::Date {
        spec.format = Some("YYYY-MM-DD".to_string());
    }
    spec
}

/// A property's enum options that are text.
pub(super) fn enum_options(prop: &Value) -> Vec<String> {
    prop.get("enum")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Whether a property's `enum` only suggests values (`x-allow-custom`), so a
/// cell may hold any text.
pub(super) fn allows_custom(prop: &Value) -> bool {
    prop.get("x-allow-custom").and_then(Value::as_bool) == Some(true)
}

/// How a property's cells read.
pub(super) fn value_type_of(prop: &Value) -> ValueType {
    if crate::services::custom_fields::money::is_money(prop) {
        return ValueType::Money;
    }
    match prop.get("type").and_then(Value::as_str) {
        Some("boolean") => return ValueType::Boolean,
        Some("number" | "integer") => return ValueType::Number,
        Some("array") => return ValueType::Array,
        _ => {}
    }
    if prop.get("enum").and_then(Value::as_array).is_some() && !allows_custom(prop) {
        return ValueType::Enum;
    }
    match prop.get("format").and_then(Value::as_str) {
        Some("date") => ValueType::Date,
        Some("date-time") => ValueType::DateTime,
        Some("user-uuid") => ValueType::User,
        Some("asset-ref") => ValueType::AssetRef,
        Some("group-ref") => ValueType::Group,
        Some("email") => ValueType::Email,
        _ => ValueType::Text,
    }
}

/// `warranty_end` as "Warranty end".
pub(super) fn humanize(key: &str) -> String {
    let words = key.replace('_', " ");
    let words = words.trim();
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A property's title, else its key in words.
fn title_of(key: &str, prop: &Value) -> String {
    prop.get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map_or_else(|| humanize(key), String::from)
}

/// Whether a property is fed by a directory sync rather than typed.
fn is_synced(key: &str, prop: &Value) -> bool {
    SYNC_OWNED_ATTRIBUTE_KEYS.contains(&key)
        || prop.get("synced").and_then(Value::as_bool) == Some(true)
}

/// Every attribute a column can feed, from the kinds in kind order, sorted
/// by title. Keys a directory sync owns, and properties marked `synced`,
/// are left out.
pub fn attribute_defs(kinds: &[AssetKind]) -> Vec<AttributeDef> {
    let mut defs: Vec<AttributeDef> = Vec::new();
    for kind in kinds {
        let Some(properties) = kind
            .attribute_schema
            .get("properties")
            .and_then(Value::as_object)
        else {
            continue;
        };
        let required = required_keys(&kind.attribute_schema);
        for (key, prop) in properties {
            if is_synced(key, prop) {
                continue;
            }
            let at = match defs.iter().position(|d| &d.key == key) {
                Some(at) => at,
                None => {
                    let id = if TEMPLATE_CORE_HEADERS.contains(&key.as_str()) {
                        format!("{ATTRIBUTE_PREFIX}{key}")
                    } else {
                        key.clone()
                    };
                    defs.push(AttributeDef {
                        key: key.clone(),
                        id,
                        title: title_of(key, prop),
                        kinds: Vec::new(),
                        required_for: Vec::new(),
                    });
                    defs.len() - 1
                }
            };
            let def = &mut defs[at];
            def.kinds
                .push((kind.slug.clone(), kind.label.clone(), prop.clone()));
            if required.contains(key) {
                def.required_for.push(kind.slug.clone());
            }
        }
    }
    defs.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.key.cmp(&b.key))
    });
    defs
}

/// The keys a kind's schema requires.
fn required_keys(schema: &Value) -> HashSet<String> {
    schema
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(|k| k.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// The template's header row for `kind` (a slug, or `None` for core
/// columns only): the core columns, then the kind's attributes in its
/// field order. `None` when no kind has that slug.
pub fn template_headers(
    conn: &mut DbConnection,
    kind: Option<&str>,
) -> Result<Option<Vec<String>>, diesel::result::Error> {
    let kinds = kind_repo::list_kinds(conn)?;
    let [cost, currency] = cost_headers(&kinds);
    let mut headers: Vec<String> = TEMPLATE_CORE_HEADERS
        .iter()
        .map(|id| match *id {
            PURCHASE_COST => cost.clone(),
            PURCHASE_CURRENCY => currency.clone(),
            other => other.to_string(),
        })
        .collect();
    let Some(kind) = kind else {
        return Ok(Some(headers));
    };
    let Some(this) = kinds.iter().find(|k| k.slug == kind) else {
        return Ok(None);
    };
    let order = normalise_order(&this.attribute_schema, &stored_order(&this.field_order));
    let position = |key: &str| order.iter().position(|k| k == key).unwrap_or(usize::MAX);
    let mut own: Vec<(usize, String)> = attribute_defs(&kinds)
        .into_iter()
        .filter(|def| def.prop(kind).is_some())
        .map(|def| (position(&def.key), def.id))
        .collect();
    own.sort();
    headers.extend(own.into_iter().map(|(_, id)| id));
    Ok(Some(headers))
}

/// The template as CSV bytes: a BOM so Excel reads it as UTF-8, then the
/// header row, each cell guarded against formulas.
pub fn template_csv(headers: &[String]) -> Result<Vec<u8>, csv::Error> {
    let mut buf = "\u{FEFF}".as_bytes().to_vec();
    {
        let mut wtr = csv::Writer::from_writer(&mut buf);
        wtr.write_record(headers.iter().map(|h| csv_formula_safe(h.clone())))?;
        wtr.flush()?;
    }
    Ok(buf)
}

pub struct AssetImporter;

impl Importer for AssetImporter {
    fn template_headers(&self) -> &'static [&'static str] {
        TEMPLATE_CORE_HEADERS
    }

    fn fields(&self, conn: &mut DbConnection) -> Result<Vec<FieldSpec>, diesel::result::Error> {
        use FieldGroup::{Core, Links};
        use ValueType::{Date, Enum, Money, Number, Text, User};
        let t = ImportType::Assets;
        let registry = kind_repo::list_kinds(conn)?;
        let kinds = registry.iter().map(|k| k.slug.clone()).collect();
        use ValueType::Array;
        let mut fields = vec![
            FieldSpec::fixed(t, "name", "Name", Core, Text, true),
            FieldSpec::fixed(t, "kind", "Kind", Core, Enum, true).with_enum(kinds),
            FieldSpec::fixed(t, "asset_tag", "Asset tag", Core, Text, false),
            FieldSpec::fixed(t, "serial_number", "Serial number", Core, Text, false),
            FieldSpec::fixed(t, "status", "Status", Core, Enum, false).with_enum(
                STATUSES
                    .iter()
                    .filter(|(status, _)| !set_after_import(*status))
                    .map(|(status, _)| status.as_str().to_string())
                    .collect(),
            ),
            // The export's named status beside the `status` key; blank is the
            // plain category.
            FieldSpec::fixed(t, "status_label", "Status name", Core, Text, false)
                .only_when_mapped(),
            FieldSpec::fixed(t, "location", "Location", Core, Text, false),
            FieldSpec::fixed(t, "notes", "Notes", Core, Text, false),
            FieldSpec::fixed(t, "quantity", "Quantity", Core, Number, false),
            FieldSpec::fixed(t, "unit", "Unit", Core, Text, false),
            FieldSpec::fixed(
                t,
                "low_stock_threshold",
                "Low stock threshold",
                Core,
                Number,
                false,
            ),
            FieldSpec::fixed(t, "purchase_date", "Purchase date", Core, Date, false)
                .with_format("YYYY-MM-DD"),
            // What was paid; one unit's cost on a stock-tracked asset. The
            // cell may carry its code (AUD 1250.50); else the currency
            // column's, the asset's, then the workspace's.
            FieldSpec::fixed(t, PURCHASE_COST, "Purchase cost", Core, Money, false)
                .with_label_key("import-field-assets-purchase-cost")
                .with_header(PURCHASE_COST_HEADER),
            // Text, not an option list: a code it can't read is a row error,
            // never a cost left in the workspace currency.
            FieldSpec::fixed(t, PURCHASE_CURRENCY, "Purchase currency", Core, Text, false)
                .with_label_key("import-field-assets-purchase-currency")
                .with_header(PURCHASE_CURRENCY_HEADER),
            FieldSpec::fixed(t, "primary_user", "Primary user", Core, User, false),
            FieldSpec::fixed(t, "manufacturer", "Manufacturer", Links, Text, false),
            FieldSpec::fixed(t, "model", "Model", Links, Text, false),
            FieldSpec::fixed(t, "groups", "Groups", Links, Array, false),
        ];
        // Where the asset is: offered once there is a site to name, so a
        // workspace without sites keeps reading a Site column as the
        // location text.
        if sites_repo::has_sites(conn, &PlaceReader::System)? {
            fields.extend(PLACE_FIELDS.iter().map(|(id, header, label, key)| {
                FieldSpec::fixed(t, id, label, Links, Text, false)
                    .with_label_key(key)
                    .with_header(header)
            }));
        }
        fields.extend(
            attribute_defs(&registry)
                .iter()
                .map(AttributeDef::field_spec),
        );
        Ok(fields)
    }

    fn synonyms(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("assetname", "name"),
            ("devicename", "name"),
            ("itemname", "name"),
            ("type", "kind"),
            ("assettype", "kind"),
            ("tag", "asset_tag"),
            ("tagno", "asset_tag"),
            ("assetno", "asset_tag"),
            ("assetnumber", "asset_tag"),
            ("serial", "serial_number"),
            ("sn", "serial_number"),
            ("serialno", "serial_number"),
            ("make", "manufacturer"),
            ("brand", "manufacturer"),
            ("modelno", "model"),
            ("modelnumber", "model"),
            ("room", "location"),
            ("site", "location"),
            // The place columns, once the workspace has a site; until then
            // nothing takes them.
            ("currentsite", SITE),
            ("homesite", USUAL_SITE),
            ("homelocation", USUAL_SITE_LOCATION),
            ("usuallocation", USUAL_SITE_LOCATION),
            ("comments", "notes"),
            ("comment", "notes"),
            ("note", "notes"),
            ("qty", "quantity"),
            ("purchased", "purchase_date"),
            ("dateofpurchase", "purchase_date"),
            ("datepurchased", "purchase_date"),
            ("purchaseprice", PURCHASE_COST),
            ("unitcost", PURCHASE_COST),
            ("assignedto", "primary_user"),
            ("assigneduser", "primary_user"),
            ("user", "primary_user"),
            ("usedby", "primary_user"),
            ("group", "groups"),
            ("assetgroup", "groups"),
            ("assetgroups", "groups"),
            ("tags", "groups"),
            ("state", "status"),
            ("assetstatus", "status"),
            ("lifecyclestatus", "status"),
        ]
    }

    fn value_choices(
        &self,
        conn: &mut DbConnection,
        field: &FieldSpec,
    ) -> Result<Option<Vec<Choice>>, diesel::result::Error> {
        if field.id == "status" {
            let mut choices: Vec<Choice> = STATUSES
                .iter()
                .map(|(status, label)| {
                    let mut choice = Choice::new(status.as_str(), *label);
                    if set_after_import(*status) {
                        choice.disabled = Some(STATUS_SET_AFTER_IMPORT.to_string());
                    }
                    choice
                })
                .collect();
            // The workspace's live named statuses, by slug, each telling its
            // category.
            for named in named_status_repo::list(conn, false)? {
                let mut choice = Choice::new(named.slug.clone(), named.label.clone());
                choice.detail = Some(status_label(&named.category).to_string());
                if named.category().is_none_or(set_after_import) {
                    choice.disabled = Some(STATUS_SET_AFTER_IMPORT.to_string());
                }
                choices.push(choice);
            }
            return Ok(Some(choices));
        }
        if field.id != "kind" {
            return Ok(values::enum_choices(field));
        }
        Ok(Some(
            kind_repo::list_kinds(conn)?
                .into_iter()
                .map(|k| Choice::new(k.slug, k.label))
                .collect(),
        ))
    }

    fn value_synonyms(&self, field: &str) -> &'static [(&'static str, &'static str)] {
        match field {
            "kind" => &[
                ("cam", "camera"),
                ("notebook", "laptop"),
                ("macbook", "laptop"),
                ("pc", "desktop"),
                ("workstation", "desktop"),
                ("display", "monitor"),
                ("screen", "monitor"),
                ("mobile", "phone"),
                ("mobile phone", "phone"),
                ("cell phone", "phone"),
                ("smartphone", "phone"),
                ("switch", "network_device"),
                ("router", "network_device"),
                ("access point", "network_device"),
                ("car", "vehicle"),
                ("van", "vehicle"),
                ("truck", "vehicle"),
                ("ute", "vehicle"),
                ("licence", "license"),
                ("software", "license"),
            ],
            "status" => &[
                ("in use", "in_service"),
                ("active", "in_service"),
                ("deployed", "in_service"),
                ("assigned", "in_service"),
                ("live", "in_service"),
                ("spare", "in_stock"),
                ("available", "in_stock"),
                ("in storage", "in_stock"),
                ("stored", "in_stock"),
                ("storage", "in_stock"),
                ("unassigned", "in_stock"),
                ("broken", "in_repair"),
                ("faulty", "in_repair"),
                ("damaged", "in_repair"),
                ("repair", "in_repair"),
                ("needs repair", "in_repair"),
                ("being repaired", "in_repair"),
                ("ordered", "on_order"),
                ("on backorder", "on_order"),
                ("shipping", "in_transit"),
                ("shipped", "in_transit"),
                ("loaned", "on_loan"),
                ("lent", "on_loan"),
                ("borrowed", "on_loan"),
                ("decommissioned", "retired"),
                ("end of life", "retired"),
                ("eol", "retired"),
                ("inactive", "retired"),
                ("missing", "lost"),
                ("stolen", "lost"),
                ("scrapped", "disposed"),
                ("recycled", "disposed"),
                ("written off", "disposed"),
            ],
            _ => &[],
        }
    }

    /// Attributes are answered per kind: each kind's options, typed as that
    /// kind's schema types the key.
    fn value_contexts(
        &self,
        conn: &mut DbConnection,
        field: &FieldSpec,
    ) -> Result<Option<Vec<ValueContext>>, diesel::result::Error> {
        if field.group != FieldGroup::Attribute {
            return Ok(None);
        }
        let kinds = kind_repo::list_kinds(conn)?;
        let Some(def) = attribute_defs(&kinds)
            .into_iter()
            .find(|d| d.id == field.id)
        else {
            return Ok(Some(Vec::new()));
        };
        Ok(Some(
            def.kinds
                .iter()
                .map(|(slug, label, prop)| {
                    let mut spec = attribute_spec(&def.id, &field.label, value_type_of(prop));
                    let options = enum_options(prop);
                    if spec.value_type == ValueType::Enum {
                        spec.enum_values = Some(options);
                    }
                    ValueContext {
                        key: slug.clone(),
                        label: label.clone(),
                        spec,
                    }
                })
                .collect(),
        ))
    }

    /// Attributes are answered per kind, models per manufacturer.
    fn context_family(&self, field: &FieldSpec) -> Option<&'static str> {
        if field.group == FieldGroup::Attribute {
            Some(KIND_FAMILY)
        } else if field.id == "model" {
            Some(MANUFACTURER_FAMILY)
        } else {
            None
        }
    }

    /// A model's kind can be a row's kind, so models settle first.
    fn context_families(&self) -> &'static [&'static str] {
        &[MANUFACTURER_FAMILY, KIND_FAMILY]
    }

    fn lookups(
        &self,
        conn: &mut DbConnection,
        field: &FieldSpec,
        contexts: &[String],
    ) -> Result<Option<Vec<values::LookupContext>>, diesel::result::Error> {
        let Some(kind) = lookup_kind(&field.id) else {
            return Ok(None);
        };
        if kind == LookupKind::Person {
            return Ok(Some(vec![values::LookupContext {
                key: String::new(),
                label: None,
                lookup: values::Lookup::new(kind, member_choices(conn)?),
            }]));
        }
        Ok(Some(Catalog::load(conn)?.lookups(kind, contexts)))
    }

    /// Each row's kind, as [`plan_row`] reads it, or the manufacturer its
    /// model is matched under.
    fn row_contexts(
        &self,
        conn: &mut DbConnection,
        grid: &ParsedCsv,
        options: &ImportOptions,
        family: &str,
    ) -> Result<HashMap<usize, String>, diesel::result::Error> {
        let lookups = Lookups::load(conn)?;
        let mut out = HashMap::new();
        for record in grid.records() {
            let row = with_constants(record.values, &lookups, options);
            let context = match family {
                MANUFACTURER_FAMILY => Some(pick_maker(&row, &lookups, options).context(&lookups)),
                KIND_FAMILY => row_kind(&row, &lookups, options),
                _ => None,
            };
            if let Some(context) = context {
                out.insert(record.source_row, context);
            }
        }
        Ok(out)
    }

    fn dry_run(
        &self,
        conn: &mut DbConnection,
        parsed: &ParsedCsv,
        ctx: &ImportContext,
    ) -> Result<RowPlan, diesel::result::Error> {
        if let Some(err) = check_headers(&parsed.headers) {
            return Ok(RowPlan {
                file_error: Some(err),
                ..Default::default()
            });
        }

        let lookups = Lookups::load(conn)?;
        let planned = plan_all(parsed, &lookups, &ctx.options);
        let mut plan = RowPlan::default();
        let mut keyless = 0;

        for entry in planned.entries {
            let row = &entry.row;
            let result = match entry.planned {
                Ok(planned) => {
                    let mut result = match planned.action {
                        RowAction::Create => {
                            if is_keyless(row) {
                                keyless += 1;
                            }
                            RowResult::planned(entry.source_row, RowOutcome::Create)
                        }
                        RowAction::Update(id) | RowAction::SyncedUpdate(id) => {
                            RowResult::planned(entry.source_row, RowOutcome::Update)
                                .with_record(RecordId::Int(id))
                        }
                        RowAction::Unchanged(id) => {
                            RowResult::planned(entry.source_row, RowOutcome::Unchanged)
                                .with_record(RecordId::Int(id))
                        }
                    };
                    result.dropped = planned.dropped;
                    result.kind = Some(planned.kind);
                    // What the commit writes: an update's every change, a
                    // new asset's status move. The commit holds both up
                    // against the plan it makes again.
                    match planned.action {
                        RowAction::Update(_) | RowAction::SyncedUpdate(_) => {
                            result.fields_written = planned.changes;
                        }
                        RowAction::Create => {
                            if let Some(to) = planned.status_to {
                                let created = [
                                    ("status", Some(to.category.as_str().to_string())),
                                    ("status_label", lookups.named_label(to.named)),
                                ];
                                for (field, after) in created {
                                    if after.is_some() {
                                        result.fields_written.insert(
                                            field.to_string(),
                                            FieldChange {
                                                before: None,
                                                after,
                                            },
                                        );
                                    }
                                }
                            }
                        }
                        RowAction::Unchanged(_) => {}
                    }
                    result
                }
                Err(field_errors) => skipped(entry.source_row, field_errors),
            };
            plan.rows
                .push(identify(result, row, &lookups, &ctx.options));
        }
        if keyless > 0 {
            plan.notices.push(keyless_notice(keyless));
        }
        if planned.locations_snapped > 0 {
            plan.notices
                .push(location_notice(planned.locations_snapped));
        }
        plan.catalog = planned.catalog;

        Ok(plan)
    }

    /// Writes exactly the rows the dry-run counted: the same plan runs
    /// against the same lookups, and invalid rows are skipped.
    fn commit(
        &self,
        conn: &mut DbConnection,
        parsed: &ParsedCsv,
        ctx: &ImportContext,
    ) -> Result<Committed, CommitError> {
        if check_headers(&parsed.headers).is_some() {
            return Err(diesel::result::Error::QueryBuilderError(
                "header validation should have caught this; refusing to commit".into(),
            )
            .into());
        }
        let lookups = Lookups::load(conn)?;
        let planned = plan_all(parsed, &lookups, &ctx.options);
        let names = planned.names;
        let options = &ctx.options;
        let mark = options.decimal_mark();
        let mut made = Made::default();

        let mut assets = Vec::new();
        let mut rows = Vec::with_capacity(parsed.rows.len());
        for entry in planned.entries {
            let row_num = entry.source_row;
            let row = &entry.row;
            let planned = match entry.planned {
                Ok(planned) => planned,
                Err(field_errors) => {
                    rows.push(identify(
                        skipped(row_num, field_errors),
                        row,
                        &lookups,
                        options,
                    ));
                    continue;
                }
            };
            // A row that matches an asset and changes nothing on it:
            // nothing to write.
            if let RowAction::Unchanged(asset_id) = planned.action {
                let mut result = RowResult::planned(row_num, RowOutcome::Unchanged)
                    .with_record(RecordId::Int(asset_id));
                result.dropped = planned.dropped;
                result.kind = Some(planned.kind);
                rows.push(identify(result, row, &lookups, options));
                continue;
            }

            let mut created = Vec::new();
            let texts = made
                .settle(conn, &lookups, &names, &planned, ctx.actor, &mut created)
                .map_err(|e| row_write_error(row_num, e))?;
            // A new asset starts in the row's status with its Imported event.
            let mut first_event = None;
            let (outcome, written) = match planned.action {
                RowAction::Create => {
                    let status = planned.status_to.unwrap_or(StatusTo {
                        category: AssetStatus::InService,
                        named: None,
                    });
                    let created = asset_lifecycle_repo::create_named(
                        conn,
                        build_new_asset(row, &planned, &texts, ctx.actor, mark),
                        texts.link,
                        status.category,
                        status.named,
                        Some(FirstEvent::imported(ctx.actor, ctx.job_id)),
                    );
                    let created = match created {
                        Ok((asset, event)) => {
                            first_event = event;
                            Ok(asset)
                        }
                        Err(MoveError::Refused(r)) => {
                            return Err(status_refused(row_num, &trimmed(row, "name"), r))
                        }
                        Err(MoveError::Db(e)) => Err(e),
                        Err(MoveError::UnknownNamedStatus(_)) => {
                            Err(diesel::result::Error::NotFound)
                        }
                    };
                    (RowOutcome::Create, created)
                }
                // Routed through update_device so the asset.updated sync
                // event fires, matching the create path.
                RowAction::Update(asset_id) => (
                    RowOutcome::Update,
                    asset_repo::update_device(
                        conn,
                        asset_id,
                        build_asset_update(row, &planned, &texts, mark),
                    ),
                ),
                // A synced asset takes its attributes and groups and
                // nothing else, as PUT re-scopes its update; its status
                // moves as the asset page moves it.
                RowAction::SyncedUpdate(asset_id) if planned.synced_writes => (
                    RowOutcome::Update,
                    asset_repo::update_device(
                        conn,
                        asset_id,
                        AssetUpdate {
                            attributes: planned.attributes.clone(),
                            updated_at: Some(chrono::Utc::now().naive_utc()),
                            purchase_cost_minor: planned
                                .purchase_cost
                                .as_ref()
                                .map(|c| Some(c.minor)),
                            purchase_cost_currency: planned
                                .purchase_cost
                                .as_ref()
                                .map(|c| Some(c.currency.clone())),
                            ..Default::default()
                        },
                    ),
                ),
                RowAction::SyncedUpdate(asset_id) => (
                    RowOutcome::Update,
                    asset_repo::get_device_by_id(conn, asset_id),
                ),
                RowAction::Unchanged(_) => unreachable!("handled above"),
            };
            let mut asset = written.map_err(|e| row_write_error(row_num, e))?;
            let before = match planned.action {
                RowAction::Update(id) | RowAction::SyncedUpdate(id) => lookups.existing.get(&id),
                _ => None,
            };
            let mut result =
                RowResult::planned(row_num, outcome).with_record(RecordId::Int(asset.id));
            result.dropped = planned.dropped;
            result.kind = Some(planned.kind.clone());
            result.catalog_created = created;
            // Additive: the groups the asset is in, and the row's.
            if !texts.groups.is_empty() {
                let current: Vec<i32> = lookups
                    .asset_groups
                    .get(&asset.id)
                    .cloned()
                    .unwrap_or_default();
                let added: Vec<i32> = texts
                    .groups
                    .iter()
                    .copied()
                    .filter(|id| !current.contains(id))
                    .collect();
                if !added.is_empty() {
                    let mut desired = current.clone();
                    desired.extend(&added);
                    let set = group_repo::set_groups_for_asset(conn, asset.id, &desired, ctx.actor)
                        .map_err(|e| row_write_error(row_num, e))?;
                    result.groups_added =
                        set.into_iter().filter(|id| !current.contains(id)).collect();
                }
            }
            // A new asset's one event, or an existing one's status move: the
            // event the row keeps.
            if let Some(event) = first_event {
                result.transition_id = Some(event.id);
            }
            if let (Some(to), true) = (planned.status_to, outcome != RowOutcome::Create) {
                let (moved, event) = move_status(conn, asset, to, ctx, row_num)?;
                asset = moved;
                if let Some(event) = event {
                    result.transition_id = Some(event.id);
                }
            }
            if !planned.places.is_empty() {
                asset = place_row(conn, asset, &planned.places, ctx, row_num)?;
            }
            result.fields_written = fields_written(before, &asset, &lookups);
            if before.is_some() && !result.groups_added.is_empty() {
                let current = lookups
                    .asset_groups
                    .get(&asset.id)
                    .cloned()
                    .unwrap_or_default();
                let mut after = current.clone();
                after.extend(&result.groups_added);
                result.fields_written.insert(
                    "groups".to_string(),
                    FieldChange {
                        before: made.group_names(&current, &lookups),
                        after: made.group_names(&after, &lookups),
                    },
                );
            }
            // An update that left every field reading as it did, added no
            // group and moved no status (a link to another model of the
            // same name, the manufacturer's text as it was) changed nothing
            // the import records: the row is Unchanged.
            if outcome == RowOutcome::Update
                && result.fields_written.is_empty()
                && result.groups_added.is_empty()
                && result.transition_id.is_none()
            {
                result.outcome = RowOutcome::Unchanged;
            }
            // Read back from the row's last write to the asset.
            result.observed_updated_at = Some(observed_timestamp(asset.updated_at));
            rows.push(identify(result, row, &lookups, options));
            assets.push(asset);
        }
        let created = made.links(&lookups);
        Ok(Committed {
            records: ImportedRecords::Assets(assets),
            rows,
            created,
        })
    }
}

/// The row with the job's constants as the record takes them: a row that
/// matches an existing asset drops the ones only new assets take.
fn with_constants(
    mut row: HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
) -> HashMap<String, String> {
    if !options.constants.is_empty() && matches_existing(&row, lookups, options) {
        options.drop_new_only_constants(&mut row);
    }
    row
}

/// Whether the row's key names an existing asset (one or several).
fn matches_existing(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
) -> bool {
    match options.key() {
        MatchBy::AssetTag | MatchBy::TagThenSerial | MatchBy::None => {
            let tag = trimmed(row, "asset_tag");
            !tag.is_empty() && lookups.tags.contains_key(&tag)
        }
        MatchBy::SerialNumber => {
            let serial = trimmed(row, "serial_number");
            !serial.is_empty() && lookups.serials.contains_key(&serial)
        }
    }
}

/// The one existing asset the row's key names, if it names exactly one.
fn matched_asset<'a>(
    row: &HashMap<String, String>,
    lookups: &'a Lookups,
    options: &ImportOptions,
) -> Option<&'a Asset> {
    let id = match options.key() {
        MatchBy::AssetTag | MatchBy::TagThenSerial | MatchBy::None => {
            match lookups.tags.get(&trimmed(row, "asset_tag")) {
                Some(ids) if ids.len() == 1 => Some(ids[0]),
                _ => None,
            }
        }
        MatchBy::SerialNumber => lookups.serials.get(&trimmed(row, "serial_number")).copied(),
    }?;
    lookups.existing.get(&id)
}

/// The row's kind as a slug: its kind cell, or for a blank cell the kind of
/// the model it links, else the matched asset's kind, else the default
/// kind. `None` when the cell names no kind.
fn row_kind(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
) -> Option<String> {
    let cell = trimmed(row, "kind");
    if !cell.is_empty() {
        return lookups.kinds.get(&cell.to_lowercase()).cloned();
    }
    let maker = pick_maker(row, lookups, options);
    let context = maker.context(lookups);
    if let ModelPick::Link(id) = pick_model(row, lookups, options, &context).0 {
        if let Some(model) = lookups.catalog.model(id) {
            return Some(model.kind.clone());
        }
    }
    if let Some(asset) = matched_asset(row, lookups, options) {
        return Some(asset.kind.clone());
    }
    let default = options.default_kind.as_deref()?;
    lookups.kinds.get(&default.to_lowercase()).cloned()
}

/// A value as `fields_written` keeps it: text, blank as `None`.
pub(super) fn value_text(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(s) if s.is_empty() => None,
        Value::String(s) => Some(s.clone()),
        Value::Array(items) => Some(
            items
                .iter()
                .filter_map(value_text)
                .collect::<Vec<_>>()
                .join("; "),
        ),
        // Money as a cell writes it, code first, so it reads back the same.
        Value::Object(map) => match (
            map.get("amount").and_then(Value::as_str),
            map.get("currency").and_then(Value::as_str),
        ) {
            (Some(amount), Some(currency)) => Some(format!("{currency} {amount}")),
            _ => Some(Value::Object(map.clone()).to_string()),
        },
        other => Some(other.to_string()),
    }
}

/// An asset's importable fields as text by field id, blank as `None`. The
/// primary user reads as their email.
fn field_values(asset: &Asset, lookups: &Lookups) -> BTreeMap<String, Option<String>> {
    let text = |v: &Option<String>| v.clone().filter(|v| !v.is_empty());
    let decimal = |v: &Option<BigDecimal>| v.as_ref().map(ToString::to_string);
    let mut out: BTreeMap<String, Option<String>> = [
        ("name", Some(asset.name.clone())),
        ("kind", Some(asset.kind.clone())),
        ("status", Some(asset.status.clone())),
        ("status_label", lookups.named_label(asset.status_id)),
        ("asset_tag", text(&asset.asset_tag)),
        ("serial_number", text(&asset.serial_number)),
        ("manufacturer", text(&asset.manufacturer)),
        ("model", text(&asset.model)),
        ("location", text(&asset.location)),
        ("notes", text(&asset.notes)),
        ("quantity", decimal(&asset.quantity)),
        ("unit", text(&asset.unit)),
        ("low_stock_threshold", decimal(&asset.low_stock_threshold)),
        (
            "purchase_date",
            asset
                .purchase_date
                .map(|d| d.format("%Y-%m-%d").to_string()),
        ),
        // Code first, as a cell writes it, so it reads back the same.
        (
            PURCHASE_COST,
            purchase_cost::of_asset(asset).and_then(|c| c.to_cell()),
        ),
        (
            "primary_user",
            asset.primary_user_uuid.map(|u| {
                lookups
                    .member_emails
                    .get(&u)
                    .cloned()
                    .unwrap_or_else(|| u.to_string())
            }),
        ),
    ]
    .into_iter()
    .map(|(field, value)| (field.to_string(), value))
    .collect();
    for (field, value) in place_cells(asset, &lookups.places) {
        out.insert(field.to_string(), value);
    }
    if let Some(attributes) = asset.attributes.as_object() {
        for (key, value) in attributes {
            out.insert(lookups.attribute_id(key), value_text(value));
        }
    }
    out
}

/// Where `asset` is and usually lives as cells an import finds again: each
/// site by its code or name, each location by its path inside the site.
/// Blank for a place `places` doesn't hold.
fn place_cells(asset: &Asset, places: &PlaceDirectory) -> [(&'static str, Option<String>); 4] {
    let site = |id: Option<i32>| id.and_then(|id| places.site_cell(id));
    let location = |id: Option<i32>| id.and_then(|id| places.location_cell(id));
    [
        (SITE, site(asset.site_id)),
        (SITE_LOCATION, location(asset.location_id)),
        (USUAL_SITE, site(asset.home_site_id)),
        (USUAL_SITE_LOCATION, location(asset.home_location_id)),
    ]
}

/// Each asset of `ids` that has a tag or a serial, with its importable
/// fields as text by field id as [`fields_written`] records them: what
/// Restore previous values compares an import's `after` against. An asset
/// that is gone, or has neither key now, is left out.
pub fn current_field_values(
    conn: &mut DbConnection,
    ids: &[i32],
) -> Result<HashMap<i32, BTreeMap<String, Option<String>>>, diesel::result::Error> {
    let lookups = Lookups::load(conn)?;
    Ok(ids
        .iter()
        .filter_map(|id| {
            lookups
                .existing
                .get(id)
                .map(|asset| (*id, field_values(asset, &lookups)))
        })
        .collect())
}

/// What a write changed on an asset, field by field: every field it holds
/// for a new asset (`before` is `None`), only the changed ones for an
/// existing one.
fn fields_written(
    before: Option<&Asset>,
    after: &Asset,
    lookups: &Lookups,
) -> BTreeMap<String, FieldChange> {
    let old = before.map(|a| field_values(a, lookups)).unwrap_or_default();
    let new = field_values(after, lookups);
    let fields: HashSet<&String> = old.keys().chain(new.keys()).collect();
    let changes = fields
        .into_iter()
        .filter_map(|field| {
            let was = old.get(field).cloned().flatten();
            let now = new.get(field).cloned().flatten();
            (was != now).then(|| {
                (
                    field.clone(),
                    FieldChange {
                        before: was,
                        after: now,
                    },
                )
            })
        })
        .collect();
    match before {
        Some(before) => with_status_beside_its_name(changes, before),
        None => changes,
    }
}

/// What a matched row writes, as the plan knows it.
struct RowWrites<'a> {
    row: &'a HashMap<String, String>,
    kind: &'a str,
    texts: &'a PlannedText,
    model_changes: bool,
    purchase_date: Option<NaiveDate>,
    purchase_cost: Option<&'a PurchaseCost>,
    primary_user: Option<Uuid>,
    /// The asset's attributes with the row's merged in, when it writes any.
    attributes: Option<&'a Value>,
    status_to: Option<StatusTo>,
    groups: &'a [GroupPick],
    /// Where the row puts the asset and where it usually lives.
    places: PlannedPlaces,
}

/// Each field an update of `asset` changes, before and after, as
/// [`fields_written`] gives a write: a blank cell leaves the field, text
/// compares trimmed, numbers and dates as values. A model link that names
/// another model counts as a change of the model even when its name reads
/// the same, and so does a group the row adds the asset to.
fn update_changes(
    asset: &Asset,
    writes: &RowWrites,
    lookups: &Lookups,
    mark: DecimalMark,
) -> BTreeMap<String, FieldChange> {
    let row = writes.row;
    let before = field_values(asset, lookups);
    let mut changes = BTreeMap::new();
    let mut change = |field: &str, after: Option<String>| {
        let was = before.get(field).cloned().flatten();
        if was.as_deref().map(str::trim) != after.as_deref().map(str::trim) {
            changes.insert(field.to_string(), FieldChange { before: was, after });
        }
    };
    let text = |value: Option<String>| value.filter(|v| !v.trim().is_empty());

    if let Some(name) = opt_string(row, "name") {
        change("name", Some(name));
    }
    change("kind", Some(writes.kind.to_string()));
    for field in ["asset_tag", "serial_number", "notes", "unit"] {
        if let Some(value) = opt_string(row, field) {
            change(field, Some(value));
        }
    }
    if let Some(maker) = text(writes.texts.maker.clone()) {
        change("manufacturer", Some(maker));
    }
    if let Some(model) = text(writes.texts.model.clone()) {
        change("model", Some(model));
    }
    if let Some(location) = text(writes.texts.location.clone()) {
        change("location", Some(location));
    }
    if let Some(date) = writes.purchase_date {
        if Some(date) != asset.purchase_date {
            change("purchase_date", Some(date.format("%Y-%m-%d").to_string()));
        }
    }
    if let Some(cost) = writes.purchase_cost {
        if Some(cost) != purchase_cost::of_asset(asset).as_ref() {
            change(PURCHASE_COST, cost.to_cell());
        }
    }
    if let Some(user) = writes.primary_user {
        if Some(user) != asset.primary_user_uuid {
            let email = lookups
                .member_emails
                .get(&user)
                .cloned()
                .unwrap_or_else(|| user.to_string());
            change("primary_user", Some(email));
        }
    }
    if let Some(to) = writes.status_to {
        change("status", Some(to.category.as_str().to_string()));
        change("status_label", lookups.named_label(to.named));
    }
    let (current, usual) = writes.places.after(asset);
    let mut after = asset.clone();
    (after.site_id, after.location_id) = (current.site_id, current.location_id);
    (after.home_site_id, after.home_location_id) = (usual.site_id, usual.location_id);
    for (field, cell) in place_cells(&after, &lookups.places) {
        change(field, cell);
    }
    for (field, current) in [
        ("quantity", &asset.quantity),
        ("low_stock_threshold", &asset.low_stock_threshold),
    ] {
        if let Some(value) = opt_decimal(row, field, mark) {
            if Some(&value) != current.as_ref() {
                change(field, Some(value.to_string()));
            }
        }
    }
    if let Some(Value::Object(merged)) = writes.attributes {
        let stored = asset.attributes.as_object();
        for (key, value) in merged {
            // As text, as the commit records what it wrote.
            if stored.and_then(|s| s.get(key)).and_then(value_text) != value_text(value) {
                let field = lookups.attribute_id(key);
                changes.insert(
                    field.clone(),
                    FieldChange {
                        before: before.get(&field).cloned().flatten(),
                        after: value_text(value),
                    },
                );
            }
        }
    }
    if writes.model_changes && !changes.contains_key("model") {
        // Another model of the same name: each side reads as the model
        // with its manufacturer, so the change shows what moved.
        let was = asset
            .model_id
            .and_then(|id| lookups.catalog.model(id))
            .map(|m| model_label(&m.name, lookups.catalog.maker_of(m)))
            .or_else(|| before.get("model").cloned().flatten());
        let now = writes
            .texts
            .model
            .as_deref()
            .map(|name| model_label(name, writes.texts.maker.as_deref().unwrap_or_default()));
        changes.insert(
            "model".to_string(),
            FieldChange {
                before: was,
                after: now,
            },
        );
    }
    let current: &[i32] = lookups
        .asset_groups
        .get(&asset.id)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let added: Vec<String> = writes
        .groups
        .iter()
        .filter_map(|g| match g {
            GroupPick::Link(id) if !current.contains(id) => {
                lookups.catalog.group(*id).map(|g| g.name.clone())
            }
            GroupPick::New { key } => Some(first_item(row, key)),
            GroupPick::Link(_) => None,
        })
        .collect();
    if !added.is_empty() {
        let names: Vec<String> = current
            .iter()
            .filter_map(|id| lookups.catalog.group(*id).map(|g| g.name.clone()))
            .collect();
        let joined = |list: &[String]| (!list.is_empty()).then(|| list.join("; "));
        let mut after = names.clone();
        after.extend(added);
        changes.insert(
            "groups".to_string(),
            FieldChange {
                before: joined(&names),
                after: joined(&after),
            },
        );
    }
    with_status_beside_its_name(changes, asset)
}

/// `changes` with the status beside a change of its named status: a file
/// of previous values then holds the category its `status_label` belongs
/// to, and a restore of the name alone isn't a restore of nothing.
fn with_status_beside_its_name(
    mut changes: BTreeMap<String, FieldChange>,
    before: &Asset,
) -> BTreeMap<String, FieldChange> {
    if changes.contains_key("status_label") && !changes.contains_key("status") {
        changes.insert(
            "status".to_string(),
            FieldChange {
                before: Some(before.status.clone()),
                after: Some(before.status.clone()),
            },
        );
    }
    changes
}

/// A model's full label: its name with its manufacturer's, as Review lists
/// created models.
fn model_label(name: &str, maker: &str) -> String {
    if maker.is_empty() {
        name.to_string()
    } else {
        format!("{name} ({maker})")
    }
}

/// `assets.updated_at` as row results keep it: microseconds, as Postgres
/// stores it, so it compares equal to the column.
fn observed_timestamp(at: chrono::NaiveDateTime) -> String {
    at.format("%Y-%m-%dT%H:%M:%S%.6f").to_string()
}

/// The row's match key and name on its result: the name cell, or for a
/// blank one the name of the asset the row matches, which it keeps.
fn identify(
    result: RowResult,
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
) -> RowResult {
    let key = match options.key() {
        MatchBy::AssetTag | MatchBy::TagThenSerial | MatchBy::None => trimmed(row, "asset_tag"),
        MatchBy::SerialNumber => trimmed(row, "serial_number"),
    };
    let name = opt_string(row, "name")
        .or_else(|| matched_asset(row, lookups, options).map(|a| a.name.clone()))
        .unwrap_or_default();
    result.with_key(Some(key)).with_label(name)
}

/// A row with neither a tag nor a serial: nothing can match it later, so
/// importing the file again creates it again.
fn is_keyless(row: &HashMap<String, String>) -> bool {
    trimmed(row, "asset_tag").is_empty() && trimmed(row, "serial_number").is_empty()
}

fn keyless_notice(count: usize) -> Notice {
    let message = if count == 1 {
        "1 row has no asset tag or serial number. Importing this file again would create it again."
            .to_string()
    } else {
        format!(
            "{count} rows have no asset tag or serial number. Importing this file again would create them again."
        )
    };
    Notice {
        code: "no_key".to_string(),
        count,
        message,
    }
}

#[derive(Debug, Clone, Copy)]
enum RowAction {
    Create,
    /// Update the existing asset with this id (matched on the match key).
    Update(i32),
    /// A synced asset whose row changes only its attributes: write those.
    SyncedUpdate(i32),
    /// A synced asset whose row matches what's stored: nothing to write.
    Unchanged(i32),
}

struct PlannedRow {
    action: RowAction,
    /// For a row that matches an asset, each field the update changes, as
    /// [`fields_written`] records a write.
    changes: BTreeMap<String, FieldChange>,
    /// The kind's slug, resolved from the slug or label in the file.
    kind: String,
    /// The asset's attributes with the row's merged in, when the row
    /// writes any.
    attributes: Option<Value>,
    purchase_date: Option<NaiveDate>,
    /// The purchase cost the row writes; a blank cell leaves it.
    purchase_cost: Option<PurchaseCost>,
    primary_user: Option<Uuid>,
    /// Values the row's kind has no attribute for, and groups left off.
    dropped: Vec<DroppedCell>,
    maker: MakerPick,
    model: ModelPick,
    /// The row links the asset to a model it isn't linked to: a new
    /// asset's, or another one.
    model_changes: bool,
    /// Groups the row lists, linked or created.
    groups: Vec<GroupPick>,
    /// The location as written: the cell, or the existing spelling it
    /// differs from only by case or spacing.
    location: Option<String>,
    location_snapped: bool,
    /// The status the commit moves the asset to through the lifecycle
    /// rules, when the row's status differs from the asset's (a new asset
    /// starts in service).
    status_to: Option<StatusTo>,
    /// A synced asset's row writes its attributes or groups, not only its
    /// status.
    synced_writes: bool,
    /// Where the row puts the asset and where it usually lives.
    places: PlannedPlaces,
}

/// Where a row puts its asset, as the move ledger records it. A usual place
/// alone puts the asset there too.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PlannedPlaces {
    current: Option<Place>,
    usual: Option<Place>,
}

impl PlannedPlaces {
    fn is_empty(&self) -> bool {
        self.current.is_none() && self.usual.is_none()
    }

    /// Where `asset` is and usually lives once the row's moves are made.
    fn after(&self, asset: &Asset) -> (Place, Place) {
        let current = self
            .current
            .or(self.usual)
            .unwrap_or_else(|| Place::current_of(asset));
        let usual = self.usual.unwrap_or_else(|| Place::home_of(asset));
        (current, usual)
    }

    /// The moves that make it so, in order, each with whether it sets the
    /// usual place: the usual place first when the asset goes somewhere
    /// else, so the later move is where it is.
    fn moves(&self) -> Vec<(Place, bool)> {
        match (self.current, self.usual) {
            (Some(current), Some(usual)) if current != usual => {
                vec![(usual, true), (current, false)]
            }
            (_, Some(usual)) => vec![(usual, true)],
            (Some(current), None) => vec![(current, false)],
            (None, None) => Vec::new(),
        }
    }
}

/// Workspace state every row is checked against, loaded once per run.
struct Lookups {
    /// Every asset holding each tag. Tags aren't unique, and a tag held by
    /// more than one asset can't say which to update.
    tags: HashMap<String, Vec<i32>>,
    serials: HashMap<String, i32>,
    /// Each asset with a tag or a serial, the rows an update can hit.
    existing: HashMap<i32, Asset>,
    /// Asset model names by id.
    models: HashMap<i32, String>,
    /// Lowercased slug and lowercased label, each to the kind's slug.
    kinds: HashMap<String, String>,
    kind_labels: Vec<String>,
    by_slug: HashMap<String, KindInfo>,
    /// The attributes columns can feed.
    attributes: Vec<AttributeDef>,
    /// Members by lowercased primary email.
    members: HashMap<String, Uuid>,
    /// Members' primary emails by user.
    member_emails: HashMap<Uuid, String>,
    /// Manufacturers, models, groups and locations rows link to.
    catalog: Catalog,
    /// Each asset's groups that aren't archived.
    asset_groups: HashMap<i32, Vec<i32>>,
    /// Assets with a loan out now.
    on_loan: HashSet<i32>,
    /// People groups by lowercased name, for group attributes.
    people_groups: HashMap<String, Vec<i32>>,
    /// The currency an amount without a code is in.
    currency: Option<String>,
    /// The people, assets and groups a reference attribute may name.
    known: crate::services::custom_fields::references::Known,
    /// The workspace's named statuses, archived ones too.
    statuses: Vec<AssetNamedStatus>,
    /// The workspace's sites and locations, for the place columns.
    places: PlaceDirectory,
}

struct KindInfo {
    label: String,
    /// Attribute keys the kind's schema defines.
    properties: HashSet<String>,
    schema: Value,
}

impl Lookups {
    fn load(conn: &mut DbConnection) -> Result<Self, diesel::result::Error> {
        use crate::schema::assets;
        let rows: Vec<Asset> = assets::table
            .filter(
                assets::asset_tag
                    .is_not_null()
                    .or(assets::serial_number.is_not_null()),
            )
            .load(conn)?;
        let mut tags = HashMap::new();
        let mut serials = HashMap::new();
        let mut existing = HashMap::new();
        for asset in rows {
            if let Some(serial) = &asset.serial_number {
                serials.insert(serial.clone(), asset.id);
            }
            if let Some(tag) = &asset.asset_tag {
                tags.entry(tag.clone())
                    .or_insert_with(Vec::new)
                    .push(asset.id);
            }
            existing.insert(asset.id, asset);
        }

        let catalog = Catalog::load(conn)?;
        let models = catalog
            .models
            .iter()
            .map(|m| (m.id, m.name.clone()))
            .collect();

        let registry = kind_repo::list_kinds(conn)?;
        let mut kinds = HashMap::new();
        // Slugs first so a label never shadows another kind's slug.
        for k in &registry {
            kinds.insert(k.slug.to_lowercase(), k.slug.clone());
        }
        for k in &registry {
            kinds
                .entry(k.label.to_lowercase())
                .or_insert_with(|| k.slug.clone());
        }
        let kind_labels = registry.iter().map(|k| k.label.clone()).collect();
        let attributes = attribute_defs(&registry);
        let by_slug = registry
            .into_iter()
            .map(|k| {
                let properties = k
                    .attribute_schema
                    .get("properties")
                    .and_then(Value::as_object)
                    .map(|props| props.keys().cloned().collect())
                    .unwrap_or_default();
                let info = KindInfo {
                    label: k.label,
                    properties,
                    schema: k.attribute_schema,
                };
                (k.slug, info)
            })
            .collect();

        let people_groups = crate::repository::groups::ids_by_name(conn)?;
        let mut members = HashMap::new();
        let mut member_emails = HashMap::new();
        for (user, email) in workspace_repo::member_primary_emails(conn)? {
            members.insert(email.to_lowercase(), user);
            member_emails.insert(user, email);
        }

        Ok(Self {
            tags,
            serials,
            existing,
            models,
            kinds,
            kind_labels,
            by_slug,
            attributes,
            members,
            member_emails,
            catalog,
            asset_groups: group_repo::active_group_ids_by_asset(conn)?,
            on_loan: asset_loans_repo::assets_on_active_loan(conn)?
                .into_iter()
                .collect(),
            people_groups: people_groups.clone(),
            currency: crate::repository::site_settings::workspace_currency(conn)?,
            known: crate::services::custom_fields::references::Known {
                members: workspace_repo::active_member_uuids(conn)?,
                asset_kinds: asset_repo::all_kinds_by_id(conn)?,
                groups: people_groups.values().flatten().copied().collect(),
            },
            statuses: named_status_repo::list(conn, true)?,
            // An import is an admin's job over the workspace: every place.
            places: placing::directory(conn, &PlaceReader::System)?,
        })
    }

    /// A named status's name as an import file writes it in
    /// `status_label`; `None` for the plain category.
    fn named_label(&self, named: Option<i32>) -> Option<String> {
        named
            .and_then(|id| self.statuses.iter().find(|s| s.id == id))
            .map(|s| s.label.clone())
    }

    /// The field id of an attribute key.
    fn attribute_id(&self, key: &str) -> String {
        self.attributes
            .iter()
            .find(|d| d.key == key)
            .map_or_else(|| key.to_string(), |d| d.id.clone())
    }

    fn kind_label(&self, slug: &str) -> String {
        self.by_slug
            .get(slug)
            .map_or_else(|| slug.to_string(), |k| k.label.clone())
    }

    /// The member a cell names by primary email (any case) or user id.
    fn member(&self, cell: &str) -> Option<Uuid> {
        if cell.contains('@') {
            return self.members.get(&cell.to_lowercase()).copied();
        }
        let id = Uuid::parse_str(cell).ok()?;
        self.member_emails.contains_key(&id).then_some(id)
    }
}

/// Tags and serials more than one row of the file holds, each with the
/// rows holding it. Every one of those rows is skipped.
struct FileKeys {
    tags: HashMap<String, Vec<usize>>,
    serials: HashMap<String, Vec<usize>>,
}

impl FileKeys {
    fn scan(parsed: &ParsedCsv) -> Self {
        let mut tags: HashMap<String, Vec<usize>> = HashMap::new();
        let mut serials: HashMap<String, Vec<usize>> = HashMap::new();
        for record in parsed.records() {
            for (column, map) in [("asset_tag", &mut tags), ("serial_number", &mut serials)] {
                let value = trimmed(&record.values, column);
                if !value.is_empty() {
                    map.entry(value).or_default().push(record.source_row);
                }
            }
        }
        tags.retain(|_, rows| rows.len() > 1);
        serials.retain(|_, rows| rows.len() > 1);
        Self { tags, serials }
    }
}

fn check_headers(headers: &[String]) -> Option<String> {
    let expected: HashSet<&str> = IMPORT_HEADERS.iter().copied().collect();
    let provided: HashSet<&str> = headers.iter().map(String::as_str).collect();
    let missing: Vec<&&str> = expected.difference(&provided).collect();
    if !missing.is_empty() {
        let names: Vec<String> = missing.iter().map(|s| (**s).to_string()).collect();
        return Some(format!("missing required columns: {}", names.join(", ")));
    }
    None
}

/// Column widths of the `assets` table (varchar limits).
const MAX_LENGTHS: &[(&str, usize)] = &[
    ("name", 255),
    ("asset_tag", 255),
    ("serial_number", 255),
    ("manufacturer", 255),
    ("model", 255),
    ("location", 255),
    ("unit", 32),
];

/// The message of a new asset with no name.
pub const NAME_REQUIRED: &str = "name is required";

/// Why a row is skipped under [`ImportMode::CreateOnly`]: its key names an
/// asset that already exists.
pub const ALREADY_EXISTS: &str = "already exists";

/// How the reason begins for a row skipped under
/// [`ImportMode::UpdateOnly`] because no asset has its tag: "no asset
/// with tag TVS-0410". Rows group under [`NO_ASSET_WITH_THIS_TAG`].
pub const NO_ASSET_WITH_TAG: &str = "no asset with tag ";
pub const NO_ASSET_WITH_THIS_TAG: &str = "no asset with this tag";
/// As [`NO_ASSET_WITH_TAG`], for a serial-matched import.
pub const NO_ASSET_WITH_SERIAL: &str = "no asset with serial number ";
pub const NO_ASSET_WITH_THIS_SERIAL: &str = "no asset with this serial number";
/// Why a row with no key is skipped under [`ImportMode::UpdateOnly`].
pub const NO_TAG_TO_MATCH: &str = "no asset tag to match an asset by";
pub const NO_SERIAL_TO_MATCH: &str = "no serial number to match an asset by";

/// A row skipped for `errors`, a not-found reason grouped with the other
/// rows that have one.
fn skipped(row: usize, errors: Vec<(Option<String>, String)>) -> RowResult {
    let mut result = RowResult::skipped(row, errors);
    for e in &mut result.errors {
        if e.message.starts_with(NO_ASSET_WITH_TAG) {
            e.group = Some(NO_ASSET_WITH_THIS_TAG.to_string());
        } else if e.message.starts_with(NO_ASSET_WITH_SERIAL) {
            e.group = Some(NO_ASSET_WITH_THIS_SERIAL.to_string());
        }
    }
    result
}

/// Check one row. On success returns what the commit will do with it; on
/// failure returns the per-field errors. The dry-run and the commit both
/// call this, in file order, so they agree on every row.
fn plan_row(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    file_keys: &FileKeys,
    options: &ImportOptions,
) -> Result<PlannedRow, Vec<(Option<String>, String)>> {
    let mut errors: Vec<(Option<String>, String)> = Vec::new();
    let mut error =
        |column: &str, message: String| errors.push((Some(column.to_string()), message));
    let mark = options.decimal_mark();

    for (column, max) in MAX_LENGTHS {
        let len = trimmed(row, column).chars().count();
        if len > *max {
            error(column, format!("longer than {max} characters ({len})"));
        }
    }

    if let Err(message) = check_decimal(row, "quantity", mark) {
        error("quantity", message);
    }
    match check_decimal(row, "low_stock_threshold", mark) {
        Err(message) => error("low_stock_threshold", message),
        Ok(Some(v)) if v < 0 => error("low_stock_threshold", "must be 0 or more".to_string()),
        Ok(_) => {}
    }

    let purchase_date = match opt_string(row, "purchase_date") {
        None => None,
        Some(raw) => match values::parse_date(&raw, options.date_order) {
            Some(date) => Some(date),
            None => {
                error("purchase_date", invalid_date(&raw, options.date_order));
                None
            }
        },
    };
    let (primary_user, unassigned) = match pick_person(row, lookups, options) {
        PersonPick::None => (None, None),
        PersonPick::Member(user) => (Some(user), None),
        PersonPick::Unassigned(raw) => (None, Some(raw)),
    };

    let tag = trimmed(row, "asset_tag");
    // Same canonical form the repository stores (trimmed, blank is none).
    let serial = trimmed(row, "serial_number");
    let tag_holders = (!tag.is_empty())
        .then(|| lookups.tags.get(&tag))
        .flatten()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let serial_holder = (!serial.is_empty())
        .then(|| lookups.serials.get(&serial).copied())
        .flatten();
    let by_serial = options.key() == MatchBy::SerialNumber;
    let (key_column, key_value) = if by_serial {
        ("serial_number", &serial)
    } else {
        ("asset_tag", &tag)
    };
    // The mode's own verdicts come first and alone: a row the mode leaves
    // out is skipped for that one reason, whatever else it holds.
    let matched = if by_serial {
        serial_holder.is_some()
    } else {
        !tag_holders.is_empty()
    };
    match options.row_mode() {
        ImportMode::CreateOnly if matched => {
            return Err(vec![(
                Some(key_column.to_string()),
                ALREADY_EXISTS.to_string(),
            )]);
        }
        ImportMode::UpdateOnly if !matched => {
            let message = match (by_serial, key_value.is_empty()) {
                (false, false) => format!("{NO_ASSET_WITH_TAG}{key_value}"),
                (false, true) => NO_TAG_TO_MATCH.to_string(),
                (true, false) => format!("{NO_ASSET_WITH_SERIAL}{key_value}"),
                (true, true) => NO_SERIAL_TO_MATCH.to_string(),
            };
            return Err(vec![(Some(key_column.to_string()), message)]);
        }
        _ => {}
    }
    // A name is needed to create an asset; a row that matches one leaves
    // its name as it is when the cell is blank or no column maps to it.
    if !matched && trimmed(row, "name").is_empty() {
        error("name", NAME_REQUIRED.to_string());
    }
    let target = if by_serial {
        serial_holder
    } else {
        match tag_holders {
            [] => None,
            [id] => Some(*id),
            ids => {
                error("asset_tag", shared_tag_error(lookups, &tag, ids));
                None
            }
        }
    };
    if let Some(rows) = file_keys.tags.get(&tag) {
        error("asset_tag", duplicate_in_file("tag", &tag, rows));
    } else if by_serial && !target.is_some_and(|id| tag_holders.contains(&id)) {
        // Matched by serial, the row's tag must not be another asset's.
        let others: Vec<i32> = tag_holders
            .iter()
            .copied()
            .filter(|id| Some(*id) != target)
            .collect();
        if !others.is_empty() {
            error(
                "asset_tag",
                format!(
                    "tag '{tag}' is already used by {}",
                    asset_names(lookups, &others)
                ),
            );
        }
    }

    if !serial.is_empty() {
        if let Some(rows) = file_keys.serials.get(&serial) {
            error(
                "serial_number",
                duplicate_in_file("serial number", &serial, rows),
            );
        } else if let Some(holder) = serial_holder {
            if Some(holder) != target {
                error(
                    "serial_number",
                    format!("serial number '{serial}' is already used by another asset"),
                );
            }
        }
    }

    // The catalog: the manufacturer, the model matched under it, and the
    // location's spelling.
    let existing = target.and_then(|id| lookups.existing.get(&id));
    let maker = pick_maker(row, lookups, options);
    if let MakerPick::Ambiguous(message) = &maker {
        error("manufacturer", message.clone());
    }
    let context = maker.context(lookups);
    let (model, model_error) = pick_model(row, lookups, options, &context);
    if let Some(message) = model_error {
        error("model", message);
    }
    let linked = match &model {
        ModelPick::Link(id) => lookups.catalog.model(*id),
        _ => None,
    };
    let model_changes = match &model {
        ModelPick::Link(id) => existing.is_none_or(|a| a.model_id != Some(*id)),
        ModelPick::New { .. } => true,
        _ => false,
    };
    let location_cell = trimmed(row, "location");
    let (location, location_snapped) = if location_cell.is_empty() {
        (None, false)
    } else {
        match lookups.catalog.snap_location(&location_cell) {
            Some(spelling) => (Some(spelling.to_string()), true),
            None => (Some(location_cell), false),
        }
    };

    // Matched on slug or label, ignoring case. A blank cell takes the
    // linked model's kind, else keeps an existing asset's kind and gives a
    // new one the default kind. A kind cell must agree with the model.
    let kind_cell = trimmed(row, "kind");
    let kind = if kind_cell.is_empty() {
        match (linked, existing, &options.default_kind) {
            (Some(model), _, _) => Some(model.kind.clone()),
            (None, Some(asset), _) => Some(asset.kind.clone()),
            (None, None, Some(default)) => {
                let found = lookups.kinds.get(&default.to_lowercase()).cloned();
                if found.is_none() {
                    error("kind", unknown_kind_error(lookups, default));
                }
                found
            }
            (None, None, None) => {
                error("kind", values::KIND_REQUIRED.to_string());
                None
            }
        }
    } else {
        let found = lookups.kinds.get(&kind_cell.to_lowercase()).cloned();
        match (&found, linked) {
            (None, _) => error("kind", unknown_kind_error(lookups, &kind_cell)),
            (Some(found), Some(model)) if *found != model.kind => error(
                "kind",
                format!(
                    "the model {} is a {}, not a {}",
                    model.name,
                    lookups.kind_label(&model.kind),
                    lookups.kind_label(found)
                ),
            ),
            _ => {}
        }
        found
    };

    // The status, for the kind the asset has after the row.
    let status_to = match plan_status(row, existing, kind.as_deref().unwrap_or_default(), lookups) {
        Ok(to) => to,
        Err(message) => {
            error("status", message);
            None
        }
    };

    // A model the import creates needs a manufacturer, and a kind whose
    // new models need no attribute values: it is created without any.
    if let ModelPick::New { text, .. } = &model {
        if !matches!(maker, MakerPick::Link(_) | MakerPick::New { .. }) {
            error("model", format!("'{text}' needs a manufacturer"));
        } else if let Some(info) = kind.as_ref().and_then(|k| lookups.by_slug.get(k)) {
            let mut needed: Vec<String> = required_keys(&info.schema)
                .into_iter()
                .map(|key| {
                    let prop = info.schema.pointer(&format!("/properties/{key}"));
                    prop.map_or_else(|| humanize(&key), |prop| title_of(&key, prop))
                })
                .collect();
            if !needed.is_empty() {
                needed.sort_unstable();
                error(
                    "model",
                    format!(
                        "'{text}' can't be created here: new {} models need {}; add it under Asset models first",
                        info.label,
                        needed.join(", ")
                    ),
                );
            }
        }
    }

    let (groups, group_drops, group_errors) =
        pick_groups(row, lookups, options, kind.as_deref().unwrap_or(""));
    for message in group_errors {
        error("groups", message);
    }

    // The purchase cost, in the currency column's code, the cell's, the
    // asset's, else the workspace's.
    let mut cost_drops = Vec::new();
    let purchase_cost = match read_purchase_cost(row, existing, lookups, mark) {
        Ok(PurchaseCostCell::Cost(cost)) => Some(cost),
        Ok(PurchaseCostCell::None) => None,
        Ok(PurchaseCostCell::CurrencyAlone(code)) => {
            // A currency alone says nothing to record.
            cost_drops.push(DroppedCell {
                column: PURCHASE_CURRENCY.to_string(),
                source_column: None,
                kind: kind.clone().unwrap_or_default(),
                value: Some(code),
                kept: false,
            });
            None
        }
        Err((column, message)) => {
            error(column, message);
            None
        }
    };
    let cost_changes = purchase_cost.as_ref().is_some_and(|cost| {
        existing.is_none_or(|a| Some(cost) != purchase_cost::of_asset(a).as_ref())
    });

    // Where the asset is and usually lives. Entra and Intune never write
    // places, so a synced asset takes them too.
    let mut places = PlannedPlaces::default();
    for (site_column, location_column, slot) in [
        (SITE, SITE_LOCATION, &mut places.current),
        (USUAL_SITE, USUAL_SITE_LOCATION, &mut places.usual),
    ] {
        match read_place(row, &lookups.places, site_column, location_column) {
            Ok(place) => *slot = place,
            Err((column, message)) => error(column, message),
        }
    }
    let place_changes = match existing {
        Some(asset) => places.after(asset) != (Place::current_of(asset), Place::home_of(asset)),
        None => !places.is_empty(),
    };
    let current_groups: &[i32] = existing
        .and_then(|a| lookups.asset_groups.get(&a.id))
        .map(Vec::as_slice)
        .unwrap_or_default();
    let groups_change = groups.iter().any(|g| match g {
        GroupPick::Link(id) => !current_groups.contains(id),
        GroupPick::New { .. } => true,
    });

    // An update follows what PUT and the asset page allow.
    let mut synced = false;
    let mut kind_ok = true;
    if let (Some(new_kind), Some(asset)) = (&kind, existing) {
        if let Some(source) = &asset.external_sync_source {
            synced = true;
            let texts = PlannedText {
                maker: maker_text(&maker, &model, lookups),
                model: model_text(&model, lookups),
                location: location.clone(),
            };
            let column = if model_changes {
                Some("model")
            } else {
                synced_column_change(
                    row,
                    asset,
                    new_kind,
                    mark,
                    purchase_date,
                    primary_user,
                    &texts,
                )
            };
            if let Some(column) = column {
                error(
                    column,
                    format!(
                        "{} is synced from {}, which sets its {}; unmanage it on the asset page to edit it here",
                        asset.name,
                        sync_source_name(source),
                        column.replace('_', " ")
                    ),
                );
            }
        } else if let Some(message) = kind_change_error(lookups, asset, new_kind, model_changes) {
            error("kind", message);
            kind_ok = false;
        }
    }

    // Attributes, read as the row's kind types them and merged into what
    // the asset holds.
    let mut attributes = None;
    let mut attributes_changed = false;
    let mut dropped = Vec::new();
    if let Some(kind) = &kind {
        let read = read_attributes(row, lookups, kind, options);
        dropped = read.dropped;
        let read_ok = read.errors.is_empty();
        for (column, message) in read.errors {
            error(&column, message);
        }
        let mut merged = existing
            .and_then(|a| a.attributes.as_object().cloned())
            .unwrap_or_default();
        let mut writes = !read.values.is_empty();
        for (key, value) in read.values {
            if merged.get(&key) != Some(&value) {
                attributes_changed = true;
            }
            merged.insert(key, value);
        }
        // A model the row links the asset to fills in its defaults where
        // the asset has no value, as the asset page's stamp does.
        if let (true, Some(model)) = (model_changes, linked) {
            let stamped =
                stamp_default_attributes(&Value::Object(merged.clone()), &model.default_attributes);
            if let Value::Object(stamped) = stamped {
                if stamped != merged {
                    merged = stamped;
                    writes = true;
                    attributes_changed = true;
                }
            }
        }
        let kind_changed = existing.is_some_and(|a| a.kind != *kind);
        // A new asset is always checked; an existing one when the row
        // writes an attribute or changes its kind, as PUT checks it.
        if read_ok && kind_ok && (existing.is_none() || writes || kind_changed) {
            if let Some(info) = lookups.by_slug.get(kind) {
                let merged_value = Value::Object(merged.clone());
                // References the row adds are checked as an asset page's
                // save checks them; under another kind, every one.
                let previous = existing.filter(|a| a.kind == *kind).map(|a| &a.attributes);
                let checked = validate_attributes(&info.schema, &merged_value).and_then(|()| {
                    references::check_known(&info.schema, &merged_value, previous, &lookups.known)
                });
                if let Err(e) = checked {
                    let (key, message) = attribute_error(&e, lookups, kind, &merged);
                    // Without a key the attributes as a whole are refused,
                    // which the kind accounts for.
                    let column =
                        key.map_or_else(|| "kind".to_string(), |k| lookups.attribute_id(&k));
                    error(&column, message);
                }
            }
        }
        if writes {
            attributes = Some(Value::Object(merged));
        }
    }

    dropped.extend(group_drops);
    dropped.extend(cost_drops);
    if let Some(value) = unassigned {
        dropped.push(DroppedCell {
            column: "primary_user".to_string(),
            source_column: None,
            kind: kind.clone().unwrap_or_default(),
            value: Some(value),
            kept: false,
        });
    }

    // The purchase cost is Nosdesk's own, never the sync's: a synced asset
    // takes it as PUT does.
    let synced_writes = attributes_changed || groups_change || cost_changes || place_changes;
    match kind {
        Some(kind) if errors.is_empty() => {
            // What an update would change, field by field: a matched row
            // that changes nothing is unchanged and writes nothing.
            let changes = match existing {
                Some(asset) => update_changes(
                    asset,
                    &RowWrites {
                        row,
                        kind: &kind,
                        texts: &PlannedText {
                            maker: maker_text(&maker, &model, lookups),
                            model: model_text(&model, lookups),
                            location: location.clone(),
                        },
                        model_changes,
                        purchase_date,
                        purchase_cost: purchase_cost.as_ref(),
                        primary_user,
                        attributes: attributes.as_ref(),
                        status_to,
                        groups: &groups,
                        places,
                    },
                    lookups,
                    mark,
                ),
                None => BTreeMap::new(),
            };
            let action = match target {
                Some(id) if synced && (synced_writes || status_to.is_some()) => {
                    RowAction::SyncedUpdate(id)
                }
                Some(id) if synced => RowAction::Unchanged(id),
                Some(id) if changes.is_empty() => RowAction::Unchanged(id),
                Some(id) => RowAction::Update(id),
                None => RowAction::Create,
            };
            Ok(PlannedRow {
                action,
                changes,
                kind,
                attributes,
                purchase_date,
                purchase_cost,
                primary_user,
                dropped,
                maker,
                model,
                model_changes,
                groups,
                location,
                location_snapped,
                status_to,
                synced_writes,
                places,
            })
        }
        _ => Err(errors),
    }
}

/// The place a row's `site_column` and `location_column` name: a live site
/// by code or name, and a live location inside it by path or a name only
/// one of its locations has. A whole path in the site column ("Head office
/// › Level 2 › Studio B", as a place's path is written) names both, when the
/// location column is blank and no site is called that. `None` when both
/// are blank. The error names the column it is about.
fn read_place(
    row: &HashMap<String, String>,
    places: &PlaceDirectory,
    site_column: &'static str,
    location_column: &'static str,
) -> Result<Option<Place>, (&'static str, String)> {
    let site_cell = opt_string(row, site_column);
    let mut location_cell = opt_string(row, location_column);
    let Some(mut site_cell) = site_cell else {
        return match location_cell {
            Some(cell) => Err((location_column, format!("'{cell}' needs its site"))),
            None => Ok(None),
        };
    };
    // Where a problem with the location is reported: the column it came
    // from.
    let mut location_column = location_column;
    if location_cell.is_none() && places.find_site(&site_cell).is_err() {
        if let [site, inside @ ..] = placing::path_names(&site_cell).as_slice() {
            if !inside.is_empty() {
                location_cell = Some(inside.join(" > "));
                site_cell = site.clone();
                location_column = site_column;
            }
        }
    }
    let site = match places.find_site(&site_cell) {
        Ok(site) => site,
        Err(FindError::Archived) => {
            return Err((site_column, format!("the site '{site_cell}' is archived")))
        }
        Err(_) => {
            return Err((
                site_column,
                format!("no site has the code or name '{site_cell}'"),
            ))
        }
    };
    let location = match location_cell {
        None => None,
        Some(cell) => match places.find_location(site.id, &cell) {
            Ok(location) => Some(location.id),
            Err(FindError::Archived) => {
                return Err((
                    location_column,
                    format!("the location '{cell}' in {} is archived", site.name),
                ))
            }
            Err(FindError::Ambiguous(paths)) => {
                return Err((
                    location_column,
                    format!(
                        "'{cell}' names more than one location in {}: {}; give its path",
                        site.name,
                        paths.join(", ")
                    ),
                ))
            }
            Err(FindError::NotFound) => {
                return Err((
                    location_column,
                    format!("{} has no location '{cell}'", site.name),
                ))
            }
        },
    };
    Ok(Some(Place::site(site.id, location)))
}

/// Make the moves a row's places ask for, through the move ledger: reason
/// `import`, naming the job. Each move to where the asset already is writes
/// nothing. The asset as it stands after.
fn place_row(
    conn: &mut DbConnection,
    mut asset: Asset,
    places: &PlannedPlaces,
    ctx: &ImportContext,
    row: usize,
) -> Result<Asset, CommitError> {
    for (to, sets_home) in places.moves() {
        let input = MoveInput {
            sets_home,
            source: MoveSource::Import,
            import_job_id: Some(ctx.job_id),
            recorded_by: ctx.actor,
            ..MoveInput::new(asset.id, to, MoveReason::Import)
        };
        asset = match asset_places::move_asset(conn, &PlaceReader::System, input) {
            Ok(moved) => moved.asset,
            Err(asset_places::MoveError::Db(e)) => return Err(row_write_error(row, e)),
            // The plan read the places; one archived or deleted since the
            // dry run is refused here.
            Err(e) => {
                let why = match e {
                    asset_places::MoveError::Place(PlaceError::Invalid { message, .. }) => message,
                    _ => "the site or location is gone".to_string(),
                };
                return Err(CommitError::Row {
                    row,
                    column: Some(SITE.to_string()),
                    message: format!("{} can't move there: {why}", asset.name),
                });
            }
        };
    }
    Ok(asset)
}

/// The status a row puts its asset of kind `kind` in, asked of the status
/// rules the commit asks ([`status_rules::check_named_initial`] for a new
/// asset, a move by hand for an existing one): `None` for a blank cell, the
/// status the asset already has, or plain in service on a new asset. The
/// error is the rules' refusal, naming the asset.
///
/// The cell names a category or a named status. Beside a category, a
/// `status_label` column (the export's) names the named status inside it,
/// blank for the plain category; without that column a category is plain.
fn plan_status(
    row: &HashMap<String, String>,
    existing: Option<&Asset>,
    kind: &str,
    lookups: &Lookups,
) -> Result<Option<StatusTo>, String> {
    let cell = trimmed(row, "status");
    if cell.is_empty() {
        return Ok(None);
    }
    let mut to = read_status_cell(&cell, &lookups.statuses)?;
    // Without a `status_label` column a bare category leaves an asset
    // already in it as it is, its named status included; with one, a blank
    // cell is the plain category.
    let Some(label) = row.get("status_label").map(|l| l.trim().to_string()) else {
        if to.named.is_none() && existing.is_some_and(|a| a.status == to.category.as_str()) {
            return Ok(None);
        }
        return plan_checked(row, existing, kind, lookups, to);
    };
    if to.named.is_none() && !label.is_empty() {
        // The asset's own status first, then a live one: an archived status
        // keeps its name, and a live one may have taken it since.
        let mut found: Vec<&AssetNamedStatus> = lookups
            .statuses
            .iter()
            .filter(|s| {
                s.category == to.category.as_str()
                    && values::loose(&s.label) == values::loose(&label)
            })
            .collect();
        found.sort_by_key(|s| {
            (
                existing.is_none_or(|a| a.status_id != Some(s.id)),
                s.archived_at.is_some(),
            )
        });
        let found = found.first();
        match found {
            Some(named) => to.named = Some(named.id),
            None => {
                return Err(format!(
                    "'{label}' isn't a status of {}",
                    status_label(to.category.as_str())
                ))
            }
        }
    }
    plan_checked(row, existing, kind, lookups, to)
}

/// [`plan_status`]'s target asked of the status rules.
fn plan_checked(
    row: &HashMap<String, String>,
    existing: Option<&Asset>,
    kind: &str,
    lookups: &Lookups,
    to: StatusTo,
) -> Result<Option<StatusTo>, String> {
    let named = to
        .named
        .and_then(|id| lookups.statuses.iter().find(|s| s.id == id))
        .map(Named::of);
    let checked = match existing {
        None if to.category.as_str() == AssetStatus::default_str() && to.named.is_none() => {
            return Ok(None)
        }
        None => status_rules::check_named_initial(to.category, named, kind),
        Some(asset) => asset_lifecycle_repo::check_named_from_stored(
            &Asset {
                kind: kind.to_string(),
                ..asset.clone()
            },
            to.category,
            to.named
                .and_then(|id| lookups.statuses.iter().find(|s| s.id == id)),
            MoveFacts::by_hand(lookups.on_loan.contains(&asset.id), false),
        )
        .map(|_| ()),
    };
    match checked {
        Ok(()) => Ok(Some(to)),
        Err(r) if r.is_same_status() => Ok(None),
        Err(r) => {
            let name = existing.map_or_else(|| trimmed(row, "name"), |a| a.name.clone());
            Err(refusal_text(&name, r))
        }
    }
}

/// A status refusal in the admin's words: the asset, then the rule.
fn refusal_text(name: &str, r: MoveRefused) -> String {
    format!("{name}: {}", r.message())
}

fn status_refused(row: usize, name: &str, r: MoveRefused) -> CommitError {
    CommitError::Row {
        row,
        column: Some("status".to_string()),
        message: refusal_text(name, r),
    }
}

/// The commit's status move for a row, through the lifecycle rules: reason
/// Imported, naming the job. The asset as it stands after, and the event;
/// no event when the asset already has the status.
fn move_status(
    conn: &mut DbConnection,
    asset: Asset,
    to: StatusTo,
    ctx: &ImportContext,
    row: usize,
) -> Result<(Asset, Option<AssetLifecycleEvent>), CommitError> {
    let input = asset_lifecycle_repo::TransitionInput {
        asset_id: asset.id,
        to_status: to.category.as_str().to_string(),
        to_status_id: to.named,
        reason: Some(asset_lifecycle_repo::IMPORTED_REASON.to_string()),
        ticket_id: None,
        metadata: serde_json::json!({ "import_job_id": ctx.job_id }),
        actor_uuid: ctx.actor,
        disposal: None,
        // An import's move writes no record, whatever the status opens.
        record: None,
        complete_record: None,
        places: None,
    };
    let name = asset.name.clone();
    let refused = |message: String| CommitError::Row {
        row,
        column: Some("status".to_string()),
        message,
    };
    match asset_lifecycle_repo::transition(conn, input) {
        Ok((moved, event)) => Ok((moved, Some(event))),
        // Moved there since the plan was checked: nothing to write.
        Err(TransitionError::Refused(r)) if r.is_same_status() => {
            let current = asset_repo::get_device_by_id(conn, asset.id)?;
            Ok((current, None))
        }
        Err(TransitionError::Refused(r)) => Err(status_refused(row, &name, r)),
        Err(TransitionError::Db(e)) => Err(row_write_error(row, e)),
        Err(TransitionError::AssetNotFound) => {
            Err(CommitError::Db(diesel::result::Error::NotFound))
        }
        // The move names a known status and asks for no disposal, record or
        // place, so none of these can happen.
        Err(
            TransitionError::UnknownStatus(_)
            | TransitionError::UnknownNamedStatus(_)
            | TransitionError::RecordOnRelabel
            | TransitionError::InvalidSanitizationMethod(_)
            | TransitionError::NoRecordType { .. }
            | TransitionError::NoOpenRecord
            | TransitionError::RecordChoiceRequired { .. }
            | TransitionError::RecordNotOpen(_)
            | TransitionError::Record(_)
            | TransitionError::Move(_)
            | TransitionError::PlaceConflict
            | TransitionError::Standin(_),
        ) => Err(refused(format!(
            "{name}: its status can't change to {}",
            to.category.as_str()
        ))),
    }
}

/// The context family attributes are answered per: the row's kind.
const KIND_FAMILY: &str = "kind";
/// The context family models are answered per: the row's manufacturer.
const MANUFACTURER_FAMILY: &str = "manufacturer";

/// The workspace's members as a primary user's choices: by user id, named
/// by name with the primary email beside it, which a value matches on.
pub(super) fn member_choices(
    conn: &mut DbConnection,
) -> Result<Vec<Choice>, diesel::result::Error> {
    Ok(workspace_repo::member_directory(conn)?
        .into_iter()
        .map(|(user, name, email)| {
            let mut choice = Choice::new(user.to_string(), name);
            choice.key = Some(normalize_value(&email));
            choice.detail = Some(email);
            choice
        })
        .collect())
}

/// The catalog a field's values link to.
fn lookup_kind(field: &str) -> Option<LookupKind> {
    match field {
        "manufacturer" => Some(LookupKind::Manufacturer),
        "model" => Some(LookupKind::Model),
        "groups" => Some(LookupKind::Group),
        "primary_user" => Some(LookupKind::Person),
        _ => None,
    }
}

/// The answer Match values gives the rows holding `value` of a lookup
/// field in `context`.
fn lookup_answer<'a>(
    options: &'a ImportOptions,
    field: &str,
    context: &str,
    value: &str,
) -> Option<&'a ValueAnswer> {
    options
        .lookups
        .get(field)?
        .get(context)?
        .get(&normalize_value(value))
}

/// The catalog entry a link answer names, by id.
fn linked_id(answer: Option<&ValueAnswer>) -> Option<i32> {
    match answer? {
        ValueAnswer::Match { target } => match target {
            Value::String(s) => s.parse().ok(),
            Value::Number(n) => n.as_i64().and_then(|n| i32::try_from(n).ok()),
            _ => None,
        },
        _ => None,
    }
}

/// What a row's manufacturer cell comes to.
#[derive(Debug, Clone, PartialEq)]
enum MakerPick {
    /// Blank, or left blank: nothing is written.
    None,
    /// Kept as text, unlinked.
    Text(String),
    /// The catalog's manufacturer.
    Link(i32),
    /// Created by the import; `key` is its name normalized, `text` the
    /// row's spelling.
    New { key: String, text: String },
    /// Names more than one manufacturer; the row is skipped.
    Ambiguous(String),
}

impl MakerPick {
    /// The manufacturer context the row's model is matched in: the name of
    /// the manufacturer the row has, normalized, or empty for none.
    fn context(&self, lookups: &Lookups) -> String {
        match self {
            Self::None | Self::Ambiguous(_) => String::new(),
            Self::Text(text) => normalize_value(text),
            Self::Link(id) => lookups
                .catalog
                .manufacturer(*id)
                .map(|m| normalize_value(&m.name))
                .unwrap_or_default(),
            Self::New { key, .. } => key.clone(),
        }
    }
}

/// What a row's model cell comes to.
#[derive(Debug, Clone, PartialEq)]
enum ModelPick {
    None,
    Text(String),
    Link(i32),
    New { key: String, text: String },
}

/// A group a row lists.
#[derive(Debug, Clone, PartialEq)]
enum GroupPick {
    Link(i32),
    New { key: String },
}

/// The row's manufacturer: the Match values answer for its cell, else the
/// one manufacturer named so; a name no manufacturer has is kept as text.
fn pick_maker(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
) -> MakerPick {
    let cell = trimmed(row, "manufacturer");
    if cell.is_empty() {
        return MakerPick::None;
    }
    let key = normalize_value(&cell);
    let answer = lookup_answer(options, "manufacturer", "", &cell);
    if let Some(id) = linked_id(answer).filter(|id| lookups.catalog.manufacturer(*id).is_some()) {
        return MakerPick::Link(id);
    }
    let named = lookups.catalog.manufacturers_named(&key);
    match (answer, named.as_slice()) {
        (Some(ValueAnswer::KeepText), _) => MakerPick::Text(cell),
        (Some(ValueAnswer::LeaveBlank), _) => MakerPick::None,
        (_, [only]) => MakerPick::Link(only.id),
        (Some(ValueAnswer::Create), []) => MakerPick::New { key, text: cell },
        (_, []) => MakerPick::Text(cell),
        (_, several) => MakerPick::Ambiguous(format!(
            "'{cell}' matches more than one manufacturer: {}",
            several
                .iter()
                .map(|m| m.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// The row's model within its manufacturer `context`: the Match values
/// answer for its cell, else the one model named so there. With no
/// manufacturer the name must be one model's across the catalog. A name no
/// model has is kept as text. The error, when the name is ambiguous.
fn pick_model(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
    context: &str,
) -> (ModelPick, Option<String>) {
    let cell = trimmed(row, "model");
    if cell.is_empty() {
        return (ModelPick::None, None);
    }
    let key = normalize_value(&cell);
    let answer = lookup_answer(options, "model", context, &cell);
    if let Some(id) = linked_id(answer).filter(|id| lookups.catalog.model(*id).is_some()) {
        return (ModelPick::Link(id), None);
    }
    let named = lookups.catalog.models_named(context, &key);
    match (answer, named.as_slice()) {
        (Some(ValueAnswer::KeepText), _) => (ModelPick::Text(cell), None),
        (Some(ValueAnswer::LeaveBlank), _) => (ModelPick::None, None),
        (_, [only]) => (ModelPick::Link(only.id), None),
        (Some(ValueAnswer::Create), []) => (ModelPick::New { key, text: cell }, None),
        (_, []) => (ModelPick::Text(cell), None),
        (_, several) => {
            let message = if context.is_empty() {
                let mut makers: Vec<&str> = several
                    .iter()
                    .map(|m| lookups.catalog.maker_of(m))
                    .collect();
                makers.sort_unstable();
                makers.dedup();
                format!(
                    "'{cell}' is a model of more than one manufacturer ({}); give the row a manufacturer",
                    makers.join(", ")
                )
            } else {
                format!(
                    "'{cell}' matches more than one model: {}",
                    several
                        .iter()
                        .map(|m| m.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            (ModelPick::Text(cell), Some(message))
        }
    }
}

/// What a row's primary user cell comes to.
#[derive(Debug, Clone, PartialEq)]
enum PersonPick {
    /// Blank: nothing is written.
    None,
    Member(Uuid),
    /// Left unassigned: the value names nobody here, or Match values says
    /// so. The asset keeps the primary user it has.
    Unassigned(String),
}

/// The row's primary user: the member Match values links the cell to,
/// else the member it names by primary email or user id. Anything else is
/// left unassigned and counted.
fn pick_person(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
) -> PersonPick {
    let Some(raw) = opt_string(row, "primary_user") else {
        return PersonPick::None;
    };
    match lookup_answer(options, "primary_user", "", &raw) {
        Some(ValueAnswer::Match { target }) => {
            let linked = target
                .as_str()
                .and_then(|t| Uuid::parse_str(t).ok())
                .filter(|user| lookups.member_emails.contains_key(user));
            if let Some(user) = linked {
                return PersonPick::Member(user);
            }
        }
        Some(ValueAnswer::LeaveBlank) => return PersonPick::Unassigned(raw),
        _ => {}
    }
    match lookups.member(&raw) {
        Some(user) => PersonPick::Member(user),
        None => PersonPick::Unassigned(raw),
    }
}

/// The groups a row lists (`;`-separated): linked to the active group of
/// each name, or created where Match values says so. A name no group has,
/// a directory group's, and one left off are left out and counted. The
/// errors, for a name too long to create.
fn pick_groups(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    options: &ImportOptions,
    kind: &str,
) -> (Vec<GroupPick>, Vec<DroppedCell>, Vec<String>) {
    let cell = trimmed(row, "groups");
    let mut picks: Vec<GroupPick> = Vec::new();
    let mut dropped = Vec::new();
    let mut errors = Vec::new();
    for item in values::list_items(&cell) {
        let key = normalize_value(item);
        let answer = lookup_answer(options, "groups", "", item);
        let linked = linked_id(answer)
            .filter(|id| lookups.catalog.group(*id).is_some())
            .or_else(|| lookups.catalog.group_named(&key).map(|g| g.id));
        let pick = match (answer, linked) {
            (Some(ValueAnswer::LeaveBlank | ValueAnswer::KeepText), _) => None,
            (_, Some(id)) => Some(GroupPick::Link(id)),
            (Some(ValueAnswer::Create), None) => {
                if item.chars().count() > GROUP_NAME_MAX {
                    errors.push(format!(
                        "'{item}' is longer than {GROUP_NAME_MAX} characters, the most a group name holds"
                    ));
                    None
                } else {
                    Some(GroupPick::New { key })
                }
            }
            _ => None,
        };
        match pick {
            Some(pick) => {
                if !picks.contains(&pick) {
                    picks.push(pick);
                }
            }
            None => dropped.push(DroppedCell {
                column: "groups".to_string(),
                source_column: None,
                kind: kind.to_string(),
                value: Some(item.to_string()),
                kept: false,
            }),
        }
    }
    (picks, dropped, errors)
}

/// Longest group name the database holds.
const GROUP_NAME_MAX: usize = 255;

/// The manufacturer, model and location text a row writes, as the plan
/// knows them: a created entry is named as this row spells it.
struct PlannedText {
    maker: Option<String>,
    model: Option<String>,
    location: Option<String>,
}

/// The manufacturer text a row writes: a linked model's maker, else the
/// manufacturer's name or the cell.
fn maker_text(maker: &MakerPick, model: &ModelPick, lookups: &Lookups) -> Option<String> {
    if let Some(linked) = match model {
        ModelPick::Link(id) => lookups.catalog.model(*id),
        _ => None,
    } {
        return Some(lookups.catalog.maker_of(linked).to_string());
    }
    match maker {
        MakerPick::None | MakerPick::Ambiguous(_) => None,
        MakerPick::Text(text) | MakerPick::New { text, .. } => Some(text.clone()),
        MakerPick::Link(id) => lookups.catalog.manufacturer(*id).map(|m| m.name.clone()),
    }
}

fn model_text(model: &ModelPick, lookups: &Lookups) -> Option<String> {
    match model {
        ModelPick::None => None,
        ModelPick::Text(text) | ModelPick::New { text, .. } => Some(text.clone()),
        ModelPick::Link(id) => lookups.catalog.model(*id).map(|m| m.name.clone()),
    }
}

/// A manufacturer a created model belongs to: one the catalog has, or one
/// the same import creates (by its key).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum MakerRef {
    Existing(i32),
    New(String),
}

/// The manufacturer a row's created model belongs to.
fn maker_ref(maker: &MakerPick) -> Option<MakerRef> {
    match maker {
        MakerPick::Link(id) => Some(MakerRef::Existing(*id)),
        MakerPick::New { key, .. } => Some(MakerRef::New(key.clone())),
        _ => None,
    }
}

/// The names created entries take: each as the file first spells it.
#[derive(Default)]
struct Names {
    makers: HashMap<String, String>,
    models: HashMap<(MakerRef, String), String>,
    groups: HashMap<String, String>,
}

/// One data row and its plan.
struct Entry {
    source_row: usize,
    row: HashMap<String, String>,
    planned: Result<PlannedRow, Vec<(Option<String>, String)>>,
}

/// Every row's plan, with what only the file as a whole can say.
struct PlannedFile {
    entries: Vec<Entry>,
    names: Names,
    catalog: CatalogPlan,
    /// Rows whose location takes an existing spelling.
    locations_snapped: usize,
}

/// Plan every row, in file order, then hold up the models the file creates
/// against each other: rows creating one model under different kinds are
/// skipped, naming each other. What's left gives the catalog entries the
/// import creates.
fn plan_all(parsed: &ParsedCsv, lookups: &Lookups, options: &ImportOptions) -> PlannedFile {
    let file_keys = FileKeys::scan(parsed);
    let mut entries: Vec<Entry> = parsed
        .records()
        .map(|record| {
            let row = with_constants(record.values, lookups, options);
            let planned = plan_row(&row, lookups, &file_keys, options);
            Entry {
                source_row: record.source_row,
                row,
                planned,
            }
        })
        .collect();

    // The kinds each created model is asked for, and by which rows.
    let mut kinds: HashMap<(MakerRef, String), BTreeMap<String, Vec<usize>>> = HashMap::new();
    for entry in &entries {
        let Ok(planned) = &entry.planned else {
            continue;
        };
        if let (ModelPick::New { key, .. }, Some(maker)) =
            (&planned.model, maker_ref(&planned.maker))
        {
            kinds
                .entry((maker, key.clone()))
                .or_default()
                .entry(planned.kind.clone())
                .or_default()
                .push(entry.source_row);
        }
    }
    for entry in &mut entries {
        let Ok(planned) = &entry.planned else {
            continue;
        };
        let ModelPick::New { key, text } = &planned.model else {
            continue;
        };
        let Some(maker) = maker_ref(&planned.maker) else {
            continue;
        };
        let Some(asked) = kinds.get(&(maker, key.clone())).filter(|k| k.len() > 1) else {
            continue;
        };
        let listed: Vec<String> = asked
            .iter()
            .map(|(kind, rows)| format!("{} ({})", lookups.kind_label(kind), rows_text(rows)))
            .collect();
        let message = format!(
            "'{text}' would be created as more than one kind: {}; give these rows one kind",
            listed.join(", ")
        );
        entry.planned = Err(vec![(Some("model".to_string()), message)]);
    }

    // Created entries, named as the file first spells them.
    let mut names = Names::default();
    let mut catalog = CatalogPlan::default();
    let mut locations_snapped = 0;
    for entry in &entries {
        // A row that writes nothing creates nothing either.
        let Ok(planned) = &entry.planned else {
            continue;
        };
        if matches!(planned.action, RowAction::Unchanged(_)) {
            continue;
        }
        if planned.location_snapped {
            locations_snapped += 1;
        }
        if let MakerPick::New { key, text } = &planned.maker {
            if !names.makers.contains_key(key) {
                names.makers.insert(key.clone(), text.clone());
                catalog.manufacturers.push(text.clone());
            }
        }
        if let (ModelPick::New { key, text }, Some(maker)) =
            (&planned.model, maker_ref(&planned.maker))
        {
            let id = (maker.clone(), key.clone());
            if let std::collections::hash_map::Entry::Vacant(slot) = names.models.entry(id) {
                slot.insert(text.clone());
                let manufacturer = match &maker {
                    MakerRef::Existing(id) => lookups
                        .catalog
                        .manufacturer(*id)
                        .map(|m| m.name.clone())
                        .unwrap_or_default(),
                    MakerRef::New(key) => names.makers.get(key).cloned().unwrap_or_default(),
                };
                catalog.models.push(PlannedModel {
                    manufacturer,
                    name: text.clone(),
                    kind: planned.kind.clone(),
                });
            }
        }
        for group in &planned.groups {
            if let GroupPick::New { key } = group {
                if !names.groups.contains_key(key) {
                    let text = first_item(&entry.row, key);
                    names.groups.insert(key.clone(), text.clone());
                    catalog.groups.push(text);
                }
            }
        }
    }
    PlannedFile {
        entries,
        names,
        catalog,
        locations_snapped,
    }
}

/// The spelling of the group item `key` in a row's groups cell.
fn first_item(row: &HashMap<String, String>, key: &str) -> String {
    let cell = trimmed(row, "groups");
    let found = values::list_items(&cell)
        .find(|item| normalize_value(item) == key)
        .unwrap_or(key)
        .to_string();
    found
}

/// File lines for a message: "row 5", "rows 2 and 4", "rows 2, 4 and 9".
fn rows_text(rows: &[usize]) -> String {
    let mut listed: Vec<String> = rows.iter().map(ToString::to_string).collect();
    match listed.len() {
        0 => String::new(),
        1 => format!("row {}", listed[0]),
        _ => {
            let last = listed.pop().unwrap_or_default();
            format!("rows {} and {last}", listed.join(", "))
        }
    }
}

fn location_notice(count: usize) -> Notice {
    let message = if count == 1 {
        "1 location matched an existing spelling.".to_string()
    } else {
        format!("{count} locations matched an existing spelling.")
    };
    Notice {
        code: "location_snapped".to_string(),
        count,
        message,
    }
}

/// What a row writes once its catalog entries exist.
struct Texts {
    maker: Option<String>,
    model: Option<String>,
    /// The model to link the asset to, when the link changes.
    link: Option<i32>,
    /// The group ids the row lists.
    groups: Vec<i32>,
}

/// Catalog entries the commit has created, by key, so each is created once.
#[derive(Default)]
struct Made {
    makers: HashMap<String, Manufacturer>,
    models: HashMap<(MakerRef, String), AssetModel>,
    groups: HashMap<String, AssetGroup>,
}

impl Made {
    /// What each entry was created for: the field, the context its value
    /// is answered in (a model's manufacturer, named as
    /// [`MakerPick::context`] names it) and the value's key.
    fn links(&self, lookups: &Lookups) -> Vec<CreatedLink> {
        let link = |field: &str, context: String, key: &str, id: i32| CreatedLink {
            field: field.to_string(),
            context,
            key: key.to_string(),
            id,
        };
        let mut out: Vec<CreatedLink> = Vec::new();
        for (key, m) in &self.makers {
            out.push(link("manufacturer", String::new(), key, m.id));
        }
        for ((owner, key), m) in &self.models {
            let context = match owner {
                MakerRef::Existing(id) => lookups
                    .catalog
                    .manufacturer(*id)
                    .map(|m| normalize_value(&m.name))
                    .unwrap_or_default(),
                MakerRef::New(key) => key.clone(),
            };
            out.push(link("model", context, key, m.id));
        }
        for (key, g) in &self.groups {
            out.push(link("groups", String::new(), key, g.id));
        }
        out
    }

    /// The names of groups by id, in order, as one text; `None` for none.
    fn group_names(&self, ids: &[i32], lookups: &Lookups) -> Option<String> {
        let names: Vec<String> = ids
            .iter()
            .filter_map(|id| {
                lookups
                    .catalog
                    .group(*id)
                    .map(|g| g.name.clone())
                    .or_else(|| {
                        self.groups
                            .values()
                            .find(|g| g.id == *id)
                            .map(|g| g.name.clone())
                    })
            })
            .collect();
        (!names.is_empty()).then(|| names.join("; "))
    }

    /// Create what the row needs and the catalog lacks, through the
    /// repositories, recording each on `created`, and say what the row
    /// writes.
    fn settle(
        &mut self,
        conn: &mut DbConnection,
        lookups: &Lookups,
        names: &Names,
        planned: &PlannedRow,
        actor: Option<Uuid>,
        created: &mut Vec<CatalogRef>,
    ) -> Result<Texts, diesel::result::Error> {
        let mut maker = maker_text(&planned.maker, &planned.model, lookups);
        let mut maker_id = match &planned.maker {
            MakerPick::Link(id) => Some(*id),
            _ => None,
        };
        if let MakerPick::New { key, text } = &planned.maker {
            let made = match self.makers.get(key) {
                Some(m) => m.clone(),
                None => {
                    let name = names.makers.get(key).unwrap_or(text).clone();
                    let m = manufacturer_repo::create(
                        conn,
                        NewManufacturer {
                            name,
                            created_by: actor,
                        },
                    )?;
                    created.push(CatalogRef {
                        kind: CatalogKind::Manufacturer,
                        id: m.id,
                        observed_updated_at: Some(observed_timestamp(m.updated_at.naive_utc())),
                    });
                    self.makers.insert(key.clone(), m.clone());
                    m
                }
            };
            maker = Some(made.name.clone());
            maker_id = Some(made.id);
        }

        let mut model = model_text(&planned.model, lookups);
        let mut link = match planned.model {
            ModelPick::Link(id) if planned.model_changes => Some(id),
            _ => None,
        };
        if let (ModelPick::New { key, text }, Some(owner), Some(maker_id)) =
            (&planned.model, maker_ref(&planned.maker), maker_id)
        {
            let id = (owner, key.clone());
            let made = match self.models.get(&id) {
                Some(m) => m.clone(),
                None => {
                    let name = names.models.get(&id).unwrap_or(text).clone();
                    let m = model_repo::create(
                        conn,
                        NewAssetModel {
                            manufacturer_id: maker_id,
                            name,
                            kind: planned.kind.clone(),
                            part_number: None,
                            default_attributes: serde_json::json!({}),
                            notes: None,
                            created_by: actor,
                        },
                    )?;
                    created.push(CatalogRef {
                        kind: CatalogKind::Model,
                        id: m.id,
                        observed_updated_at: Some(observed_timestamp(m.updated_at.naive_utc())),
                    });
                    self.models.insert(id, m.clone());
                    m
                }
            };
            model = Some(made.name.clone());
            link = Some(made.id);
        }

        let mut groups = Vec::with_capacity(planned.groups.len());
        for group in &planned.groups {
            match group {
                GroupPick::Link(id) => groups.push(*id),
                GroupPick::New { key } => {
                    let made = match self.groups.get(key) {
                        Some(g) => g.clone(),
                        None => {
                            let name = names
                                .groups
                                .get(key)
                                .cloned()
                                .unwrap_or_else(|| key.clone());
                            let g = group_repo::create_group(
                                conn,
                                NewAssetGroup {
                                    name,
                                    description: None,
                                    color: None,
                                    display_order: 0,
                                    created_by: actor,
                                },
                            )?;
                            created.push(CatalogRef {
                                kind: CatalogKind::Group,
                                id: g.id,
                                observed_updated_at: Some(observed_timestamp(g.updated_at)),
                            });
                            self.groups.insert(key.clone(), g.clone());
                            g
                        }
                    };
                    if !groups.contains(&made.id) {
                        groups.push(made.id);
                    }
                }
            }
        }
        Ok(Texts {
            maker,
            model,
            link,
            groups,
        })
    }
}

/// What one row's attribute cells come to.
struct ReadAttributes {
    /// Key to value, typed.
    values: Map<String, Value>,
    /// Field id and why its cell doesn't read.
    errors: Vec<(String, String)>,
    dropped: Vec<DroppedCell>,
}

/// Read a row's attribute cells as `kind`'s schema types them. A value for
/// an attribute the kind doesn't have, or has only as a synced field, is
/// dropped; one a constant set is dropped without a count, since the file
/// didn't hold it.
fn read_attributes(
    row: &HashMap<String, String>,
    lookups: &Lookups,
    kind: &str,
    options: &ImportOptions,
) -> ReadAttributes {
    let mut out = ReadAttributes {
        values: Map::new(),
        errors: Vec::new(),
        dropped: Vec::new(),
    };
    for def in &lookups.attributes {
        let raw = trimmed(row, &def.id);
        if raw.is_empty() {
            continue;
        }
        let Some(prop) = def.prop(kind) else {
            if !options.constants.iter().any(|c| c.field == def.id) {
                out.dropped.push(DroppedCell {
                    column: def.id.clone(),
                    source_column: None,
                    kind: kind.to_string(),
                    value: None,
                    kept: false,
                });
            }
            continue;
        };
        match parse_attribute(&raw, prop, lookups, options) {
            Ok(value) => {
                out.values.insert(def.key.clone(), value);
            }
            Err(message) => out.errors.push((def.id.clone(), message)),
        }
    }
    out
}

/// One attribute cell as its property's schema types it. The schema's
/// other rules (length, pattern, range) are checked with the whole row.
fn parse_attribute(
    raw: &str,
    prop: &Value,
    lookups: &Lookups,
    options: &ImportOptions,
) -> Result<Value, String> {
    match prop.get("type").and_then(Value::as_str).unwrap_or("string") {
        "array" => {
            let items = prop.get("items").cloned().unwrap_or(Value::Null);
            raw.split(';')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(|item| parse_attribute(item, &items, lookups, options))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array)
        }
        "boolean" => values::read_boolean(raw)
            .map(Value::Bool)
            .ok_or_else(|| format!("'{raw}' is not yes or no")),
        "object" => money_cell(
            raw,
            prop,
            lookups.currency.as_deref(),
            options.decimal_mark(),
        ),
        ty @ ("number" | "integer") => {
            let number = values::parse_decimal(raw, options.decimal_mark())?
                .ok_or_else(|| format!("'{raw}' is not a number"))?;
            number_value(&number, ty == "integer").ok_or_else(|| {
                if ty == "integer" {
                    format!("'{raw}' is not a whole number")
                } else {
                    format!("'{raw}' is not a number")
                }
            })
        }
        _ => parse_text_attribute(raw, prop, lookups, options).map(Value::String),
    }
}

/// A number as JSON: whole numbers as integers.
pub(super) fn number_value(number: &BigDecimal, integer: bool) -> Option<Value> {
    if number.is_integer() {
        return number.to_i64().map(Value::from);
    }
    if integer {
        return None;
    }
    let float: f64 = number.to_string().parse().ok()?;
    serde_json::Number::from_f64(float).map(Value::Number)
}

/// A text attribute cell: an enum option in its own spelling, a date, a
/// date-time, a member, an asset, or the text as it is.
fn parse_text_attribute(
    raw: &str,
    prop: &Value,
    lookups: &Lookups,
    options: &ImportOptions,
) -> Result<String, String> {
    let choices = enum_options(prop);
    if prop.get("enum").is_some() {
        let wanted = values::loose(raw);
        let found = choices.iter().find(|c| values::loose(c) == wanted).cloned();
        if allows_custom(prop) {
            return Ok(found.unwrap_or_else(|| raw.to_string()));
        }
        return found.ok_or_else(|| format!("'{raw}' is not one of: {}", choices.join(", ")));
    }
    let order = options.date_order;
    match prop.get("format").and_then(Value::as_str) {
        Some("date") => values::parse_date(raw, order)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .ok_or_else(|| invalid_date(raw, order)),
        Some("date-time") => parse_date_time(raw, order).ok_or_else(|| {
            format!(
                "'{raw}' is not a valid date and time; use YYYY-MM-DDTHH:MM:SSZ or {}",
                values::date_hint(order)
            )
        }),
        Some("user-uuid") => lookups
            .member(raw)
            .map(|u| u.to_string())
            .ok_or_else(|| not_a_member(raw)),
        Some("asset-ref") => asset_ref(raw, lookups),
        Some("group-ref") => group_ref(raw, lookups),
        _ => Ok(raw.to_string()),
    }
}

/// An amount of money: `1250.50`, `1 250,50` under a `,` mark, or with its
/// code, `AUD 1250.50`. A bare amount is in the property's pinned currency,
/// else `default_currency` (the workspace's). Written canonical to the
/// currency's exponent.
pub(super) fn money_cell(
    raw: &str,
    prop: &Value,
    default_currency: Option<&str>,
    mark: crate::utils::money::DecimalMark,
) -> Result<Value, String> {
    use crate::services::custom_fields::money::pinned_currency;
    use crate::utils::money;
    let written = money::read_number(raw, mark)
        .ok()
        .and_then(|n| n.code.map(str::to_string));
    let pinned = pinned_currency(prop);
    if let (Some(written), Some(pinned)) = (&written, pinned) {
        if written != pinned {
            return Err(format!(
                "'{raw}' is in {written}; this attribute takes {pinned}"
            ));
        }
    }
    let code = written
        .or_else(|| pinned.map(str::to_string))
        .or_else(|| default_currency.map(str::to_string))
        .ok_or_else(|| {
            format!("'{raw}' needs a currency code, such as AUD {raw}, while the workspace has no currency (Admin, Regional settings)")
        })?;
    let minor = money::parse_amount(raw, &code, mark).map_err(|e| format!("'{raw}': {e}"))?;
    let amount = money::format_minor(minor, &code).map_err(|e| format!("'{raw}': {e}"))?;
    Ok(serde_json::json!({ "amount": amount, "currency": code }))
}

/// A people group: one group's name (any case), or a group id.
fn group_ref(raw: &str, lookups: &Lookups) -> Result<String, String> {
    match lookups
        .people_groups
        .get(&raw.trim().to_lowercase())
        .map(Vec::as_slice)
    {
        Some([id]) => return Ok(id.to_string()),
        Some(ids) if ids.len() > 1 => {
            return Err(format!(
                "{} groups are named '{raw}'; use the group's id",
                ids.len()
            ))
        }
        _ => {}
    }
    match raw.parse::<i32>() {
        Ok(id) if id > 0 && lookups.people_groups.values().flatten().any(|g| *g == id) => {
            Ok(id.to_string())
        }
        _ => Err(format!("no group is named '{raw}'")),
    }
}

/// An RFC 3339 date-time, a date-time without an offset (read as UTC), or a
/// date (midnight UTC), as RFC 3339.
fn parse_date_time(raw: &str, order: DateOrder) -> Option<String> {
    use chrono::SecondsFormat;
    if let Ok(at) = chrono::DateTime::parse_from_rfc3339(raw) {
        return Some(at.to_rfc3339_opts(SecondsFormat::AutoSi, true));
    }
    for format in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(at) = chrono::NaiveDateTime::parse_from_str(raw, format) {
            return Some(at.and_utc().to_rfc3339_opts(SecondsFormat::AutoSi, true));
        }
    }
    let date = values::parse_date(raw, order)?;
    Some(
        date.and_hms_opt(0, 0, 0)?
            .and_utc()
            .to_rfc3339_opts(SecondsFormat::AutoSi, true),
    )
}

/// An asset reference: a tag one asset holds, or an asset id.
fn asset_ref(raw: &str, lookups: &Lookups) -> Result<String, String> {
    match lookups.tags.get(raw).map(Vec::as_slice) {
        Some([id]) => return Ok(id.to_string()),
        Some(ids) if ids.len() > 1 => return Err(shared_tag_error(lookups, raw, ids)),
        _ => {}
    }
    match raw.parse::<i32>() {
        Ok(id) if id > 0 => Ok(id.to_string()),
        _ => Err(format!("no asset has the tag '{raw}'")),
    }
}

fn invalid_date(raw: &str, order: DateOrder) -> String {
    format!(
        "'{raw}' is not a valid date; use {}",
        values::date_hint(order)
    )
}

fn not_a_member(raw: &str) -> String {
    format!("'{raw}' is not a member of this workspace")
}

/// An attribute check that failed, as the key it's about (when one) and a
/// message for the admin.
fn attribute_error(
    e: &AttributeError,
    lookups: &Lookups,
    kind: &str,
    attributes: &Map<String, Value>,
) -> (Option<String>, String) {
    use AttributeError as E;
    let shown = |key: &str| attributes.get(key).and_then(value_text).unwrap_or_default();
    let kind_label = lookups.kind_label(kind);
    let about = |key: &String, message: String| (Some(key.clone()), message);
    match e {
        E::NotObject => (None, "attributes must be an object".to_string()),
        // Shown after the attribute's name: "Fuel: required for Vehicle
        // assets".
        E::MissingRequired(key) => {
            about(key, format!("{}{kind_label} assets", values::REQUIRED_FOR))
        }
        E::UnknownProperty(key) => about(
            key,
            format!("{kind_label} assets have no attribute '{key}'; remove it on the asset page"),
        ),
        E::WrongType {
            property, expected, ..
        } => about(
            property,
            format!("'{}' is not a {expected}", shown(property)),
        ),
        E::NotInEnum { property, allowed } => {
            let allowed: Vec<String> = allowed.iter().filter_map(value_text).collect();
            about(
                property,
                format!(
                    "'{}' is not one of: {}",
                    shown(property),
                    allowed.join(", ")
                ),
            )
        }
        E::TooShort { property, min } => about(
            property,
            format!("'{}' is shorter than {min} characters", shown(property)),
        ),
        E::TooLong { property, max } => about(
            property,
            format!("'{}' is longer than {max} characters", shown(property)),
        ),
        E::PatternMismatch { property } => about(
            property,
            format!(
                "'{}' doesn't match the pattern {kind_label} sets for it",
                shown(property)
            ),
        ),
        E::BadFormat { property, format } => about(
            property,
            format!("'{}' is not a valid {format}", shown(property)),
        ),
        E::BelowMinimum { property, min } => about(
            property,
            format!("'{}' is below the minimum of {min}", shown(property)),
        ),
        E::AboveMaximum { property, max } => about(
            property,
            format!("'{}' is above the maximum of {max}", shown(property)),
        ),
        E::NotMultipleOf { property, step } => about(
            property,
            format!("'{}' is not a multiple of {step}", shown(property)),
        ),
        E::BadMoney { property, reason } => about(
            property,
            format!("'{}' is not an amount of money: {reason}", shown(property)),
        ),
        E::CurrencyNotAllowed { property, currency } => about(
            property,
            format!("'{}' must be in {currency}", shown(property)),
        ),
        E::MissingReference { property, value } => about(
            property,
            format!("'{value}' doesn't exist in this workspace"),
        ),
        E::WrongAssetKind {
            property,
            value,
            kind,
        } => about(property, format!("asset '{value}' is not a {kind}")),
    }
}

fn unknown_kind_error(lookups: &Lookups, kind: &str) -> String {
    format!(
        "unknown kind '{kind}'. Use one of: {}, or add it under Admin → Asset Kinds",
        lookups.kind_labels.join(", ")
    )
}

/// The names of existing assets, sorted, for an error message.
fn asset_names(lookups: &Lookups, ids: &[i32]) -> String {
    let mut names: Vec<&str> = ids
        .iter()
        .filter_map(|id| lookups.existing.get(id))
        .map(|asset| asset.name.as_str())
        .collect();
    names.sort_unstable();
    names.join(", ")
}

/// A tag more than one existing asset holds, naming them.
fn shared_tag_error(lookups: &Lookups, tag: &str, ids: &[i32]) -> String {
    format!(
        "tag '{tag}' is held by {} assets ({}); give each its own tag on the asset page, then import again",
        ids.len(),
        asset_names(lookups, ids)
    )
}

/// Display name of an `external_sync_source`, worded as on the asset page.
fn sync_source_name(source: &str) -> &'static str {
    match source {
        "entra" => "Microsoft Entra",
        "intune" => "Microsoft Intune",
        _ => "an external source",
    }
}

/// What a row's purchase cost cells say.
enum PurchaseCostCell {
    /// Nothing: a blank cost leaves the asset's as it is.
    None,
    Cost(PurchaseCost),
    /// A currency with no amount, which writes nothing.
    CurrencyAlone(String),
}

/// The row's purchase cost: the [`PURCHASE_COST`] cell read as money
/// (`1250.50`, `1 250,50` under a `,` mark, or `AUD 1250.50`) in the
/// [`PURCHASE_CURRENCY`] column's code, else the code the cell carries, else
/// the asset's currency, else the workspace's. A code in the cell that
/// disagrees with the column is refused, as is a negative amount. The error
/// names its column.
fn read_purchase_cost(
    row: &HashMap<String, String>,
    existing: Option<&Asset>,
    lookups: &Lookups,
    mark: DecimalMark,
) -> Result<PurchaseCostCell, (&'static str, String)> {
    let column = opt_string(row, PURCHASE_CURRENCY).map(|c| c.to_ascii_uppercase());
    if let Some(code) = &column {
        if crate::utils::money::currency(code).is_none() {
            return Err((
                PURCHASE_CURRENCY,
                format!("'{code}' is not an ISO 4217 currency code"),
            ));
        }
    }
    let Some(raw) = opt_string(row, PURCHASE_COST) else {
        return Ok(column.map_or(PurchaseCostCell::None, PurchaseCostCell::CurrencyAlone));
    };
    let written = crate::utils::money::read_number(&raw, mark)
        .ok()
        .and_then(|n| n.code.map(str::to_string));
    if let (Some(written), Some(code)) = (&written, &column) {
        if written != code {
            return Err((
                PURCHASE_COST,
                format!("'{raw}' is in {written}; the purchase currency column says {code}"),
            ));
        }
    }
    let mut prop = serde_json::json!({ "type": "object", "format": "money" });
    if let Some(code) = &column {
        prop["currency"] = Value::String(code.clone());
    }
    let fallback = existing
        .and_then(|a| a.purchase_cost_currency.clone())
        .or_else(|| lookups.currency.clone());
    let value = money_cell(&raw, &prop, fallback.as_deref(), mark)
        .map_err(|message| (PURCHASE_COST, message))?;
    let cost = purchase_cost::read(&value, None).map_err(|message| {
        let message = message
            .strip_prefix("purchase_cost ")
            .unwrap_or(&message)
            .to_string();
        (PURCHASE_COST, format!("'{raw}': {message}"))
    })?;
    Ok(PurchaseCostCell::Cost(cost))
}

/// The first column, in file order, where the row would change a synced
/// asset. PUT takes none of these on a synced asset; attributes it does
/// take. Values compare as the update would write them, so a blank cell
/// never differs, and stored values compare trimmed, so a re-imported
/// export matches. Manufacturer, model and location compare as the row
/// writes them (`texts`): linked, or snapped to a stored spelling.
fn synced_column_change(
    row: &HashMap<String, String>,
    asset: &Asset,
    new_kind: &str,
    mark: DecimalMark,
    purchase_date: Option<NaiveDate>,
    primary_user: Option<Uuid>,
    texts: &PlannedText,
) -> Option<&'static str> {
    fn stored(value: &Option<String>) -> Option<&str> {
        value.as_deref().map(str::trim).filter(|v| !v.is_empty())
    }
    // A blank cell leaves any column as it is.
    let kept = |column: &str, current: &Option<String>| {
        opt_string(row, column).is_some_and(|v| Some(v.as_str()) != stored(current))
    };
    let written = |value: &Option<String>, current: &Option<String>| {
        value
            .as_deref()
            .is_some_and(|v| Some(v.trim()) != stored(current))
    };
    let kept_decimal = |column: &str, current: &Option<BigDecimal>| {
        check_decimal(row, column, mark).is_ok_and(|v| v.is_some_and(|v| Some(v) != *current))
    };
    let changed: [(&'static str, bool); 12] = [
        ("name", kept("name", &Some(asset.name.clone()))),
        ("kind", new_kind != asset.kind),
        ("serial_number", kept("serial_number", &asset.serial_number)),
        ("manufacturer", written(&texts.maker, &asset.manufacturer)),
        ("model", written(&texts.model, &asset.model)),
        ("location", written(&texts.location, &asset.location)),
        ("notes", kept("notes", &asset.notes)),
        ("quantity", kept_decimal("quantity", &asset.quantity)),
        ("unit", kept("unit", &asset.unit)),
        (
            "low_stock_threshold",
            kept_decimal("low_stock_threshold", &asset.low_stock_threshold),
        ),
        (
            "purchase_date",
            purchase_date.is_some_and(|d| Some(d) != asset.purchase_date),
        ),
        (
            "primary_user",
            primary_user.is_some_and(|u| Some(u) != asset.primary_user_uuid),
        ),
    ];
    changed
        .into_iter()
        .find_map(|(column, changed)| changed.then_some(column))
}

/// The error for an update that moves `existing` (not synced) to
/// `new_kind`, if the asset page wouldn't allow it: its model sets its
/// kind (unless the row links it to another model, which is what changes
/// the kind), or it holds attributes the new kind doesn't define.
fn kind_change_error(
    lookups: &Lookups,
    existing: &Asset,
    new_kind: &str,
    model_changes: bool,
) -> Option<String> {
    let old_kind = &existing.kind;
    if old_kind == new_kind {
        return None;
    }
    if let (Some(model_id), false) = (existing.model_id, model_changes) {
        let model = lookups.models.get(&model_id).map_or_else(
            || "its model".to_string(),
            |name| format!("its model {name}"),
        );
        return Some(format!(
            "{} takes its kind from {model}; change the model on the asset page instead",
            existing.name
        ));
    }
    let attributes = &existing.attributes;
    let defined = lookups.by_slug.get(new_kind).map(|k| &k.properties);
    let mut dropped: Vec<&str> = attributes
        .as_object()?
        .keys()
        .filter(|key| !defined.is_some_and(|d| d.contains(*key)))
        .map(String::as_str)
        .collect();
    if dropped.is_empty() {
        return None;
    }
    dropped.sort_unstable();
    Some(format!(
        "changing kind from {} to {} would drop attributes: {}; change the kind on the asset page instead",
        lookups.kind_label(old_kind),
        lookups.kind_label(new_kind),
        dropped.join(", ")
    ))
}

/// A row the database refused at commit, named for the admin. Anything
/// that isn't about the row's values stays a database error.
fn row_write_error(row: usize, e: diesel::result::Error) -> CommitError {
    use diesel::result::{DatabaseErrorKind, Error};
    let (column, message) = match &e {
        Error::DatabaseError(DatabaseErrorKind::UniqueViolation, info)
            if info.constraint_name() == Some("idx_asset_serial_unique") =>
        {
            (
                Some("serial_number".to_string()),
                "its serial number is already used by another asset".to_string(),
            )
        }
        Error::DatabaseError(
            DatabaseErrorKind::UniqueViolation
            | DatabaseErrorKind::CheckViolation
            | DatabaseErrorKind::NotNullViolation
            | DatabaseErrorKind::Unknown,
            info,
        ) => (None, info.message().to_string()),
        _ => return CommitError::Db(e),
    };
    CommitError::Row {
        row,
        column,
        message,
    }
}

fn trimmed(row: &HashMap<String, String>, key: &str) -> String {
    row.get(key).cloned().unwrap_or_default().trim().to_string()
}

/// A decimal cell, read as [`values::parse_decimal`] reads it.
fn check_decimal(
    row: &HashMap<String, String>,
    key: &str,
    mark: DecimalMark,
) -> Result<Option<BigDecimal>, String> {
    values::parse_decimal(&trimmed(row, key), mark)
}

fn opt_string(row: &HashMap<String, String>, key: &str) -> Option<String> {
    let v = trimmed(row, key);
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

fn opt_decimal(row: &HashMap<String, String>, key: &str, mark: DecimalMark) -> Option<BigDecimal> {
    check_decimal(row, key, mark).ok().flatten()
}

fn build_new_asset(
    row: &HashMap<String, String>,
    planned: &PlannedRow,
    texts: &Texts,
    created_by: Option<Uuid>,
    mark: DecimalMark,
) -> NewAsset {
    NewAsset {
        name: trimmed(row, "name"),
        serial_number: opt_string(row, "serial_number"),
        manufacturer: texts.maker.clone(),
        model: texts.model.clone(),
        location: planned.location.clone(),
        notes: opt_string(row, "notes"),
        primary_user_uuid: planned.primary_user,
        purchase_date: planned.purchase_date,
        asset_tag: opt_string(row, "asset_tag"),
        kind: planned.kind.clone(),
        attributes: planned
            .attributes
            .clone()
            .unwrap_or_else(|| serde_json::json!({})),
        quantity: opt_decimal(row, "quantity", mark),
        unit: opt_string(row, "unit"),
        external_sync_source: None,
        low_stock_threshold: opt_decimal(row, "low_stock_threshold", mark),
        created_by,
        purchase_cost_minor: planned.purchase_cost.as_ref().map(|c| c.minor),
        purchase_cost_currency: planned.purchase_cost.as_ref().map(|c| c.currency.clone()),
    }
}

fn build_asset_update(
    row: &HashMap<String, String>,
    planned: &PlannedRow,
    texts: &Texts,
    mark: DecimalMark,
) -> AssetUpdate {
    // A blank cell leaves the column as it is (outer `None`); it never clears.
    AssetUpdate {
        name: opt_string(row, "name"),
        serial_number: opt_string(row, "serial_number").map(Some),
        manufacturer: texts.maker.clone(),
        model: texts.model.clone(),
        location: planned.location.clone().map(Some),
        notes: opt_string(row, "notes").map(Some),
        primary_user_uuid: planned.primary_user.map(Some),
        managed_by_user_uuid: None,
        purchase_date: planned.purchase_date.map(Some),
        asset_tag: opt_string(row, "asset_tag").map(Some),
        updated_at: Some(chrono::Utc::now().naive_utc()),
        kind: Some(planned.kind.clone()),
        attributes: planned.attributes.clone(),
        quantity: opt_decimal(row, "quantity", mark).map(Some),
        unit: opt_string(row, "unit").map(Some),
        external_sync_source: None,
        low_stock_threshold: opt_decimal(row, "low_stock_threshold", mark).map(Some),
        // Linked when the row links another model; otherwise the existing
        // link stays.
        model_id: texts.link.map(Some),
        purchase_cost_minor: planned.purchase_cost.as_ref().map(|c| Some(c.minor)),
        purchase_cost_currency: planned
            .purchase_cost
            .as_ref()
            .map(|c| Some(c.currency.clone())),
    }
}

fn opt_decimal_string(value: &Option<bigdecimal::BigDecimal>) -> String {
    value.as_ref().map(ToString::to_string).unwrap_or_default()
}

fn opt_string_field(value: &Option<String>) -> String {
    value.as_deref().unwrap_or("").to_string()
}

/// One CSV data row for an asset, its named status's name from
/// `status_labels` and its places from `places`. Column order matches
/// `export_header_row`.
fn asset_export_row(
    asset: &Asset,
    status_labels: &HashMap<i32, String>,
    places: &PlaceDirectory,
) -> Vec<String> {
    [
        asset.name.clone(),
        asset.kind.clone(),
        opt_string_field(&asset.asset_tag),
        opt_string_field(&asset.serial_number),
        opt_string_field(&asset.manufacturer),
        opt_string_field(&asset.model),
        opt_string_field(&asset.location),
        opt_string_field(&asset.notes),
        opt_decimal_string(&asset.quantity),
        opt_string_field(&asset.unit),
        opt_decimal_string(&asset.low_stock_threshold),
        asset.status.clone(),
        asset.attributes.to_string(),
        asset
            .status_id
            .and_then(|id| status_labels.get(&id).cloned())
            .unwrap_or_default(),
        purchase_cost::of_asset(asset)
            .and_then(|c| crate::utils::money::format_minor(c.minor, &c.currency).ok())
            .unwrap_or_default(),
        opt_string_field(&asset.purchase_cost_currency),
    ]
    .into_iter()
    .chain(
        place_cells(asset, places)
            .into_iter()
            .map(|(_, cell)| cell.unwrap_or_default()),
    )
    .map(csv_formula_safe)
    .collect()
}

/// The snapshot export's headers beside the importer's: the purchase cost's
/// ([`cost_headers`]) and the place columns' ([`place_headers`]).
#[derive(Debug, Clone)]
pub struct ExportHeaders {
    pub cost: [String; 2],
    pub place: [String; 4],
}

impl ExportHeaders {
    pub fn of(kinds: &[AssetKind]) -> Self {
        Self {
            cost: cost_headers(kinds),
            place: place_headers(kinds),
        }
    }

    /// For the pinned workspace.
    pub fn workspace(conn: &mut DbConnection) -> Result<Self, diesel::result::Error> {
        Ok(Self::of(&kind_repo::list_kinds(conn)?))
    }
}

fn export_header_row(headers: &ExportHeaders) -> Vec<String> {
    IMPORT_HEADERS
        .iter()
        .chain(EXPORT_EXTRA_HEADERS.iter())
        .map(ToString::to_string)
        .chain(headers.cost.iter().cloned())
        .chain(headers.place.iter().cloned())
        .collect()
}

/// Serialize workspace assets to CSV bytes. Headers match the
/// importer columns plus `status` and `attributes`.
///
/// v1 buffers the full export in memory (`Vec<u8>`), same tradeoff
/// as the import pipeline. Streaming can replace this if workspace
/// asset counts outgrow RAM.
/// `cost_headers` are the purchase cost columns' ([`cost_headers`]).
pub fn write_assets_csv(
    assets: &[Asset],
    status_labels: &HashMap<i32, String>,
    headers: &ExportHeaders,
    places: &PlaceDirectory,
) -> Result<Vec<u8>, csv::Error> {
    let mut buf = Vec::new();
    {
        let mut wtr = csv::Writer::from_writer(&mut buf);
        wtr.write_record(export_header_row(headers))?;
        for asset in assets {
            wtr.write_record(asset_export_row(asset, status_labels, places))?;
        }
        wtr.flush()?;
    }
    Ok(buf)
}

/// Columns of the lifecycle-history export. One row per event.
const HISTORY_HEADERS: &[&str] = &[
    "asset_tag",
    "asset_name",
    "occurred_at",
    "from_status",
    "to_status",
    "reason",
    "actor_uuid",
    "ticket_id",
    "metadata",
];

/// A lifecycle-history export row: an event enriched with its asset's tag +
/// name. Shared by the CSV and JSON exports. Actor + ticket stay as ids (the
/// ticket id is the correlation handle); `metadata` is the raw JSON.
#[derive(serde::Serialize)]
pub struct AssetHistoryExportRow {
    pub asset_tag: Option<String>,
    pub asset_name: String,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
    pub from_status: Option<String>,
    pub to_status: String,
    pub reason: Option<String>,
    pub actor_uuid: Option<uuid::Uuid>,
    pub ticket_id: Option<i32>,
    pub metadata: serde_json::Value,
}

/// Enrich lifecycle events with their asset's tag + name, in the given order.
/// The single source for both the CSV and JSON history exports.
pub fn build_history_rows(
    assets: &[Asset],
    events: &[AssetLifecycleEvent],
) -> Vec<AssetHistoryExportRow> {
    let by_id: HashMap<i32, &Asset> = assets.iter().map(|a| (a.id, a)).collect();
    events
        .iter()
        .map(|e| {
            let asset = by_id.get(&e.asset_id);
            AssetHistoryExportRow {
                asset_tag: asset.and_then(|a| a.asset_tag.clone()),
                asset_name: asset.map(|a| a.name.clone()).unwrap_or_default(),
                occurred_at: e.occurred_at,
                from_status: e.from_status.clone(),
                to_status: e.to_status.clone(),
                reason: e.reason.clone(),
                actor_uuid: e.actor_uuid,
                ticket_id: e.ticket_id,
                metadata: e.metadata.clone(),
            }
        })
        .collect()
}

/// CSV of lifecycle history (one row per event). Mirrors `write_assets_csv`,
/// every cell guarded against formulas; shares `build_history_rows` with the
/// JSON export.
pub fn write_history_csv(
    assets: &[Asset],
    events: &[AssetLifecycleEvent],
) -> Result<Vec<u8>, csv::Error> {
    let rows = build_history_rows(assets, events);
    let mut buf = Vec::new();
    {
        let mut wtr = csv::Writer::from_writer(&mut buf);
        wtr.write_record(HISTORY_HEADERS)?;
        for r in &rows {
            wtr.write_record(
                [
                    r.asset_tag.clone().unwrap_or_default(),
                    r.asset_name.clone(),
                    r.occurred_at.to_rfc3339(),
                    r.from_status.clone().unwrap_or_default(),
                    r.to_status.clone(),
                    r.reason.clone().unwrap_or_default(),
                    r.actor_uuid.map(|u| u.to_string()).unwrap_or_default(),
                    r.ticket_id.map(|t| t.to_string()).unwrap_or_default(),
                    r.metadata.to_string(),
                ]
                .map(csv_formula_safe),
            )?;
        }
        wtr.flush()?;
    }
    Ok(buf)
}

/// The column holding a record's type fields as JSON when the export spans
/// types.
pub const RECORD_EXPORT_ATTRIBUTES: &str = "attributes";

/// A record type's fields in its order: the ordered keys, then any the order
/// leaves out.
fn record_field_keys(rtype: &crate::models::AssetRecordType) -> Vec<String> {
    let Some(properties) = rtype
        .field_schema
        .get("properties")
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let mut keys: Vec<String> = rtype
        .field_order
        .iter()
        .flatten()
        .filter(|k| properties.contains_key(*k))
        .cloned()
        .collect();
    let rest: Vec<String> = properties
        .keys()
        .filter(|k| !keys.contains(k))
        .cloned()
        .collect();
    keys.extend(rest);
    keys
}

/// A type field's column: its key, or `attr:<key>` when a shared column
/// already has that name.
fn record_field_header(key: &str) -> String {
    if super::asset_records::TEMPLATE_HEADERS.contains(&key) {
        format!("{ATTRIBUTE_PREFIX}{key}")
    } else {
        key.to_string()
    }
}

/// The records export's header row: the records import template's shared
/// columns, so an export imports back, then `record_type`'s fields when the
/// export is of one type, else one JSON column of them.
pub fn record_export_headers(record_type: Option<&crate::models::AssetRecordType>) -> Vec<String> {
    let mut headers: Vec<String> = super::asset_records::TEMPLATE_HEADERS
        .iter()
        .map(ToString::to_string)
        .collect();
    match record_type {
        Some(rtype) => headers.extend(
            record_field_keys(rtype)
                .iter()
                .map(|k| record_field_header(k)),
        ),
        None => headers.push(RECORD_EXPORT_ATTRIBUTES.to_string()),
    }
    headers
}

/// What the records export reads besides the records: the assets, types,
/// people, tickets and replacement tags they name, and the workspace's
/// timezone.
pub struct RecordExportLookups<'a> {
    pub assets: HashMap<i32, &'a Asset>,
    pub types: HashMap<i32, crate::models::AssetRecordType>,
    /// Primary email by user.
    pub emails: HashMap<Uuid, String>,
    /// Ticket number by ticket id.
    pub ticket_numbers: HashMap<i32, i32>,
    /// Asset tag by asset id, for replacements.
    pub tags: HashMap<i32, String>,
    pub tz: chrono_tz::Tz,
}

/// A day or moment as the import reads it back: the day, or the moment in
/// the workspace's timezone with its offset.
fn work_date_cell(
    on: Option<NaiveDate>,
    at: Option<chrono::DateTime<chrono::Utc>>,
    tz: chrono_tz::Tz,
) -> String {
    match (on, at) {
        (_, Some(at)) => at
            .with_timezone(&tz)
            .to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false),
        (Some(on), None) => on.format("%Y-%m-%d").to_string(),
        (None, None) => String::new(),
    }
}

/// The records export's rows, one per record, in the columns of
/// [`record_export_headers`] for `record_type`. Cells are as the import
/// reads them: people by email, the ticket by its number, the replacement by
/// its tag, the type by its slug. Not yet guarded against formulas.
pub fn build_record_rows(
    records: &[crate::models::AssetRecord],
    record_type: Option<&crate::models::AssetRecordType>,
    lookups: &RecordExportLookups,
) -> Vec<Vec<String>> {
    let field_keys = record_type.map(record_field_keys);
    let text = |v: &Option<String>| v.clone().unwrap_or_default();
    let email = |u: Option<Uuid>| {
        u.and_then(|u| lookups.emails.get(&u).cloned())
            .unwrap_or_default()
    };
    records
        .iter()
        .map(|r| {
            let asset = lookups.assets.get(&r.asset_id);
            let cost = match (r.cost_minor, r.cost_currency.as_deref()) {
                (Some(minor), Some(code)) => {
                    crate::utils::money::format_minor(minor, code).unwrap_or_default()
                }
                _ => String::new(),
            };
            let mut row = vec![
                asset.and_then(|a| a.asset_tag.clone()).unwrap_or_default(),
                asset
                    .and_then(|a| a.serial_number.clone())
                    .unwrap_or_default(),
                lookups
                    .types
                    .get(&r.record_type_id)
                    .map(|t| t.slug.clone())
                    .unwrap_or_default(),
                work_date_cell(Some(r.occurred_on), r.occurred_at, lookups.tz),
                work_date_cell(r.completed_on, r.completed_at, lookups.tz),
                text(&r.outcome),
                text(&r.summary),
                text(&r.notes),
                text(&r.vendor),
                email(r.performed_by_uuid),
                text(&r.reference),
                cost,
                text(&r.cost_currency),
                r.ticket_id
                    .and_then(|t| lookups.ticket_numbers.get(&t))
                    .map(ToString::to_string)
                    .unwrap_or_default(),
                email(r.holder_uuid),
                text(&r.location),
                r.replacement_asset_id
                    .and_then(|a| lookups.tags.get(&a).cloned())
                    .unwrap_or_default(),
                text(&r.source_ref),
            ];
            match &field_keys {
                Some(keys) => row.extend(
                    keys.iter()
                        .map(|k| r.attributes.get(k).and_then(value_text).unwrap_or_default()),
                ),
                None => row.push(r.attributes.to_string()),
            }
            row
        })
        .collect()
}

/// A table of cells as CSV, every cell guarded against formulas.
pub fn write_cells_csv(headers: &[String], rows: &[Vec<String>]) -> Result<Vec<u8>, csv::Error> {
    let mut buf = Vec::new();
    {
        let mut wtr = csv::Writer::from_writer(&mut buf);
        // Headers carry type field names an admin wrote, so they're cells too.
        wtr.write_record(headers.iter().map(|h| csv_formula_safe(h.clone())))?;
        for row in rows {
            wtr.write_record(row.iter().map(|c| csv_formula_safe(c.clone())))?;
        }
        wtr.flush()?;
    }
    Ok(buf)
}

/// A table of cells as JSON objects keyed by header, for the JSON exports.
pub fn cells_json(headers: &[String], rows: &[Vec<String>]) -> Vec<Map<String, Value>> {
    rows.iter()
        .map(|row| {
            headers
                .iter()
                .cloned()
                .zip(row.iter().map(|c| Value::String(c.clone())))
                .collect()
        })
        .collect()
}

/// Columns of the timeline export and the record card. One row per entry.
pub const TIMELINE_HEADERS: &[&str] = &[
    "asset_tag",
    "asset_name",
    "source",
    "day",
    "at",
    "type",
    "summary",
    "outcome",
    "vendor",
    "reference",
    "cost",
    "currency",
    "ticket_id",
    "actor_uuid",
    "recorded_at",
    "recorded_by",
    "details",
];

/// A timeline export row: an entry with its asset's tag and name, the
/// fields reports read, and the whole entry as `details`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TimelineExportRow {
    pub asset_tag: Option<String>,
    pub asset_name: String,
    pub source: &'static str,
    pub day: NaiveDate,
    pub at: Option<chrono::DateTime<chrono::Utc>>,
    /// The record's type, the status moved to, the ticket's state, or which
    /// loan, replacement or marker entry it is.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub summary: Option<String>,
    pub outcome: Option<String>,
    pub vendor: Option<String>,
    pub reference: Option<String>,
    /// A record's cost as a decimal, in `currency`.
    pub cost: Option<String>,
    pub currency: Option<String>,
    pub ticket_id: Option<i32>,
    pub actor_uuid: Option<Uuid>,
    /// Absent where the entry shows only its day.
    pub recorded_at: Option<chrono::DateTime<chrono::Utc>>,
    pub recorded_by: Option<Uuid>,
    pub details: Value,
}

/// CSV of timeline rows, every cell guarded against formulas.
pub fn write_timeline_csv(rows: &[TimelineExportRow]) -> Result<Vec<u8>, csv::Error> {
    let headers: Vec<String> = TIMELINE_HEADERS.iter().map(ToString::to_string).collect();
    let id = |u: Option<Uuid>| u.map(|u| u.to_string()).unwrap_or_default();
    let text = |v: &Option<String>| v.clone().unwrap_or_default();
    let cells: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            vec![
                text(&r.asset_tag),
                r.asset_name.clone(),
                r.source.to_string(),
                r.day.format("%Y-%m-%d").to_string(),
                r.at.map(|at| at.to_rfc3339()).unwrap_or_default(),
                text(&r.kind),
                text(&r.summary),
                text(&r.outcome),
                text(&r.vendor),
                text(&r.reference),
                text(&r.cost),
                text(&r.currency),
                r.ticket_id.map(|t| t.to_string()).unwrap_or_default(),
                id(r.actor_uuid),
                r.recorded_at.map(|at| at.to_rfc3339()).unwrap_or_default(),
                id(r.recorded_by),
                r.details.to_string(),
            ]
        })
        .collect();
    write_cells_csv(&headers, &cells)
}

#[cfg(test)]
mod export_tests {
    use super::*;
    use bigdecimal::BigDecimal;
    use chrono::NaiveDateTime;
    use serde_json::json;
    use std::str::FromStr;

    #[test]
    fn cells_csv_guards_its_headers_as_well_as_its_cells() {
        let headers = vec!["asset_tag".to_string(), "=cmd()".to_string()];
        let rows = vec![vec!["CAM-1".to_string(), "+1".to_string()]];
        let text = String::from_utf8(write_cells_csv(&headers, &rows).expect("csv")).expect("utf8");
        assert_eq!(text, "asset_tag,'=cmd()\nCAM-1,'+1\n");
    }

    fn sample_asset() -> Asset {
        Asset {
            id: 1,
            name: "Laptop".to_string(),
            serial_number: Some("SN-1".to_string()),
            manufacturer: Some("Acme".to_string()),
            model: Some("X1".to_string()),
            location: Some("Lab".to_string()),
            created_at: NaiveDateTime::parse_from_str("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S")
                .unwrap(),
            updated_at: NaiveDateTime::parse_from_str("2024-01-01 00:00:00", "%Y-%m-%d %H:%M:%S")
                .unwrap(),
            created_by: None,
            notes: Some("note".to_string()),
            primary_user_uuid: None,
            purchase_date: None,
            asset_tag: Some("TAG-1".to_string()),
            kind: "device".to_string(),
            attributes: json!({"hostname":"pc-1"}),
            quantity: Some(BigDecimal::from_str("12.5").unwrap()),
            unit: Some("pcs".to_string()),
            external_sync_source: None,
            low_stock_threshold: Some(BigDecimal::from_str("2").unwrap()),
            workspace_id: 1,
            status: "in_service".to_string(),
            model_id: None,
            managed_by_user_uuid: None,
            status_id: None,
            purchase_cost_minor: Some(125_050),
            purchase_cost_currency: Some("AUD".to_string()),
            site_id: None,
            location_id: None,
            home_site_id: None,
            home_location_id: None,
            client_id: None,
        }
    }

    #[test]
    fn a_rows_places_move_the_asset_to_its_usual_place_first() {
        let studio = Place::site(1, Some(10));
        let workshop = Place::site(2, None);
        let both = PlannedPlaces {
            current: Some(workshop),
            usual: Some(studio),
        };
        assert_eq!(both.moves(), vec![(studio, true), (workshop, false)]);
        let same = PlannedPlaces {
            current: Some(studio),
            usual: Some(studio),
        };
        assert_eq!(same.moves(), vec![(studio, true)]);
        let usual_alone = PlannedPlaces {
            current: None,
            usual: Some(studio),
        };
        assert_eq!(usual_alone.moves(), vec![(studio, true)]);
        let mut asset = sample_asset();
        asset.site_id = Some(2);
        assert_eq!(usual_alone.after(&asset), (studio, studio));
        assert!(PlannedPlaces::default().moves().is_empty());
        assert_eq!(
            PlannedPlaces::default().after(&asset),
            (workshop, Place::NOWHERE)
        );
    }

    #[test]
    fn money_reads_back_as_the_cell_that_writes_it() {
        let value = serde_json::json!({ "amount": "1250.50", "currency": "AUD" });
        let text = value_text(&value).expect("text");
        assert_eq!(text, "AUD 1250.50");
        let prop = serde_json::json!({ "type": "object", "format": "money" });
        assert_eq!(
            money_cell(&text, &prop, None, crate::utils::money::DecimalMark::Dot),
            Ok(value)
        );
    }

    #[test]
    fn export_csv_headers_match_importer_plus_extras() {
        let csv = write_assets_csv(
            &[sample_asset()],
            &HashMap::new(),
            &ExportHeaders::of(&[]),
            &PlaceDirectory::default(),
        )
        .unwrap();
        let text = String::from_utf8(csv).unwrap();
        let header = text.lines().next().unwrap();
        assert_eq!(
            header,
            "name,kind,asset_tag,serial_number,manufacturer,model,location,notes,quantity,unit,low_stock_threshold,status,attributes,status_label,purchase_cost,purchase_currency,site,site_location,usual_site,usual_site_location"
        );
    }

    fn kind_with(properties: serde_json::Value) -> AssetKind {
        AssetKind {
            id: 1,
            slug: "dock".to_string(),
            label: "Dock".to_string(),
            description: None,
            icon: None,
            attribute_schema: json!({ "type": "object", "properties": properties }),
            sort_order: 0,
            is_builtin: false,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            created_by: None,
            category: "physical".to_string(),
            workspace_id: 1,
            field_order: Vec::new(),
        }
    }

    #[test]
    fn the_cost_headers_are_plain_unless_an_attribute_has_the_name() {
        assert_eq!(
            cost_headers(&[kind_with(json!({ "colour": { "type": "string" } }))]),
            ["purchase_cost".to_string(), "purchase_currency".to_string()]
        );
        // The plain header names the attribute, so the file names the
        // asset's own cost by its id.
        assert_eq!(
            cost_headers(&[kind_with(json!({ "purchase_cost": { "type": "string" } }))]),
            [PURCHASE_COST.to_string(), "purchase_currency".to_string()]
        );
    }

    #[test]
    fn export_writes_the_purchase_cost_as_amount_and_code() {
        let mut none = sample_asset();
        none.purchase_cost_minor = None;
        none.purchase_cost_currency = None;
        let csv = write_assets_csv(
            &[sample_asset(), none],
            &HashMap::new(),
            &ExportHeaders::of(&[]),
            &PlaceDirectory::default(),
        )
        .unwrap();
        let rows: Vec<csv::StringRecord> = csv::Reader::from_reader(csv.as_slice())
            .records()
            .map(Result::unwrap)
            .collect();
        let cost = |r: &csv::StringRecord| (r[14].to_string(), r[15].to_string());
        assert_eq!(cost(&rows[0]), ("1250.50".to_string(), "AUD".to_string()));
        assert_eq!(cost(&rows[1]), (String::new(), String::new()));
        // As a previous value, code first, which reads back as a cell.
        let cell = purchase_cost::of_asset(&sample_asset()).and_then(|c| c.to_cell());
        assert_eq!(cell.as_deref(), Some("AUD 1250.50"));
    }

    fn named(id: i32, category: &str, slug: &str, label: &str) -> AssetNamedStatus {
        AssetNamedStatus {
            id,
            workspace_id: 1,
            category: category.to_string(),
            slug: slug.to_string(),
            label: label.to_string(),
            description: None,
            color: None,
            position: 0,
            is_default: false,
            applies_to_kinds: None,
            archived_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            created_by: None,
        }
    }

    #[test]
    fn a_categorys_own_key_or_name_is_that_category_whatever_answers_to_it() {
        // Rows the rules refuse today, as an older or hand-written row
        // might have them.
        let statuses = [
            named(1, "retired", "in_repair_x", "in  repair"),
            named(2, "in_stock", "spare", "Spare"),
        ];
        let plain = |category| StatusTo {
            category,
            named: None,
        };
        for cell in ["in_repair", "In repair", "IN_REPAIR"] {
            assert_eq!(
                read_status_cell(cell, &statuses),
                Ok(plain(AssetStatus::InRepair)),
                "{cell}"
            );
        }
        assert_eq!(
            read_status_cell("spare", &statuses),
            Ok(StatusTo {
                category: AssetStatus::InStock,
                named: Some(2),
            })
        );
        assert!(read_status_cell("in - repair", &statuses).is_err());
    }

    #[test]
    fn export_names_the_named_status_after_the_category() {
        let mut named = sample_asset();
        named.status = "in_repair".to_string();
        named.status_id = Some(7);
        let labels = HashMap::from([(7, "At vendor".to_string())]);
        let csv = write_assets_csv(
            &[sample_asset(), named],
            &labels,
            &ExportHeaders::of(&[]),
            &PlaceDirectory::default(),
        )
        .unwrap();
        let rows: Vec<csv::StringRecord> = csv::Reader::from_reader(csv.as_slice())
            .records()
            .map(Result::unwrap)
            .collect();
        let last = |r: &csv::StringRecord| (r[11].to_string(), r[13].to_string());
        assert_eq!(last(&rows[0]), ("in_service".to_string(), String::new()));
        assert_eq!(
            last(&rows[1]),
            ("in_repair".to_string(), "At vendor".to_string())
        );
    }

    #[test]
    fn history_csv_header_and_row() {
        let asset = sample_asset();
        let occurred_at: chrono::DateTime<chrono::Utc> = "2024-02-01T00:00:00Z".parse().unwrap();
        let event = AssetLifecycleEvent {
            id: 1,
            asset_id: 1,
            from_status: Some("in_service".to_string()),
            to_status: "in_repair".to_string(),
            reason: Some("screen".to_string()),
            ticket_id: Some(42),
            metadata: json!({"vendor": "Acme"}),
            actor_uuid: None,
            occurred_at,
            workspace_id: 1,
            from_status_id: None,
            to_status_id: None,
        };
        let csv = write_history_csv(&[asset], &[event]).unwrap();
        let text = String::from_utf8(csv).unwrap();
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            "asset_tag,asset_name,occurred_at,from_status,to_status,reason,actor_uuid,ticket_id,metadata"
        );
        let row = lines.next().unwrap();
        assert!(row.starts_with("TAG-1,Laptop,"));
        // reason, empty actor, ticket id in order (the ticket id is the correlation).
        assert!(row.contains(",in_service,in_repair,screen,,42,"));
    }

    #[test]
    fn history_prefixes_formula_trigger_cells() {
        let mut asset = sample_asset();
        asset.name = "=SUM(A1)".to_string();
        let event = |reason: &str| AssetLifecycleEvent {
            id: 1,
            asset_id: 1,
            from_status: None,
            to_status: "in_repair".to_string(),
            reason: Some(reason.to_string()),
            ticket_id: None,
            metadata: json!({}),
            actor_uuid: None,
            occurred_at: "2024-02-01T00:00:00Z".parse().unwrap(),
            workspace_id: 1,
            from_status_id: None,
            to_status_id: None,
        };
        let events: Vec<_> = ["+cmd", "-1+1", "@SUM(1)", "=1"]
            .into_iter()
            .map(event)
            .collect();
        let csv = write_history_csv(&[asset], &events).unwrap();
        let rows: Vec<csv::StringRecord> = csv::Reader::from_reader(csv.as_slice())
            .records()
            .map(Result::unwrap)
            .collect();
        let reasons: Vec<&str> = rows.iter().map(|r| &r[5]).collect();
        assert_eq!(reasons, vec!["'+cmd", "'-1+1", "'@SUM(1)", "'=1"]);
        assert!(rows.iter().all(|r| &r[1] == "'=SUM(A1)"));
    }

    #[test]
    fn export_prefixes_formula_trigger_cells() {
        let mut asset = sample_asset();
        asset.name = "=SUM(A1)".to_string();
        asset.notes = Some("+cmd".to_string());
        let csv = write_assets_csv(
            &[asset],
            &HashMap::new(),
            &ExportHeaders::of(&[]),
            &PlaceDirectory::default(),
        )
        .unwrap();
        let text = String::from_utf8(csv).unwrap();
        let row = text.lines().nth(1).unwrap();
        assert!(row.starts_with("'=SUM(A1)"));
        assert!(row.contains(",'+cmd,"));
    }
}
