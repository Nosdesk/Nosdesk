//! An address's global standing, and the gate that alone raises it.
//!
//! `user_emails.standing` is `unverified`, `held` or `proven`; one account at
//! most holds an address as held or proven, in any case. Only an account event
//! raises it, through `repository::addresses` and the database function
//! `address_claim`; a trigger refuses every other raise, whatever role the
//! connection runs as. Vouches (a workspace's SSO, a directory) and portal
//! proofs keep writing `is_verified` and `proven_at` and leave standing alone.

#![allow(clippy::expect_used)]

use diesel::prelude::*;
use diesel::sql_types::{BigInt, Text};
use uuid::Uuid;

use backend::models::{NewUserAuthIdentity, NewUserEmail};
use backend::repository::addresses::{self, Claim, How, Refusal};
use backend::repository::{user_auth_identities, user_emails};
use backend::services::oauth_provisioning::{
    find_or_create_projected_user, EmailLink, ProjectedUserInput,
};

use crate::common::{insert_plain_user, seat, TestDb};

const PASSWORD: &str = "correct horse battery";

fn person(conn: &mut PgConnection, name: &str, role: &str) -> Uuid {
    let uuid = insert_plain_user(conn, name);
    seat(conn, 1, uuid, role);
    uuid
}

fn address(conn: &mut backend::db::DbConnection, user: Uuid, email: &str, primary: bool) {
    user_emails::add_email(
        conn,
        &NewUserEmail {
            user_uuid: user,
            email: email.to_string(),
            email_type: "personal".to_string(),
            is_primary: primary,
            is_verified: false,
            source: Some("manual".to_string()),
        },
    )
    .expect("add address");
}

fn set_password(conn: &mut backend::db::DbConnection, user: Uuid, email: &str) {
    let hash = bcrypt::hash(PASSWORD, 4).expect("hash");
    user_auth_identities::create_local_identity(
        NewUserAuthIdentity {
            user_uuid: user,
            provider_type: "local".to_string(),
            external_id: email.to_string(),
            email: Some(email.to_string()),
            metadata: None,
            password_hash: Some(hash),
            workspace_id: None,
        },
        conn,
    )
    .expect("set password");
}

#[derive(QueryableByName)]
struct Standing {
    #[diesel(sql_type = Text)]
    standing: String,
}

/// The standing of the row with exactly this text.
fn standing(conn: &mut PgConnection, email: &str) -> String {
    diesel::sql_query("SELECT standing FROM user_emails WHERE email = $1")
        .bind::<Text, _>(email)
        .get_result::<Standing>(conn)
        .expect("read standing")
        .standing
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn logged(conn: &mut PgConnection, outcome: &str, holder: Uuid) -> i64 {
    diesel::sql_query(
        "SELECT count(*) AS n FROM address_claim_log WHERE outcome = $1 AND holder_uuid = $2",
    )
    .bind::<Text, _>(outcome)
    .bind::<diesel::sql_types::Uuid, _>(holder)
    .get_result::<Count>(conn)
    .expect("read claim log")
    .n
}

#[test]
fn two_accounts_never_both_hold_an_address_in_any_case() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let first = person(&mut conn, "First", "agent");
    let second = person(&mut conn, "Second", "agent");
    address(&mut conn, first, "pat@standing.test", true);
    address(&mut conn, second, "PAT@Standing.test", true);

    let take = addresses::claim(&mut conn, first, "pat@standing.test", How::Credential);
    assert_eq!(take.expect("claim"), Claim::Claimed);
    assert_eq!(standing(&mut conn, "pat@standing.test"), "held");

    for how in [How::Credential, How::StaffSeat] {
        let claim = addresses::claim(&mut conn, second, "PAT@Standing.test", how).expect("claim");
        assert_eq!(
            claim,
            Claim::InUse,
            "{how:?} on an address another account holds"
        );
    }
    for how in [How::Mailbox, How::Oidc] {
        let claim = addresses::claim(&mut conn, second, "PAT@Standing.test", how).expect("claim");
        assert_eq!(
            claim,
            Claim::NotVerified,
            "{how:?} on an address another account holds"
        );
    }
    assert_eq!(standing(&mut conn, "PAT@Standing.test"), "unverified");
    assert_eq!(logged(&mut conn, "in_use", first), 2);
    assert_eq!(logged(&mut conn, "not_verified", first), 2);

    // Past the trigger (a restore's replica mode), the index still refuses a
    // second trusted holder in another case.
    diesel::sql_query("SET session_replication_role = replica")
        .execute(&mut conn)
        .expect("replica");
    let second_trusted = diesel::sql_query(
        "UPDATE user_emails SET standing = 'held' WHERE email = 'PAT@Standing.test'",
    )
    .execute(&mut conn);
    diesel::sql_query("SET session_replication_role = origin")
        .execute(&mut conn)
        .expect("origin");
    let err = second_trusted.expect_err("the partial unique refuses a second holder");
    assert!(
        format!("{err}").contains("user_emails_trusted_email_key"),
        "refused by the case-insensitive index: {err}"
    );
}

