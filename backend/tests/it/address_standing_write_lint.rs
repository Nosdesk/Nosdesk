//! Lint: an address's global standing moves only through
//! `repository/addresses.rs`.
//!
//! `user_emails.standing` rises only in the database function
//! `address_claim`, and a trigger refuses any other write that puts a row into
//! `held` or `proven`, whatever the role. This lint is the second line: in
//! `src/` (the binaries included), outside test code and outside
//! `repository/addresses.rs`, it finds
//!
//! - a call of `address_claim` or `address_lock` in SQL;
//! - Diesel's `standing.eq(..)` through any path or alias (`user_emails::`,
//!   `ue::`, a bare `standing` after a `dsl::*` import) that isn't inside
//!   `.filter(..)` (a `.set(..)` or an insert tuple);
//! - a `standing` field on an `Insertable` or `AsChangeset` struct;
//! - SQL that updates `user_emails` and sets `standing`, or inserts into it
//!   naming `standing`, in any case and quoting (`"public"."user_emails"`),
//!   including SQL split across several literals (`format!`, `concat!`,
//!   string continuations);
//! - DDL that would switch the gate off: disabling or dropping a trigger on
//!   `user_emails`, or `SET ROLE nosdesk_address_gate`.
//!
//! `standing` is a column of `user_emails` only (`schema.rs`), so a bare
//! `standing.eq(` can only be that column. A demotion written anywhere else
//! would pass the trigger, which is why the lint covers every write of the
//! column and not only raises. Out of its reach, as for the other table lints:
//! the restores that copy every table generically, which put rows back as they
//! were saved.

#![allow(clippy::expect_used)]

use regex::Regex;

use crate::lint_source::{mask, rust_sources, test_only_files, test_regions};

/// The one file allowed to claim addresses or write standing.
const OWNER: &str = "repository/addresses.rs";

