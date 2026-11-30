//! Account-wide routes (design 3.6): a session a workspace vouched for (its
//! sign-in, the widget, Teams) reaches nothing that changes or reveals the
//! account beyond that workspace, whoever the workspace maps the address to.
//! A credential sign-in to the same portal manages its account as before.
//!
//! [`ACCOUNT_WIDE_ROUTES`] lists every route of `handlers::account::config`;
//! a lint holds the list to the config and every handler there to the
//! `AccountSession` gate, so a new route is caught until it is gated and
//! listed.

#![allow(clippy::expect_used)]

use actix_web::dev::Service as _;
use actix_web::middleware::from_fn;
use actix_web::{test, web, App, HttpMessage as _};
use diesel::prelude::*;
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::models::{NewUserEmail, ProvenBy, User};
use backend::repository::addresses::{claim, How};
use backend::repository::workspaces::find_by_id;
use backend::sync::session::run_in_workspace;

const REF: &str = "test:account_wide_routes";

/// Every route `handlers::account::config` mounts, under `/account`: its
/// method, path and a body that would be accepted if the gate let it by.
const ACCOUNT_WIDE_ROUTES: &[(&str, &str)] = &[
    ("GET", ""),
    ("PATCH", ""),
    ("POST", "/image?type_=avatar"),
    ("POST", "/password"),
    ("POST", "/mfa/setup"),
    ("POST", "/mfa/verify-setup"),
    ("POST", "/mfa/enable"),
    ("POST", "/mfa/disable"),
    ("POST", "/mfa/regenerate-backup-codes"),
    ("GET", "/mfa/status"),
    ("POST", "/passkeys/register/start"),
    ("POST", "/passkeys/register/finish"),
    ("GET", "/passkeys"),
    ("PATCH", "/passkeys/some-credential"),
    ("DELETE", "/passkeys/some-credential"),
    ("GET", "/sessions"),
    ("DELETE", "/sessions/others"),
    ("DELETE", "/sessions/00000000-0000-7000-8000-000000000001"),
    ("GET", "/step-up"),
    ("POST", "/step-up"),
    ("POST", "/step-up/passkey/start"),
    ("POST", "/step-up/passkey/finish"),
    ("GET", "/notifications"),
    ("PUT", "/notifications"),
    ("GET", "/notifications/interrupt"),
    ("PUT", "/notifications/interrupt"),
];

/// The routes a workspace's own contact reaches on a vouched session: its
/// profile, preferences and sessions, all of which are the workspace's
/// record of it. The rest (password, factors, passkeys, step-up) need the
/// account's own sign-in.
const PROFILE_ROUTES: &[(&str, &str)] = &[
    ("GET", ""),
    ("PATCH", ""),
    ("POST", "/image?type_=avatar"),
    ("GET", "/sessions"),
    ("DELETE", "/sessions/others"),
    ("DELETE", "/sessions/00000000-0000-7000-8000-000000000001"),
    ("GET", "/notifications"),
    ("PUT", "/notifications"),
    ("GET", "/notifications/interrupt"),
    ("PUT", "/notifications/interrupt"),
];

fn source(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("read {path}: {e}"))
}

/// The handlers `account::config` routes to, as written there.
fn routed_handlers() -> Vec<String> {
    let src = source("src/handlers/account.rs");
    let start = src.find("pub fn config(").expect("account::config");
    let body = &src[start..];
    let end = body.find("\n}\n").expect("end of config");
    body[..end]
        .match_indices(".to(")
        .map(|(i, _)| {
            let rest = &body[i + 4..];
            rest[..rest.find(')').expect("closing paren")]
                .trim()
                .to_string()
        })
        .collect()
}

