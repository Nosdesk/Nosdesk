//! Address ownership slice 1b: contacts and what a workspace knows.
//!
//! A workspace decides from its own records (`addresses::resolve`): a
//! contact it makes for an address is invisible elsewhere, a proof in it
//! raises its trust and nothing global, an account entering it on an address
//! it mapped to a contact takes the address (the interim move), a contact
//! becomes an account in place on an account event, its own addresses are
//! nobody's mail address, and a removed seat stays removed for a vouch.

#![allow(clippy::expect_used)]

use diesel::prelude::*;
use diesel::sql_types::{BigInt, Text};

use backend::repository::addresses::{self, Connect, Ensured, Party, Recorded, Trust};

use crate::common::{self, TestDb};

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn count(conn: &mut PgConnection, sql: &str) -> i64 {
    diesel::sql_query(sql)
        .get_result::<Count>(conn)
        .expect("count")
        .n
}

fn pin(conn: &mut PgConnection, workspace_id: i32) {
    diesel::sql_query("SELECT set_config('app.workspace_id', $1, false)")
        .bind::<Text, _>(workspace_id.to_string())
        .execute(conn)
        .expect("pin");
}

#[test]
fn a_contact_one_workspace_makes_is_nobody_in_another() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let other = common::mint_workspace(&mut conn, "other-1b", "Other");

    let made = addresses::ensure_contact(
        &mut conn,
        1,
        "jo@contacts.test",
        "Jo",
        Recorded::Typed,
        None,
    )
    .expect("ensure");
    let Ensured::Created(jo) = made else {
        panic!("a new contact")
    };
    assert_eq!(jo.home_workspace_id, Some(1));
    assert!(jo.is_contact());
    assert_eq!(
        addresses::mail_address(&mut conn, 1, jo.uuid).expect("mail"),
        Some("jo@contacts.test".to_string())
    );
    // The same address again: the same person, no second contact.
    let again = addresses::ensure_contact(
        &mut conn,
        1,
        "JO@contacts.test",
        "Jo again",
        Recorded::Typed,
        None,
    )
    .expect("ensure again");
    assert!(matches!(again, Ensured::Existing(u) if u.uuid == jo.uuid));

    // Another workspace knows nothing of it, and makes its own contact.
    pin(&mut conn, other);
    assert!(addresses::resolve(&mut conn, other, "jo@contacts.test")
        .expect("resolve")
        .is_none());
    let theirs = addresses::ensure_contact(
        &mut conn,
        other,
        "jo@contacts.test",
        "Jo",
        Recorded::Typed,
        None,
    )
    .expect("ensure elsewhere")
    .person()
    .expect("a person");
    assert_ne!(theirs.uuid, jo.uuid, "two workspaces, two contacts");
    // Nothing global was written for either.
    assert_eq!(
        count(
            &mut conn,
            "SELECT count(*) AS n FROM user_emails WHERE email ILIKE 'jo@contacts.test'"
        ),
        0
    );
    assert!(addresses::resolve_global(&mut conn, "jo@contacts.test")
        .expect("global")
        .is_none());
}

#[test]
fn a_proof_raises_the_workspaces_trust_and_moves_an_accounts_typed_row_to_its_prover() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let jo = addresses::ensure_contact(&mut conn, 1, "jo@proof.test", "Jo", Recorded::Typed, None)
        .expect("ensure")
        .person()
        .expect("jo");
    let proved = addresses::prove_here(&mut conn, 1, "jo@proof.test")
        .expect("prove")
        .expect("someone");
    assert_eq!(proved.uuid, jo.uuid);
    assert_eq!(
        addresses::trust_in(&mut conn, 1, "jo@proof.test").expect("trust"),
        Trust::ProvenHere
    );
    assert!(
        addresses::resolve_global(&mut conn, "jo@proof.test")
            .expect("global")
            .is_none(),
        "a proof in a workspace makes no global holder"
    );

    // An agent's mistyped address for an account: whoever proves the
    // mailbox owns it, so the row moves to a new contact for them.
    let account = common::insert_plain_user(&mut conn, "Account");
    common::seat(&mut conn, 1, account, "member");
    addresses::add_address(
        &mut conn,
        1,
        account,
        "typo@proof.test",
        Recorded::Typed,
        Trust::None,
        None,
        false,
    )
    .expect("typed row");
    let prover = addresses::prove_here(&mut conn, 1, "typo@proof.test")
        .expect("prove")
        .expect("a prover");
    assert_ne!(prover.uuid, account);
    assert!(prover.is_contact());
    match addresses::resolve(&mut conn, 1, "typo@proof.test").expect("resolve") {
        Some(Party::Person { user, .. }) => assert_eq!(user.uuid, prover.uuid),
        other => panic!("the prover holds it: {other:?}"),
    }
}