/// Run `sql` on `conn` and return its error text, failing if it succeeds.
fn refused(conn: &mut PgConnection, sql: &str) -> String {
    let err = diesel::sql_query(sql)
        .execute(conn)
        .expect_err("the gate refuses it");
    format!("{err}")
}

#[test]
fn the_gate_refuses_a_raise_from_every_role_but_address_claim() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let user = person(&mut conn, "Gated", "agent");
    address(&mut conn, user, "gate@standing.test", true);
    let raise = "UPDATE user_emails SET standing = 'held' WHERE email = 'gate@standing.test'";
    let insert = format!(
        "INSERT INTO user_emails (user_uuid, email, standing) \
         VALUES ('{user}', 'gate.two@standing.test', 'proven')"
    );

    // The test connection is the superuser, the self-hosted default.
    let superuser: bool = diesel::select(diesel::dsl::sql::<diesel::sql_types::Bool>(
        "(SELECT rolsuper FROM pg_roles WHERE rolname = current_user)",
    ))
    .get_result(&mut conn)
    .expect("rolsuper");
    assert!(superuser, "the default test connection is a superuser");
    for sql in [raise, insert.as_str()] {
        assert!(
            refused(&mut conn, sql).contains("address_claim"),
            "superuser: {sql}"
        );
    }

    // The runtime role, and the owner role the app switches to.
    let runtime = db.runtime_pool(1);
    let mut app = runtime.get().expect("runtime conn");
    for sql in [raise, insert.as_str()] {
        assert!(
            refused(&mut app, sql).contains("address_claim"),
            "nosdesk_app: {sql}"
        );
    }
    diesel::sql_query("SET ROLE nosdesk_admin")
        .execute(&mut app)
        .expect("switch to nosdesk_admin");
    for sql in [raise, insert.as_str()] {
        assert!(
            refused(&mut app, sql).contains("address_claim"),
            "nosdesk_admin: {sql}"
        );
    }
    diesel::sql_query("RESET ROLE")
        .execute(&mut app)
        .expect("reset");

    // Neither the runtime role nor the owner role it switches to can become
    // the gate role. (Read from the catalog: this pool's session user is the
    // test superuser, which may SET ROLE to anything.)
    #[derive(QueryableByName)]
    struct Member {
        #[diesel(sql_type = diesel::sql_types::Bool)]
        member: bool,
    }
    for role in ["nosdesk_app", "nosdesk_admin"] {
        let member =
            diesel::sql_query("SELECT pg_has_role($1, 'nosdesk_address_gate', 'MEMBER') AS member")
                .bind::<Text, _>(role)
                .get_result::<Member>(&mut conn)
                .expect("role membership")
                .member;
        assert!(!member, "{role} must not be able to act as the gate role");
    }

    // Through address_claim, as the runtime role, it rises.
    assert_eq!(
        addresses::claim(&mut app, user, "gate@standing.test", How::StaffSeat).expect("claim"),
        Claim::Claimed
    );
    assert_eq!(standing(&mut conn, "gate@standing.test"), "held");

    // A held row can't change address or account behind the gate, but its
    // other fields can change, and it can be demoted.
    assert!(refused(
        &mut app,
        "UPDATE user_emails SET email = 'moved@standing.test' WHERE email = 'gate@standing.test'"
    )
    .contains("address_claim"));
    assert!(refused(
        &mut app,
        "UPDATE user_emails SET standing = 'proven' WHERE email = 'gate@standing.test'"
    )
    .contains("address_claim"));
    diesel::sql_query(
        "UPDATE user_emails SET is_verified = true WHERE email = 'gate@standing.test'",
    )
    .execute(&mut app)
    .expect("other fields of a held row change");
    diesel::sql_query(
        "UPDATE user_emails SET standing = 'unverified' WHERE email = 'gate@standing.test'",
    )
    .execute(&mut app)
    .expect("a demotion passes the gate");
    assert_eq!(standing(&mut conn, "gate@standing.test"), "unverified");
}

