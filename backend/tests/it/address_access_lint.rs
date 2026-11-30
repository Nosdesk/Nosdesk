//! Lint: who an address stands for is decided in `repository/addresses.rs`.
//!
//! A workspace's knowledge of an address is its `person_addresses` row and an
//! account's own addresses are its `user_emails` rows. The database holds the
//! rules (kinds, homes, one party per address per workspace, the mirror of an
//! account's own address); `repository::addresses` is the one place that
//! resolves an address (`resolve`, `resolve_inbound`, `resolve_global`) and
//! answers a person's mail address (`mail_address`). This lint is the second
//! line: across `src/` (the binaries in `src/bin/` included), outside test
//! code and the files below, it finds
//!
//! - a Diesel path into `user_emails`, `person_addresses` or `absorb_pending`
//!   through `schema` (`crate::schema::user_emails`, `schema::{users,
//!   user_emails}`);
//! - SQL naming one of those tables, in any case and quoting, including SQL
//!   split across several literals.
//!
//! A line that must read one of them (a generic table copy, a join a query
//! can't make through the module) says why on the line itself or the two
//! before it with an `address-rules:` comment, which the lint accepts.

#![allow(clippy::expect_used)]

use regex::Regex;

use crate::lint_source::{mask, rust_sources, test_only_files, test_regions};

/// The files allowed to read and write the address tables: the module that
/// owns the rules, the account's own-address writes it delegates to, and the
/// generated schema.
const OWNERS: &[&str] = &[
    "repository/addresses.rs",
    "repository/user_emails.rs",
    "models/users.rs",
    "schema.rs",
    "schema_joins.rs",
];

const MARKER: &str = "address-rules:";

fn hits(src: &str) -> Vec<(usize, String)> {
    let code = mask(src, true);
    let sql = mask(src, false);
    let skipped = test_regions(&code);
    let tables = r"(?:user_emails|person_addresses|absorb_pending)";
    let diesel = Regex::new(&format!(
        r"\bschema\s*::\s*(?:{tables}\b|\{{[^}}]*\b{tables}\b)"
    ))
    .expect("diesel pattern");
    // The table name inside a string literal: SQL. `code` has string contents
    // blanked, `sql` doesn't, so a match in `sql` that `code` lacks is inside a
    // literal.
    let in_sql = Regex::new(&format!(r#"(?i)\b"?{tables}"?\b"#)).expect("sql pattern");
    let mut at: Vec<usize> = diesel.find_iter(&code).map(|m| m.start()).collect();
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

#[test]
fn addresses_are_read_and_written_only_through_the_addresses_repository() {
    let sources = rust_sources();
    let test_files = test_only_files(&sources);
    for owner in OWNERS {
        if *owner == "schema_joins.rs" {
            continue;
        }
        assert!(
            sources.iter().any(|(rel, _)| rel == owner),
            "{owner} doesn't exist"
        );
    }
    let mut stray = Vec::new();
    for (rel, src) in &sources {
        if OWNERS.contains(&rel.as_str()) || test_files.contains(rel) {
            continue;
        }
        let found = hits(src);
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
        "user_emails, person_addresses or absorb_pending is read or written outside \
         repository::addresses; resolve an address with addresses::resolve (or \
         resolve_inbound / resolve_global) and a person's address with \
         addresses::mail_address, or say why on the line with an `{MARKER}` comment:\n  {}",
        stray.join("\n  ")
    );
}

/// The lint catches what it says it does.
#[test]
fn the_address_access_lint_catches_paths_and_sql() {
    let src = r#"
use crate::schema::{users, user_emails};
fn a() { crate::schema::person_addresses::table; }
fn b() { diesel::sql_query("SELECT 1 FROM \"user_emails\" WHERE x"); }
fn c() {
    // address-rules: a reason
    diesel::sql_query("SELECT 1 FROM person_addresses");
}
fn d() { crate::repository::user_emails::add_email(); }
"#;
    let found: Vec<usize> = hits(src).into_iter().map(|(line, _)| line).collect();
    assert_eq!(found, vec![2, 3, 4]);
}

/// A recorded legacy reason (`legacy-...`) makes an account without any other
/// reason, so only the migration that found such people and the module that
/// reads them may name one.
#[test]
fn only_the_addresses_repository_names_a_legacy_account_reason() {
    let sources = rust_sources();
    let test_files = test_only_files(&sources);
    let legacy = Regex::new(r#""legacy-"#).expect("legacy pattern");
    let mut stray = Vec::new();
    for (rel, src) in &sources {
        if rel == "repository/addresses.rs" || test_files.contains(rel) {
            continue;
        }
        let code = mask(src, false);
        let skipped = test_regions(&mask(src, true));
        for m in legacy.find_iter(&code) {
            if skipped.iter().any(|r| r.contains(&m.start())) {
                continue;
            }
            stray.push(format!(
                "{rel}:{}",
                src[..m.start()].matches('\n').count() + 1
            ));
        }
    }
    assert!(
        stray.is_empty(),
        "a legacy account reason is named outside repository::addresses: {stray:?}"
    );
}
