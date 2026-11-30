//! A sign-in email's link changes nothing when it is opened: mail scanners
//! open every link on delivery. It lands on the portal's sign-in page, and
//! only that page's POST spends the link, signs in and marks the address
//! proven.

use actix_web::dev::Service as _;
use actix_web::{test as http_test, web, App, HttpMessage as _};
use diesel::prelude::*;

use backend::schema::{reset_tokens, user_emails};
use backend::utils::reset_tokens::{ResetTokenUtils, TokenType};

use crate::common::{self, TestDb};
use crate::portal_session::context_of;

#[actix_web::test]
async fn only_the_sign_in_pages_post_spends_the_link_and_proves_the_address() {
    common::ensure_test_keyring();
    let db = TestDb::new();
    let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
    let ws = seeded.a;
    let mut c = db.conn();
    // A requester of the workspace with two addresses there; the link went to
    // the second, not their mail address (design §3.1: the workspace's
    // records are a contact's addresses).
    let person = common::insert_contact(
        &mut c,
        ws.workspace_id,
        "Member",
        Some("member@example.com"),
    );
    diesel::sql_query(
        "INSERT INTO person_addresses (workspace_id, holder, user_uuid, email, kind) \
         VALUES ($1, 'person', $2, 'second@example.com', 'typed')",
    )
    .bind::<diesel::sql_types::Integer, _>(ws.workspace_id)
    .bind::<diesel::sql_types::Uuid, _>(person)
    .execute(&mut c)
    .expect("second address");
    let issued = ResetTokenUtils::create_reset_token(person, TokenType::PortalMagicLink);
    backend::repository::reset_tokens::create_reset_token(
        &mut c,
        &issued.token_hash,
        person,
        TokenType::PortalMagicLink.as_str(),
        None,
        None,
        issued.expires_at,
        Some(serde_json::json!({ "sent_to": "Second@Example.com" })),
    )
    .expect("mint token");
    let pool = db.runtime_pool(4);
    let ctx = context_of(&mut pool.get().expect("conn"), ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(ctx.clone());
                srv.call(req)
            })
            .service(
                web::scope("/api/portal/auth").configure(backend::handlers::portal::auth_config),
            ),
    )
    .await;
    let used = |c: &mut backend::db::DbConnection| -> bool {
        reset_tokens::table
            .find(&issued.token_hash)
            .select(reset_tokens::is_used)
            .first(c)
            .expect("token")
    };
    // A proof in the workspace raises its trust in the address and writes
    // nothing global (design §3.4).
    let trust_here = |c: &mut backend::db::DbConnection, address: &str| -> String {
        use backend::schema::person_addresses as p;
        p::table
            .filter(p::workspace_id.eq(ws.workspace_id))
            .filter(p::email_key.eq(address))
            .select(p::trust)
            .first(c)
            .expect("the workspace's record")
    };
    let proven = |c: &mut backend::db::DbConnection| trust_here(c, "second@example.com") != "none";

    // A scanner (or anyone) opening the link, twice.
    for _ in 0..2 {
        let resp = http_test::call_service(
            &app,
            http_test::TestRequest::get()
                .uri(&format!(
                    "/api/portal/auth/callback?token={}",
                    issued.raw_token
                ))
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), 302);
        let location = resp
            .headers()
            .get("location")
            .expect("location")
            .to_str()
            .expect("ascii");
        assert!(location.contains("/sign-in?token="), "{location}");
        assert!(
            resp.headers().get("set-cookie").is_none(),
            "no session from a GET"
        );
    }
    assert!(!used(&mut c), "opening the link spends nothing");
    assert!(!proven(&mut c), "and proves nothing");

    // The page's Continue.
    let continue_with = |token: &str| {
        http_test::TestRequest::post()
            .uri("/api/portal/auth/callback")
            .set_json(serde_json::json!({ "token": token }))
            .to_request()
    };
    let resp = http_test::call_service(&app, continue_with(&issued.raw_token)).await;
    assert_eq!(resp.status(), 200);
    assert!(
        resp.headers().get_all("set-cookie").count() > 0,
        "a session"
    );
    assert!(used(&mut c));
    assert!(proven(&mut c), "the mailbox the link went to answered");
    assert_eq!(
        trust_here(&mut c, "member@example.com"),
        "none",
        "not the mail address it wasn't sent to"
    );
    let global: i64 = user_emails::table
        .filter(user_emails::user_uuid.eq(person))
        .count()
        .get_result(&mut c)
        .expect("own rows");
    assert_eq!(global, 0, "nothing global");

    let again = http_test::call_service(&app, continue_with(&issued.raw_token)).await;
    assert_eq!(again.status(), 400, "the link works once");
}
