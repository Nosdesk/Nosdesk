//! Lint: places are read and written only through `repository::places`, and
//! every function there takes a `PlaceReader`.
//!
//! Who may see which place is decided once, in `repository::places::access`
//! (architecture section 6.2). Two checks keep a second copy of that rule
//! from appearing:
//!
//! - **The tables are fenced.** Across `src/`, outside test code and the
//!   files below, nothing names `sites`, `site_locations`, `site_contacts`,
//!   `ticket_places`, `clients` or `client_domains`:
//!   no Diesel path into them through `schema` (`crate::schema::sites`,
//!   `schema::{sites, ..}`), no table item (`sites::table`, `site_contacts::dsl`),
//!   and no SQL that reads or writes one (`FROM sites`, `JOIN
//!   public.site_locations`, `INSERT INTO site_contacts`). Bare words in a
//!   string ("sites") are not SQL and pass.
//! - **Every function takes a reader.** In `repository/places/`, a `pub` (or
//!   `pub(crate)`, `pub(super)`) function that takes a database connection
//!   takes a `PlaceReader` too, so there is no unfiltered read or write.
//!
//! A line that must name a place table anyway says why on the line itself or
//! the two before it with a `place-rules:` comment; a function that must take
//! a connection without a reader says why with `// place-reader-exempt:`
//! directly above it (doc comments and attributes between are skipped).

#![allow(clippy::expect_used)]

use regex::Regex;

use crate::lint_source::{mask, rust_sources, test_only_files, test_regions};

/// The files allowed to name the place tables: the module that owns the
/// rule, the Diesel models, the generated schema, and the archive's
/// registries, which name every workspace table to classify it.
const OWNERS: &[&str] = &[
    "models/places.rs",
    "models/clients.rs",
    "schema.rs",
    "schema_joins.rs",
    "services/workspace_archive/policy.rs",
    "services/workspace_archive/refs.rs",
];

/// The directory whose files own the rule.
const RULE_DIR: &str = "repository/places/";

const TABLES: &str = r"(?:sites|site_locations|site_contacts|ticket_places|clients|client_domains)";
const MARKER: &str = "place-rules:";
const EXEMPT: &str = "// place-reader-exempt:";

/// The lines of `src` outside test code that name a place table.
fn table_hits(src: &str) -> Vec<(usize, String)> {
    let code = mask(src, true);
    let sql = mask(src, false);
    let skipped = test_regions(&code);
    let through_schema = Regex::new(&format!(
        r"\bschema\s*::\s*(?:{TABLES}\b|\{{[^}}]*\b{TABLES}\b)"
    ))
    .expect("schema pattern");
    let table_item = Regex::new(&format!(
        r"\b{TABLES}\s*::\s*(?:table|dsl|all_columns|columns)\b"
    ))
    .expect("item pattern");
    let in_sql = Regex::new(&format!(
        r#"(?i)\b(?:from|join|into|update|table)\s+(?:only\s+)?(?:\\?"?public\\?"?\s*\.\s*)?\\?"?{TABLES}\b"#
    ))
    .expect("sql pattern");
    let mut at: Vec<usize> = through_schema
        .find_iter(&code)
        .chain(table_item.find_iter(&code))
        .map(|m| m.start())
        .collect();
    // In `sql` but not `code`: inside a string literal.
    for m in in_sql.find_iter(&sql) {
        if code[m.range()] != sql[m.range()] {
            at.push(m.start());
        }
    }
    let lines: Vec<&str> = src.lines().collect();
    let mut found: Vec<(usize, String)> = at
        .into_iter()
        .filter(|start| !skipped.iter().any(|r| r.contains(start)))
        .map(|start| src[..start].matches('\n').count() + 1)
        .filter(|&line| {
            let from = line.saturating_sub(3);
            !lines[from..line.min(lines.len())]
                .iter()
                .any(|l| l.contains(MARKER))
        })
        .map(|line| {
            let text = lines
                .get(line - 1)
                .copied()
                .unwrap_or_default()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            (line, text)
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The `pub` functions of `src`, outside test code, that take a connection
/// and no `PlaceReader`, by name.
fn readerless_functions(src: &str) -> Vec<String> {
    let code = mask(src, true);
    let skipped = test_regions(&code);
    let head =
        Regex::new(r"\bpub(?:\s*\([^)]*\))?\s+fn\s+(\w+)\s*(?:<[^>]*>)?\s*\(").expect("fn pattern");
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::new();
    for caps in head.captures_iter(&code) {
        let whole = caps.get(0).expect("match");
        if skipped.iter().any(|r| r.contains(&whole.start())) {
            continue;
        }
        // The parameter list: up to the parenthesis that closes it.
        let open = whole.end() - 1;
        let mut depth = 0usize;
        let mut close = code.len();
        for (i, c) in code[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        close = open + i;
                        break;
                    }
                }
                _ => {}
            }
        }
        let params = &code[open..close];
        let takes_conn = params.contains("DbConnection") || params.contains("PgConnection");
        if !takes_conn || params.contains("PlaceReader") {
            continue;
        }
        // The marker: the first line above the signature that isn't a doc
        // comment, an attribute or blank.
        let line = src[..whole.start()].matches('\n').count();
        let marked = lines[..line]
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|l| !(l.is_empty() || l.starts_with("///") || l.starts_with("#[")))
            .is_some_and(|l| l.starts_with(EXEMPT));
        if !marked {
            out.push(caps[1].to_string());
        }
    }
    out
}

