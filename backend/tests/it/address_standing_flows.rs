//! The account events that prove a mailbox, end to end through their
//! handlers: a password reset, an invitation accepted with a password, an
//! address confirmed. Each takes the address lock before it spends its token,
//! claims the address the link was mailed to as `proven`, and against an
//! address another account holds answers a neutral "couldn't verify" (D4)
//! with the token spent and the refusal logged. A staff seat or a staff-set
//! password on an address another account holds answers 409 "address in use"
//! (D2) and changes nothing.

use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use diesel::sql_types::{BigInt, Bool, Text};
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, NewUserAuthIdentity, NewUserEmail};
use backend::repository::addresses::{self, How};
use backend::repository::{reset_tokens, user_auth_identities, user_emails};
use backend::services::search::SearchService;
use backend::sync::actor::ActorContext;
use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};

use crate::common;

const PASSWORD: &str = "correct horse battery";
const NEUTRAL: &str = "This email address couldn't be verified.";

fn person(pool: &common::TestPool, name: &str, role: &str, email: &str, primary: bool) -> Uuid {
    let mut conn = pool.get().expect("conn");
    let uuid = common::insert_plain_user(&mut conn, name);
    common::seat(&mut conn, 1, uuid, role);
    address(pool, uuid, email, primary);
    uuid
}

fn address(pool: &common::TestPool, user: Uuid, email: &str, primary: bool) {
    user_emails::add_email(
        &mut pool.get().expect("conn"),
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

fn set_password(pool: &common::TestPool, user: Uuid, email: &str) {
    user_auth_identities::create_local_identity(
        NewUserAuthIdentity {
            user_uuid: user,
            provider_type: "local".to_string(),
            external_id: email.to_string(),
            email: Some(email.to_string()),
            metadata: None,
            password_hash: Some(bcrypt::hash(PASSWORD, 4).expect("hash")),
            workspace_id: None,
        },
        &mut pool.get().expect("conn"),
    )
    .expect("set password");
}

fn has_password(pool: &common::TestPool, user: Uuid) -> bool {
    addresses::has_credential(&mut pool.get().expect("conn"), user).expect("credential")
}

/// A token of `kind` for `user`, recording `address` as the one it was
/// mailed to; the raw token and its hash.
fn token(
    pool: &common::TestPool,
    user: Uuid,
    kind: TokenType,
    metadata: Value,
) -> (String, String) {
    let kind_name = kind.as_str().to_string();
    let issued = ResetTokenUtils::create_reset_token(user, kind);
    reset_tokens::create_reset_token(
        &mut pool.get().expect("conn"),
        &issued.token_hash,
        user,
        &kind_name,
        None,
        None,
        issued.expires_at,
        Some(metadata),
    )
    .expect("mint token");
    (issued.raw_token, issued.token_hash)
}

fn token_used(pool: &common::TestPool, hash: &str) -> bool {
    reset_tokens::find_token_by_hash(&mut pool.get().expect("conn"), hash)
        .expect("token")
        .is_used
}

#[derive(QueryableByName)]
struct Standing {
    #[diesel(sql_type = Text)]
    standing: String,
    #[diesel(sql_type = Bool)]
    is_verified: bool,
}

fn standing(pool: &common::TestPool, email: &str) -> (String, bool) {
    let row = diesel::sql_query("SELECT standing, is_verified FROM user_emails WHERE email = $1")
        .bind::<Text, _>(email)
        .get_result::<Standing>(&mut pool.get().expect("conn"))
        .expect("standing");
    (row.standing, row.is_verified)
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = BigInt)]
    n: i64,
}

fn refusals_logged(pool: &common::TestPool, claimant: Uuid, holder: Uuid) -> i64 {
    diesel::sql_query(
        "SELECT count(*) AS n FROM address_claim_log \
         WHERE outcome = 'not_verified' AND claimant_uuid = $1 AND holder_uuid = $2",
    )
    .bind::<diesel::sql_types::Uuid, _>(claimant)
    .bind::<diesel::sql_types::Uuid, _>(holder)
    .get_result::<Count>(&mut pool.get().expect("conn"))
    .expect("log")
    .n
}

