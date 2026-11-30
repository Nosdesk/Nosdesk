//! Customer-portal session primitive: establishment + the authorization gate.
//!
//! The portal is a separate principal realm. These tests exercise the two
//! security-critical primitives directly (the way `workspace_selection_resolution`
//! exercises the agent gate), independent of the actix middleware that will
//! later wrap them:
//!
//! - `establish_portal_session` sets the three portal cookies.
//! - `authorize_portal_request` admits a portal token only when it is
//!   portal-scoped, bound to the origin's workspace, and the subject is a
//!   member; every other case is a uniform 403.

#![allow(clippy::expect_used)]

use actix_web::test::TestRequest;
use actix_web::HttpMessage as _;
use actix_web::ResponseError as _;

use backend::extractors::WorkspaceContext;
use backend::handlers::portal::{authorize_portal_request, establish_portal_session};
use backend::middleware::cookie_auth::PORTAL_SCOPE;
use backend::models::Claims;
use backend::repository::workspaces::{add_membership, find_by_id, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

pub(crate) fn context_of(
    conn: &mut backend::db::DbConnection,
    workspace_id: i32,
) -> WorkspaceContext {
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

/// Portal-scope claims bound to `workspace_uuid` (or `None` to omit the
/// binding), with the given scope so we can also exercise a non-portal token.
/// Claims for a portal token, naming a live session (whose record holds the
/// session's scope).
fn portal_claims(
    conn: &mut backend::db::DbConnection,
    user_uuid: uuid::Uuid,
    scope: &str,
    workspace_uuid: Option<uuid::Uuid>,
) -> Claims {
    let sid = backend::repository::active_sessions::create_session(
        conn,
        backend::models::NewActiveSession {
            user_uuid,
            device_name: None,
            ip_address: None,
            user_agent: None,
            location: None,
            expires_at: (chrono::Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        },
        backend::models::ProvenBy::Account,
        None,
    )
    .expect("session")
    .session_id;
    Claims {
        sub: user_uuid.to_string(),
        name: "Customer".to_string(),
        email: String::new(),
        platform_role: "user".to_string(),
        scope: scope.to_string(),
        sid: Some(sid.to_string()),
        workspace_uuid,
        exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
        iat: chrono::Utc::now().timestamp() as usize,
        file_path: None,
    }
}

fn status_of(err: &actix_web::Error) -> u16 {
    err.as_response_error().status_code().as_u16()
}

#[test]
fn portal_session_establishment_and_gate() {
    crate::common::ensure_test_keyring();
    let test_db = crate::common::TestDb::new();
    let pool = test_db.pool_with_size(2);

    // acme (the customer's workspace) and other (a different tenant). The
    // customer is a baseline Member of acme only.
    let (acme_id, other_id, customer, stranger_uuid) = {
        let mut conn = pool.get().expect("conn");
        let acme = crate::common::mint_workspace(&mut conn, "acme-portal", "Acme Portal");
        let other = crate::common::mint_workspace(&mut conn, "other-portal", "Other Portal");
        let customer = crate::common::insert_user(&mut conn, "Portal Customer");
        let stranger = crate::common::insert_user(&mut conn, "Portal Stranger");
        (acme, other, customer, stranger.uuid)
    };
    {
        let mut conn = pool.get().expect("conn");
        let actor = ActorContext::user(customer.uuid, None).with_workspace(acme_id);
        with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            add_membership(
                c,
                acme_id,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )?;
            Ok(())
        })
        .expect("add acme membership");
    }

    let acme = {
        let mut conn = pool.get().expect("conn");
        context_of(&mut conn, acme_id)
    };

    // --- establish_portal_session sets the three portal cookies ---
    {
        let mut conn = pool.get().expect("conn");
        let http_req = TestRequest::default().to_http_request();
        let resp = establish_portal_session(
            &customer,
            acme.workspace_uuid,
            &http_req,
            &mut conn,
            backend::models::ProvenBy::Account,
        )
        .expect("establishing a portal session succeeds");
        let names: Vec<String> = resp.cookies().map(|c| c.name().to_string()).collect();
        for expected in ["portal_access", "portal_refresh", "portal_csrf"] {
            assert!(
                names.iter().any(|n| n == expected),
                "missing portal cookie {expected}; got {names:?}"
            );
        }
    }

    // --- authorize: member with a portal token bound to the origin workspace ---
    {
        let mut conn = pool.get().expect("conn");
        let req = TestRequest::default().to_srv_request();
        req.extensions_mut().insert(acme.clone());
        let claims = portal_claims(
            &mut conn,
            customer.uuid,
            PORTAL_SCOPE,
            Some(acme.workspace_uuid),
        );
        let ctx = authorize_portal_request(&req, &mut conn, &claims)
            .expect("member on a matching origin must be authorized");
        assert_eq!(ctx.user_uuid, customer.uuid);
        assert_eq!(ctx.workspace_id, acme_id);
    }

    // --- binding mismatch: token bound to acme, origin serves other ---
    {
        let mut conn = pool.get().expect("conn");
        let other = context_of(&mut pool.get().expect("conn"), other_id);
        let req = TestRequest::default().to_srv_request();
        req.extensions_mut().insert(other);
        let claims = portal_claims(
            &mut conn,
            customer.uuid,
            PORTAL_SCOPE,
            Some(acme.workspace_uuid),
        );
        let err = authorize_portal_request(&req, &mut conn, &claims)
            .expect_err("a token bound to another tenant must be denied");
        assert_eq!(status_of(&err), 403, "binding mismatch must be 403");
    }

    // --- non-member: portal token for the right origin, but not a member ---
    {
        let mut conn = pool.get().expect("conn");
        let req = TestRequest::default().to_srv_request();
        req.extensions_mut().insert(acme.clone());
        let claims = portal_claims(
            &mut conn,
            stranger_uuid,
            PORTAL_SCOPE,
            Some(acme.workspace_uuid),
        );
        let err = authorize_portal_request(&req, &mut conn, &claims)
            .expect_err("a non-member must be denied");
        assert_eq!(status_of(&err), 403, "non-member must be 403");
    }

    // --- non-portal token is refused by the portal gate ---
    {
        let mut conn = pool.get().expect("conn");
        let req = TestRequest::default().to_srv_request();
        req.extensions_mut().insert(acme.clone());
        let claims = portal_claims(&mut conn, customer.uuid, "full", Some(acme.workspace_uuid));
        let err = authorize_portal_request(&req, &mut conn, &claims)
            .expect_err("a non-portal token must not act as a customer");
        assert_eq!(status_of(&err), 403, "non-portal scope must be 403");
    }

    // --- portal token with no workspace binding is refused ---
    {
        let mut conn = pool.get().expect("conn");
        let req = TestRequest::default().to_srv_request();
        req.extensions_mut().insert(acme.clone());
        let claims = portal_claims(&mut conn, customer.uuid, PORTAL_SCOPE, None);
        let err = authorize_portal_request(&req, &mut conn, &claims)
            .expect_err("an unbound portal token must be denied");
        assert_eq!(status_of(&err), 403, "unbound portal token must be 403");
    }

    // --- magic-link token is single-use and resolves to the customer ---
    {
        use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};
        let mut conn = pool.get().expect("conn");
        let token = ResetTokenUtils::create_reset_token(customer.uuid, TokenType::PortalMagicLink);
        backend::repository::reset_tokens::create_reset_token(
            &mut conn,
            &token.token_hash,
            customer.uuid,
            TokenType::PortalMagicLink.as_str(),
            None,
            None,
            token.expires_at,
            None,
        )
        .expect("issue magic-link token");

        let resolved = backend::repository::reset_tokens::validate_and_consume_token(
            &mut conn,
            &token.raw_token,
            TokenType::PortalMagicLink.as_str(),
        )
        .expect("a fresh magic-link token resolves to its user");
        assert_eq!(resolved, customer.uuid, "token resolves to the customer");

        // Single-use: a second consume of the same token fails.
        backend::repository::reset_tokens::validate_and_consume_token(
            &mut conn,
            &token.raw_token,
            TokenType::PortalMagicLink.as_str(),
        )
        .expect_err("a consumed magic-link token cannot be reused");
    }
}

