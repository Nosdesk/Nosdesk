//! Lint: an asset's place is written only by the move ledger.
//!
//! `assets.site_id` and `location_id` cache the latest move, and
//! `home_site_id` and `home_location_id` the latest move that set the usual
//! place (location 1.2, P6). `repository::asset_places::move_asset` is their
//! one writer, and the only code that adds to `asset_moves`, so the cache
//! and the ledger can't disagree and every move passes the places rule
//! (`PlaceReader`). This finds, outside test code:
//!
//! - Diesel's `assets::site_id.eq(..)` (or `location_id`, `home_site_id`,
//!   `home_location_id`) in a `.set(..)` or an insert tuple, but not one
//!   inside `.filter(..)`, which reads;
//! - SQL that updates `assets` and sets one of them, or inserts into
//!   `assets` naming one;
//! - an insert into `asset_moves`, by Diesel or SQL.
//!
//! Out of its reach, as for the other table lints: the restores that copy
//! every table generically, which put rows back as they were saved.
//!
//! ## Escape hatch
//!
//! `WRITERS` lists each file that writes and how many writes it has, with
//! the reason. A count that changes fails the lint, so a second writer in a
//! listed file is seen too.

#![allow(clippy::expect_used)]

use regex::Regex;

use crate::lint_source::{mask, rust_sources, test_only_files, test_regions};

/// The files that write an asset's place or add a move, how many writes
/// each has, and why.
const WRITERS: &[(&str, usize, &str)] = &[(
    "repository/asset_places.rs",
    5,
    "`write_move`: the move's insert, and the four place columns it caches, under the \
     asset's lock",
)];

const COLUMNS: &str = r"(?:site_id|location_id|home_site_id|home_location_id)";

/// The writes of an asset's place in `src`, outside test code, as (line,
/// text).
fn place_writes(src: &str) -> Vec<(usize, String)> {
    let code = mask(src, true);
    let sql = mask(src, false);
    let skipped = test_regions(&code);
    let diesel =
        Regex::new(&format!(r"\bassets\s*::\s*{COLUMNS}\s*\.\s*eq\s*\(")).expect("diesel pattern");
    let filter = Regex::new(r"\.\s*filter\s*\(\s*$").expect("filter pattern");
    let ledger = Regex::new(r"\binsert_into\s*\(\s*(?:crate\s*::\s*schema\s*::\s*)?asset_moves\b")
        .expect("ledger pattern");
    // An UPDATE's SET list (up to its WHERE) or an INSERT's column list.
    let update = Regex::new(
        r#"(?is)\bupdate\s+(?:only\s+)?(?:public\.)?"?assets"?(?:\s+(?:as\s+)?\w+)?\s+set\b([^;"]*)"#,
    )
    .expect("update pattern");
    let insert = Regex::new(r#"(?is)\binsert\s+into\s+(?:public\.)?"?assets"?\s*\(([^)]*)\)"#)
        .expect("insert pattern");
    let insert_move = Regex::new(r#"(?is)\binsert\s+into\s+(?:public\.)?"?asset_moves\b"#)
        .expect("move insert pattern");
    let where_clause = Regex::new(r"(?is)\bwhere\b.*").expect("where pattern");
    let sets = Regex::new(&format!(r"(?i)\b{COLUMNS}\s*=")).expect("set pattern");
    let names = Regex::new(&format!(r"(?i)\b{COLUMNS}\b")).expect("column pattern");
    // In `sql` but not `code`: inside a string literal.
    let in_string = |m: &regex::Match| code[m.range()] != sql[m.range()];
    let sql_writes = update
        .captures_iter(&sql)
        .filter(|c| sets.is_match(&where_clause.replace(&c[1], "")))
        .chain(insert.captures_iter(&sql).filter(|c| names.is_match(&c[1])))
        .filter_map(|c| c.get(0))
        .chain(insert_move.find_iter(&sql))
        .filter(|m| in_string(m))
        .collect::<Vec<_>>();
    let mut found: Vec<(usize, String)> = diesel
        .find_iter(&code)
        .filter(|m| !filter.is_match(&code[..m.start()]))
        .chain(ledger.find_iter(&code))
        .chain(sql_writes)
        .filter(|m| !skipped.iter().any(|r| r.contains(&m.start())))
        .map(|m| {
            let line = src[..m.start()].matches('\n').count() + 1;
            let text = src[m.range()]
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
fn an_asset_place_is_written_only_by_the_move_ledger() {
    let sources = rust_sources();
    let test_files = test_only_files(&sources);

    let mut stray = Vec::new();
    for (rel, src) in &sources {
        if rel == "schema.rs" || test_files.contains(rel) {
            continue;
        }
        let writes = place_writes(src);
        let expected = WRITERS
            .iter()
            .find(|(file, _, _)| file == rel)
            .map_or(0, |(_, count, _)| *count);
        if writes.len() != expected {
            stray.push(format!(
                "{rel}: {} writes of an asset's place or the move ledger, {expected} expected:\n    {}",
                writes.len(),
                writes
                    .iter()
                    .map(|(line, text)| format!("{line}: {text}"))
                    .collect::<Vec<_>>()
                    .join("\n    ")
            ));
        }
    }
    for (file, _, _) in WRITERS {
        assert!(
            sources.iter().any(|(rel, _)| rel == file),
            "WRITERS names {file}, which doesn't exist"
        );
    }
    assert!(
        stray.is_empty(),
        "an asset's place or the move ledger is written outside \
         repository::asset_places::move_asset; move the asset through it, or list the file in \
         WRITERS with a reason:\n  {}",
        stray.join("\n  ")
    );
}

/// Each spelling the lint must catch, and the code it must not.
#[test]
fn the_lint_sees_every_spelling_and_skips_reads_and_test_code() {
    let caught = [
        "diesel::update(assets::table.find(id)).set(assets::site_id.eq(Some(3)))",
        "diesel::update(t).set((assets::home_location_id.eq(l), assets::updated_at.eq(now)))",
        "crate::schema::assets::location_id.eq(None)",
        "diesel::insert_into(asset_moves::table).values(&row)",
        "diesel::insert_into(crate::schema::asset_moves::table).values(&row)",
        r#"diesel::sql_query("UPDATE assets SET site_id = $1 WHERE id = $2")"#,
        r#"sql_query("update public.assets a set updated_at = now(), home_site_id = 4")"#,
        r#"sql_query("INSERT INTO assets (name, kind, location_id) VALUES ($1, $2, $3)")"#,
        r#"sql_query("INSERT INTO public.asset_moves (asset_id) VALUES ($1)")"#,
    ];
    for code in caught {
        assert_eq!(place_writes(code).len(), 1, "should catch: {code}");
    }
    let ignored = [
        "assets::table.filter(assets::site_id.eq(7)).load(conn)",
        "query.filter(assets::site_id.eq_any(ids))",
        "query.filter(assets::site_id.is_null().or(assets::site_id.eq_any(ids)))",
        "diesel::update(user_profiles::table).set(user_profiles::site_id.eq(s))",
        r#"sql_query("UPDATE assets SET name = $1 WHERE site_id = 4")"#,
        r#"sql_query("SELECT site_id FROM assets")"#,
        r#"sql_query("SELECT 1 FROM asset_moves")"#,
        "// assets::site_id.eq(s) in a comment",
        "#[cfg(test)]\nmod tests {\n    fn f() { diesel::update(t).set(assets::site_id.eq(s)); }\n}",
    ];
    for code in ignored {
        assert!(place_writes(code).is_empty(), "should ignore: {code}");
    }
}