#[test]
fn vouch_writers_and_the_portal_proof_leave_standing_alone() {
    let db = TestDb::new();
    let mut conn = db.conn();

    // A portal proof and a workspace's vouch on an account's address.
    let staff = person(&mut conn, "Vouched staff", "agent");
    address(&mut conn, staff, "vouched@standing.test", true);
    user_emails::mark_primary_verified(&mut conn, &staff).expect("vouch");
    user_emails::mark_primary_proven(&mut conn, &staff).expect("portal proof");
    user_emails::mark_address_proven(&mut conn, &staff, "vouched@standing.test")
        .expect("portal proof of the address");
    // Graph sync writes the workspace's records, never an account's own
    // addresses (design 3.3).
    addresses::sync_directory_addresses(
        &mut conn,
        1,
        staff,
        &[
            ("vouched@standing.test".to_string(), true),
            ("graph.alias@standing.test".to_string(), true),
        ],
        "microsoft",
    )
    .expect("graph addresses");
    let rows = user_emails::get_user_emails_by_uuid(&mut conn, &staff).expect("rows");
    assert_eq!(
        rows.len(),
        1,
        "the directory added nothing of the account's own"
    );
    for row in &rows {
        assert!(row.is_verified, "{}: the vouch is kept", row.email);
        assert_eq!(
            row.standing, "unverified",
            "{}: standing untouched",
            row.email
        );
    }
    assert!(
        rows.iter().any(|r| r.proven_at.is_some()),
        "the portal proof is kept"
    );

    // A held address stays held: a proof outside an account event doesn't
    // make it proven.
    let held = person(&mut conn, "Held staff", "agent");
    address(&mut conn, held, "held@standing.test", true);
    addresses::claim(&mut conn, held, "held@standing.test", How::StaffSeat).expect("claim");
    user_emails::mark_primary_proven(&mut conn, &held).expect("portal proof");
    assert_eq!(standing(&mut conn, "held@standing.test"), "held");

    // Requester SSO: the workspace's identity provider vouches for a new
    // requester.
    let key = backend::repository::requester_identities::IdentityKey {
        provider_type: "entra:tenant-standing".to_string(),
        external_id: "object-standing".to_string(),
    };
    let requester = backend::repository::requester_identities::resolve(
        &mut conn,
        1,
        &["standing.test".to_string()],
        &backend::repository::requester_identities::Assertion {
            keys: std::slice::from_ref(&key),
            email: Some("sso.requester@standing.test"),
            email_verified: Some(true),
            name: Some("SSO Requester"),
            via: "requester_sso",
        },
    )
    .expect("resolve")
    .expect("signed in");
    // The requester is the workspace's contact: the vouch is the
    // workspace's record of the address, and nothing global (design §3.2,
    // §3.3).
    let rows = user_emails::get_user_emails_by_uuid(&mut conn, &requester).expect("rows");
    assert!(rows.is_empty(), "no global address for a contact");
    assert_eq!(
        addresses::trust_in(&mut conn, 1, "sso.requester@standing.test").expect("trust"),
        addresses::Trust::Vouched,
        "the vouch is kept"
    );

    // A directory's sign-in (LDAP, SCIM): a workspace-scoped identity.
    let directory = find_or_create_projected_user(
        &mut conn,
        projection(
            "ldap",
            "entry-standing",
            Some(1),
            "ldap.person@standing.test",
        ),
    )
    .expect("directory sign-in")
    .into_user();
    // A requester the directory provisions is the workspace's contact, the
    // vouch its record (design §3.2, §3.3).
    let rows = user_emails::get_user_emails_by_uuid(&mut conn, &directory.uuid).expect("rows");
    assert!(rows.is_empty(), "no global address for a contact");
    assert_eq!(
        addresses::trust_in(&mut conn, 1, "ldap.person@standing.test").expect("trust"),
        addresses::Trust::Vouched
    );
}