/// A portal refresh token must not be exchangeable for an agent session.
///
/// Portal sign-in mints a portal-scoped ACCESS token but a generic refresh
/// token, stored in the same `refresh_tokens` table the agent app uses. Before
/// the `audience` column existed the two were byte-identical, so
/// `POST /api/auth/refresh` would look a portal token up by hash and mint a
/// full staff session. The refresh cookie is Path-scoped to the portal endpoint,
/// but that handler also reads the token from the request body, so a customer
/// could copy their own cookie out of devtools and escalate.
///
/// This pins the property the handler's equality check depends on: what portal
/// sign-in writes is not what the agent endpoint accepts.
#[test]
fn portal_refresh_tokens_are_not_agent_credentials() {
    use backend::models::{REFRESH_AUDIENCE_AGENT, REFRESH_AUDIENCE_PORTAL};
    use backend::schema::refresh_tokens;
    use diesel::prelude::*;

    crate::common::ensure_test_keyring();
    let test_db = crate::common::TestDb::new();
    let pool = test_db.pool_with_size(2);

    let (workspace_id, customer) = {
        let mut conn = pool.get().expect("conn");
        let ws = crate::common::mint_workspace(&mut conn, "acme-realm", "Acme Realm");
        let customer = crate::common::insert_user(&mut conn, "Realm Customer");
        (ws, customer)
    };
    {
        let mut conn = pool.get().expect("conn");
        let actor = ActorContext::user(customer.uuid, None).with_workspace(workspace_id);
        with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            add_membership(
                c,
                workspace_id,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )?;
            Ok(())
        })
        .expect("add membership");
    }

    let workspace_uuid = {
        let mut conn = pool.get().expect("conn");
        context_of(&mut conn, workspace_id).workspace_uuid
    };

    {
        let mut conn = pool.get().expect("conn");
        let http_req = TestRequest::default().to_http_request();
        establish_portal_session(
            &customer,
            workspace_uuid,
            &http_req,
            &mut conn,
            backend::models::ProvenBy::Account,
        )
        .expect("establishing a portal session succeeds");
    }

    let stored: Vec<String> = {
        let mut conn = pool.get().expect("conn");
        refresh_tokens::table
            .filter(refresh_tokens::user_uuid.eq(customer.uuid))
            .select(refresh_tokens::audience)
            .load(&mut conn)
            .expect("load refresh tokens")
    };

    assert!(
        !stored.is_empty(),
        "portal sign-in should store a refresh token"
    );
    for audience in &stored {
        assert_eq!(
            audience, REFRESH_AUDIENCE_PORTAL,
            "portal sign-in must mark its refresh token as portal-realm"
        );
        // The agent refresh endpoint accepts only an exact match on the agent
        // realm, so this inequality is what stops the exchange.
        assert_ne!(
            audience, REFRESH_AUDIENCE_AGENT,
            "a portal token must never satisfy the agent endpoint's realm check"
        );
    }
}

