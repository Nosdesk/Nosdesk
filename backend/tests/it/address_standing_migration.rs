//! The address standing migration on rows the way earlier releases wrote
//! them: who becomes a trusted holder, the conflicts it settles, and the
//! review log it leaves.
//!
//! Runs the migration set against a database seeded just before the standing
//! migration. Only accounts (a password, a passkey, a global identity other
//! than a Graph-written `microsoft` one, a platform role, a staff seat
//! current or removed) can hold an address; same-account case variants fold
//! into one row; between two trusted holders the one with a credential wins;
//! a deleted holder is demoted. Every demotion and fold is in
//! `address_migration_review`, and the people with passwords still sign in.

#![allow(clippy::expect_used)]

use diesel::connection::SimpleConnection;
use diesel::prelude::*;
use diesel::sql_types::{Jsonb, Nullable, Text};
use diesel_migrations::MigrationHarness;

use backend::db::MIGRATIONS;

use crate::migration_backfill_existing_workspace::FreshDb;

const PASSWORD: &str = "correct horse battery";

fn uuid(n: u32) -> String {
    format!("00000000-0000-0000-0000-{n:012}")
}

/// Accounts, contacts and conflicts as earlier releases left them.
fn seed(conn: &mut PgConnection) {
    let hash = bcrypt::hash(PASSWORD, 4).expect("hash");
    let users = [
        (1, "Staff with a password", None),
        (2, "Requester", None),
        (3, "Passkey with case variants", None),
        (4, "Requester with a password", None),
        (5, "Admin sharing an address", None),
        (6, "Deleted staff", Some("2026-01-01")),
        (7, "Entra staff", None),
        (8, "Entra staff with a password", None),
        (9, "Control plane staff", None),
        (10, "LDAP staff", None),
        (11, "Removed agent", None),
        (12, "LDAP staff, unverified primary", None),
        (13, "Older proof", None),
        (14, "Newer proof", None),
        (15, "Older account", None),
        (16, "Newer account", None),
        (17, "Lower row", None),
        (18, "Higher row", None),
        (19, "Variants without a primary", None),
        (20, "Deleted with variants", Some("2026-01-01")),
    ];
    let mut sql = String::from(
        "ALTER TABLE users DISABLE TRIGGER USER;\
         ALTER TABLE workspace_members DISABLE TRIGGER USER;",
    );
    for (n, name, deleted) in users {
        sql.push_str(&format!(
            "INSERT INTO users (uuid, name, created_at, deleted_at) \
             VALUES ('{}', '{name}', '2020-01-{n:02}', {});",
            uuid(n),
            deleted.map_or("NULL".to_string(), |d| format!("'{d}'")),
        ));
    }
    for (n, role, removed) in [
        (1, "agent", false),
        (2, "member", false),
        (3, "member", false),
        (4, "member", false),
        (5, "admin", false),
        (6, "agent", false),
        (7, "agent", false),
        (8, "agent", false),
        (9, "owner", false),
        (10, "agent", false),
        (11, "agent", true),
        (12, "agent", false),
        (13, "admin", false),
        (14, "admin", false),
        (15, "admin", false),
        (16, "admin", false),
        (17, "admin", false),
        (18, "admin", false),
        (19, "admin", false),
        (20, "agent", false),
    ] {
        sql.push_str(&format!(
            "INSERT INTO workspace_members (workspace_id, user_uuid, role, removed_at) \
             VALUES (1, '{}', '{role}', {});",
            uuid(n),
            if removed { "now()" } else { "NULL" },
        ));
    }
    // The two whose tie only the row id settles were created together.
    sql.push_str(&format!(
        "UPDATE users SET created_at = '2020-01-17' WHERE uuid = '{}';",
        uuid(18)
    ));
    sql.push_str(
        "ALTER TABLE users ENABLE TRIGGER USER;\
         ALTER TABLE workspace_members ENABLE TRIGGER USER;",
    );
    for (n, provider, external, password, workspace) in [
        (1, "local", "u1", true, "NULL"),
        (4, "local", "u4", true, "NULL"),
        (8, "local", "u8", true, "NULL"),
        (8, "microsoft", "ms8", false, "NULL"),
        (7, "microsoft", "ms7", false, "NULL"),
        (9, "https://id.example", "sub9", false, "NULL"),
        (10, "ldap", "ldap10", false, "1"),
        (12, "ldap", "ldap12", false, "1"),
    ] {
        sql.push_str(&format!(
            "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, \
             password_hash, workspace_id) VALUES ('{}', '{provider}', '{external}', {}, {workspace});",
            uuid(n),
            if password { format!("'{hash}'") } else { "NULL".to_string() },
        ));
    }
    sql.push_str(&format!(
        "INSERT INTO passkey_credentials (user_uuid, credential_id, name, credential) \
         VALUES ('{}', 'cred3', 'key', '{{}}');",
        uuid(3)
    ));
    for (n, email, primary, verified, source, proven) in [
        (1, "alice@mig.test", true, true, "NULL", "NULL"),
        // A requester holding a case variant of a staff address: no account,
        // so unverified, and no conflict.
        (
            2,
            "Alice@mig.test",
            true,
            false,
            "'guest_submission'",
            "NULL",
        ),
        // Case variants on one account fold into the primary, which takes the
        // variant's proof.
        (3, "bob@mig.test", true, false, "NULL", "NULL"),
        (3, "BOB@mig.test", false, true, "'portal'", "'2026-02-01'"),
        (4, "carol@mig.test", true, false, "NULL", "NULL"),
        // An admin's verified secondary another account holds as its primary:
        // the one with a password keeps it.
        (5, "five@mig.test", true, true, "NULL", "NULL"),
        (5, "CAROL@mig.test", false, true, "NULL", "NULL"),
        (6, "dave@mig.test", true, true, "NULL", "NULL"),
        // Entra wrote it: a vouch, not standing.
        (7, "erin@mig.test", true, true, "'microsoft'", "NULL"),
        // Unless it is the sign-in of an account with a password.
        (8, "frank@mig.test", true, true, "'microsoft'", "NULL"),
        // The issuer the account signs in with globally: the control plane's.
        (
            9,
            "gina@mig.test",
            true,
            true,
            "'https://id.example'",
            "NULL",
        ),
        (
            9,
            "gina.alt@mig.test",
            false,
            true,
            "'control-plane'",
            "NULL",
        ),
        // Only a workspace-scoped sign-in: the primary is the sign-in
        // identifier, verified or not; the scoped provider's vouch for any
        // other row is no global trust.
        (10, "hal@mig.test", true, true, "'ldap'", "NULL"),
        (10, "hal.alias@mig.test", false, true, "'ldap'", "NULL"),
        (12, "june@mig.test", true, false, "'ldap'", "NULL"),
        (11, "ivy@mig.test", true, false, "NULL", "NULL"),
        (11, "ivy.unverified@mig.test", false, false, "NULL", "NULL"),
        // Past "has a credential", each tiebreaker in turn. Every one of
        // these accounts has a primary of its own, and holds the contested
        // address as a verified secondary: the newest proof wins,
        (13, "older.proof@mig.test", true, false, "NULL", "NULL"),
        (
            13,
            "tie.proof@mig.test",
            false,
            true,
            "NULL",
            "'2026-03-01'",
        ),
        (14, "newer.proof@mig.test", true, false, "NULL", "NULL"),
        (
            14,
            "TIE.PROOF@mig.test",
            false,
            true,
            "NULL",
            "'2026-04-01'",
        ),
        // then the oldest account,
        (15, "older.account@mig.test", true, false, "NULL", "NULL"),
        (15, "tie.age@mig.test", false, true, "NULL", "NULL"),
        (16, "newer.account@mig.test", true, false, "NULL", "NULL"),
        (16, "TIE.AGE@mig.test", false, true, "NULL", "NULL"),
        // then the lowest row id.
        (17, "lower.row@mig.test", true, false, "NULL", "NULL"),
        (17, "tie.id@mig.test", false, true, "NULL", "NULL"),
        (18, "higher.row@mig.test", true, false, "NULL", "NULL"),
        (18, "TIE.ID@mig.test", false, true, "NULL", "NULL"),
        // Case variants with no primary among them fold into the most
        // trusted.
        (19, "own.primary@mig.test", true, false, "NULL", "NULL"),
        (19, "NOP@mig.test", false, false, "NULL", "NULL"),
        (19, "nop@mig.test", false, true, "NULL", "'2026-01-01'"),
        // A deleted account's variants: demoted, then folded.
        (20, "del@mig.test", true, true, "NULL", "NULL"),
        (20, "DEL@mig.test", false, false, "NULL", "NULL"),
    ] {
        sql.push_str(&format!(
            "INSERT INTO user_emails (user_uuid, email, is_primary, is_verified, source, proven_at) \
             VALUES ('{}', '{email}', {primary}, {verified}, {source}, {proven});",
            uuid(n)
        ));
    }
    conn.batch_execute(&sql).expect("seed earlier rows");
}