/// The string literals in `src`, joined in order with a space between them,
/// each joined offset mapped back to where its literal starts in `src`. SQL a
/// statement builds from several literals reads as one text here.
fn joined_literals(src: &str) -> (String, Vec<(usize, usize)>) {
    let code = mask(src, true);
    let sql = mask(src, false);
    let literal = Regex::new(r#"(?:\br#*)?"([ \n]*)""#).expect("literal pattern");
    let mut joined = String::new();
    let mut starts = Vec::new();
    for c in literal.captures_iter(&code) {
        let Some(content) = c.get(1) else { continue };
        if content.start() == content.end() {
            continue;
        }
        starts.push((joined.len(), content.start()));
        joined.push_str(&sql[content.range()]);
        joined.push(' ');
    }
    (joined, starts)
}

/// Where in `src` the joined offset `at` came from.
fn source_offset(starts: &[(usize, usize)], at: usize) -> usize {
    match starts.binary_search_by(|(j, _)| j.cmp(&at)) {
        Ok(i) => starts[i].1,
        Err(0) => 0,
        Err(i) => starts[i - 1].1 + (at - starts[i - 1].0),
    }
}

/// The claims, standing writes and gate DDL in `src`, outside test code, as
/// (line, text).
fn standing_writes(src: &str) -> Vec<(usize, String)> {
    let code = mask(src, true);
    let skipped = test_regions(&code);
    // Quoted identifiers, escaped or not inside a Rust literal.
    let table = r#"(?:\\?"?public\\?"?\s*\.\s*)?\\?"?user_emails\\?"?"#;
    let diesel = Regex::new(r"\bstanding\s*\.\s*eq\s*\(").expect("diesel pattern");
    let filter = Regex::new(r"\.\s*filter\s*\(\s*(?:[\w:]+\s*::\s*)?$").expect("filter pattern");
    let derive = Regex::new(r"#\[derive\(([^)]*)\)\]").expect("derive pattern");
    let writable = Regex::new(r"\b(?:Insertable|AsChangeset)\b").expect("writable pattern");
    let field = Regex::new(r"\bstanding\s*:").expect("field pattern");
    let claim = Regex::new(r"(?i)\baddress_(?:claim|lock)\s*\(").expect("claim pattern");
    let update = Regex::new(&format!(
        r#"(?is)\bupdate\s+(?:only\s+)?{table}(?:\s+(?:as\s+)?\w+)?\s+set\b([^;]*)"#
    ))
    .expect("update pattern");
    let insert = Regex::new(&format!(r#"(?is)\binsert\s+into\s+{table}\s*\(([^)]*)\)"#))
        .expect("insert pattern");
    let gate_off = Regex::new(&format!(
        r#"(?is)\balter\s+table\s+(?:if\s+exists\s+)?(?:only\s+)?{table}\s+(?:disable|enable\s+(?:replica|always))\s+trigger\b|\bdrop\s+trigger\s+(?:if\s+exists\s+)?"?user_emails_standing_gate\b|\bset\s+(?:local\s+|session\s+)?role\s+"?nosdesk_address_gate\b"#
    ))
    .expect("gate pattern");
    let where_clause = Regex::new(r"(?is)\bwhere\b.*").expect("where pattern");
    let sets_standing = Regex::new(r"(?i)\bstanding\s*=").expect("set pattern");
    let names_standing = Regex::new(r"(?i)\bstanding\b").expect("column pattern");

    let mut at: Vec<usize> = diesel
        .find_iter(&code)
        .filter(|m| !filter.is_match(&code[..m.start()]))
        .map(|m| m.start())
        .collect();
    for d in derive.captures_iter(&code) {
        if !writable.is_match(&d[1]) {
            continue;
        }
        let after = d.get(0).map_or(0, |m| m.end());
        let Some(open) = code[after..].find('{').map(|o| after + o) else {
            continue;
        };
        let close = code[open..].find('}').map_or(code.len(), |c| open + c);
        if let Some(f) = field.find(&code[open..close]) {
            at.push(open + f.start());
        }
    }
    let (joined, starts) = joined_literals(src);
    let sql_hits = claim
        .find_iter(&joined)
        .map(|m| m.start())
        .chain(
            update
                .captures_iter(&joined)
                .filter(|c| sets_standing.is_match(&where_clause.replace(&c[1], "")))
                .filter_map(|c| c.get(0).map(|m| m.start())),
        )
        .chain(
            insert
                .captures_iter(&joined)
                .filter(|c| names_standing.is_match(&c[1]))
                .filter_map(|c| c.get(0).map(|m| m.start())),
        )
        .chain(gate_off.find_iter(&joined).map(|m| m.start()))
        .collect::<Vec<_>>();
    at.extend(sql_hits.into_iter().map(|j| source_offset(&starts, j)));

    let mut found: Vec<(usize, String)> = at
        .into_iter()
        .filter(|start| !skipped.iter().any(|r| r.contains(start)))
        .map(|start| {
            let line = src[..start].matches('\n').count() + 1;
            let text = src[start..]
                .lines()
                .next()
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
fn address_standing_is_written_only_through_the_addresses_repository() {
    let sources = rust_sources();
    let test_files = test_only_files(&sources);
    assert!(
        sources.iter().any(|(rel, _)| rel == OWNER),
        "{OWNER} doesn't exist"
    );

    let mut stray = Vec::new();
    for (rel, src) in &sources {
        if rel == OWNER || rel == "schema.rs" || test_files.contains(rel) {
            continue;
        }
        let writes = standing_writes(src);
        if !writes.is_empty() {
            stray.push(format!(
                "{rel}:\n    {}",
                writes
                    .iter()
                    .map(|(line, text)| format!("{line}: {text}"))
                    .collect::<Vec<_>>()
                    .join("\n    ")
            ));
        }
    }
    assert!(
        stray.is_empty(),
        "address_claim is called, user_emails.standing written, or the gate switched off \
         outside {OWNER}; make the account event go through repository::addresses:\n  {}",
        stray.join("\n  ")
    );
}

/// `standing` is a column of `user_emails` alone, which is what lets the lint
/// treat any `standing.eq(` as that column.
#[test]
fn standing_is_a_column_of_user_emails_only() {
    let schema = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/schema.rs"))
        .expect("schema.rs");
    let mut table = "";
    let mut owners = Vec::new();
    for line in schema.lines() {
        let line = line.trim();
        if let Some(name) = line
            .strip_suffix('{')
            .and_then(|l| l.split_whitespace().next())
        {
            table = name;
        }
        if line.starts_with("standing ->") {
            owners.push(table.to_string());
        }
    }
    assert_eq!(owners, ["user_emails"]);
}

/// Each spelling the lint must catch, and the code it must not.
#[test]
fn the_lint_sees_every_spelling_and_skips_reads_and_test_code() {
    let caught = [
        r#"diesel::sql_query("SELECT public.address_claim($1, $2, $3) AS outcome")"#,
        r#"sql_query("select address_claim($1,$2,'mailbox')")"#,
        r#"sql_query("SELECT address_lock($1)")"#,
        "diesel::update(user_emails::table.find(id)).set(user_emails::standing.eq(\"held\"))",
        "diesel::update(t).set((user_emails::is_verified.eq(true), user_emails::standing.eq(s)))",
        "diesel::insert_into(user_emails::table).values((&new, user_emails::standing.eq(s)))",
        "crate::schema::user_emails::standing.eq(s)",
        // A module alias, and a bare column after `use user_emails::dsl::*`.
        "use crate::schema::user_emails as ue;\ndiesel::update(t).set(ue::standing.eq(s))",
        "use crate::schema::user_emails::dsl::*;\ndiesel::update(user_emails).set(standing.eq(s))",
        "#[derive(Insertable)]\n#[diesel(table_name = user_emails)]\nstruct Row { email: String, standing: String }",
        "#[derive(Debug, AsChangeset)]\nstruct Change {\n    standing: Option<String>,\n}",
        r#"diesel::sql_query("UPDATE user_emails SET standing = 'proven' WHERE id = $1")"#,
        r#"sql_query("update public.user_emails ue set is_verified = true, standing = 'held'")"#,
        r#"sql_query("UPDATE \"public\".\"user_emails\" SET standing = 'held'")"#,
        r#"sql_query("INSERT INTO user_emails (user_uuid, email, standing) VALUES ($1, $2, $3)")"#,
        // SQL split across literals.
        r#"sql_query(format!("{} {}", "UPDATE user_emails", "SET standing = 'held' WHERE id = $1"))"#,
        r#"sql_query(concat!("UPDATE user_emails ", "SET standing = 'held'"))"#,
        // Switching the gate off.
        r#"sql_query("ALTER TABLE user_emails DISABLE TRIGGER user_emails_standing_gate")"#,
        r#"sql_query("alter table public.user_emails disable trigger all")"#,
        r#"sql_query("DROP TRIGGER IF EXISTS user_emails_standing_gate ON user_emails")"#,
        r#"sql_query("SET LOCAL ROLE nosdesk_address_gate")"#,
    ];
    for code in caught {
        assert_eq!(standing_writes(code).len(), 1, "should catch: {code}");
    }
    let ignored = [
        "user_emails::table.filter(user_emails::standing.eq(\"held\")).load(conn)",
        "query.filter(user_emails::standing.eq_any(standings))",
        "use crate::schema::user_emails as ue;\nq.filter(ue::standing.eq(\"held\"))",
        "query.order(user_emails::standing.asc())",
        "address_claim_log::table.filter(address_claim_log::outcome.eq(o))",
        "#[derive(Queryable)]\nstruct Row { standing: String }",
        "#[derive(Insertable)]\nstruct Row { email: String }",
        r#"sql_query("UPDATE user_emails SET is_verified = true WHERE standing = 'held'")"#,
        r#"sql_query("SELECT standing FROM user_emails")"#,
        r#"sql_query("INSERT INTO address_claim_log (email_key, outcome) VALUES ($1, $2)")"#,
        r#"sql_query("ALTER TABLE users DISABLE TRIGGER USER")"#,
        r#"sql_query("SET LOCAL ROLE nosdesk_app")"#,
        "// address_claim(user) in a comment",
        "#[cfg(test)]\nmod tests {\n    fn f() { sql_query(\"SELECT address_claim($1, $2, $3)\"); }\n}",
        "#[cfg(test)]\nmod tests {\n    fn f() { sql_query(\"ALTER TABLE user_emails DISABLE TRIGGER USER\"); }\n}",
    ];
    for code in ignored {
        assert!(standing_writes(code).is_empty(), "should ignore: {code}");
    }
}