fn projection(
    iss: &str,
    sub: &str,
    identity_workspace_id: Option<i32>,
    email: &str,
) -> ProjectedUserInput {
    ProjectedUserInput {
        iss: iss.to_string(),
        sub: sub.to_string(),
        identity_workspace_id,
        email: email.to_string(),
        email_verified: true,
        name: Some("Projected".to_string()),
        real_name: None,
        username: None,
        avatar_url: None,
        verified_email_set: None,
        role: "member".to_string(),
        workspace_id: 1,
        password_hash: None,
        metadata: None,
        global_link: EmailLink::ControlPlane {
            projecting_into: Some(1),
        },
    }
}

#[test]
fn projection_links_a_proven_holder_or_the_workspace_contact_and_outranks_held() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let iss = "https://id.standing.test";

    // A proven holder: the projection links its new identity there.
    let proven = person(&mut conn, "Proven", "agent");
    address(&mut conn, proven, "proven@standing.test", true);
    addresses::claim(&mut conn, proven, "proven@standing.test", How::Mailbox).expect("claim");
    let linked = find_or_create_projected_user(
        &mut conn,
        projection(iss, "sub-proven", None, "proven@standing.test"),
    )
    .expect("project");
    assert!(!linked.is_created());
    assert_eq!(linked.into_user().uuid, proven);

    // A held holder is not linked. The control plane's account takes the
    // address (a case variant here: the exact text can't have two rows), and
    // the held holder is demoted and logged.
    let held = person(&mut conn, "Held", "agent");
    address(&mut conn, held, "Held@Standing.test", true);
    addresses::claim(&mut conn, held, "Held@Standing.test", How::StaffSeat).expect("claim");
    let created = find_or_create_projected_user(
        &mut conn,
        projection(iss, "sub-held", None, "held@standing.test"),
    )
    .expect("project");
    assert!(created.is_created(), "a new account, not the held holder");
    let created = created.into_user();
    assert_ne!(created.uuid, held);
    assert_eq!(standing(&mut conn, "held@standing.test"), "proven");
    assert_eq!(standing(&mut conn, "Held@Standing.test"), "unverified");
    assert_eq!(logged(&mut conn, "outranked", held), 1);

    // Workspace 1's contact for the address is promoted in place: linked, and
    // its address proven (design 3.4 step 3).
    let contact =
        crate::common::insert_contact(&mut conn, 1, "Contact", Some("contact@standing.test"));
    let promoted = find_or_create_projected_user(
        &mut conn,
        projection(iss, "sub-contact", None, "contact@standing.test"),
    )
    .expect("project");
    assert!(!promoted.is_created(), "no second person for the contact");
    assert_eq!(promoted.into_user().uuid, contact);
    assert_eq!(standing(&mut conn, "contact@standing.test"), "proven");
    assert_eq!(logged(&mut conn, "promoted_contact", contact), 1);

    // Another account holding the exact text unverified is nobody's holder:
    // the control plane's new account takes it beside that row (the exact
    // UNIQUE(email) is gone). A held holder with a password at the exact text
    // is outranked.
    let elsewhere_ws = crate::common::mint_workspace(&mut conn, "standing-elsewhere", "Elsewhere");
    let elsewhere = person(&mut conn, "Requester elsewhere", "member");
    seat(&mut conn, elsewhere_ws, elsewhere, "member");
    address(&mut conn, elsewhere, "elsewhere@standing.test", true);
    let credentialed = person(&mut conn, "Credentialed", "member");
    address(&mut conn, credentialed, "credentialed@standing.test", true);
    set_password(&mut conn, credentialed, "credentialed@standing.test");
    for (holder, email) in [
        (elsewhere, "elsewhere@standing.test"),
        (credentialed, "credentialed@standing.test"),
    ] {
        let created = find_or_create_projected_user(
            &mut conn,
            projection(iss, &format!("sub-{email}"), None, email),
        )
        .expect("project");
        assert!(
            created.is_created(),
            "{email}: a new account, not the other holder"
        );
        assert_ne!(created.into_user().uuid, holder);
        let identities =
            user_auth_identities::get_user_identities(&holder, &mut conn).expect("ids");
        assert!(
            identities.iter().all(|i| i.provider_type != iss),
            "{email}: no identity attached to the other holder"
        );
    }
    assert_eq!(logged(&mut conn, "outranked", credentialed), 1);

    // The verified set the control plane sends is claimed too, and a held
    // holder of one of its addresses is outranked.
    let other = person(&mut conn, "Other", "agent");
    address(&mut conn, other, "Alias@Standing.test", false);
    address(&mut conn, other, "other@standing.test", true);
    addresses::claim(&mut conn, other, "Alias@Standing.test", How::StaffSeat).expect("claim");
    let mut reproject = projection(iss, "sub-proven", None, "proven@standing.test");
    reproject.verified_email_set = Some(vec!["alias@standing.test".to_string()]);
    find_or_create_projected_user(&mut conn, reproject).expect("reproject");
    assert_eq!(standing(&mut conn, "alias@standing.test"), "proven");
    assert_eq!(standing(&mut conn, "Alias@Standing.test"), "unverified");
    assert_eq!(logged(&mut conn, "outranked", other), 1);
}

