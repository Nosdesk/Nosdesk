//! On Cloud a workspace admin turns the reference rates on: the deployment
//! fetches them anyway, so choosing them asks nothing more of the server.
//!
//! Part of the hosted binary rather than `tests/it`: the deployment mode is
//! process-wide environment.

use crate::common;

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::Claims;
use backend::sync::actor::ActorContext;

async fn call(
    pool: &common::TestPool,
    ws: &common::WorkspaceSeed,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{viewer}@example.com"),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (Utc::now().timestamp() + 3600) as usize,
        iat: Utc::now().timestamp() as usize,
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
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .configure(backend::handlers::regional::config)
                    .configure(backend::handlers::exchange_rates::config),
            ),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let bytes = http_test::read_body(resp).await;
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[actix_web::test]
async fn a_workspace_admin_turns_on_the_reference_rates_on_cloud() {
    crate::hosted_env();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = &seeded.a;

    let (status, regional) = call(
        &pool,
        ws,
        ws.admin_uuid,
        Method::GET,
        "/api/admin/regional",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{regional}");
    let state = &regional["exchange_rates"];
    assert_eq!(state["default_source"], "ecb", "{regional}");
    assert_eq!(state["ecb_needs_platform_admin"], false);

    // The admin is no platform admin, and still chooses them.
    let (status, state) = call(
        &pool,
        ws,
        ws.admin_uuid,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "ecb" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{state}");
    assert_eq!(state["source"], "ecb");
    assert_eq!(state["chosen"], true);

    // A member still chooses nothing.
    let (status, _) = call(
        &pool,
        ws,
        ws.member_uuid,
        Method::PUT,
        "/api/admin/exchange-rates",
        Some(json!({ "source": "off" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