/// Both refresh endpoints share one rotation core, so the realm check is
/// symmetric: neither realm's token works at the other's endpoint.
///
/// The portal route exists now (its cookie was always `Path`-scoped to it), so
/// portal sessions rotate instead of dying at the 15-minute access cookie. This
/// asserts the property that makes adding that route safe: the audience stored
/// at sign-in is the portal realm, and the agent endpoint accepts only its own.
#[test]
fn the_two_realms_mint_distinguishable_refresh_tokens() {
    use backend::models::{REFRESH_AUDIENCE_AGENT, REFRESH_AUDIENCE_PORTAL};
    use backend::schema::refresh_tokens;
    use diesel::prelude::*;

    crate::common::ensure_test_keyring();
    let test_db = crate::common::TestDb::new();
    let pool = test_db.pool_with_size(2);

    let (workspace_id, customer) = {
        let mut conn = pool.get().expect("conn");
        let ws = crate::common::mint_workspace(&mut conn, "acme-symmetry", "Acme Symmetry");
        let customer = crate::common::insert_user(&mut conn, "Symmetry Customer");
        (ws, customer)
    };
    {
        let mut conn = pool.get().expect("conn");
        let actor = ActorContext::user(customer.uuid, None).with_workspace(workspace_id);
        with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            add_membership(
                c,
                workspace_id,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )?;
            Ok(())
        })
        .expect("add membership");
    }

    let workspace_uuid = {
        let mut conn = pool.get().expect("conn");
        context_of(&mut conn, workspace_id).workspace_uuid
    };
    {
        let mut conn = pool.get().expect("conn");
        let http_req = TestRequest::default().to_http_request();
        establish_portal_session(
            &customer,
            workspace_uuid,
            &http_req,
            &mut conn,
            backend::models::ProvenBy::Account,
        )
        .expect("portal session");
    }

    let audiences: Vec<String> = {
        let mut conn = pool.get().expect("conn");
        refresh_tokens::table
            .filter(refresh_tokens::user_uuid.eq(customer.uuid))
            .select(refresh_tokens::audience)
            .load(&mut conn)
            .expect("load")
    };

    assert!(!audiences.is_empty());
    assert!(
        audiences.iter().all(|a| a == REFRESH_AUDIENCE_PORTAL),
        "portal sign-in must mint portal-realm refresh tokens, got {audiences:?}"
    );
    assert!(
        audiences.iter().all(|a| a != REFRESH_AUDIENCE_AGENT),
        "and none of them may satisfy the agent endpoint"
    );
}