#[test]
fn an_account_entering_a_workspace_takes_its_address_from_the_contact_there() {
    let db = TestDb::new();
    let mut conn = db.conn();
    // The agent added a colleague as a requester.
    let contact = addresses::ensure_contact(
        &mut conn,
        1,
        "sam@colleague.test",
        "Sam",
        Recorded::Typed,
        None,
    )
    .expect("ensure")
    .person()
    .expect("sam");

    // Sam's own account elsewhere, holding the address.
    let account = common::insert_plain_user(&mut conn, "Sam's account");
    let other = common::mint_workspace(&mut conn, "sam-home", "Sam's home");
    common::seat(&mut conn, other, account, "agent");
    diesel::sql_query(
        "INSERT INTO user_emails (user_uuid, email, is_primary) VALUES ($1, 'sam@colleague.test', true)",
    )
    .bind::<diesel::sql_types::Uuid, _>(account)
    .execute(&mut conn)
    .expect("own address");
    addresses::claim(
        &mut conn,
        account,
        "sam@colleague.test",
        addresses::How::Mailbox,
    )
    .expect("claim");

    // The account enters the workspace: the address moves to it, and the
    // contact's mail reads the account's until slice 2 absorbs it.
    common::seat(&mut conn, 1, account, "member");
    match addresses::resolve(&mut conn, 1, "sam@colleague.test").expect("resolve") {
        Some(Party::Person { user, row }) => {
            assert_eq!(user.uuid, account);
            assert_eq!(row.kind, "own");
        }
        other => panic!("the account holds it: {other:?}"),
    }
    assert_eq!(
        count(
            &mut conn,
            &format!(
                "SELECT count(*) AS n FROM absorb_pending WHERE workspace_id = 1 \
                 AND contact_uuid = '{}' AND account_uuid = '{account}'",
                contact.uuid
            )
        ),
        1
    );
    assert_eq!(
        addresses::mail_address(&mut conn, 1, contact.uuid).expect("mail"),
        Some("sam@colleague.test".to_string()),
        "replies on the contact's tickets still reach the person"
    );
}

#[test]
fn a_contact_becomes_an_account_in_place() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let contact = addresses::ensure_contact(
        &mut conn,
        1,
        "lee@promote.test",
        "Lee",
        Recorded::Typed,
        None,
    )
    .expect("ensure")
    .person()
    .expect("lee");
    let brought = conn
        .transaction::<_, diesel::result::Error, _>(|c| {
            let email = addresses::promote(c, contact.uuid, "credential")?;
            diesel::sql_query(
                "INSERT INTO user_auth_identities (user_uuid, provider_type, external_id, password_hash) \
                 VALUES ($1, 'local', $1::text, 'x')",
            )
            .bind::<diesel::sql_types::Uuid, _>(contact.uuid)
            .execute(c)?;
            addresses::claim(c, contact.uuid, "lee@promote.test", addresses::How::Credential)?;
            Ok(email)
        })
        .expect("promote");
    assert_eq!(brought.as_deref(), Some("lee@promote.test"));
    let user =
        backend::repository::users::get_user_by_uuid(&contact.uuid, &mut conn).expect("user");
    assert!(!user.is_contact(), "the same uuid is the account now");
    assert_eq!(user.home_workspace_id, None);
    assert_eq!(user.claim_reason.as_deref(), Some("credential"));
    // Its address is its own, held, and the workspace's row mirrors it.
    let holder = addresses::resolve_global(&mut conn, "lee@promote.test")
        .expect("global")
        .expect("held");
    assert_eq!(holder.user.uuid, contact.uuid);
    match addresses::resolve(&mut conn, 1, "lee@promote.test").expect("resolve") {
        Some(Party::Person { row, .. }) => assert_eq!(row.kind, "own"),
        other => panic!("{other:?}"),
    }
    // The typed name stays the workspace's persona (D1).
    assert_eq!(
        count(
            &mut conn,
            &format!(
                "SELECT count(*) AS n FROM user_profiles WHERE workspace_id = 1 \
                 AND user_uuid = '{}' AND display_name = 'Lee'",
                contact.uuid
            )
        ),
        1
    );

    // Without a reason, the claim is refused at commit.
    let other =
        addresses::ensure_contact(&mut conn, 1, "no@reason.test", "No", Recorded::Typed, None)
            .expect("ensure")
            .person()
            .expect("no");
    let refused = conn.transaction::<_, diesel::result::Error, _>(|c| {
        addresses::promote(c, other.uuid, "credential").map(|_| ())
    });
    assert!(refused.is_err(), "an account needs a reason");
}

