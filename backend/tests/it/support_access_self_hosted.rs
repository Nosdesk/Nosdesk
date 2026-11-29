//! Self-hosted deployments have no support surface (support-access.md P7):
//! the support routes, the ops routes and the customer's access log all
//! answer 404, whatever credential is presented, as the rest of
//! `/api/internal/v1` does. This binary runs self-hosted.

use actix_web::{test, web, App};

use backend::handlers::{internal_support, internal_workspaces};
use backend::middleware::idempotency_middleware;

#[actix_web::test]
async fn the_support_surface_is_absent_on_self_hosted() {
    assert_ne!(
        std::env::var("NOSDESK_DEPLOYMENT_MODE").as_deref(),
        Ok("hosted"),
        "tests/it runs self-hosted"
    );
    let app = test::init_service(
        App::new().service(
            web::scope("/api/internal/v1")
                .wrap(actix_web::middleware::from_fn(idempotency_middleware))
                .wrap(actix_web::middleware::from_fn(
                    backend::extractors::platform_auth_middleware,
                ))
                .configure(internal_workspaces::config)
                .configure(internal_support::config),
        ),
    )
    .await;

    let mut paths: Vec<String> = internal_support::SUPPORT_ROUTES
        .iter()
        .map(|r| format!("/api/internal/v1/workspaces/acme/support{}", r.path))
        .collect();
    paths.push("/api/internal/v1/workspaces/acme/ops/setup".to_string());
    paths.push("/api/internal/v1/workspaces/acme/support-access-log".to_string());
    for path in paths {
        for auth in [None, Some("Bearer not-a-jwt")] {
            let mut req = test::TestRequest::get().uri(&path);
            if let Some(a) = auth {
                req = req.insert_header(("Authorization", a));
            }
            // The middleware refuses with an error, which a real server
            // renders as its response.
            let status = match test::try_call_service(&app, req.to_request()).await {
                Ok(resp) => resp.status(),
                Err(e) => e.error_response().status(),
            };
            assert_eq!(status, 404, "{path} with {auth:?}");
        }
    }
}