/// A portal refresh cookie is a bearer credential. Replayed at another
/// tenant's origin it must not mint a session there, and it must not be spent
/// in the attempt: the refusal has to land before the family rotates, or a
/// customer's own cookie could be burned by anyone who copies it.
#[test]
fn a_portal_refresh_cookie_is_refused_at_another_tenants_origin() {
    use actix_web::cookie::Cookie;
    use backend::handlers::portal::refresh_portal_session;
    use backend::schema::refresh_tokens;
    use backend::utils::cookies::PORTAL_REFRESH_TOKEN_COOKIE;
    use diesel::prelude::*;

    crate::common::ensure_test_keyring();
    let test_db = crate::common::TestDb::new();
    let pool = test_db.pool_with_size(2);

    let (home, foreign, customer) = {
        let mut conn = pool.get().expect("conn");
        let home = crate::common::mint_workspace(&mut conn, "acme-home", "Acme Home");
        let foreign = crate::common::mint_workspace(&mut conn, "acme-foreign", "Acme Foreign");
        let customer = crate::common::insert_user(&mut conn, "Replay Customer");
        (home, foreign, customer)
    };
    {
        let mut conn = pool.get().expect("conn");
        let actor = ActorContext::user(customer.uuid, None).with_workspace(home);
        with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            add_membership(
                c,
                home,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )?;
            Ok(())
        })
        .expect("add membership");
    }

    // Sign in at the home workspace and keep the refresh cookie it hands back.
    let refresh_raw = {
        let mut conn = pool.get().expect("conn");
        let home_uuid = context_of(&mut conn, home).workspace_uuid;
        let http_req = TestRequest::default().to_http_request();
        let response = establish_portal_session(
            &customer,
            home_uuid,
            &http_req,
            &mut conn,
            backend::models::ProvenBy::Account,
        )
        .expect("portal session");
        response
            .cookies()
            .find(|c| c.name() == PORTAL_REFRESH_TOKEN_COOKIE)
            .expect("refresh cookie")
            .value()
            .to_string()
    };

    // Present it at the foreign workspace's origin, where the customer is not
    // a member.
    let foreign_ctx = {
        let mut conn = pool.get().expect("conn");
        context_of(&mut conn, foreign)
    };
    let request = TestRequest::default()
        .cookie(Cookie::new(
            backend::utils::cookies::cookie_name(PORTAL_REFRESH_TOKEN_COOKIE),
            refresh_raw.clone(),
        ))
        .to_http_request();
    request.extensions_mut().insert(foreign_ctx);

    let response = actix_web::rt::System::new()
        .block_on(refresh_portal_session(
            actix_web::web::Data::new(pool.clone()),
            request,
        ))
        .unwrap_or_else(|e| e.error_response());
    assert_eq!(
        response.status().as_u16(),
        401,
        "a non-member must not be handed a session for this workspace"
    );

    let spent: Vec<bool> = {
        let mut conn = pool.get().expect("conn");
        refresh_tokens::table
            .filter(refresh_tokens::user_uuid.eq(customer.uuid))
            .select(refresh_tokens::is_used)
            .load(&mut conn)
            .expect("load")
    };
    assert_eq!(spent.len(), 1, "the refusal must not have minted anything");
    assert!(
        !spent[0],
        "and it must not have consumed the customer's own credential"
    );
}