#[test]
fn our_addresses_are_nobodys_and_connecting_one_a_person_holds_asks_first() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let admin = common::insert_plain_user(&mut conn, "Admin");
    common::seat(&mut conn, 1, admin, "admin");
    diesel::sql_query(
        "INSERT INTO user_emails (user_uuid, email, is_primary) VALUES ($1, 'help@ours.test', true)",
    )
    .bind::<diesel::sql_types::Uuid, _>(admin)
    .execute(&mut conn)
    .expect("admin's address");
    addresses::claim(
        &mut conn,
        admin,
        "help@ours.test",
        addresses::How::StaffSeat,
    )
    .expect("held");

    assert_eq!(
        addresses::connect_ours(&mut conn, 1, "help@ours.test", "channel:1", false).expect("ask"),
        Connect::PersonHolds {
            person: admin,
            staff: true
        }
    );
    assert_eq!(
        addresses::connect_ours(&mut conn, 1, "help@ours.test", "channel:1", true).expect("take"),
        Connect::Ours
    );
    assert!(matches!(
        addresses::resolve(&mut conn, 1, "help@ours.test").expect("resolve"),
        Some(Party::Ours(_))
    ));
    // The admin keeps it for sign-in, and has no mail address here by it.
    assert!(addresses::resolve_global(&mut conn, "help@ours.test")
        .expect("global")
        .is_some());
    assert_eq!(
        addresses::mail_address(&mut conn, 1, admin).expect("mail"),
        None
    );
    // Nobody is made for it.
    assert!(matches!(
        addresses::ensure_contact(&mut conn, 1, "help@ours.test", "x", Recorded::Typed, None)
            .expect("ensure"),
        Ensured::Ours
    ));
}

#[test]
fn a_removed_seat_stays_removed_for_a_vouch_and_the_audit_log_says_why() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let jo = addresses::ensure_contact(&mut conn, 1, "jo@sso.test", "Jo", Recorded::Typed, None)
        .expect("ensure")
        .person()
        .expect("jo");
    diesel::sql_query(
        "UPDATE workspace_members SET removed_at = now() WHERE workspace_id = 1 AND user_uuid = $1",
    )
    .bind::<diesel::sql_types::Uuid, _>(jo.uuid)
    .execute(&mut conn)
    .expect("remove");
    let keys = [backend::repository::requester_identities::IdentityKey {
        provider_type: "https://idp.sso.test".into(),
        external_id: "jo".into(),
    }];
    let refused = backend::repository::requester_identities::resolve(
        &mut conn,
        1,
        &["sso.test".to_string()],
        &backend::repository::requester_identities::Assertion {
            keys: &keys,
            email: Some("jo@sso.test"),
            email_verified: Some(true),
            name: Some("Jo"),
            via: "requester_sso",
        },
    )
    .expect("resolve");
    assert_eq!(
        refused,
        Err(backend::repository::requester_identities::Refused::SeatRemoved)
    );
    assert_eq!(
        count(
            &mut conn,
            &format!(
                "SELECT count(*) AS n FROM audit_log WHERE workspace_id = 1 \
                 AND table_name = 'workspace_members' AND pk_text = '{}' \
                 AND after_jsonb->>'sign_in_refused' = 'seat_removed'",
                jo.uuid
            )
        ),
        1
    );
}

#[test]
fn a_workspaces_hard_delete_takes_its_contacts() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let other = common::mint_workspace(&mut conn, "doomed-1b", "Doomed");
    pin(&mut conn, other);
    let contact = addresses::ensure_contact(
        &mut conn,
        other,
        "gone@doomed.test",
        "Gone",
        Recorded::Typed,
        None,
    )
    .expect("ensure")
    .person()
    .expect("contact");
    diesel::sql_query(
        "INSERT INTO tickets (title, workflow_state_id, requester_uuid) \
         SELECT 'Theirs', id, $1 FROM workflow_states WHERE workspace_id = $2 LIMIT 1",
    )
    .bind::<diesel::sql_types::Uuid, _>(contact.uuid)
    .bind::<diesel::sql_types::Integer, _>(other)
    .execute(&mut conn)
    .expect("their ticket");
    pin(&mut conn, 1);
    diesel::sql_query(
        "UPDATE workspaces SET archived_at = now() - interval '90 days' WHERE id = $1",
    )
    .bind::<diesel::sql_types::Integer, _>(other)
    .execute(&mut conn)
    .expect("archive");
    conn.transaction::<_, diesel::result::Error, _>(|c| {
        backend::repository::workspaces::hard_delete_workspace(c, other, chrono::Utc::now())
    })
    .expect("hard delete");
    assert_eq!(
        count(
            &mut conn,
            &format!(
                "SELECT count(*) AS n FROM users WHERE uuid = '{}'",
                contact.uuid
            )
        ),
        0
    );
}