/// The signature of handler `target` (a path as `account::config` names it).
fn signature_of(target: &str) -> String {
    let segments: Vec<&str> = target
        .trim_start_matches("crate::handlers::")
        .split("::")
        .collect();
    let (files, name): (Vec<String>, &str) = match segments.as_slice() {
        [name] if !target.contains("::") => (vec!["src/handlers/account.rs".into()], name),
        [name] => {
            let dir = format!("{}/src/handlers", env!("CARGO_MANIFEST_DIR"));
            let files = std::fs::read_dir(dir)
                .expect("handlers")
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|f| f.ends_with(".rs"))
                .map(|f| format!("src/handlers/{f}"))
                .collect();
            (files, name)
        }
        [module, name] => (vec![format!("src/handlers/{module}.rs")], name),
        _ => panic!("unexpected handler path {target}"),
    };
    let needle = format!("pub async fn {name}(");
    let found: Vec<String> = files
        .iter()
        .filter_map(|f| {
            let src = source(f);
            let at = src.find(&needle)?;
            let sig = &src[at..];
            Some(sig[..sig.find('{').expect("handler body")].to_string())
        })
        .collect();
    assert_eq!(found.len(), 1, "{target}: one definition, found {found:?}");
    found.into_iter().next().expect("one")
}

#[core::prelude::v1::test]
fn every_account_wide_route_is_listed_and_gated() {
    let handlers = routed_handlers();
    assert_eq!(
        handlers.len(),
        ACCOUNT_WIDE_ROUTES.len(),
        "account::config routes {handlers:?}; list each in ACCOUNT_WIDE_ROUTES"
    );
    for (handler, (method, path)) in handlers.iter().zip(ACCOUNT_WIDE_ROUTES) {
        let sig = signature_of(handler);
        let gate = if PROFILE_ROUTES.contains(&(*method, *path)) {
            "ProfileSession"
        } else {
            "AccountSession"
        };
        assert!(
            sig.contains(gate),
            "{handler} ({method} /account{path}) is routed in account::config without the {gate} gate: {sig}"
        );
    }
}

fn context_of(conn: &mut backend::db::DbConnection, workspace_id: i32) -> WorkspaceContext {
    let ws = find_by_id(conn, workspace_id)
        .expect("workspace lookup")
        .expect("workspace exists");
    WorkspaceContext {
        workspace_id: ws.id,
        workspace_uuid: ws.uuid,
        slug: ws.slug,
        name: ws.name,
        custom_domain: ws.custom_domain,
        organisation_id: ws.organisation_id,
    }
}

/// An account with a held primary address, seated as `seats` say.
fn account(
    conn: &mut backend::db::DbConnection,
    name: &str,
    email: &str,
    seats: &[(i32, &str)],
) -> User {
    let uuid = crate::common::insert_plain_user(conn, name);
    diesel::insert_into(backend::schema::user_emails::table)
        .values(&NewUserEmail {
            user_uuid: uuid,
            email: email.to_string(),
            email_type: "work".to_string(),
            is_primary: true,
            is_verified: true,
            source: None,
        })
        .execute(conn)
        .expect("address");
    claim(conn, uuid, email, How::Credential).expect("claim");
    for (ws, role) in seats {
        crate::common::seat(conn, *ws, uuid, role);
    }
    backend::repository::users::find_active_by_uuid(&uuid, conn).expect("account")
}

/// What an account-wide route could change about `user`.
fn account_state(conn: &mut backend::db::DbConnection, user: Uuid) -> String {
    #[derive(QueryableByName)]
    struct State {
        #[diesel(sql_type = diesel::sql_types::Text)]
        state: String,
    }
    diesel::sql_query(
        "SELECT concat_ws('|', u.name, u.mfa_enabled::text, coalesce(u.mfa_secret, ''), \
           u.avatar_url, u.pronouns, \
           (SELECT count(*) FROM passkey_credentials p WHERE p.user_uuid = u.uuid)::text, \
           (SELECT count(*) FROM active_sessions s WHERE s.user_uuid = u.uuid)::text, \
           (SELECT count(*) FROM user_auth_identities i WHERE i.user_uuid = u.uuid)::text, \
           (SELECT count(*) FROM notification_preferences n WHERE n.user_uuid = u.uuid)::text, \
           (SELECT string_agg(e.email || e.standing, ',' ORDER BY e.id) FROM user_emails e \
            WHERE e.user_uuid = u.uuid)) AS state \
         FROM users u WHERE u.uuid = $1",
    )
    .bind::<diesel::sql_types::Uuid, _>(user)
    .get_result::<State>(conn)
    .expect("account state")
    .state
}

