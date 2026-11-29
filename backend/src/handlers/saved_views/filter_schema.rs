//! What a saved ticket filter may hold.
//!
//! `filter_schema.json` is the schema the ticket list's evaluator applies
//! (`packages/core/src/sync/views/filterSchema.ts` holds the same schema,
//! and a frontend spec fails when the two differ). A filter with a part
//! outside it would pass every ticket or none on the client, so it is
//! refused on save. Only ticket views are checked: asset and user views
//! store a filter of their own shape.
//!
//! INTERIM(1.2 shared contracts, one walker over the one schema for both sides)

use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Deserialize)]
struct Schema {
    keys: Vec<String>,
    combinators: Vec<String>,
    operators: Vec<String>,
    list_operators: Vec<String>,
    fields: Vec<String>,
    quick_filters: Vec<String>,
    scope: Map<String, Value>,
    base_views: Vec<String>,
    /// Each chip's value: "string", "integers", "strings", or the list
    /// of values it may hold.
    chips: Map<String, Value>,
    duration_pattern: String,
    max_depth: usize,
}

static SCHEMA: LazyLock<Schema> = LazyLock::new(|| {
    serde_json::from_str(include_str!("filter_schema.json")).expect("filter_schema.json parses")
});

static DURATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&SCHEMA.duration_pattern).expect("duration_pattern compiles"));

