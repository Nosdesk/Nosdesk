//! The contacts migration (address ownership slice 1b) on rows the way
//! earlier releases wrote them: who becomes a contact and who an account,
//! where each address moves, what the workspace's own addresses take, and the
//! review log it leaves. Then the rules it installs: the kind, the home, the
//! one party per address per workspace, and the exact `UNIQUE(email)` gone.

#![allow(clippy::expect_used)]

use diesel::connection::SimpleConnection;
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Bool, Integer, Nullable, Text};
use diesel_migrations::MigrationHarness;

use backend::db::MIGRATIONS;

use crate::migration_backfill_existing_workspace::FreshDb;

fn uuid(n: u32) -> String {
    format!("00000000-0000-0000-0000-{n:012}")
}

/// People as slice 1a left them, one per case.
fn seed(conn: &mut PgConnection) {
    let hash = bcrypt::hash("correct horse battery", 4).expect("hash");
    let mut sql = String::from(
        "ALTER TABLE users DISABLE TRIGGER USER;\
         ALTER TABLE workspace_members DISABLE TRIGGER USER;\
         ALTER TABLE user_profiles DISABLE TRIGGER USER;\
         ALTER TABLE channels DISABLE TRIGGER USER;\
         ALTER TABLE user_emails DISABLE TRIGGER USER;\
         INSERT INTO workspaces (id, slug, name) VALUES (2, 'second', 'Second');",
    );
    for (n, name) in [
        (1, "Staff"),
        (2, "Contact"),
        (3, "Legacy two workspaces"),
        (4, "Orphan"),
        (5, "Seatless profile"),
        (6, "Holds the channel address"),
        (7, "Microsoft sign-in requester"),
        (8, "Graph-synced staff"),
    ] {
        sql.push_str(&format!(
            "INSERT INTO users (uuid, name, created_at) VALUES ('{}', '{name}', '2020-01-{n:02}');",
            uuid(n)
        ));
    }
    for (ws, n, role) in [
        (1, 1, "agent"),
        (1, 2, "member"),
        (1, 3, "member"),
        (2, 3, "member"),
        (1, 6, "member"),
        (1, 7, "member"),
        (1, 8, "agent"),
    ] {
        sql.push_str(&format!(
            "INSERT INTO workspace_members (workspace_id, user_uuid, role) VALUES ({ws}, '{}', '{role}');",
            uuid(n)
        ));
    }
    sql.push_str(&format!(
        "INSERT INTO user_profiles (workspace_id, user_uuid, display_name) VALUES (1, '{}', 'Pat');",
        uuid(5)
    ));
    sql.push_str(
        "INSERT INTO channels (provider, name, config, workspace_id) \
         VALUES ('email_imap', 'Help', '{\"username\": \"help@mig1b.test\"}', 1);",
    );
    sql.push_str(&format!(
        "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, password_hash) \
         VALUES ('{}', 'local', 'staff', '{hash}');\
         INSERT INTO user_auth_identities (user_uuid, provider_type, external_id) \
         VALUES ('{}', 'microsoft', 'entra-2');\
         INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, password_hash) \
         VALUES ('{}', 'microsoft', 'ms-login-7', '{hash}');\
         INSERT INTO user_auth_identities (user_uuid, provider_type, external_id) \
         VALUES ('{}', 'microsoft', 'entra-8');",
        uuid(1),
        uuid(2),
        uuid(7),
        uuid(8)
    ));
    for (n, email, primary, verified, standing) in [
        (1, "staff@mig1b.test", true, true, "held"),
        (2, "contact@mig1b.test", true, false, "unverified"),
        (2, "contact.alias@mig1b.test", false, true, "unverified"),
        (3, "legacy@mig1b.test", true, false, "unverified"),
        (4, "orphan@mig1b.test", true, false, "unverified"),
        (5, "pat@mig1b.test", true, false, "unverified"),
        (6, "help@mig1b.test", true, true, "unverified"),
        (7, "mslogin@mig1b.test", true, true, "unverified"),
        (8, "graphstaff@mig1b.test", true, true, "held"),
    ] {
        sql.push_str(&format!(
            "INSERT INTO user_emails (user_uuid, email, is_primary, is_verified, standing) \
             VALUES ('{}', '{email}', {primary}, {verified}, '{standing}');",
            uuid(n)
        ));
    }
    // Sessions from before: the agent app's, a portal sign-in's, the
    // widget's and a ticket link's.
    for (n, sid, device, audience) in [
        (1, "a1", "Laptop", Some("agent")),
        (2, "b2", "Phone", Some("portal")),
        (2, "c3", "Help widget", None),
    ] {
        sql.push_str(&format!(
            "INSERT INTO active_sessions (user_uuid, session_id, device_name, expires_at) \
             VALUES ('{u}', '00000000-0000-0000-0000-0000000000{sid}', '{device}', now() + interval '1 day');",
            u = uuid(n)
        ));
        if let Some(audience) = audience {
            sql.push_str(&format!(
                "INSERT INTO refresh_tokens (token_hash, user_uuid, expires_at, session_id, family_id, audience) \
                 VALUES ('hash-{sid}', '{u}', now() + interval '1 day', \
                         '00000000-0000-0000-0000-0000000000{sid}', gen_random_uuid(), '{audience}');",
                u = uuid(n)
            ));
        }
    }
    sql.push_str(
        "ALTER TABLE users ENABLE TRIGGER USER;\
         ALTER TABLE workspace_members ENABLE TRIGGER USER;\
         ALTER TABLE user_profiles ENABLE TRIGGER USER;\
         ALTER TABLE channels ENABLE TRIGGER USER;\
         ALTER TABLE user_emails ENABLE TRIGGER USER;",
    );
    conn.batch_execute(&sql).expect("seed earlier rows");
}

