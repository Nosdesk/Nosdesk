//! CI check: every user column of a workspace table keeps a contact home.
//!
//! A contact is seated only in its home workspace, and every row naming it
//! must be a row of that home. `person_addresses` holds it by its own guard
//! (`person_of_workspace`); every other user column of a workspace table (a
//! uuid or uuid[] column with a foreign key to `users`, or a loose one listed
//! in `address_loose_user_columns`) carries the `contact_reference_guard`
//! trigger naming it. A migration that adds such a column runs
//! `address_install_contact_guards()` again, or this fails.

#![allow(clippy::expect_used)]

use diesel::prelude::*;
use diesel::sql_types::{Bool, Text};

use crate::common::TestDb;

#[derive(QueryableByName, Debug)]
struct Column {
    #[diesel(sql_type = Text)]
    table_name: String,
    #[diesel(sql_type = Text)]
    column_name: String,
    #[diesel(sql_type = Bool)]
    guarded: bool,
}

#[test]
fn every_user_column_of_a_workspace_table_keeps_a_contact_home() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let columns: Vec<Column> = diesel::sql_query(
        "SELECT c.table_name, c.column_name, \
                EXISTS (SELECT 1 FROM pg_trigger t \
                        WHERE t.tgrelid = ('public.' || quote_ident(c.table_name))::regclass \
                          AND t.tgname = 'contact_reference_guard' \
                          AND c.column_name = ANY (string_to_array( \
                                encode(t.tgargs, 'escape'), E'\\\\000'))) AS guarded \
         FROM public.address_user_columns() c",
    )
    .load(&mut conn)
    .expect("user columns");
    assert!(
        columns.len() > 50,
        "the catalog finds the workspace tables' user columns ({} found)",
        columns.len()
    );
    let unguarded: Vec<String> = columns
        .iter()
        .filter(|c| !c.guarded)
        .map(|c| format!("{}.{}", c.table_name, c.column_name))
        .collect();
    assert!(
        unguarded.is_empty(),
        "user columns of workspace tables without the contact reference guard (run \
         SELECT public.address_install_contact_guards() in the migration that added them): {unguarded:?}"
    );

    // `person_addresses` keeps its rows to people of its workspace by its
    // own guard (`person_of_workspace`), not a seat row.
    #[derive(QueryableByName)]
    struct Has {
        #[diesel(sql_type = Bool)]
        has: bool,
    }
    let guarded: Has = diesel::sql_query(
        "SELECT EXISTS (SELECT 1 FROM pg_trigger \
                        WHERE tgrelid = 'public.person_addresses'::regclass \
                          AND tgname = 'person_addresses_person_guard') AS has",
    )
    .get_result(&mut conn)
    .expect("guard");
    assert!(guarded.has, "person_addresses is guarded");
}

/// The loose user columns the guard covers are the archive's: one list of
/// user references without a foreign key, so the two can't drift.
#[test]
fn the_loose_user_columns_match_the_archive_registry() {
    let db = TestDb::new();
    let mut conn = db.conn();
    #[derive(QueryableByName)]
    struct Loose {
        #[diesel(sql_type = Text)]
        table_name: String,
        #[diesel(sql_type = Text)]
        column_name: String,
    }
    let sql: Vec<(String, String)> = diesel::sql_query(
        "SELECT table_name, column_name FROM public.address_loose_user_columns()",
    )
    .load::<Loose>(&mut conn)
    .expect("loose columns")
    .into_iter()
    .map(|l| (l.table_name, l.column_name))
    .collect();
    for (table, column) in backend::services::workspace_archive::plan::USER_REFERENCES_WITHOUT_FK {
        assert!(
            sql.iter().any(|(t, c)| t == table && c == column),
            "{table}.{column} names a person without a foreign key; add it to \
             address_loose_user_columns() and reinstall the guards"
        );
    }
}
