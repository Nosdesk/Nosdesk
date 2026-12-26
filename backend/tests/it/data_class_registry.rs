//! CI check: every table and every column says what it holds about people.
//!
//! `data_class_table_entries` gives each table of `public` a class (identity,
//! content, trace or copy), and `data_class_column_entries` names every column
//! that could hold a string, and every uuid column that references no person
//! by foreign key, with its own class. `data_class_tables()`,
//! `data_class_listed_columns()` and `data_class_columns()` read them. A
//! migration that adds a table or such a column without inserting its entry
//! fails here; so does an entry that names a table or column the schema no
//! longer has, which the migration that dropped it should have deleted. The
//! primary keys and CHECK constraints rule out a doubled entry or an unknown
//! class.

#![allow(clippy::expect_used)]

use diesel::prelude::*;
use diesel::sql_types::Text;

use crate::common::TestDb;

#[derive(QueryableByName, Debug)]
struct Named {
    #[diesel(sql_type = Text)]
    name: String,
}

fn names(conn: &mut PgConnection, sql: &str) -> Vec<String> {
    diesel::sql_query(sql)
        .load::<Named>(conn)
        .expect(sql)
        .into_iter()
        .map(|n| n.name)
        .collect()
}

/// The columns that must be listed: anything that could hold a string (so
/// not a number, flag, time or enum), and uuid columns with no foreign key to
/// `users`, which may still name a person.
const MUST_BE_LISTED: &str = "\
    SELECT c.relname::text AS table_name, a.attname::text AS column_name \
    FROM pg_class c \
    JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped \
    JOIN pg_type t ON t.oid = a.atttypid \
    LEFT JOIN pg_type et ON et.oid = t.typelem AND t.typcategory = 'A' \
    WHERE c.relnamespace = 'public'::regnamespace \
      AND c.relkind IN ('r', 'p') AND NOT c.relispartition \
      AND t.typtype <> 'e' AND COALESCE(et.typtype, '') <> 'e' \
      AND a.atttypid NOT IN ('int2'::regtype, 'int4'::regtype, 'int8'::regtype, \
                             'int4[]'::regtype, 'int8[]'::regtype, 'bool'::regtype, \
                             'timestamp'::regtype, 'timestamptz'::regtype, 'date'::regtype, \
                             'time'::regtype, 'interval'::regtype, 'numeric'::regtype, \
                             'float4'::regtype, 'float8'::regtype) \
      AND NOT (a.atttypid IN ('uuid'::regtype, 'uuid[]'::regtype) \
               AND EXISTS (SELECT 1 FROM pg_constraint k \
                           WHERE k.conrelid = c.oid AND k.contype = 'f' \
                             AND k.confrelid = 'public.users'::regclass \
                             AND a.attnum = ANY (k.conkey)))";

#[test]
fn every_table_has_a_data_class() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let unclassified = names(
        &mut conn,
        "SELECT c.relname::text AS name FROM pg_class c \
         WHERE c.relnamespace = 'public'::regnamespace \
           AND c.relkind IN ('r', 'p') AND NOT c.relispartition \
           AND c.relname::text NOT IN (SELECT table_name FROM public.data_class_tables()) \
         ORDER BY 1",
    );
    assert!(
        unclassified.is_empty(),
        "tables without a data class (insert them into data_class_table_entries in the \
         migration that made them): {unclassified:?}"
    );
    let stale = names(
        &mut conn,
        "SELECT table_name AS name FROM public.data_class_tables() \
         WHERE to_regclass('public.' || quote_ident(table_name)) IS NULL ORDER BY 1",
    );
    assert!(
        stale.is_empty(),
        "classified tables that don't exist (delete them from data_class_table_entries \
         in the migration that dropped them): {stale:?}"
    );
}

#[test]
fn every_column_that_could_name_a_person_is_classified() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let unlisted = names(
        &mut conn,
        &format!(
            "SELECT m.table_name || '.' || m.column_name AS name FROM ({MUST_BE_LISTED}) m \
             WHERE NOT EXISTS (SELECT 1 FROM public.data_class_listed_columns() l \
                               WHERE l.table_name = m.table_name \
                                 AND l.column_name = m.column_name) \
             ORDER BY 1"
        ),
    );
    assert!(
        unlisted.is_empty(),
        "columns without a data class (insert them into data_class_column_entries in \
         the migration that made them): {unlisted:?}"
    );
    let stale = names(
        &mut conn,
        &format!(
            "SELECT l.table_name || '.' || l.column_name AS name \
             FROM public.data_class_listed_columns() l \
             WHERE NOT EXISTS (SELECT 1 FROM ({MUST_BE_LISTED}) m \
                               WHERE m.table_name = l.table_name \
                                 AND m.column_name = l.column_name) \
             ORDER BY 1"
        ),
    );
    assert!(
        stale.is_empty(),
        "listed columns that don't exist, or that need no listing (a reference to users \
         is a key already; a number, time or enum takes its table's class); delete them \
         from data_class_column_entries: {stale:?}"
    );
}

