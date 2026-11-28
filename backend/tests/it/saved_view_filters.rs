//! A saved ticket view's filter is checked against the shared filter
//! schema (`handlers/saved_views/filter_schema.json`) when it is created or
//! changed, after the caller's permission is: a filter the ticket list
//! can't apply is refused, a view whose stored filter predates the check
//! can still be renamed, and asset views keep a filter of their own shape.

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::RunQueryDsl;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::Claims;
use backend::sync::actor::ActorContext;

use crate::common;

fn claims(user: Uuid) -> Claims {
    let now = chrono::Utc::now().timestamp();
    Claims {
        sub: user.to_string(),
        name: "Someone".to_string(),
        email: "someone@example.com".to_string(),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (now + 3600) as usize,
        iat: now as usize,
        file_path: None,
    }
}

fn supported() -> Value {
    json!({
        "predicate": { "combinator": "AND", "children": [
            { "field": "workflow_state.category", "op": "not_in", "value": ["done", "cancelled", "merged"] }
        ]},
        "quick_filters": [],
        "base_view": "all-active",
        "chips": { "priority": ["high"] },
    })
}

fn unsupported() -> Value {
    json!({
        "predicate": { "combinator": "AND", "children": [
            { "field": "tag_ids", "op": "has", "value": 3 }
        ]},
        "quick_filters": [],
    })
}

fn view(scope: &str, scope_id: Option<String>, filter: Value) -> Value {
    json!({
        "scope": scope,
        "scope_id": scope_id,
        "name": "Mine",
        "shape": { "type": "list" },
        "filter": filter,
    })
}

#[actix_web::test]
async fn a_ticket_filter_the_list_cannot_apply_is_refused_after_the_permission_check() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
    let ws = &seeded.a;
    let pool = db.runtime_pool(4);
    let workspace = WorkspaceContext {
        workspace_id: ws.workspace_id,
        workspace_uuid: ws.workspace_uuid,
        slug: ws.slug.clone(),
        name: ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let app_for = |user: Uuid| {
        let workspace = workspace.clone();
        let claims = claims(user);
        let corr = Uuid::now_v7();
        let actor = ActorContext::user(user, Some(corr)).with_workspace(ws.workspace_id);
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::saved_views::config))
    };
    let admin = http_test::init_service(app_for(ws.admin_uuid)).await;
    let member = http_test::init_service(app_for(ws.member_uuid)).await;
    let mine = Some(ws.admin_uuid.to_string());
    let post = |body: Value| {
        http_test::TestRequest::post()
            .uri("/api/saved-views")
            .set_json(body)
            .to_request()
    };

    // Create: a supported filter saves; an unsupported one is refused.
    let resp =
        http_test::call_service(&admin, post(view("private", mine.clone(), supported()))).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let created: Value = http_test::read_body_json(resp).await;
    let uuid = created["uuid"].as_str().expect("uuid").to_string();
    let resp =
        http_test::call_service(&admin, post(view("private", mine.clone(), unsupported()))).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body = String::from_utf8(http_test::read_body(resp).await.to_vec()).unwrap();
    assert!(body.contains("tag_ids"), "names the part: {body}");

    // A member may not write a workspace view: told so, whatever the filter.
    let resp = http_test::call_service(&member, post(view("workspace", None, unsupported()))).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // An asset view's filter is its own shape and isn't checked.
    let mut asset = view("private", mine.clone(), json!({ "status": ["in_use"] }));
    asset["dataset"] = json!("assets");
    let resp = http_test::call_service(&admin, post(asset)).await;
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Patch: an unsupported filter is refused.
    let patch = |body: Value| {
        http_test::TestRequest::patch()
            .uri(&format!("/api/saved-views/{uuid}"))
            .set_json(body)
            .to_request()
    };
    let resp = http_test::call_service(&admin, patch(json!({ "filter": unsupported() }))).await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // A view stored before the check, with a filter it would now refuse,
    // can still be renamed.
    let updated = diesel::sql_query("UPDATE saved_views SET filter = $1 WHERE uuid = $2")
        .bind::<diesel::sql_types::Jsonb, _>(unsupported())
        .bind::<diesel::sql_types::Uuid, _>(Uuid::parse_str(&uuid).unwrap())
        .execute(&mut db.conn())
        .expect("store an old filter");
    assert_eq!(updated, 1);
    let resp = http_test::call_service(&admin, patch(json!({ "name": "Renamed" }))).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let renamed: Value = http_test::read_body_json(resp).await;
    assert_eq!(renamed["name"], "Renamed");
}