#[test]
fn place_tables_are_named_only_in_the_places_repository() {
    let sources = rust_sources();
    let test_files = test_only_files(&sources);
    assert!(
        sources.iter().any(|(rel, _)| rel.starts_with(RULE_DIR)),
        "{RULE_DIR} doesn't exist"
    );
    for owner in OWNERS {
        assert!(
            sources.iter().any(|(rel, _)| rel == owner),
            "{owner} doesn't exist"
        );
    }
    let mut stray = Vec::new();
    for (rel, src) in &sources {
        if rel.starts_with(RULE_DIR) || OWNERS.contains(&rel.as_str()) || test_files.contains(rel) {
            continue;
        }
        let found = table_hits(src);
        if !found.is_empty() {
            stray.push(format!(
                "{rel}:\n    {}",
                found
                    .iter()
                    .map(|(line, text)| format!("{line}: {text}"))
                    .collect::<Vec<_>>()
                    .join("\n    ")
            ));
        }
    }
    assert!(
        stray.is_empty(),
        "sites, site_locations, site_contacts or ticket_places is named outside \
         repository::places; read and \
         write places through it with a PlaceReader, or say why on the line with a \
         `{MARKER}` comment:\n  {}",
        stray.join("\n  ")
    );
}

#[test]
fn every_places_function_that_takes_a_connection_takes_a_reader() {
    let sources = rust_sources();
    let test_files = test_only_files(&sources);
    let mut checked = 0;
    let mut missing = Vec::new();
    for (rel, src) in &sources {
        if !rel.starts_with(RULE_DIR) || test_files.contains(rel) {
            continue;
        }
        checked += 1;
        for name in readerless_functions(src) {
            missing.push(format!("{rel}: {name}"));
        }
    }
    assert!(
        checked >= 5,
        "the places repository has its modules ({checked})"
    );
    assert!(
        missing.is_empty(),
        "functions in repository::places that take a connection and no PlaceReader (take \
         `reader: &PlaceReader`, or say why with `{EXEMPT}` above it):\n  {}",
        missing.join("\n  ")
    );
}

/// The lint catches what it says it does.
#[test]
fn the_places_lint_catches_paths_sql_and_readerless_functions() {
    let src = r#"
use crate::schema::{users, sites};
fn a() { crate::schema::site_locations::table; }
fn b() { site_contacts::table.load(c); }
fn c() { diesel::sql_query("SELECT 1 FROM \"site_locations\" WHERE x"); }
fn d() { diesel::sql_query("DELETE FROM public.sites"); }
fn e() { let s = "List at most 10 sites"; }
fn f() {
    // place-rules: a reason
    diesel::sql_query("SELECT 1 FROM sites");
}
fn g() { crate::repository::places::sites::list(c, r, f); }
fn h() { ticket_places::table.filter(x); }
fn i() { diesel::sql_query("UPDATE ticket_places SET street = NULL"); }
"#;
    let found: Vec<usize> = table_hits(src).into_iter().map(|(line, _)| line).collect();
    assert_eq!(found, vec![2, 3, 4, 5, 6, 13, 14]);

    let src = r#"
pub fn reads(conn: &mut DbConnection, reader: &PlaceReader, id: i32) {}
pub(super) fn bare(conn: &mut DbConnection, id: i32) {}
pub fn pure(site: &Site) -> Value {}
fn private(conn: &mut DbConnection) {}
/// Docs.
// place-reader-exempt: builds the reader
pub fn resolve(
    conn: &mut DbConnection,
) -> PlaceReader {}
"#;
    assert_eq!(readerless_functions(src), vec!["bare".to_string()]);
}