/// Portal sign-in runs before any workspace is pinned. Under the production
/// runtime role (NOBYPASSRLS) an unpinned `workspace_members` read sees no
/// rows, which silently turned every magic-link request into a no-op. The
/// membership check has to pin itself.
#[test]
fn membership_check_sees_the_member_under_the_runtime_role_unpinned() {
    use diesel::prelude::*;
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool();
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "portalrls", "Portal RLS");
    let customer = crate::common::insert_user(&mut conn, "Customer");
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(ws),
        |c| {
            add_membership(
                c,
                ws,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("add membership");

    // Production shape: runtime role, no workspace pin.
    diesel::sql_query("SET ROLE nosdesk_app")
        .execute(&mut conn)
        .expect("set role");
    diesel::sql_query("SELECT set_config('app.workspace_id', '', false)")
        .execute(&mut conn)
        .expect("clear pin");

    let unpinned = backend::repository::workspaces::membership(&mut conn, ws, customer.uuid)
        .expect("unpinned read");
    assert!(
        unpinned.is_none(),
        "RLS hides membership from an unpinned read"
    );
    assert!(backend::middleware::cookie_auth::is_workspace_member(
        &mut conn,
        ws,
        customer.uuid
    ));

    diesel::sql_query("RESET ROLE")
        .execute(&mut conn)
        .expect("reset role");
}

/// `staff_seat_holders` answers "staff in any workspace" from a tenant
/// connection, where `workspace_members` is RLS-hidden, without elevating it.
#[test]
fn staff_seat_holders_sees_across_workspaces_under_the_runtime_role() {
    use diesel::prelude::*;
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool();
    let mut conn = pool.get().expect("conn");
    let other = crate::common::mint_workspace(&mut conn, "otherws", "Other");
    let agent = crate::common::insert_user(&mut conn, "Agent elsewhere");
    let requester = crate::common::insert_user(&mut conn, "Requester");
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(other),
        |c| {
            add_membership(
                c,
                other,
                agent.uuid,
                "agent",
                SeatWriteAuthority::ControlPlane,
            )?;
            add_membership(
                c,
                other,
                requester.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("seed");

    diesel::sql_query("SET ROLE nosdesk_app")
        .execute(&mut conn)
        .expect("role");
    diesel::sql_query("SELECT set_config('app.workspace_id', '1', false)")
        .execute(&mut conn)
        .expect("pin another workspace");
    let found = backend::repository::workspaces::staff_seat_holders(
        &mut conn,
        &[agent.uuid, requester.uuid],
    )
    .expect("lookup");
    assert!(found.contains(&agent.uuid), "staff in another workspace");
    assert!(!found.contains(&requester.uuid), "a requester is not staff");
    let role: String = diesel::sql_query("SELECT current_user AS role")
        .get_result::<RoleRow>(&mut conn)
        .expect("role")
        .role;
    assert_eq!(role, "nosdesk_app", "the caller's role is not elevated");
    diesel::sql_query("RESET ROLE")
        .execute(&mut conn)
        .expect("reset");
}

#[derive(diesel::QueryableByName)]
struct RoleRow {
    #[diesel(sql_type = diesel::sql_types::Text)]
    role: String,
}

/// A ticket in `workspace`, numbered within it.
fn seed_ticket(
    conn: &mut backend::db::DbConnection,
    workspace: i32,
    title: &str,
) -> backend::models::Ticket {
    use diesel::RunQueryDsl as _;
    with_actor_context(
        conn,
        &ActorContext::system("test:seed").with_workspace(workspace),
        |c| {
            backend::services::seed::seed_workspace_defaults(c, None)?;
            let state = backend::repository::workflow_states::default_state(c)?;
            diesel::insert_into(backend::schema::tickets::table)
                .values(&backend::models::NewTicket {
                    title: title.to_string(),
                    workflow_state_id: state.id,
                    ..Default::default()
                })
                .get_result(c)
        },
    )
    .expect("ticket")
}

pub(crate) fn link_server(
    pool: &crate::common::TestPool,
    ctx: WorkspaceContext,
) -> actix_test::TestServer {
    use actix_web::dev::Service;
    use actix_web::{web, App};
    let pool = pool.clone();
    actix_test::start(move || {
        let ctx = ctx.clone();
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(ctx.clone());
                srv.call(req)
            })
            .route(
                "/api/portal/auth/ticket",
                web::get().to(backend::handlers::portal::ticket_link_callback),
            )
    })
}

/// The "View request" link in a requester email signs its requester in and
/// opens the ticket by its number (the link signs its id); a forged link, or
/// one for someone no longer a member, lands on sign-in instead, and one for a
/// ticket since deleted opens the request list.
#[actix_web::test]
async fn a_view_request_link_signs_the_requester_in_and_opens_the_ticket() {
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "linkws", "Link WS");
    let customer = crate::common::insert_user(&mut conn, "Customer");
    let stranger = crate::common::insert_user(&mut conn, "Stranger");
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(ws),
        |c| {
            add_membership(
                c,
                ws,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("membership");
    // A ticket elsewhere first, so this workspace's ticket has an id that
    // differs from its number.
    let other = crate::common::mint_workspace(&mut conn, "linkother", "Other WS");
    seed_ticket(&mut conn, other, "Elsewhere");
    let ticket = seed_ticket(&mut conn, ws, "Printer jammed");
    assert_ne!(ticket.id, ticket.number);
    let ctx = context_of(&mut conn, ws);
    let srv = link_server(&pool, ctx);
    let client = awc::Client::builder().disable_redirects().finish();
    let open = |token: String| {
        client
            .get(srv.url(&format!("/api/portal/auth/ticket?t={token}")))
            .send()
    };

    let good = backend::utils::portal_ticket_link::sign(&mut conn, ws, customer.uuid, ticket.id)
        .expect("sign");
    let resp = open(good.clone()).await.expect("send");
    assert_eq!(resp.status(), 302);
    assert_eq!(
        resp.headers().get("location").unwrap(),
        backend::handlers::portal::portal_path(&format!("/tickets/{}", ticket.number)).as_str()
    );
    assert!(
        resp.cookies()
            .expect("cookies")
            .iter()
            .any(|c| c.name().contains("portal_access")),
        "signed in"
    );

    let forged = good.replacen(
        &format!(".{}.", ticket.id),
        &format!(".{}.", ticket.id + 1),
        1,
    );
    assert_ne!(forged, good);
    let resp = open(forged).await.expect("send");
    assert_eq!(
        resp.headers().get("location").unwrap(),
        backend::handlers::portal::portal_path("/login?signin_error=1").as_str()
    );

    let not_member =
        backend::utils::portal_ticket_link::sign(&mut conn, ws, stranger.uuid, ticket.id)
            .expect("sign");
    let resp = open(not_member).await.expect("send");
    assert_eq!(
        resp.headers().get("location").unwrap(),
        backend::handlers::portal::portal_path("/login?signin_error=1").as_str()
    );

    let gone = backend::utils::portal_ticket_link::sign(&mut conn, ws, customer.uuid, i32::MAX)
        .expect("sign");
    let resp = open(gone).await.expect("send");
    assert_eq!(
        resp.headers().get("location").unwrap(),
        backend::handlers::portal::portal_path("/tickets").as_str()
    );

    // Signing the customer out everywhere ends the links already sent, and a
    // link sent afterwards works.
    backend::repository::active_sessions::revoke_all_sessions(&mut conn, &customer.uuid)
        .expect("sign out everywhere");
    let resp = open(good).await.expect("send");
    assert_eq!(
        resp.headers().get("location").unwrap(),
        backend::handlers::portal::portal_path("/login?signin_error=1").as_str(),
        "a link sent before signing out everywhere"
    );
    let fresh = backend::utils::portal_ticket_link::sign(&mut conn, ws, customer.uuid, ticket.id)
        .expect("sign");
    let resp = open(fresh).await.expect("send");
    assert_eq!(
        resp.headers().get("location").unwrap(),
        backend::handlers::portal::portal_path(&format!("/tickets/{}", ticket.number)).as_str()
    );
}

fn code_server(pool: &crate::common::TestPool, ctx: WorkspaceContext) -> actix_test::TestServer {
    use actix_web::dev::Service;
    use actix_web::{web, App};
    let pool = pool.clone();
    actix_test::start(move || {
        let ctx = ctx.clone();
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(ctx.clone());
                srv.call(req)
            })
            .route(
                "/api/portal/auth/code",
                web::post().to(backend::handlers::portal::sign_in_with_code),
            )
    })
}

