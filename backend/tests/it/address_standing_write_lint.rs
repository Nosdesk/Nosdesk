//! Lint: an address's global standing moves only through
//! `repository/addresses.rs`.
//!
//! `user_emails.standing` rises only in the database function
//! `address_claim`, and a trigger refuses any other write that puts a row into
//! `held` or `proven`, whatever the role. This lint is the second line: in
//! `src/` (the binaries included), outside test code and outside
//! `repository/addresses.rs`, it finds
//!
//! - a call of `address_claim` (or `address_lock`) in SQL;
//! - Diesel's `user_emails::standing.eq(..)` that isn't inside `.filter(..)`
//!   (a `.set(..)` or an insert tuple);
//! - SQL that updates `user_emails` and sets `standing`, or inserts into
//!   `user_emails` naming it.
//!
//! A demotion written anywhere else would pass the trigger, which is why the
//! lint covers every write of the column and not only raises. Out of its
//! reach, as for the other table lints: the restores that copy every table
//! generically, which put rows back as they were saved.

#![allow(clippy::expect_used)]

use regex::Regex;

use crate::lint_source::{mask, rust_sources, test_only_files, test_regions};

/// The one file allowed to claim addresses or write standing.
const OWNER: &str = "repository/addresses.rs";

/// The claims and standing writes in `src`, outside test code, as (line,
/// text).
fn standing_writes(src: &str) -> Vec<(usize, String)> {
    let code = mask(src, true);
    let sql = mask(src, false);
    let skipped = test_regions(&code);
    let claim = Regex::new(r"(?i)\baddress_(?:claim|lock)\s*\(").expect("claim pattern");
    let diesel =
        Regex::new(r"\buser_emails\s*::\s*standing\s*\.\s*eq\s*\(").expect("diesel pattern");
    let filter = Regex::new(r"\.\s*filter\s*\(\s*$").expect("filter pattern");
    let update = Regex::new(
        r#"(?is)\bupdate\s+(?:only\s+)?(?:public\.)?"?user_emails"?(?:\s+(?:as\s+)?\w+)?\s+set\b([^;"]*)"#,
    )
    .expect("update pattern");
    let insert = Regex::new(r#"(?is)\binsert\s+into\s+(?:public\.)?"?user_emails"?\s*\(([^)]*)\)"#)
        .expect("insert pattern");
    let where_clause = Regex::new(r"(?is)\bwhere\b.*").expect("where pattern");
    let sets_standing = Regex::new(r"(?i)\bstanding\s*=").expect("set pattern");
    let names_standing = Regex::new(r"(?i)\bstanding\b").expect("column pattern");
    let sql_writes = update
        .captures_iter(&sql)
        .filter(|c| sets_standing.is_match(&where_clause.replace(&c[1], "")))
        .chain(
            insert
                .captures_iter(&sql)
                .filter(|c| names_standing.is_match(&c[1])),
        )
        .filter_map(|c| c.get(0));
    let mut found: Vec<(usize, String)> = diesel
        .find_iter(&code)
        .filter(|m| !filter.is_match(&code[..m.start()]))
        .chain(claim.find_iter(&sql))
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
        "address_claim is called, or user_emails.standing written, outside {OWNER}; make the \
         account event go through repository::addresses:\n  {}",
        stray.join("\n  ")
    );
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
        r#"diesel::sql_query("UPDATE user_emails SET standing = 'proven' WHERE id = $1")"#,
        r#"sql_query("update public.user_emails ue set is_verified = true, standing = 'held'")"#,
        r#"sql_query("INSERT INTO user_emails (user_uuid, email, standing) VALUES ($1, $2, $3)")"#,
    ];
    for code in caught {
        assert_eq!(standing_writes(code).len(), 1, "should catch: {code}");
    }
    let ignored = [
        "user_emails::table.filter(user_emails::standing.eq(\"held\")).load(conn)",
        "query.filter(user_emails::standing.eq_any(standings))",
        "query.order(user_emails::standing.asc())",
        "address_claim_log::table.filter(address_claim_log::outcome.eq(o))",
        r#"sql_query("UPDATE user_emails SET is_verified = true WHERE standing = 'held'")"#,
        r#"sql_query("SELECT standing FROM user_emails")"#,
        r#"sql_query("INSERT INTO address_claim_log (email_key, outcome) VALUES ($1, $2)")"#,
        "// address_claim(user) in a comment",
        "#[cfg(test)]\nmod tests {\n    fn f() { sql_query(\"SELECT address_claim($1, $2, $3)\"); }\n}",
    ];
    for code in ignored {
        assert!(standing_writes(code).is_empty(), "should ignore: {code}");
    }
}