/// The entry tables refuse a doubled entry or an unknown class, and the app
/// role can read them but not change them.
#[test]
fn the_registry_refuses_bad_entries() {
    let db = TestDb::new();
    let mut conn = db.conn();
    for sql in [
        "INSERT INTO public.data_class_table_entries VALUES ('users', 'content')",
        "INSERT INTO public.data_class_table_entries VALUES ('no_such_table', 'secret')",
        "INSERT INTO public.data_class_column_entries VALUES ('users', 'name', 'content')",
        "INSERT INTO public.data_class_column_entries VALUES ('users', 'no_such', 'copy')",
        "INSERT INTO public.data_class_column_entries VALUES ('no_such_table', 'x', 'content')",
    ] {
        let refused = conn
            .transaction(|c| diesel::sql_query(sql).execute(c))
            .is_err();
        assert!(refused, "the registry took {sql}");
    }
    let privileges = names(
        &mut conn,
        "SELECT t || ': ' || p AS name \
         FROM unnest(ARRAY['data_class_table_entries', 'data_class_column_entries']) t, \
              unnest(ARRAY['SELECT', 'INSERT', 'UPDATE', 'DELETE']) p \
         WHERE has_table_privilege('nosdesk_app', 'public.' || t, p) \
         ORDER BY 1",
    );
    assert_eq!(
        privileges,
        [
            "data_class_column_entries: SELECT",
            "data_class_table_entries: SELECT"
        ]
    );
}

/// A key is a person's uuid, and every user column the contact guard covers
/// is one.
#[test]
fn keys_are_person_uuids() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let not_uuid = names(
        &mut conn,
        "SELECT d.table_name || '.' || d.column_name AS name \
         FROM public.data_class_columns() d \
         JOIN pg_attribute a \
           ON a.attrelid = ('public.' || quote_ident(d.table_name))::regclass \
          AND a.attname = d.column_name \
         WHERE d.class = 'key' AND a.atttypid NOT IN ('uuid'::regtype, 'uuid[]'::regtype)",
    );
    assert!(not_uuid.is_empty(), "keys that aren't uuids: {not_uuid:?}");
    let unkeyed = names(
        &mut conn,
        "SELECT u.table_name || '.' || u.column_name AS name \
         FROM public.address_user_columns() u \
         WHERE NOT EXISTS (SELECT 1 FROM public.data_class_columns() d \
                           WHERE d.table_name = u.table_name \
                             AND d.column_name = u.column_name AND d.class = 'key')",
    );
    assert!(
        unkeyed.is_empty(),
        "user columns the contact guard covers that the registry doesn't call keys: \
         {unkeyed:?}"
    );
}

/// The person store holds identity, and nothing else is classed as a table of
/// identity without being listed here: a new one is a decision, not a default.
#[test]
fn the_person_store_is_the_identity_tables() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let identity = names(
        &mut conn,
        "SELECT table_name AS name FROM public.data_class_tables() \
         WHERE class = 'identity' ORDER BY 1",
    );
    let expected = [
        "absorb_pending",
        "documentation_starred_pages",
        "documentation_subscriptions",
        "notification_preferences",
        "passkey_credentials",
        "person_addresses",
        "site_contacts",
        "user_addresses",
        "user_auth_identities",
        "user_emails",
        "user_groups",
        "user_phone_numbers",
        "user_preferences",
        "user_profiles",
        "user_recovery_codes",
        "users",
        "workspace_members",
    ];
    assert_eq!(identity, expected);
}

/// The erasure engine deletes a person's identity and trace rows through the
/// subject column the registry names. Every identity or trace table whose
/// rows cascade from `users` (the person's own rows) names one, the column exists and points at `users`,
/// and every identity table with a subject refuses rows for an erased person.
#[test]
fn identity_and_trace_tables_name_their_subject() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let unnamed = names(
        &mut conn,
        "SELECT DISTINCT t.table_name AS name \
         FROM public.data_class_tables() t \
         JOIN pg_constraint k ON k.conrelid = ('public.' || quote_ident(t.table_name))::regclass \
          AND k.contype = 'f' AND k.confrelid = 'public.users'::regclass \
          AND k.confdeltype = 'c' \
         WHERE t.class IN ('identity', 'trace') AND t.table_name <> 'users' \
           AND NOT EXISTS (SELECT 1 FROM public.data_class_subjects() s \
                           WHERE s.table_name = t.table_name) \
         ORDER BY 1",
    );
    assert!(
        unnamed.is_empty(),
        "identity or trace tables with a key to users and no subject column: {unnamed:?}"
    );
    let not_keys = names(
        &mut conn,
        "SELECT s.table_name || '.' || s.column_name AS name \
         FROM public.data_class_subjects() s \
         WHERE NOT EXISTS ( \
           SELECT 1 FROM pg_constraint k \
           JOIN pg_attribute a ON a.attrelid = k.conrelid AND a.attnum = ANY (k.conkey) \
           WHERE k.conrelid = ('public.' || quote_ident(s.table_name))::regclass \
             AND k.contype = 'f' AND k.confrelid = 'public.users'::regclass \
             AND a.attname = s.column_name)",
    );
    assert!(
        not_keys.is_empty(),
        "subject columns with no foreign key to users: {not_keys:?}"
    );
    let unguarded = names(
        &mut conn,
        "SELECT DISTINCT s.table_name AS name \
         FROM public.data_class_subjects() s \
         WHERE s.class = 'identity' \
           AND NOT EXISTS (SELECT 1 FROM pg_trigger g \
                           JOIN pg_proc p ON p.oid = g.tgfoid \
                           WHERE g.tgrelid = ('public.' || quote_ident(s.table_name))::regclass \
                             AND p.proname = 'refuse_erased_person') \
         ORDER BY 1",
    );
    assert!(
        unguarded.is_empty(),
        "identity tables that would take a row for an erased person: {unguarded:?}"
    );
}