fn issue_code(conn: &mut backend::db::DbConnection, user: uuid::Uuid, code: &str) -> String {
    use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};
    let issued = ResetTokenUtils::create_reset_token(user, TokenType::PortalMagicLink);
    backend::repository::reset_tokens::create_reset_token(
        conn,
        &issued.token_hash,
        user,
        TokenType::PortalMagicLink.as_str(),
        None,
        None,
        issued.expires_at,
        Some(serde_json::json!({
            "code_hash": backend::handlers::portal::sign_in_code_hash(user, code),
            "attempts": 0,
        })),
    )
    .expect("token");
    issued.token_hash
}

/// The 6-digit code from the sign-in email signs a member in once; wrong codes
/// are counted and five disable it (the emailed link stays usable); a non-member
/// looks like a wrong code.
#[actix_web::test]
async fn the_sign_in_code_signs_in_once_and_dies_after_five_wrong_tries() {
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "codews", "Code WS");
    let customer = backend::repository::user_helpers::create_user_with_email(
        backend::models::NewUser {
            uuid: uuid::Uuid::now_v7(),
            name: "Customer".into(),
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: None,
            claim_reason: Some("fixture".to_string()),
        },
        backend::models::WorkspaceRole::Member,
        "customer@example.com".into(),
        true,
        Some("test".into()),
        &mut conn,
        None,
        SeatWriteAuthority::ControlPlane,
    )
    .and_then(|o| o.into_created())
    .expect("customer")
    .0;
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(ws),
        |c| {
            add_membership(
                c,
                ws,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("membership");
    let srv = code_server(&pool, context_of(&mut conn, ws));
    let client = awc::Client::new();
    let post = |email: &str, code: &str| {
        client
            .post(srv.url("/api/portal/auth/code"))
            .send_json(&serde_json::json!({ "email": email, "code": code }))
    };

    let _ = issue_code(&mut conn, customer.uuid, "123456");
    let resp = post("customer@example.com", "123 456").await.expect("send");
    assert_eq!(resp.status(), 200, "the right code, spaced as in the email");
    assert!(resp
        .cookies()
        .expect("cookies")
        .iter()
        .any(|c| c.name().contains("portal_access")));
    assert_eq!(
        post("customer@example.com", "123456")
            .await
            .expect("send")
            .status(),
        400,
        "spent"
    );

    let link_hash = issue_code(&mut conn, customer.uuid, "654321");
    for _ in 0..5 {
        assert_eq!(
            post("customer@example.com", "000000")
                .await
                .expect("send")
                .status(),
            400
        );
    }
    assert_eq!(
        post("customer@example.com", "654321")
            .await
            .expect("send")
            .status(),
        400,
        "five wrong tries disable the code"
    );
    let link = backend::repository::reset_tokens::find_token_by_hash(&mut conn, &link_hash)
        .expect("token");
    assert!(
        !link.is_used,
        "the emailed link still works: guessing can't burn it"
    );

    assert_eq!(
        post("nobody@example.com", "123456")
            .await
            .expect("send")
            .status(),
        400
    );
}

/// Wrong codes sent all at once are each counted before they're compared, so
/// no more than five are ever checked and the right code then fails.
#[actix_web::test]
async fn sign_in_code_guesses_sent_at_once_get_five_tries_in_all() {
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(8);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "racews", "Race WS");
    let customer = backend::repository::user_helpers::create_user_with_email(
        backend::models::NewUser {
            uuid: uuid::Uuid::now_v7(),
            name: "Customer".into(),
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: None,
            claim_reason: Some("fixture".to_string()),
        },
        backend::models::WorkspaceRole::Member,
        "racer@example.com".into(),
        true,
        Some("test".into()),
        &mut conn,
        None,
        SeatWriteAuthority::ControlPlane,
    )
    .and_then(|o| o.into_created())
    .expect("customer")
    .0;
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(ws),
        |c| {
            add_membership(
                c,
                ws,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("membership");
    let srv = code_server(&pool, context_of(&mut conn, ws));
    let client = awc::Client::new();
    let post = |code: &'static str| {
        client
            .post(srv.url("/api/portal/auth/code"))
            .send_json(&serde_json::json!({ "email": "racer@example.com", "code": code }))
    };

    let hash = issue_code(&mut conn, customer.uuid, "654321");
    let guesses = futures::future::join_all((0..20).map(|_| post("000000"))).await;
    assert!(guesses
        .into_iter()
        .all(|r| r.expect("send").status() == 400));
    let token =
        backend::repository::reset_tokens::find_token_by_hash(&mut conn, &hash).expect("token");
    let meta = token.metadata.expect("metadata");
    assert_eq!(meta["attempts"], serde_json::json!(5), "{meta}");
    assert!(meta["code_hash"].is_null(), "{meta}");
    assert_eq!(post("654321").await.expect("send").status(), 400);
}

fn requested_ticket(
    conn: &mut backend::db::DbConnection,
    workspace: i32,
    requester: uuid::Uuid,
    title: &str,
) -> backend::models::Ticket {
    use diesel::RunQueryDsl as _;
    with_actor_context(
        conn,
        &ActorContext::system("test:seed").with_workspace(workspace),
        |c| {
            backend::services::seed::seed_workspace_defaults(c, None)?;
            let state = backend::repository::workflow_states::default_state(c)?;
            diesel::insert_into(backend::schema::tickets::table)
                .values(&backend::models::NewTicket {
                    title: title.to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(requester),
                    ..Default::default()
                })
                .get_result(c)
        },
    )
    .expect("ticket")
}

/// The link callback, refresh, and the authenticated portal API.
fn portal_server(
    pool: &crate::common::TestPool,
    ctx: WorkspaceContext,
    dir: &std::path::Path,
) -> actix_test::TestServer {
    use actix_web::dev::Service;
    use actix_web::middleware::from_fn;
    use actix_web::{web, App};
    use backend::utils::storage::{create_storage, StorageConfig};
    let pool = pool.clone();
    let storage = create_storage(StorageConfig::Local {
        base_path: dir.join("files").to_string_lossy().into_owned(),
    });
    let search = std::sync::Arc::new(
        backend::services::search::SearchService::new(&dir.join("search"), &pool)
            .expect("init search"),
    );
    actix_test::start(move || {
        let ctx = ctx.clone();
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(storage.clone()))
            .app_data(web::Data::new(search.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(ctx.clone());
                srv.call(req)
            })
            .route(
                "/api/portal/auth/ticket",
                web::get().to(backend::handlers::portal::ticket_link_callback),
            )
            .route(
                "/api/portal/auth/refresh",
                web::post().to(backend::handlers::portal::refresh_portal_session),
            )
            .service(
                web::scope("/api/portal")
                    .wrap(from_fn(backend::handlers::portal::portal_auth_middleware))
                    .configure(backend::handlers::portal::config),
            )
    })
}