/// POST `body` to the public `route` (reset, accept, verify).
async fn post_public(pool: &common::TestPool, route: &str, body: Value) -> (StatusCode, Value) {
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = Arc::new(SearchService::new(search_dir.path(), pool).expect("init search"));
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(search))
            .route(
                "/reset",
                web::post().to(backend::handlers::password_reset::reset_password_with_token),
            )
            .route(
                "/accept",
                web::post().to(backend::handlers::invitation::accept_invitation),
            )
            .route(
                "/verify",
                web::post().to(backend::handlers::email_verification::verify_email),
            ),
    )
    .await;
    let resp = http_test::call_service(
        &app,
        http_test::TestRequest::post()
            .uri(route)
            .set_json(body)
            .to_request(),
    )
    .await;
    let status = resp.status();
    let bytes = http_test::read_body(resp).await;
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn message(body: &Value) -> &str {
    body["error"]
        .as_str()
        .or_else(|| body["message"].as_str())
        .unwrap_or_default()
}

#[actix_web::test]
async fn a_reset_proves_its_address_and_refuses_one_another_account_holds() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);

    // A passwordless requester's first password: the reset makes them an
    // account and proves the address.
    let requester = person(&pool, "Requester", "member", "first@flows.test", true);
    let (raw, hash) = token(
        &pool,
        requester,
        TokenType::PasswordReset,
        json!({ "address": "first@flows.test" }),
    );
    let (status, body) = post_public(
        &pool,
        "/reset",
        json!({ "token": raw, "new_password": PASSWORD }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(token_used(&pool, &hash));
    assert!(has_password(&pool, requester));
    assert_eq!(
        standing(&pool, "first@flows.test").0,
        "proven",
        "the reset proved it"
    );

    // Another account holds the address: a neutral refusal, the token
    // spent, the refusal logged, no password.
    let holder = person(&pool, "Holder", "agent", "shared@flows.test", true);
    set_password(&pool, holder, "shared@flows.test");
    let other = person(&pool, "Other", "agent", "SHARED@flows.test", true);
    let (raw, hash) = token(
        &pool,
        other,
        TokenType::PasswordReset,
        json!({ "address": "SHARED@flows.test" }),
    );
    let (status, body) = post_public(
        &pool,
        "/reset",
        json!({ "token": raw, "new_password": PASSWORD }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(message(&body), NEUTRAL);
    assert!(token_used(&pool, &hash), "the spent token commits");
    assert_eq!(
        refusals_logged(&pool, other, holder),
        1,
        "and so does the log"
    );
    assert!(!has_password(&pool, other));
    assert_eq!(standing(&pool, "SHARED@flows.test").0, "unverified");
    assert_eq!(standing(&pool, "shared@flows.test").0, "held");

    // A token naming an address the account no longer has is answered
    // neutrally too.
    let moved = person(&pool, "Moved", "member", "moved@flows.test", true);
    let (raw, _) = token(
        &pool,
        moved,
        TokenType::PasswordReset,
        json!({ "address": "gone@flows.test" }),
    );
    let (status, body) = post_public(
        &pool,
        "/reset",
        json!({ "token": raw, "new_password": PASSWORD }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(message(&body), NEUTRAL);
    assert!(!has_password(&pool, moved));
}

/// The address lock comes before the token: while another transaction holds
/// the address's lock, the reset waits with its token unspent.
#[test]
fn a_reset_takes_the_address_lock_before_it_spends_the_token() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let requester = person(&pool, "Locked", "member", "locked@flows.test", true);
    let (raw, hash) = token(
        &pool,
        requester,
        TokenType::PasswordReset,
        json!({ "address": "locked@flows.test" }),
    );

    let mut holder = pool.get().expect("conn");
    diesel::sql_query(
        "SELECT pg_advisory_lock(hashtext('nosdesk:address'), hashtext('locked@flows.test'))",
    )
    .execute(&mut holder)
    .expect("hold the address lock");

    let reset_pool = pool.clone();
    let reset = std::thread::spawn(move || {
        actix_web::rt::System::new().block_on(async move {
            post_public(
                &reset_pool,
                "/reset",
                json!({ "token": raw, "new_password": PASSWORD }),
            )
            .await
        })
    });
    std::thread::sleep(std::time::Duration::from_millis(1500));
    assert!(!reset.is_finished(), "the reset waits for the address lock");
    assert!(!token_used(&pool, &hash), "with its token unspent");

    diesel::sql_query(
        "SELECT pg_advisory_unlock(hashtext('nosdesk:address'), hashtext('locked@flows.test'))",
    )
    .execute(&mut holder)
    .expect("release");
    let (status, body) = reset.join().expect("reset thread");
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(token_used(&pool, &hash));
    assert_eq!(standing(&pool, "locked@flows.test").0, "proven");
}

#[actix_web::test]
async fn an_invitation_accepted_proves_its_address_and_refuses_one_another_account_holds() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);

    let invited = person(&pool, "Invited", "agent", "invited@flows.test", true);
    let (raw, hash) = token(
        &pool,
        invited,
        TokenType::Invitation,
        json!({ "address": "invited@flows.test" }),
    );
    let (status, body) = post_public(
        &pool,
        "/accept",
        json!({ "token": raw, "password": PASSWORD }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(token_used(&pool, &hash));
    assert!(has_password(&pool, invited));
    assert_eq!(standing(&pool, "invited@flows.test").0, "proven");

    let holder = person(&pool, "Holder", "agent", "taken@flows.test", true);
    set_password(&pool, holder, "taken@flows.test");
    let other = person(&pool, "Other", "agent", "Taken@Flows.test", true);
    let (raw, hash) = token(
        &pool,
        other,
        TokenType::Invitation,
        json!({ "address": "Taken@Flows.test" }),
    );
    let (status, body) = post_public(
        &pool,
        "/accept",
        json!({ "token": raw, "password": PASSWORD }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(message(&body), NEUTRAL);
    assert!(token_used(&pool, &hash), "the spent token commits");
    assert_eq!(refusals_logged(&pool, other, holder), 1);
    assert!(!has_password(&pool, other));
}

#[actix_web::test]
async fn a_confirmed_address_is_proven_for_an_account_only() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let verify_token = |user: Uuid, email: &str| {
        let id = user_emails::get_user_emails_by_uuid(&mut pool.get().expect("conn"), &user)
            .expect("rows")
            .into_iter()
            .find(|r| r.email == email)
            .expect("row")
            .id;
        token(
            &pool,
            user,
            TokenType::EmailVerification,
            json!({ "user_email_id": id, "address": email }),
        )
    };

    // An account's own address: proven.
    let staff = person(&pool, "Staff", "agent", "staff@flows.test", true);
    address(&pool, staff, "staff.second@flows.test", false);
    let (raw, _) = verify_token(staff, "staff.second@flows.test");
    let (status, body) = post_public(&pool, "/verify", json!({ "token": raw })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        standing(&pool, "staff.second@flows.test"),
        ("proven".to_string(), true)
    );

    // An admin-added address on a requester, clicked: verified as today, and
    // no standing, since a requester is no account.
    let requester = person(&pool, "Requester", "member", "req@flows.test", true);
    address(&pool, requester, "req.added@flows.test", false);
    let (raw, _) = verify_token(requester, "req.added@flows.test");
    let (status, body) = post_public(&pool, "/verify", json!({ "token": raw })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        standing(&pool, "req.added@flows.test"),
        ("unverified".to_string(), true)
    );

    // Another account holds it: neutral, the token spent, the refusal
    // logged, the row unverified.
    let holder = person(&pool, "Holder", "agent", "held.elsewhere@flows.test", true);
    set_password(&pool, holder, "held.elsewhere@flows.test");
    address(&pool, staff, "HELD.ELSEWHERE@flows.test", false);
    let (raw, hash) = verify_token(staff, "HELD.ELSEWHERE@flows.test");
    let (status, body) = post_public(&pool, "/verify", json!({ "token": raw })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(message(&body), NEUTRAL);
    assert!(token_used(&pool, &hash));
    assert_eq!(refusals_logged(&pool, staff, holder), 1);
    assert_eq!(
        standing(&pool, "HELD.ELSEWHERE@flows.test"),
        ("unverified".to_string(), false)
    );
}

/// The app with `caller` signed in to `ws`, serving the user create and the
/// member role change.
async fn admin_call(
    pool: &common::TestPool,
    ws: &common::WorkspaceSeed,
    request: http_test::TestRequest,
) -> (StatusCode, Value) {
    let caller = ws.admin_uuid;
    let now = chrono::Utc::now().timestamp();
    let claims = Claims {
        sub: caller.to_string(),
        name: "Admin".to_string(),
        email: "admin@example.com".to_string(),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (now + 3600) as usize,
        iat: now as usize,
        file_path: None,
    };
    let workspace = WorkspaceContext {
        workspace_id: ws.workspace_id,
        workspace_uuid: ws.workspace_uuid,
        slug: ws.slug.clone(),
        name: ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(caller, Some(corr)).with_workspace(ws.workspace_id);
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = Arc::new(SearchService::new(search_dir.path(), pool).expect("init search"));
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(search))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .route("/users", web::post().to(backend::handlers::create_user))
                    .route(
                        "/workspace/members/{user_uuid}",
                        web::patch().to(backend::handlers::workspace_members::update_member_role),
                    ),
            ),
    )
    .await;
    let resp = http_test::call_service(&app, request.to_request()).await;
    let status = resp.status();
    let bytes = http_test::read_body(resp).await;
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[actix_web::test]
async fn staff_seats_and_staff_set_passwords_on_another_accounts_address_are_in_use() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;

    // Another account holds the address as a secondary (a primary holder is
    // refused earlier as a duplicate).
    let holder = person(&pool, "Holder", "agent", "holder@flows.test", true);
    set_password(&pool, holder, "holder@flows.test");
    // In another case than the create stores (it lowercases the address),
    // so the exact UNIQUE(email) isn't what answers.
    address(&pool, holder, "CONTESTED@FLOWS.TEST", false);
    addresses::claim(
        &mut pool.get().expect("conn"),
        holder,
        "CONTESTED@FLOWS.TEST",
        How::Credential,
    )
    .expect("claim");

    // A requester created with a password on it: 409, and no account.
    let (status, body) = admin_call(
        &pool,
        &ws,
        http_test::TestRequest::post()
            .uri("/api/users")
            .set_json(json!({
                "name": "Contested",
                "email": "Contested@flows.test",
                "role": "user",
                "password": PASSWORD,
                "send_invitation": false,
            })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "ADDRESS_IN_USE");
    assert_eq!(
        exact_rows(&pool, "contested@flows.test"),
        0,
        "the whole create rolled back"
    );

    // A requester of the workspace raised to agent: 409, role unchanged.
    let target = {
        let mut conn = pool.get().expect("conn");
        let uuid = common::insert_plain_user(&mut conn, "Target");
        common::seat(&mut conn, ws.workspace_id, uuid, "member");
        uuid
    };
    address(&pool, target, "Contested@Flows.test", true);
    let (status, body) = admin_call(
        &pool,
        &ws,
        http_test::TestRequest::patch()
            .uri(&format!("/api/workspace/members/{target}"))
            .set_json(json!({ "role": "agent" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "ADDRESS_IN_USE");
    let role = backend::repository::workspaces::get_membership_role(
        &mut pool.get().expect("conn"),
        ws.workspace_id,
        target,
    )
    .expect("role");
    assert_eq!(role.as_deref(), Some("member"));
}

/// Rows holding `email`'s exact text.
fn exact_rows(pool: &common::TestPool, email: &str) -> i64 {
    backend::schema::user_emails::table
        .filter(backend::schema::user_emails::email.eq(email))
        .count()
        .get_result(&mut pool.get().expect("conn"))
        .expect("count")
}