#[test]
fn a_staff_set_password_on_an_address_another_account_holds_is_in_use() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let holder = person(&mut conn, "Holder", "agent");
    address(&mut conn, holder, "taken@standing.test", true);
    set_password(&mut conn, holder, "taken@standing.test");
    assert_eq!(standing(&mut conn, "taken@standing.test"), "held");

    let other = person(&mut conn, "Other", "member");
    address(&mut conn, other, "TAKEN@standing.test", true);
    let err = user_auth_identities::create_local_identity(
        NewUserAuthIdentity {
            user_uuid: other,
            provider_type: "local".to_string(),
            external_id: "TAKEN@standing.test".to_string(),
            email: Some("TAKEN@standing.test".to_string()),
            metadata: None,
            password_hash: Some(bcrypt::hash(PASSWORD, 4).expect("hash")),
            workspace_id: None,
        },
        &mut conn,
    )
    .expect_err("address in use");
    match err {
        user_auth_identities::LocalCredentialError::Db(e) => {
            assert_eq!(addresses::refusal(&e), Some(Refusal::InUse))
        }
        other => panic!("unexpected: {other:?}"),
    }
    assert!(
        user_auth_identities::get_user_identities(&other, &mut conn)
            .expect("ids")
            .is_empty(),
        "the refused password isn't kept"
    );

    // A staff seat granted on it is refused the same way. The seat writers
    // claim after writing the seat, which is what makes the person an account.
    seat(&mut conn, 1, other, "agent");
    let seat_claim =
        addresses::claim_staff_seat(&mut conn, other, "agent", addresses::SeatClaim::Refuse)
            .expect_err("in use");
    // With nobody to answer, the seat's claim is logged and the address left
    // unverified.
    addresses::claim_staff_seat(&mut conn, other, "agent", addresses::SeatClaim::LogAndGrant)
        .expect("granted anyway");
    assert_eq!(standing(&mut conn, "TAKEN@standing.test"), "unverified");
    assert_eq!(addresses::refusal(&seat_claim), Some(Refusal::InUse));
}

#[test]
fn a_mailbox_proof_against_a_credentialed_holder_is_refused_neutrally() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let holder = person(&mut conn, "Holder", "agent");
    address(&mut conn, holder, "owner@standing.test", true);
    set_password(&mut conn, holder, "owner@standing.test");

    // An account (a staff seat): a proof by someone who is no account
    // writes nothing at all (`not_account`, tested below).
    let prover = person(&mut conn, "Prover", "agent");
    address(&mut conn, prover, "Owner@Standing.test", false);
    let claim =
        addresses::claim(&mut conn, prover, "Owner@Standing.test", How::Mailbox).expect("claim");
    assert_eq!(claim, Claim::NotVerified);
    assert_eq!(claim.refusal(), Some(Refusal::NotVerified));
    assert_eq!(
        addresses::refusal_message(Refusal::NotVerified),
        "This email address couldn't be verified."
    );
    assert_eq!(standing(&mut conn, "Owner@Standing.test"), "unverified");
    assert_eq!(standing(&mut conn, "owner@standing.test"), "held");

    #[derive(QueryableByName)]
    struct Detail {
        #[diesel(sql_type = Text)]
        detail: String,
    }
    let detail = diesel::sql_query(
        "SELECT detail FROM address_claim_log WHERE outcome = 'not_verified' AND holder_uuid = $1",
    )
    .bind::<diesel::sql_types::Uuid, _>(holder)
    .get_result::<Detail>(&mut conn)
    .expect("logged")
    .detail;
    assert!(
        detail.contains("operator"),
        "the log says what to do next: {detail}"
    );
}