#[derive(QueryableByName, Debug)]
struct Kind {
    #[diesel(sql_type = Nullable<Integer>)]
    home: Option<i32>,
    #[diesel(sql_type = Nullable<Text>)]
    reason: Option<String>,
}

#[derive(QueryableByName, Debug, PartialEq)]
struct Addr {
    #[diesel(sql_type = Integer)]
    workspace_id: i32,
    #[diesel(sql_type = Nullable<Text>)]
    owner: Option<String>,
    #[diesel(sql_type = Text)]
    email: String,
    #[diesel(sql_type = Text)]
    kind: String,
    #[diesel(sql_type = Text)]
    trust: String,
    #[diesel(sql_type = Bool)]
    mail: bool,
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn migrate_to_contacts(conn: &mut PgConnection) {
    diesel::sql_query(
        "CREATE TABLE IF NOT EXISTS __diesel_schema_migrations (\
         version VARCHAR(50) PRIMARY KEY NOT NULL, \
         run_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)",
    )
    .execute(conn)
    .expect("create migrations table");
    let mut pending = conn
        .pending_migrations(MIGRATIONS)
        .expect("list pending migrations");
    pending.sort_by_key(|m| m.name().to_string());
    let mut seeded = false;
    for m in &pending {
        if m.name().to_string().contains("person_addresses") {
            seed(conn);
            seeded = true;
        }
        conn.run_migration(&**m)
            .unwrap_or_else(|e| panic!("migration {} failed: {e}", m.name()));
    }
    assert!(seeded, "the contacts migration ran");
}

#[test]
fn people_become_contacts_or_accounts_and_addresses_move_to_their_workspaces() {
    let db = FreshDb::new();
    let mut conn = backend::db::establish(&db.url).expect("connect fresh db");
    migrate_to_contacts(&mut conn);

    let kind = |conn: &mut PgConnection, n: u32| -> Kind {
        diesel::sql_query(format!(
            "SELECT home_workspace_id AS home, claim_reason AS reason FROM users WHERE uuid = '{}'",
            uuid(n)
        ))
        .get_result(conn)
        .expect("kind")
    };
    let staff = kind(&mut conn, 1);
    assert_eq!(
        (staff.home, staff.reason.as_deref()),
        (None, Some("credential"))
    );
    let contact = kind(&mut conn, 2);
    assert_eq!(
        (contact.home, contact.reason),
        (Some(1), None),
        "one workspace, no account reason"
    );
    let legacy = kind(&mut conn, 3);
    assert_eq!(
        (legacy.home, legacy.reason.as_deref()),
        (None, Some("legacy-multi-workspace"))
    );
    let orphan = kind(&mut conn, 4);
    assert_eq!(
        (orphan.home, orphan.reason.as_deref()),
        (None, Some("legacy-orphan"))
    );
    let seatless = kind(&mut conn, 5);
    assert_eq!((seatless.home, seatless.reason), (Some(1), None));

    let addrs: Vec<Addr> = diesel::sql_query(
        "SELECT workspace_id, user_uuid::text AS owner, email::text AS email, kind, trust, \
                is_mail_address AS mail \
         FROM person_addresses WHERE email LIKE '%@mig1b.test' \
         ORDER BY workspace_id, email",
    )
    .load(&mut conn)
    .expect("addresses");
    let find = |ws: i32, email: &str| {
        addrs
            .iter()
            .find(|a| a.workspace_id == ws && a.email == email)
            .unwrap_or_else(|| panic!("{email} in workspace {ws}: {addrs:#?}"))
    };
    // The staff account's own held address, mirrored where it is seated.
    let s = find(1, "staff@mig1b.test");
    assert_eq!((s.kind.as_str(), s.mail), ("own", true));
    assert_eq!(
        s.trust, "proven_here",
        "a legacy verified row keeps its trust here"
    );
    // The contact's rows moved home; its verified alias kept its trust there.
    let c = find(1, "contact@mig1b.test");
    assert_eq!(
        (c.kind.as_str(), c.trust.as_str(), c.mail),
        ("typed", "none", true)
    );
    let alias = find(1, "contact.alias@mig1b.test");
    assert_eq!((alias.trust.as_str(), alias.mail), ("proven_here", false));
    // The legacy person's rows in each workspace that names them.
    assert_eq!(
        find(1, "legacy@mig1b.test").owner.as_deref(),
        Some(uuid(3).as_str())
    );
    assert_eq!(
        find(2, "legacy@mig1b.test").owner.as_deref(),
        Some(uuid(3).as_str())
    );
    // The seatless contact's address is the workspace's, with no seat.
    assert!(find(1, "pat@mig1b.test").mail);
    // The channel's mailbox is the workspace's own; the person holding it
    // lost it there.
    let help = find(1, "help@mig1b.test");
    assert_eq!((help.kind.as_str(), help.owner.as_deref()), ("ours", None));
    // The orphan's row stays its own; no workspace knows it.
    assert!(!addrs.iter().any(|a| a.email == "orphan@mig1b.test"));

    let own: Vec<Addr> = diesel::sql_query(
        "SELECT 0 AS workspace_id, user_uuid::text AS owner, email::text AS email, \
                'own' AS kind, standing AS trust, is_primary AS mail \
         FROM user_emails WHERE email LIKE '%@mig1b.test' ORDER BY email",
    )
    .load(&mut conn)
    .expect("own rows");
    let emails: Vec<&str> = own.iter().map(|a| a.email.as_str()).collect();
    assert_eq!(
        emails,
        vec![
            "graphstaff@mig1b.test",
            "legacy@mig1b.test",
            "mslogin@mig1b.test",
            "orphan@mig1b.test",
            "staff@mig1b.test"
        ],
        "contacts hold no own rows; accounts keep theirs"
    );

    let seats: Count = diesel::sql_query(format!(
        "SELECT count(*) AS n FROM workspace_members WHERE user_uuid = '{}'",
        uuid(5)
    ))
    .get_result(&mut conn)
    .expect("seat");
    assert_eq!(
        seats.n, 0,
        "no seat row is made up for a person the workspace names"
    );

    let scoped: Count = diesel::sql_query(format!(
        "SELECT count(*) AS n FROM user_auth_identities \
         WHERE user_uuid = '{}' AND provider_type = 'microsoft' AND workspace_id = 1",
        uuid(2)
    ))
    .get_result(&mut conn)
    .expect("graph identity");
    assert_eq!(scoped.n, 1, "the Graph identity moved to its workspace");

    #[derive(QueryableByName)]
    struct Action {
        #[diesel(sql_type = Text)]
        action: String,
    }
    let actions: Vec<String> = diesel::sql_query(
        "SELECT action FROM address_migration_review WHERE action IN \
         ('orphan', 'legacy_multi_workspace', 'ours_took_address') \
         ORDER BY action",
    )
    .load::<Action>(&mut conn)
    .expect("review")
    .into_iter()
    .map(|a| a.action)
    .collect();
    assert_eq!(
        actions,
        vec!["legacy_multi_workspace", "orphan", "ours_took_address"]
    );
    assert_eq!(
        crate::common::contacts_named_outside_home(&mut conn),
        0,
        "no row names a contact outside its home"
    );

    // The agent app's session is the account's own; a portal session from
    // before can't say how it was proven or where it is bound, so it ended
    // (design 3.6).
    #[derive(QueryableByName, Debug, PartialEq)]
    struct Session {
        #[diesel(sql_type = Text)]
        device: String,
        #[diesel(sql_type = Text)]
        proven_by: String,
    }
    let sessions: Vec<Session> = diesel::sql_query(
        "SELECT device_name AS device, proven_by FROM active_sessions \
         WHERE session_id::text LIKE '00000000-0000-0000-0000-0000000000%' ORDER BY device_name",
    )
    .load(&mut conn)
    .expect("sessions");
    assert_eq!(
        sessions,
        vec![Session {
            device: "Laptop".into(),
            proven_by: "account".into()
        }]
    );
}

#[test]
fn the_kind_rules_hold_after_the_migration() {
    let db = FreshDb::new();
    let mut conn = backend::db::establish(&db.url).expect("connect fresh db");
    migrate_to_contacts(&mut conn);

    // An unpinned insert with no claim makes nobody.
    let unpinned =
        diesel::sql_query("INSERT INTO users (uuid, name) VALUES (gen_random_uuid(), 'x')")
            .execute(&mut conn);
    assert!(unpinned.is_err(), "an unpinned insert with no claim fails");

    // A contact holds no own address.
    let own = diesel::sql_query(format!(
        "INSERT INTO user_emails (user_uuid, email, is_primary) VALUES ('{}', 'x@mig1b.test', false)",
        uuid(2)
    ))
    .execute(&mut conn);
    assert!(own.is_err(), "a contact holds no user_emails row");

    // A contact is seated only at home.
    let elsewhere = diesel::sql_query(format!(
        "INSERT INTO workspace_members (workspace_id, user_uuid, role) VALUES (2, '{}', 'member')",
        uuid(2)
    ))
    .execute(&mut conn);
    assert!(elsewhere.is_err(), "a contact is seated only in its home");

    // An account never becomes a contact.
    let back = diesel::sql_query(format!(
        "UPDATE users SET claimed_at = NULL, claim_reason = NULL, home_workspace_id = 1 WHERE uuid = '{}'",
        uuid(1)
    ))
    .execute(&mut conn);
    assert!(back.is_err(), "an account never becomes a contact");

    // One party per address per workspace, in any case.
    let twin = diesel::sql_query(format!(
        "INSERT INTO person_addresses (workspace_id, holder, user_uuid, email, kind) \
         VALUES (1, 'person', '{}', 'CONTACT@mig1b.test', 'typed')",
        uuid(1)
    ))
    .execute(&mut conn);
    assert!(twin.is_err(), "the workspace already maps the address");

    // The exact UNIQUE(email) is gone: two accounts may each hold the same
    // text unverified.
    diesel::sql_query(format!(
        "INSERT INTO user_emails (user_uuid, email, is_primary) VALUES ('{}', 'shared@mig1b.test', false)",
        uuid(1)
    ))
    .execute(&mut conn)
    .expect("first holder");
    diesel::sql_query(format!(
        "INSERT INTO user_emails (user_uuid, email, is_primary) VALUES ('{}', 'shared@mig1b.test', false)",
        uuid(4)
    ))
    .execute(&mut conn)
    .expect("a second unverified holder of the same text");

    // A reference to a contact stays home.
    let foreign = diesel::sql_query(format!(
        "INSERT INTO user_profiles (workspace_id, user_uuid) VALUES (2, '{}')",
        uuid(2)
    ))
    .execute(&mut conn);
    assert!(
        foreign.is_err(),
        "a contact is named only by its home's rows"
    );
}

/// A Microsoft sign-in identity is a global identity, an account reason; a
/// Graph directory's is scoped to its workspace (design 3.2, 3.3, §5).
#[test]
fn microsoft_sign_in_stays_global_and_signs_in_across_the_migration() {
    use backend::services::oauth_provisioning::{
        find_or_create_projected_user, EmailLink, ProjectedUserInput,
    };
    let db = FreshDb::new();
    let mut conn = backend::db::establish(&db.url).expect("connect fresh db");
    migrate_to_contacts(&mut conn);

    #[derive(QueryableByName, Debug, PartialEq)]
    struct Identity {
        #[diesel(sql_type = Text)]
        external_id: String,
        #[diesel(sql_type = Nullable<Integer>)]
        workspace_id: Option<i32>,
    }
    let identities: Vec<Identity> = diesel::sql_query(
        "SELECT external_id, workspace_id FROM user_auth_identities \
         WHERE provider_type = 'microsoft' ORDER BY external_id",
    )
    .load(&mut conn)
    .expect("identities");
    let place = |id: &str| {
        identities
            .iter()
            .find(|i| i.external_id == id)
            .unwrap_or_else(|| panic!("{id}: {identities:?}"))
            .workspace_id
    };
    assert_eq!(place("entra-2"), Some(1), "a directory's row moves home");
    assert_eq!(place("ms-login-7"), None, "a sign-in identity stays global");
    assert_eq!(
        place("entra-8"),
        None,
        "staff keep theirs global, where their sign-in and step-up read it"
    );
    let reason = |conn: &mut PgConnection, n: u32| -> Option<String> {
        #[derive(QueryableByName)]
        struct R {
            #[diesel(sql_type = Nullable<Text>)]
            reason: Option<String>,
        }
        diesel::sql_query(format!(
            "SELECT claim_reason AS reason FROM users WHERE uuid = '{}'",
            uuid(n)
        ))
        .get_result::<R>(conn)
        .expect("reason")
        .reason
    };
    assert_eq!(reason(&mut conn, 7).as_deref(), Some("global_identity"));
    assert!(reason(&mut conn, 8).is_some(), "staff are accounts");

    // Self-hosted Microsoft sign-in (`auth_providers::find_or_create_oauth_user`).
    let pool = backend::db::build_runtime_pool(db.url.clone(), 2, 0, 10).expect("pool");
    let sign_in = |_: &mut PgConnection, sub: &str, email: &str| {
        let mut pooled = pool.get().expect("pooled conn");
        let conn = &mut pooled;
        let input = ProjectedUserInput {
            iss: "microsoft".to_string(),
            sub: sub.to_string(),
            identity_workspace_id: None,
            email: email.to_string(),
            email_verified: true,
            name: Some("Signed In".to_string()),
            real_name: None,
            username: None,
            avatar_url: None,
            verified_email_set: None,
            role: "member".to_string(),
            workspace_id: 1,
            password_hash: Some("random-hash".to_string()),
            metadata: None,
            global_link: EmailLink::Deployment,
        };
        let actor = backend::sync::actor::ActorContext::system("oauth_callback").with_workspace(1);
        backend::sync::session::with_actor_context_str(conn, &actor, |c| {
            find_or_create_projected_user(c, input).map(|o| o.into_user().uuid.to_string())
        })
    };
    // The requester who signed in with Microsoft before the migration.
    assert_eq!(
        sign_in(&mut conn, "ms-login-7", "mslogin@mig1b.test").as_deref(),
        Ok(uuid(7).as_str())
    );
    // A first Microsoft sign-in by someone new, not staff: an account by
    // its global identity, committed.
    let fresh = sign_in(&mut conn, "ms-new", "newcomer@mig1b.test").expect("first sign-in");
    #[derive(QueryableByName)]
    struct Kind {
        #[diesel(sql_type = Nullable<Text>)]
        reason: Option<String>,
        #[diesel(sql_type = Nullable<Integer>)]
        home: Option<i32>,
    }
    let kind: Kind = diesel::sql_query(format!(
        "SELECT claim_reason AS reason, home_workspace_id AS home FROM users WHERE uuid = '{fresh}'"
    ))
    .get_result(&mut conn)
    .expect("kind");
    assert_eq!(
        (kind.reason.as_deref(), kind.home),
        (Some("global_identity"), None)
    );
    // The Graph-synced contact signs in with Microsoft: the workspace's
    // contact becomes the account in place (design 3.4), not a second person.
    assert_eq!(
        sign_in(&mut conn, "entra-2", "contact@mig1b.test").as_deref(),
        Ok(uuid(2).as_str())
    );
    assert_eq!(reason(&mut conn, 2).as_deref(), Some("global_identity"));
}
