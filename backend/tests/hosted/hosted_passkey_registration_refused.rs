//! Hosted: passkey registration is refused, as passkey sign-in is. A passkey
//! is a credential, and a credential set is an account event that claims the
//! account's address (`repository::addresses`); hosted accounts are the
//! control plane's, so hosted never reaches the "address in use" (D2) or
//! "couldn't verify" (D4) refusals a self-hosted registration can.
//!
//! Each registration route refuses before it reads a session or the
//! database, so the pool here never connects.
//!
//! Part of the hosted binary rather than `tests/it`: the deployment mode is
//! process-wide environment.

use actix_web::test::TestRequest;
use actix_web::web;
use serde_json::json;

use backend::errors::ApiError;
use backend::handlers::passkeys;

fn unconnected_pool() -> web::Data<backend::db::Pool> {
    web::Data::new(r2d2::Pool::builder().max_size(1).build_unchecked(
        backend::db::ResettingManager::new("postgres://unused@127.0.0.1:1/unused"),
    ))
}

fn refused(result: Result<actix_web::HttpResponse, ApiError>, route: &str) {
    match result {
        Err(ApiError::Forbidden(message)) => {
            assert!(
                message.contains("organisation account"),
                "{route}: {message}"
            )
        }
        Err(other) => panic!("{route}: expected a 403 refusal, got {other:?}"),
        Ok(resp) => panic!("{route}: expected a 403 refusal, got {}", resp.status()),
    }
}

fn credential() -> serde_json::Value {
    json!({
        "id": "credential",
        "rawId": "credential",
        "response": {},
        "type": "public-key",
        "email": "someone@example.test",
        "password": "correct horse battery",
    })
}

#[actix_web::test]
async fn hosted_refuses_every_passkey_registration_route() {
    crate::hosted_env();
    let pool = unconnected_pool();

    refused(
        passkeys::start_passkey_registration(
            // Called directly: the gate a route runs first is past.
            backend::handlers::account::AccountSession,
            TestRequest::default().to_http_request(),
            pool.clone(),
            web::Json(serde_json::from_value(json!({})).expect("start body")),
        )
        .await,
        "start registration",
    );
    refused(
        passkeys::finish_passkey_registration(
            // Called directly: the gate a route runs first is past.
            backend::handlers::account::AccountSession,
            TestRequest::default().to_http_request(),
            pool.clone(),
            web::Json(serde_json::from_value(credential()).expect("finish body")),
        )
        .await,
        "finish registration",
    );
    refused(
        passkeys::start_passkey_setup_login(
            TestRequest::default().to_http_request(),
            pool.clone(),
            web::Json(
                serde_json::from_value(json!({
                    "email": "someone@example.test",
                    "password": "correct horse battery",
                }))
                .expect("setup start body"),
            ),
        )
        .await,
        "start setup registration",
    );
    refused(
        passkeys::finish_passkey_setup_login(
            TestRequest::default().to_http_request(),
            pool,
            web::Json(serde_json::from_value(credential()).expect("setup finish body")),
        )
        .await,
        "finish setup registration",
    );
}