#[derive(QueryableByName, Debug, PartialEq)]
struct Row {
    #[diesel(sql_type = Text)]
    email: String,
    #[diesel(sql_type = Text)]
    standing: String,
}

#[derive(QueryableByName, Debug)]
struct Review {
    #[diesel(sql_type = Text)]
    action: String,
    #[diesel(sql_type = Text)]
    email: String,
    #[diesel(sql_type = Text)]
    standing_before: String,
    #[diesel(sql_type = Nullable<Text>)]
    standing_after: Option<String>,
    #[diesel(sql_type = Nullable<Text>)]
    kept: Option<String>,
    #[diesel(sql_type = Jsonb)]
    row_data: serde_json::Value,
}

#[test]
fn standing_is_backfilled_conflicts_settled_and_every_change_logged() {
    let db = FreshDb::new();
    let mut conn = backend::db::establish(&db.url).expect("connect fresh db");
    diesel::sql_query(
        "CREATE TABLE IF NOT EXISTS __diesel_schema_migrations (\
         version VARCHAR(50) PRIMARY KEY NOT NULL, \
         run_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)",
    )
    .execute(&mut conn)
    .expect("create migrations table");
    let mut pending = conn
        .pending_migrations(MIGRATIONS)
        .expect("list pending migrations");
    pending.sort_by_key(|m| m.name().to_string());
    let mut seeded = false;
    for m in &pending {
        // The contacts migration (slice 1b) moves contacts' rows; this test is
        // about standing as slice 1a left it.
        if m.name().to_string().contains("person_addresses") {
            break;
        }
        if m.name().to_string().contains("address_standing") {
            seed(&mut conn);
            seeded = true;
        }
        conn.run_migration(&**m)
            .unwrap_or_else(|e| panic!("migration {} failed: {e}", m.name()));
    }
    assert!(seeded, "the address standing migration ran");

    let rows: Vec<Row> = diesel::sql_query(
        "SELECT email::text AS email, standing FROM user_emails \
         WHERE email LIKE '%@mig.test' OR email LIKE '%@MIG.test' ORDER BY email",
    )
    .load(&mut conn)
    .expect("rows");
    let standing = |email: &str| {
        rows.iter()
            .find(|r| r.email == email)
            .map(|r| r.standing.as_str())
            .unwrap_or_else(|| panic!("{email} is gone"))
    };
    assert_eq!(standing("alice@mig.test"), "held", "staff with a password");
    assert_eq!(
        standing("Alice@mig.test"),
        "unverified",
        "a requester holds nothing"
    );
    assert_eq!(
        standing("bob@mig.test"),
        "proven",
        "the fold kept the variant's proof"
    );
    assert!(
        !rows.iter().any(|r| r.email == "BOB@mig.test"),
        "the case variant folded into its twin"
    );
    assert_eq!(
        standing("carol@mig.test"),
        "held",
        "the account with a password wins"
    );
    assert_eq!(
        standing("CAROL@mig.test"),
        "unverified",
        "the loser is demoted"
    );
    assert_eq!(standing("five@mig.test"), "held");
    assert_eq!(
        standing("dave@mig.test"),
        "unverified",
        "a deleted holder is demoted"
    );
    assert_eq!(standing("erin@mig.test"), "unverified", "Entra's vouch");
    assert_eq!(
        standing("frank@mig.test"),
        "held",
        "a password's sign-in identifier"
    );
    assert_eq!(
        standing("gina@mig.test"),
        "proven",
        "the control plane's issuer"
    );
    assert_eq!(
        standing("gina.alt@mig.test"),
        "proven",
        "a control-plane address"
    );
    assert_eq!(
        standing("hal@mig.test"),
        "held",
        "a scoped-only account's verified primary"
    );
    assert_eq!(
        standing("june@mig.test"),
        "held",
        "a scoped-only account's unverified primary"
    );
    assert_eq!(
        standing("hal.alias@mig.test"),
        "unverified",
        "a scoped-only account's other rows"
    );
    assert_eq!(
        standing("ivy@mig.test"),
        "held",
        "a removed staff seat is an account"
    );
    assert_eq!(standing("ivy.unverified@mig.test"), "unverified");

    let reviews: Vec<Review> = diesel::sql_query(
        "SELECT action, email, standing_before, standing_after, kept_user_uuid::text AS kept, \
         row_data FROM address_migration_review ORDER BY id",
    )
    .load(&mut conn)
    .expect("review");
    assert_eq!(reviews.len(), 9, "{reviews:?}");
    let review = |action: &str, email: &str| {
        reviews
            .iter()
            .find(|r| r.action == action && r.email == email)
            .unwrap_or_else(|| panic!("no {action} review of {email}: {reviews:?}"))
    };
    let deleted = review("demoted_deleted", "dave@mig.test");
    assert_eq!(deleted.standing_before, "held");
    assert_eq!(deleted.standing_after.as_deref(), Some("unverified"));
    let folded = review("collapsed", "BOB@mig.test");
    assert_eq!(folded.standing_after, None);
    assert_eq!(folded.kept.as_deref(), Some(uuid(3).as_str()));
    assert_eq!(
        folded.row_data["email"], "BOB@mig.test",
        "the removed row is copied whole"
    );
    assert_eq!(folded.row_data["source"], "portal");
    assert!(folded.row_data["proven_at"].is_string());
    let lost = review("demoted_conflict", "CAROL@mig.test");
    assert_eq!(lost.kept.as_deref(), Some(uuid(4).as_str()));

    // The tiebreakers past the credential.
    let newest_proof = review("demoted_conflict", "tie.proof@mig.test");
    assert_eq!(newest_proof.kept.as_deref(), Some(uuid(14).as_str()));
    let oldest_account = review("demoted_conflict", "TIE.AGE@mig.test");
    assert_eq!(oldest_account.kept.as_deref(), Some(uuid(15).as_str()));
    let lowest_row = review("demoted_conflict", "TIE.ID@mig.test");
    assert_eq!(lowest_row.kept.as_deref(), Some(uuid(17).as_str()));
    assert_eq!(standing("TIE.PROOF@mig.test"), "proven");
    assert_eq!(standing("tie.proof@mig.test"), "unverified");
    assert_eq!(standing("tie.age@mig.test"), "held");
    assert_eq!(standing("tie.id@mig.test"), "held");

    // Variants with no primary: the proven one is kept, the other folded.
    let no_primary = review("collapsed", "NOP@mig.test");
    assert_eq!(no_primary.kept.as_deref(), Some(uuid(19).as_str()));
    assert_eq!(standing("nop@mig.test"), "proven");
    assert!(!rows.iter().any(|r| r.email == "NOP@mig.test"));

    // A deleted account's variants: its primary demoted, the variant folded.
    review("demoted_deleted", "del@mig.test");
    review("collapsed", "DEL@mig.test");
    assert_eq!(standing("del@mig.test"), "unverified");

    // The people with passwords still sign in, in any case, once the rest of
    // the migrations (the contacts migration among them) have run, as the
    // sign-in code reads the schema they leave.
    conn.run_pending_migrations(MIGRATIONS)
        .unwrap_or_else(|e| panic!("the remaining migrations: {e}"));
    let pool = r2d2::Pool::builder()
        .max_size(1)
        .build(backend::db::ResettingManager::new(&db.url))
        .expect("pool");
    let mut pooled = pool.get().expect("conn");
    for (email, n) in [
        ("ALICE@mig.test", 1),
        ("carol@mig.test", 4),
        ("frank@mig.test", 8),
    ] {
        let user = backend::utils::login_timing::verify_credentials(&mut pooled, email, PASSWORD)
            .unwrap_or_else(|| panic!("{email} signs in"));
        assert_eq!(user.uuid.to_string(), uuid(n));
    }
}