#[actix_web::test]
async fn a_session_bound_to_a_workspace_carries_only_its_portal() {
    common::ensure_test_keyring();
    let db = TestDb::new();
    let mut conn = db.conn();
    let account = common::insert_plain_user(&mut conn, "Bound");
    common::seat(&mut conn, 1, account, "member");
    let user = backend::repository::users::get_user_by_uuid(&account, &mut conn).expect("user");
    let session = backend::repository::active_sessions::create_session(
        &mut conn,
        backend::models::NewActiveSession {
            user_uuid: account,
            device_name: Some("portal".into()),
            ip_address: None,
            user_agent: None,
            location: None,
            expires_at: (chrono::Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        },
        backend::models::ProvenBy::WorkspaceVouch,
        Some(1),
    )
    .expect("session");

    // An agent-surface token on the bound session is refused: it reaches
    // neither the agent app nor the account's own settings.
    let agent = backend::utils::jwt::JwtUtils::create_token(&user, &session.session_id)
        .expect("agent token");
    assert!(
        backend::utils::jwt::JwtUtils::validate_token_with_user_check(&agent, &mut conn)
            .await
            .is_err(),
        "a workspace-bound session carries no agent token"
    );
    // Its portal token works.
    let workspace_uuid = backend::repository::workspaces::uuid_for_id(&mut conn, 1)
        .expect("ws")
        .expect("uuid");
    let portal = backend::utils::jwt::JwtUtils::create_portal_token(
        &user,
        workspace_uuid,
        &session.session_id,
    )
    .expect("portal token");
    assert!(
        backend::utils::jwt::JwtUtils::validate_token_with_user_check(&portal, &mut conn)
            .await
            .is_ok()
    );
}

#[test]
fn a_contact_holds_nothing_global_and_the_refusal_says_so() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let contact = common::insert_contact(&mut conn, 1, "Contact", Some("c@global.test"));

    // A platform role.
    let role =
        diesel::sql_query("UPDATE users SET platform_role = 'platform_admin' WHERE uuid = $1")
            .bind::<diesel::sql_types::Uuid, _>(contact)
            .execute(&mut conn)
            .expect_err("no platform role");
    assert!(addresses::contact_rule(&role), "{role:?}");

    // A passkey.
    let passkey = backend::repository::passkey_credentials::create(
        &mut conn,
        backend::models::NewPasskeyCredential {
            user_uuid: contact,
            credential_id: "contact-key".to_string(),
            name: "Key".to_string(),
            credential: serde_json::json!({}),
            transports: Vec::new(),
            backup_eligible: false,
            backup_state: false,
        },
    )
    .expect_err("no passkey");
    assert!(addresses::contact_rule(&passkey), "{passkey:?}");

    // A global sign-in identity, and a scoped one of another workspace.
    let other = common::mint_workspace(&mut conn, "global-1b", "Other");
    for workspace_id in [None, Some(other)] {
        let identity = backend::repository::user_auth_identities::create_identity(
            backend::models::NewUserAuthIdentity {
                user_uuid: contact,
                provider_type: "https://idp.global.test".to_string(),
                external_id: format!("sub-{workspace_id:?}"),
                email: None,
                metadata: None,
                password_hash: None,
                workspace_id,
            },
            &mut conn,
        )
        .expect_err("no identity outside home");
        assert!(addresses::contact_rule(&identity), "{identity:?}");
    }
    // Its home's own provider may sign it in.
    backend::repository::user_auth_identities::create_identity(
        backend::models::NewUserAuthIdentity {
            user_uuid: contact,
            provider_type: "https://idp.global.test".to_string(),
            external_id: "sub-home".to_string(),
            email: None,
            metadata: None,
            password_hash: None,
            workspace_id: Some(1),
        },
        &mut conn,
    )
    .expect("a home identity");

    // The answer a handler gives is a 400 with the rule's words.
    let resp = backend::errors::db_error(&role);
    assert_eq!(resp.status(), actix_web::http::StatusCode::BAD_REQUEST);
}