macro_rules! portal_app {
    ($pool:expr, $ctx:expr, $dir:expr) => {{
        let pool = $pool.clone();
        let ctx = $ctx.clone();
        let search = std::sync::Arc::new(
            backend::services::search::SearchService::new(&$dir.join("search"), &pool)
                .expect("init search"),
        );
        test::init_service(
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .app_data(web::Data::new(search))
                .wrap_fn(move |req, srv| {
                    req.extensions_mut().insert(ctx.clone());
                    srv.call(req)
                })
                .service(
                    web::scope("/api/portal/auth")
                        .configure(backend::handlers::portal::auth_config),
                )
                .service(
                    web::scope("/api/portal")
                        .wrap(from_fn(backend::handlers::portal::portal_auth_middleware))
                        .service(
                            web::scope("/account")
                                .wrap(from_fn(backend::handlers::account::full_portal_session))
                                .configure(backend::handlers::account::config),
                        )
                        .configure(backend::handlers::portal::config),
                ),
        )
        .await
    }};
}

/// The status a request ends with, whether a handler answered or a middleware
/// refused it.
macro_rules! status_of {
    ($app:expr, $req:expr) => {
        match test::try_call_service($app, $req).await {
            Ok(resp) => resp.status().as_u16(),
            Err(e) => e.as_response_error().status_code().as_u16(),
        }
    };
}