#[test]
fn staff_and_requesters_with_passwords_sign_in_and_reset() {
    let db = TestDb::new();
    let mut conn = db.conn();

    let staff = person(&mut conn, "Staff", "agent");
    address(&mut conn, staff, "Staff@Standing.test", true);
    set_password(&mut conn, staff, "Staff@Standing.test");
    let requester = person(&mut conn, "Requester", "member");
    address(&mut conn, requester, "requester@standing.test", true);
    set_password(&mut conn, requester, "requester@standing.test");

    for (email, uuid) in [
        ("staff@standing.test", staff),
        ("STAFF@standing.test", staff),
        ("requester@standing.test", requester),
    ] {
        let user = backend::utils::login_timing::verify_credentials(&mut conn, email, PASSWORD)
            .unwrap_or_else(|| panic!("{email} signs in"));
        assert_eq!(user.uuid, uuid);
        assert!(
            backend::utils::login_timing::verify_credentials(&mut conn, email, "wrong").is_none()
        );
    }

    // A passwordless requester (a contact of workspace 1) reaches "forgot
    // password" on the workspace's host, and the reset proves the address.
    let passwordless = crate::common::insert_contact(
        &mut conn,
        1,
        "Passwordless",
        Some("first.time@standing.test"),
    );
    let found = addresses::resolve_for_recovery(&mut conn, Some(1), "First.Time@standing.test")
        .expect("resolve")
        .expect("found");
    assert_eq!(found.uuid, passwordless);
    assert!(
        addresses::resolve_for_recovery(&mut conn, None, "First.Time@standing.test")
            .expect("resolve")
            .is_none(),
        "nobody's global holder: a contact is found only on its workspace's host"
    );
    // Before the password the requester is no account, so the proof alone
    // writes nothing; the password makes them one in place, and the proof
    // then raises the address, as the reset does.
    assert_eq!(
        addresses::claim(
            &mut conn,
            passwordless,
            "first.time@standing.test",
            How::Mailbox
        )
        .expect("claim"),
        Claim::NotAccount
    );
    conn.transaction::<_, diesel::result::Error, _>(|c| {
        addresses::promote(c, passwordless, "credential")?;
        set_password(c, passwordless, "first.time@standing.test");
        addresses::claim(c, passwordless, "first.time@standing.test", How::Credential)?;
        Ok(())
    })
    .expect("password");
    assert_eq!(standing(&mut conn, "first.time@standing.test"), "held");
    assert_eq!(
        addresses::claim(
            &mut conn,
            passwordless,
            "first.time@standing.test",
            How::Mailbox
        )
        .expect("claim"),
        Claim::Raised
    );
    assert_eq!(standing(&mut conn, "first.time@standing.test"), "proven");
    assert!(backend::utils::login_timing::verify_credentials(
        &mut conn,
        "first.time@standing.test",
        PASSWORD
    )
    .is_some());

    // An address no account holds reaches nobody.
    assert!(
        addresses::resolve_for_recovery(&mut conn, None, "nobody@standing.test")
            .expect("resolve")
            .is_none()
    );
}

/// Nobody but an account holds an address, and the function itself checks:
/// a person with no account reason gets `not_account`, whatever the event,
/// and nothing is written or logged.
#[test]
fn address_claim_writes_nothing_for_someone_who_is_no_account() {
    let db = TestDb::new();
    let mut conn = db.conn();
    // A contact: one workspace's person, whose address is the workspace's.
    let requester = crate::common::insert_contact(
        &mut conn,
        1,
        "Requester",
        Some("requester.only@standing.test"),
    );
    for how in [
        How::Credential,
        How::StaffSeat,
        How::Mailbox,
        How::Oidc,
        How::ControlPlane,
    ] {
        assert_eq!(
            addresses::claim(&mut conn, requester, "requester.only@standing.test", how)
                .expect("claim"),
            Claim::NotAccount,
            "{how:?}"
        );
    }
    let own: i64 = diesel::sql_query("SELECT count(*) AS n FROM user_emails WHERE user_uuid = $1")
        .bind::<diesel::sql_types::Uuid, _>(requester)
        .get_result::<Count>(&mut conn)
        .expect("own rows")
        .n;
    assert_eq!(own, 0, "a contact holds no address of its own");
    let rows: i64 =
        diesel::sql_query("SELECT count(*) AS n FROM address_claim_log WHERE claimant_uuid = $1")
            .bind::<diesel::sql_types::Uuid, _>(requester)
            .get_result::<Count>(&mut conn)
            .expect("log")
            .n;
    assert_eq!(rows, 0, "nothing logged for someone who is no account");

    // A successful claim is logged with its event, the reason 1b records.
    let staff = person(&mut conn, "Staff", "agent");
    address(&mut conn, staff, "staff.claim@standing.test", true);
    assert_eq!(
        addresses::claim(
            &mut conn,
            staff,
            "staff.claim@standing.test",
            How::StaffSeat
        )
        .expect("claim"),
        Claim::Claimed
    );
    #[derive(QueryableByName)]
    struct Logged {
        #[diesel(sql_type = Text)]
        how: String,
    }
    let how = diesel::sql_query(
        "SELECT how FROM address_claim_log WHERE claimant_uuid = $1 AND outcome = 'claimed'",
    )
    .bind::<diesel::sql_types::Uuid, _>(staff)
    .get_result::<Logged>(&mut conn)
    .expect("logged")
    .how;
    assert_eq!(how, "staff_seat");
}