fn listed(list: &[String], value: &Value) -> bool {
    value.as_str().is_some_and(|v| list.iter().any(|l| l == v))
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The parts of a ticket filter outside the schema, as short
/// descriptions (`operator "contains"`); empty when all of it is
/// supported.
pub fn unsupported_parts(filter: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(filter) = filter.as_object() else {
        return vec!["filter".to_string()];
    };
    for key in filter.keys() {
        if !SCHEMA.keys.iter().any(|k| k == key) {
            out.push(format!("key \"{key}\""));
        }
    }
    // Both are required: clients before 1.1.12 evaluate them unchecked.
    node(filter.get("predicate").unwrap_or(&Value::Null), 1, &mut out);
    match filter.get("quick_filters") {
        Some(Value::Array(quick)) => {
            for q in quick {
                if !listed(&SCHEMA.quick_filters, q) {
                    out.push(format!("quick filter \"{}\"", shown(q)));
                }
            }
        }
        _ => out.push("quick_filters".to_string()),
    }
    match filter.get("scope") {
        None => {}
        Some(Value::Object(scope)) => {
            for (k, v) in scope {
                if SCHEMA.scope.get(k) != Some(v) {
                    out.push(format!("scope \"{k}\""));
                }
            }
        }
        Some(_) => out.push("scope".to_string()),
    }
    if let Some(text) = filter.get("text_query") {
        if !text.is_string() {
            out.push("text_query".to_string());
        }
    }
    if let Some(base) = filter.get("base_view") {
        if !listed(&SCHEMA.base_views, base) {
            out.push(format!("base view \"{}\"", shown(base)));
        }
    }
    match filter.get("chips") {
        None => {}
        Some(Value::Object(chips)) => {
            for (k, v) in chips {
                match SCHEMA.chips.get(k) {
                    None => out.push(format!("chip \"{k}\"")),
                    Some(kind) if !chip_value_fits(kind, v) => {
                        out.push(format!("value of chip \"{k}\""))
                    }
                    Some(_) => {}
                }
            }
        }
        Some(_) => out.push("chips".to_string()),
    }
    out
}

fn chip_value_fits(kind: &Value, value: &Value) -> bool {
    match kind.as_str() {
        Some("string") => value.is_string(),
        Some("integers") => value
            .as_array()
            .is_some_and(|a| a.iter().all(|v| v.as_i64().is_some())),
        Some("strings") => value
            .as_array()
            .is_some_and(|a| a.iter().all(Value::is_string)),
        _ => match (kind.as_array(), value.as_array()) {
            (Some(allowed), Some(values)) => {
                values.iter().all(|v| v.is_string() && allowed.contains(v))
            }
            _ => false,
        },
    }
}

fn node(value: &Value, depth: usize, out: &mut Vec<String>) {
    if depth > SCHEMA.max_depth {
        out.push("nesting".to_string());
        return;
    }
    let Some(obj) = value.as_object() else {
        out.push("predicate".to_string());
        return;
    };
    if let Some(combinator) = obj.get("combinator") {
        if !listed(&SCHEMA.combinators, combinator) {
            out.push(format!("combinator \"{}\"", shown(combinator)));
        }
        match obj.get("children") {
            Some(Value::Array(children)) => {
                for child in children {
                    node(child, depth + 1, out);
                }
            }
            _ => out.push("children".to_string()),
        }
        return;
    }
    let field = obj.get("field").unwrap_or(&Value::Null);
    if !listed(&SCHEMA.fields, field) {
        out.push(format!("field \"{}\"", shown(field)));
    }
    let op = obj.get("op").unwrap_or(&Value::Null);
    if !listed(&SCHEMA.operators, op) {
        out.push(format!("operator \"{}\"", shown(op)));
        return;
    }
    let operand = obj.get("value").unwrap_or(&Value::Null);
    let op = op.as_str().unwrap_or_default();
    if SCHEMA.list_operators.iter().any(|l| l == op) && !operand.is_array() {
        out.push(format!("value of \"{op}\""));
    }
    if op == "between" && operand.as_array().is_none_or(|a| a.len() != 2) {
        out.push("value of \"between\"".to_string());
    }
    if op == "changed_in_last" && !operand.as_str().is_some_and(|v| DURATION.is_match(v)) {
        out.push("value of \"changed_in_last\"".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn active(quick: &[&str]) -> Value {
        json!({
            "predicate": { "combinator": "AND", "children": [
                { "field": "workflow_state.category", "op": "not_in", "value": ["done", "cancelled", "merged"] }
            ]},
            "quick_filters": quick,
            "scope": { "project_ids": "all", "cycle_ids": "all", "group_ids": "all", "include_archived": false },
        })
    }

    #[test]
    fn accepts_the_built_in_filters_and_a_saved_copy() {
        assert!(unsupported_parts(&active(&["mine"])).is_empty());
        let mut copy = active(&[]);
        copy["base_view"] = json!("all-active");
        copy["chips"] = json!({ "sla": ["breached"], "text": "printer" });
        assert!(unsupported_parts(&copy).is_empty());
        let resolved = json!({
            "predicate": { "combinator": "AND", "children": [
                { "field": "closed_at", "op": "gte", "value": "2026-11-01" },
                { "combinator": "OR", "children": [
                    { "field": "assignee_uuid", "op": "eq", "value": "u" },
                    { "combinator": "AND", "children": [
                        { "field": "assignee_uuid", "op": "is_empty", "value": null },
                        { "field": "closed_by", "op": "eq", "value": "u" }
                    ]}
                ]}
            ]},
            "quick_filters": [],
        });
        assert!(unsupported_parts(&resolved).is_empty());
    }

    #[test]
    fn names_each_unsupported_part() {
        let filter = json!({
            "predicate": { "combinator": "XOR", "children": [
                { "field": "priority", "op": "contains", "value": "x" },
                { "field": "tag_ids", "op": "has", "value": 3 },
                { "field": "updated_at", "op": "changed_in_last", "value": "yesterday" },
                { "field": "priority", "op": "in", "value": "high" }
            ]},
            "quick_filters": ["sla_at_risk", "made_up"],
            "scope": { "project_ids": [9] },
            "base_view": "dashboard-open",
            "chips": { "colour": ["red"], "status": ["open"], "sla": ["late"], "text": 3 },
            "sort": "x",
        });
        let parts = unsupported_parts(&filter);
        for expected in [
            "key \"sort\"",
            "combinator \"XOR\"",
            "operator \"contains\"",
            "field \"tag_ids\"",
            "value of \"changed_in_last\"",
            "value of \"in\"",
            "quick filter \"sla_at_risk\"",
            "quick filter \"made_up\"",
            "scope \"project_ids\"",
            "base view \"dashboard-open\"",
            "chip \"colour\"",
            "value of chip \"status\"",
            "value of chip \"sla\"",
            "value of chip \"text\"",
        ] {
            assert!(
                parts.iter().any(|p| p == expected),
                "{expected} missing from {parts:?}"
            );
        }
    }

    #[test]
    fn requires_a_predicate_and_quick_filters() {
        let parts = unsupported_parts(&json!({}));
        assert!(parts.contains(&"predicate".to_string()));
        assert!(parts.contains(&"quick_filters".to_string()));
        assert_eq!(unsupported_parts(&json!("x")), vec!["filter".to_string()]);
    }

    #[test]
    fn accepts_a_changed_in_last_window() {
        let filter = json!({
            "predicate": { "combinator": "AND", "children": [
                { "field": "updated_at", "op": "changed_in_last", "value": "7d" }
            ]},
            "quick_filters": ["has_kb_gap"],
        });
        assert!(unsupported_parts(&filter).is_empty());
    }

    #[test]
    fn refuses_deep_nesting() {
        let mut predicate = json!({ "field": "priority", "op": "eq", "value": "high" });
        for _ in 0..10 {
            predicate = json!({ "combinator": "AND", "children": [predicate] });
        }
        let parts = unsupported_parts(&json!({ "predicate": predicate, "quick_filters": [] }));
        assert!(parts.contains(&"nesting".to_string()));
    }

    /// Every built-in filter the saved-view migration writes, Triage's
    /// awaiting-triage predicate among them, saves as a copy of its built-in:
    /// "Save as view" on any built-in stores that filter with its `base_view`.
    #[test]
    fn accepts_every_filter_the_builtin_migration_writes() {
        let sql = include_str!(
            "../../../migrations/2026-11-28-100000_saved_view_builtin_references/up.sql"
        );
        let mut rows = 0;
        for line in sql.lines().filter(|l| l.trim_start().starts_with("('")) {
            let jsonb: Vec<Value> = line
                .split("'::jsonb")
                .filter_map(|part| part.rsplit_once('\'').map(|(_, json)| json))
                .map(|json| serde_json::from_str(json).expect("a jsonb literal"))
                .collect();
            let [_, _, predicate, quick] = jsonb.as_slice() else {
                panic!("a row has four jsonb values: {line}");
            };
            let base_view = line
                .rsplit_once("::text, '")
                .and_then(|(_, rest)| rest.split('\'').next())
                .expect("a row names its built-in");
            let copy = json!({
                "predicate": predicate,
                "quick_filters": quick,
                "base_view": base_view,
            });
            assert_eq!(
                unsupported_parts(&copy),
                Vec::<String>::new(),
                "{base_view}: {line}"
            );
            rows += 1;
        }
        assert!(rows > 0, "the migration's rows were read");
    }
}