/// A request to account route `(method, path)` carrying `auth`, a header.
fn request(method: &str, path: &str, auth: &(&'static str, String)) -> test::TestRequest {
    let uri = format!("/api/portal/account{path}");
    let req = match method {
        "GET" => test::TestRequest::get(),
        "PATCH" => test::TestRequest::patch(),
        "POST" => test::TestRequest::post(),
        "PUT" => test::TestRequest::put(),
        "DELETE" => test::TestRequest::delete(),
        other => panic!("method {other}"),
    };
    req.uri(&uri)
        .insert_header((auth.0, auth.1.clone()))
        .set_json(serde_json::json!({ "name": "Taken Over", "password": "x" }))
}

/// Portal cookies from a session-minting response.
fn cookies_of(resp: &actix_web::HttpResponse) -> String {
    resp.cookies()
        .map(|c| format!("{}={}", c.name(), c.value()))
        .collect::<Vec<_>>()
        .join("; ")
}

struct Setup {
    _db: crate::common::TestDb,
    pool: crate::common::TestPool,
    a: WorkspaceContext,
    staff_of_b: User,
    operator: User,
}

/// Workspaces A and B; B's agent and a platform admin, both people of A as
/// requesters, so A maps their addresses to their accounts (D6).
fn setup() -> Setup {
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let a = crate::common::mint_workspace(&mut conn, "vouch-a", "Vouch A");
    let b = crate::common::mint_workspace(&mut conn, "vouch-b", "Vouch B");
    let staff_of_b = account(
        &mut conn,
        "Agent of B",
        "agent@b.victim.test",
        &[(b, "agent"), (a, "member")],
    );
    let operator = account(
        &mut conn,
        "Operator",
        "operator@victim.test",
        &[(a, "member")],
    );
    diesel::update(backend::schema::users::table.find(operator.uuid))
        .set(backend::schema::users::platform_role.eq("platform_admin"))
        .execute(&mut conn)
        .expect("platform role");
    let operator = backend::repository::users::find_active_by_uuid(&operator.uuid, &mut conn)
        .expect("operator");
    let a = context_of(&mut conn, a);
    drop(conn);
    Setup {
        _db: db,
        pool,
        a,
        staff_of_b,
        operator,
    }
}

/// Every account-wide route refuses `auth`, and `user`'s account is as it
/// was.
macro_rules! refused_everywhere {
    ($app:expr, $conn:expr, $user:expr, $auth:expr) => {{
        let before = account_state($conn, $user);

        for (method, path) in ACCOUNT_WIDE_ROUTES {
            let status = status_of!($app, request(method, path, $auth).to_request());
            assert_eq!(status, 403, "{method} /account{path}");
        }
        assert_eq!(
            account_state($conn, $user),
            before,
            "the account is unchanged"
        );
    }};
}

/// Replaces "requester SSO never signs in an account with a platform role":
/// A's own sign-in now signs in whoever A maps the address to (D6), and the
/// session it opens reaches no account-wide route (§3.6).
#[actix_web::test]
async fn a_workspace_sign_in_for_staff_elsewhere_or_an_operator_changes_nothing_account_wide() {
    use backend::repository::requester_identities::{resolve, Assertion, IdentityKey};
    let s = setup();
    let dir = tempfile::tempdir().expect("dir");
    let app = portal_app!(s.pool, s.a, dir.path());
    let domains = vec!["victim.test".to_string(), "b.victim.test".to_string()];
    for (n, person) in [&s.staff_of_b, &s.operator].into_iter().enumerate() {
        let email = backend::repository::addresses::own_address(
            &mut s.pool.get().expect("conn"),
            person.uuid,
        )
        .expect("read")
        .expect("own address");
        let keys = [IdentityKey {
            provider_type: "oidc:https://idp.vouch-a.test".to_string(),
            external_id: format!("sub-{n}"),
        }];
        let signed_in = run_in_workspace(&s.pool, REF, s.a.workspace_id, |c| {
            resolve(
                c,
                s.a.workspace_id,
                &domains,
                &Assertion {
                    keys: &keys,
                    email: Some(&email),
                    email_verified: Some(true),
                    name: Some("Someone"),
                    via: "requester_sso",
                },
            )
        })
        .expect("resolve");
        assert_eq!(signed_in, Ok(person.uuid), "A maps {email} to the account");

        // The session the requester sign-in opens (`portal_sso::callback`).
        let mut conn = s.pool.get().expect("conn");
        let resp = backend::handlers::portal::establish_portal_session(
            person,
            s.a.workspace_uuid,
            &test::TestRequest::default().to_http_request(),
            &mut conn,
            ProvenBy::WorkspaceVouch,
        )
        .expect("sign in");
        let auth = ("Cookie", cookies_of(&resp));
        refused_everywhere!(&app, &mut conn, person.uuid, &auth);
        // It is still a portal session in A, as that person.
        let me = test::call_and_read_body_json::<_, _, serde_json::Value>(
            &app,
            test::TestRequest::get()
                .uri("/api/portal/me")
                .insert_header(auth.clone())
                .to_request(),
        )
        .await;
        assert_eq!(me["uuid"], person.uuid.to_string());
        assert_eq!(me["manages_account"], false);
    }
}

/// Replaces "the widget signs in no staff and no account with a platform
/// role": A's widget signs in whoever A maps the address to (§3.6, D6), and
/// its session reaches no account-wide route.
#[actix_web::test]
async fn a_widget_sign_in_for_staff_elsewhere_or_an_operator_changes_nothing_account_wide() {
    use backend::repository::widget_visitors::{resolve, Visitor};
    let s = setup();
    let dir = tempfile::tempdir().expect("dir");
    let app = portal_app!(s.pool, s.a, dir.path());
    for (n, person) in [&s.staff_of_b, &s.operator].into_iter().enumerate() {
        let mut conn = s.pool.get().expect("conn");
        let email = backend::repository::addresses::own_address(&mut conn, person.uuid)
            .expect("read")
            .expect("own address");
        let sub = format!("site-{n}");
        let signed_in = run_in_workspace(&s.pool, REF, s.a.workspace_id, |c| {
            resolve(
                c,
                s.a.workspace_id,
                &Visitor {
                    sub: &sub,
                    email: &email,
                    name: "Visitor",
                    email_verified: true,
                },
            )
        })
        .expect("resolve");
        assert_eq!(signed_in, Ok(person.uuid), "A maps {email} to the account");

        // The session the widget's exchange opens (`portal::embedded_sign_in`).
        let session = backend::repository::active_sessions::embedded_session(
            &mut conn,
            backend::repository::active_sessions::EmbedHost::Widget,
            person.uuid,
            s.a.workspace_id,
            None,
            None,
        )
        .expect("session");
        let token = backend::utils::jwt::JwtUtils::create_portal_token(
            person,
            s.a.workspace_uuid,
            &session.session_id,
        )
        .expect("token");
        let auth = ("Authorization", format!("Bearer {token}"));
        refused_everywhere!(&app, &mut conn, person.uuid, &auth);
    }
}

/// A requester who signed in with their own password manages their account
/// from the portal, bound to it as the vouched session is.
#[actix_web::test]
async fn a_credential_sign_in_to_the_portal_still_manages_its_account() {
    let s = setup();
    let dir = tempfile::tempdir().expect("dir");
    let app = portal_app!(s.pool, s.a, dir.path());
    let mut conn = s.pool.get().expect("conn");
    let requester = account(
        &mut conn,
        "Credentialed Requester",
        "requester@victim.test",
        &[(s.a.workspace_id, "member")],
    );
    crate::common::give_local_password(&mut conn, requester.uuid);
    // The portal's credential sign-in (`auth::portal_sign_in`).
    let resp = backend::handlers::portal::establish_portal_session(
        &requester,
        s.a.workspace_uuid,
        &test::TestRequest::default().to_http_request(),
        &mut conn,
        ProvenBy::Account,
    )
    .expect("sign in");
    let auth = ("Cookie", cookies_of(&resp));
    for (method, path) in [("GET", ""), ("GET", "/sessions"), ("GET", "/mfa/status")] {
        let status = status_of!(&app, request(method, path, &auth).to_request());
        assert_eq!(status, 200, "{method} /account{path}");
    }
    let resp = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri("/api/portal/account")
            .insert_header(auth.clone())
            .set_json(serde_json::json!({ "name": "Renamed Requester" }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), 200);
    let renamed = backend::repository::users::find_active_by_uuid(&requester.uuid, &mut conn)
        .expect("requester");
    assert_eq!(renamed.name, "Renamed Requester");
}

/// A's own contact signed in by A's sign-in is nobody beyond A: its account
/// page is A's record of it, and stays reachable.
#[actix_web::test]
async fn a_workspace_sign_in_for_its_own_contact_reaches_the_account_page() {
    let s = setup();
    let dir = tempfile::tempdir().expect("dir");
    let app = portal_app!(s.pool, s.a, dir.path());
    let mut conn = s.pool.get().expect("conn");
    let contact = crate::common::insert_contact(
        &mut conn,
        s.a.workspace_id,
        "Contact of A",
        Some("contact@victim.test"),
    );
    let contact =
        backend::repository::users::find_active_by_uuid(&contact, &mut conn).expect("contact");
    let resp = backend::handlers::portal::establish_portal_session(
        &contact,
        s.a.workspace_uuid,
        &test::TestRequest::default().to_http_request(),
        &mut conn,
        ProvenBy::WorkspaceVouch,
    )
    .expect("sign in");
    let auth = ("Cookie", cookies_of(&resp));
    let status = status_of!(&app, request("GET", "", &auth).to_request());
    assert_eq!(status, 200);
    // Its way in is never the workspace's to set.
    let before = account_state(&mut conn, contact.uuid);
    for (method, path) in ACCOUNT_WIDE_ROUTES
        .iter()
        .filter(|r| !PROFILE_ROUTES.contains(r))
    {
        let status = status_of!(&app, request(method, path, &auth).to_request());
        assert_eq!(status, 403, "{method} /account{path}");
    }
    assert_eq!(account_state(&mut conn, contact.uuid), before);
}

/// A sign-in link redeemed through the portal's own route is the
/// workspace's proof (design 3.4), even to an account's own held address:
/// its session reaches no account-wide route.
#[actix_web::test]
async fn a_sign_in_link_to_an_accounts_own_address_opens_a_vouched_session() {
    use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};
    let s = setup();
    let dir = tempfile::tempdir().expect("dir");
    let app = portal_app!(s.pool, s.a, dir.path());
    let mut conn = s.pool.get().expect("conn");
    let person = &s.staff_of_b;
    let issued = ResetTokenUtils::create_reset_token(person.uuid, TokenType::PortalMagicLink);
    backend::repository::reset_tokens::create_reset_token(
        &mut conn,
        &issued.token_hash,
        person.uuid,
        TokenType::PortalMagicLink.as_str(),
        None,
        None,
        issued.expires_at,
        Some(serde_json::json!({ "sent_to": "agent@b.victim.test" })),
    )
    .expect("mint token");
    let resp = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/portal/auth/callback")
            .set_json(serde_json::json!({ "token": issued.raw_token }))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), 200);
    let cookies = resp
        .response()
        .cookies()
        .map(|c| format!("{}={}", c.name(), c.value()))
        .collect::<Vec<_>>()
        .join("; ");
    let auth = ("Cookie", cookies);
    refused_everywhere!(&app, &mut conn, person.uuid, &auth);
}