/// The cookies a response set, as a `Cookie` request header.
fn cookie_header(resp: &awc::ClientResponse<impl futures::Stream>) -> String {
    resp.cookies()
        .expect("cookies")
        .iter()
        .map(|c| format!("{}={}", c.name(), c.value()))
        .collect::<Vec<_>>()
        .join("; ")
}

/// A session opened from a "View request" link reaches that ticket alone, and
/// keeps that limit across a refresh; signing in reaches every request.
#[actix_web::test]
async fn a_links_session_reaches_only_its_ticket() {
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(6);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "scopews", "Scope WS");
    let customer = crate::common::insert_user(&mut conn, "Scoped Customer");
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(ws),
        |c| {
            add_membership(
                c,
                ws,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("membership");
    let linked = requested_ticket(&mut conn, ws, customer.uuid, "Printer jammed");
    let other = requested_ticket(&mut conn, ws, customer.uuid, "Laptop slow");
    let ctx = context_of(&mut conn, ws);
    let dir = tempfile::tempdir().expect("server dir");
    let srv = portal_server(&pool, ctx.clone(), dir.path());
    let client = awc::Client::builder().disable_redirects().finish();

    let token = backend::utils::portal_ticket_link::sign(&mut conn, ws, customer.uuid, linked.id)
        .expect("sign");
    let resp = client
        .get(srv.url(&format!("/api/portal/auth/ticket?t={token}")))
        .send()
        .await
        .expect("open link");
    assert_eq!(resp.status(), 302);
    let cookies = cookie_header(&resp);

    let get = |path: &str, cookies: &str| {
        client
            .get(srv.url(path))
            .insert_header(("Cookie", cookies.to_string()))
            .send()
    };
    let listed = |cookies: String| {
        let req = get("/api/portal/tickets", &cookies);
        async move {
            let mut resp = req.await.expect("list");
            assert_eq!(resp.status(), 200);
            let rows: serde_json::Value = resp.json().await.expect("json");
            let mut ids: Vec<i64> = rows
                .as_array()
                .expect("array")
                .iter()
                .filter_map(|t| t["id"].as_i64())
                .collect();
            ids.sort_unstable();
            ids
        }
    };

    assert_eq!(listed(cookies.clone()).await, vec![linked.id as i64]);
    let resp = get(&format!("/api/portal/tickets/{}", linked.id), &cookies)
        .await
        .expect("get linked");
    assert_eq!(resp.status(), 200);
    let resp = get(&format!("/api/portal/tickets/{}", other.id), &cookies)
        .await
        .expect("get other");
    assert_eq!(
        resp.status(),
        404,
        "their other request is outside the link's session"
    );
    let resp = client
        .post(srv.url("/api/portal/tickets"))
        .insert_header(("Cookie", cookies.clone()))
        .send_json(&serde_json::json!({ "title": "A new one", "description": "Hello" }))
        .await
        .expect("create");
    assert_eq!(resp.status(), 403, "a new request needs a full sign-in");
    let mut resp = get("/api/portal/me", &cookies).await.expect("me");
    let me: serde_json::Value = resp.json().await.expect("json");
    assert_eq!(me["scope"]["kind"], "ticket", "{me}");
    assert_eq!(me["scope"]["ticket_number"], linked.number, "{me}");

    // A refreshed token keeps the limit: it lives on the session.
    let resp = client
        .post(srv.url("/api/portal/auth/refresh"))
        .insert_header(("Cookie", cookies.clone()))
        .send()
        .await
        .expect("refresh");
    assert_eq!(resp.status(), 200);
    let refreshed = cookie_header(&resp);
    assert_eq!(listed(refreshed).await, vec![linked.id as i64]);

    // Signing in reaches every request.
    let http_req = actix_web::test::TestRequest::default().to_http_request();
    let full = backend::handlers::portal::establish_portal_session(
        &customer,
        ctx.workspace_uuid,
        &http_req,
        &mut conn,
        backend::models::ProvenBy::Account,
    )
    .expect("sign in");
    let full_cookies = full
        .cookies()
        .map(|c| format!("{}={}", c.name(), c.value()))
        .collect::<Vec<_>>()
        .join("; ");
    let mut both = vec![linked.id as i64, other.id as i64];
    both.sort_unstable();
    assert_eq!(listed(full_cookies).await, both);
}

/// Signing out everywhere else ends a link's session: its next request and
/// its refresh are both 401, so the portal sends the browser to sign in.
#[actix_web::test]
async fn signing_out_other_sessions_ends_a_links_session() {
    crate::common::ensure_test_keyring();
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(6);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "endlink", "End Link");
    let customer = crate::common::insert_user(&mut conn, "Ended Customer");
    with_actor_context(
        &mut conn,
        &ActorContext::system("test:seed").with_workspace(ws),
        |c| {
            add_membership(
                c,
                ws,
                customer.uuid,
                "member",
                SeatWriteAuthority::ControlPlane,
            )
        },
    )
    .expect("membership");
    let ticket = requested_ticket(&mut conn, ws, customer.uuid, "Printer jammed");
    let ctx = context_of(&mut conn, ws);
    let dir = tempfile::tempdir().expect("server dir");
    let srv = portal_server(&pool, ctx.clone(), dir.path());
    let client = awc::Client::builder().disable_redirects().finish();

    let token = backend::utils::portal_ticket_link::sign(&mut conn, ws, customer.uuid, ticket.id)
        .expect("sign");
    let resp = client
        .get(srv.url(&format!("/api/portal/auth/ticket?t={token}")))
        .send()
        .await
        .expect("open link");
    assert_eq!(resp.status(), 302);
    let cookies = cookie_header(&resp);

    // Signed in elsewhere, they sign out every other session.
    let kept = backend::repository::active_sessions::create_session(
        &mut conn,
        backend::models::NewActiveSession {
            user_uuid: customer.uuid,
            device_name: None,
            ip_address: None,
            user_agent: None,
            location: None,
            expires_at: (chrono::Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        },
        backend::models::ProvenBy::Account,
        None,
    )
    .expect("session")
    .session_id;
    backend::repository::active_sessions::revoke_other_sessions_by_uuid(
        &mut conn,
        &customer.uuid,
        &kept,
    )
    .expect("sign out others");

    let resp = client
        .get(srv.url(&format!("/api/portal/tickets/by-number/{}", ticket.number)))
        .insert_header(("Cookie", cookies.clone()))
        .send()
        .await
        .expect("request");
    assert_eq!(resp.status(), 401, "the request");
    let resp = client
        .post(srv.url("/api/portal/auth/refresh"))
        .insert_header(("Cookie", cookies))
        .send()
        .await
        .expect("refresh");
    assert_eq!(resp.status(), 401, "the refresh");
}

/// Self-hosted, the portal's sign-in page links to the password sign-in: the
/// portal shares the agent app's origin, and a requester the admin gave a
/// password has no other way in when the server can't send email.
#[actix_web::test]
async fn the_self_hosted_portal_offers_password_sign_in() {
    let db = crate::common::TestDb::new();
    let pool = db.pool_with_size(2);
    let mut conn = pool.get().expect("conn");
    let ws = crate::common::mint_workspace(&mut conn, "ssoinfo", "SSO info");
    let req = TestRequest::default().to_http_request();
    req.extensions_mut().insert(context_of(&mut conn, ws));
    let resp =
        backend::handlers::portal_sso::sso_info(req, actix_web::web::Data::new(pool.clone())).await;
    let body: serde_json::Value = serde_json::from_slice(
        &actix_web::body::to_bytes(resp.into_body())
            .await
            .expect("body"),
    )
    .expect("json");
    assert_eq!(
        body,
        serde_json::json!({ "enabled": false, "password": true })
    );
}