/// A passkey is a credential: registering one claims the account's primary
/// address held, and an address another account holds refuses it, keeping
/// no passkey.
#[test]
fn a_passkey_registration_claims_the_address() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let passkey = |user: Uuid, id: &str| backend::models::NewPasskeyCredential {
        user_uuid: user,
        credential_id: id.to_string(),
        name: "Key".to_string(),
        credential: serde_json::json!({}),
        transports: Vec::new(),
        backup_eligible: false,
        backup_state: false,
    };
    let requester = person(&mut conn, "Passkey requester", "member");
    address(&mut conn, requester, "Passkey@Standing.test", true);
    backend::repository::passkey_credentials::create(&mut conn, passkey(requester, "key-1"))
        .expect("register");
    assert_eq!(standing(&mut conn, "Passkey@Standing.test"), "held");

    let other = person(&mut conn, "Other", "member");
    address(&mut conn, other, "passkey@standing.test", true);
    let err = backend::repository::passkey_credentials::create(&mut conn, passkey(other, "key-2"))
        .expect_err("address in use");
    assert_eq!(addresses::refusal(&err), Some(Refusal::InUse));
    let kept: i64 =
        diesel::sql_query("SELECT count(*) AS n FROM passkey_credentials WHERE user_uuid = $1")
            .bind::<diesel::sql_types::Uuid, _>(other)
            .get_result::<Count>(&mut conn)
            .expect("passkeys")
            .n;
    assert_eq!(kept, 0, "the refused passkey isn't kept");
    assert_eq!(standing(&mut conn, "passkey@standing.test"), "unverified");
}

/// Keys fold in SQL on both sides (`email_key` is Postgres's `lower`), never
/// with Rust's `to_lowercase`, which folds a final sigma differently.
/// Addresses outside ASCII can't be stored today (`valid_email_format`), so
/// the two folds can't disagree on a key yet; the resolver folds in SQL
/// anyway, and the stored-lowercase helper is Postgres's fold.
#[test]
fn addresses_fold_in_sql_on_both_sides() {
    let db = TestDb::new();
    let mut conn = db.conn();
    let greek = "ΟΔΥΣΣΕΥΣ@example.test";
    let sql: String = diesel::select(diesel::dsl::sql::<Text>(&format!("lower('{greek}')")))
        .get_result(&mut conn)
        .expect("sql lower");
    assert_eq!(user_emails::folded(&mut conn, greek).expect("fold"), sql);
    assert_ne!(
        greek.to_lowercase(),
        sql,
        "Rust and Postgres fold a final sigma differently, which is why keys fold in SQL"
    );
    let user = person(&mut conn, "Greek", "agent");
    let stored = user_emails::add_email(
        &mut conn,
        &NewUserEmail {
            user_uuid: user,
            email: greek.to_string(),
            email_type: "personal".to_string(),
            is_primary: true,
            is_verified: false,
            source: None,
        },
    );
    assert!(
        stored.is_err(),
        "addresses outside ASCII aren't stored today"
    );

    // An ASCII address resolves in any case, folded in SQL.
    address(&mut conn, user, "Fold@Standing.test", true);
    addresses::claim(&mut conn, user, "Fold@Standing.test", How::StaffSeat).expect("claim");
    let found = addresses::resolve_global(&mut conn, "  FOLD@standing.TEST ")
        .expect("resolve")
        .expect("found");
    assert_eq!(found.user.uuid, user);
}
