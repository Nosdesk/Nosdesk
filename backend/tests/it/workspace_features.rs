//! Workspace shape (F1): the resolver, the admin write and what it refuses,
//! the audit row each choice writes, the read route, and the shape in the
//! sync meta and every delta, with `sla_enabled` following SLA's state.
//! The archive's carry is in `portability_round_trip`; what SLA off does is
//! in `sla_off`.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use diesel::sql_types::Text;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, Feature, FeatureState};
use backend::repository::workspace_features as features;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:workspace_features";

pub struct Fixture {
    pub pool: TestPool,
    pub ws: WorkspaceSeed,
    pub agent: Uuid,
}

pub fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(6);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent");
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("seat the agent");
    Fixture { pool, ws, agent }
}

pub fn in_ws<T>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, op).expect("run in the workspace")
}

/// Send `method uri` with `body` as `viewer` in workspace A, signed in. The
/// body comes back as text, which a bootstrap stream is.
pub async fn call(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{viewer}@example.com"),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (chrono::Utc::now().timestamp() + 3600) as usize,
        iat: chrono::Utc::now().timestamp() as usize,
        file_path: None,
    };
    let workspace = WorkspaceContext {
        workspace_id: f.ws.workspace_id,
        workspace_uuid: f.ws.workspace_uuid,
        slug: f.ws.slug.clone(),
        name: f.ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(f.ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(
                web::scope("/api")
                    .configure(backend::handlers::workspace_features::config)
                    .configure(backend::handlers::sla::config)
                    .configure(backend::handlers::sync::config),
            ),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8 body");
    (status, body)
}

pub async fn call_json(
    f: &Fixture,
    viewer: Uuid,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (status, text) = call(f, viewer, method, uri, body).await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

/// `PATCH /api/admin/workspace/features` as the workspace's admin.
pub async fn set(f: &Fixture, feature: &str, state: &str) -> (StatusCode, Value) {
    call_json(
        f,
        f.ws.admin_uuid,
        Method::PATCH,
        "/api/admin/workspace/features",
        Some(json!({ "feature": feature, "state": state })),
    )
    .await
}

/// The feature's row in an admin view.
fn row<'a>(view: &'a Value, key: &str) -> &'a Value {
    view["features"]
        .as_array()
        .and_then(|rows| rows.iter().find(|r| r["key"] == key))
        .unwrap_or_else(|| panic!("{key} in {view}"))
}

#[derive(QueryableByName)]
struct AuditRow {
    #[diesel(sql_type = Text)]
    pk_text: String,
    #[diesel(sql_type = Text)]
    op: String,
}

fn audit_rows(f: &Fixture) -> Vec<(String, String)> {
    in_ws(f, |c| {
        diesel::sql_query(
            "SELECT pk_text, op::text AS op FROM audit_log \
             WHERE table_name = 'workspace_features' ORDER BY id",
        )
        .load::<AuditRow>(c)
    })
    .into_iter()
    .map(|r| (r.pk_text, r.op))
    .collect()
}

/// An admin tucks an area away and turns an engine off; the choice is
/// audited once, a repeat writes nothing, a state the feature doesn't take
/// and an unknown feature are refused, and only an admin may write.
#[actix_web::test]
async fn an_admin_sets_a_feature_and_each_choice_is_audited_once() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let before = audit_rows(&f).len();

    let (status, view) = set(&f, "projects", "tucked").await;
    assert_eq!(status, StatusCode::OK, "{view}");
    let projects = row(&view, "projects");
    assert_eq!(projects["state"], "tucked");
    assert_eq!(projects["kind"], "area");
    assert_eq!(projects["default"], "shown");
    assert_eq!(projects["states"], json!(["shown", "tucked"]));
    assert_eq!(projects["updated_by"], f.ws.admin_uuid.to_string());
    assert_eq!(row(&view, "sla")["kind"], "engine");
    assert_eq!(row(&view, "sla")["states"], json!(["shown", "off"]));
    assert_eq!(
        row(&view, "costs")["state"],
        "tucked",
        "costs starts tucked away"
    );

    let audited = audit_rows(&f);
    assert_eq!(
        audited[before..],
        [("projects".to_string(), "I".to_string())],
        "one audit row names the feature"
    );

    let (status, _) = set(&f, "projects", "tucked").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        audit_rows(&f).len(),
        audited.len(),
        "the same state writes nothing"
    );

    let (status, _) = set(&f, "projects", "shown").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        audit_rows(&f).last(),
        Some(&("projects".to_string(), "U".to_string()))
    );

    for (feature, state) in [
        ("sla", "tucked"),
        ("projects", "off"),
        ("costs", "off"),
        ("timesheets", "shown"),
        ("projects", "hidden"),
    ] {
        let (status, body) = set(&f, feature, state).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{feature} {state}: {body}");
    }

    let (status, _) = call_json(
        &f,
        f.agent,
        Method::PATCH,
        "/api/admin/workspace/features",
        Some(json!({ "feature": "projects", "state": "tucked" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "an agent can't change the shape"
    );
    let (status, _) = call_json(
        &f,
        f.agent,
        Method::GET,
        "/api/admin/workspace/features",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, map) = call_json(&f, f.agent, Method::GET, "/api/workspace/features", None).await;
    assert_eq!(status, StatusCode::OK, "{map}");
    assert_eq!(map["projects"], "shown");
    assert_eq!(map["costs"], "tucked");
}

/// The map needs location on for the server (`LOCATION_ENABLED`), which no
/// test process sets. Off, it is as absent as a feature that doesn't exist:
/// not listed, not in the feature map, and refused when set. Places ship with
/// no map, so the area is listed, starts shown and takes an admin's choice.
#[actix_web::test]
async fn the_map_is_not_offered_while_location_is_off_and_places_are() {
    assert!(!backend::utils::location_gate::enabled());
    let db = common::TestDb::new();
    let f = seed(&db);

    let (status, map) = call_json(&f, f.agent, Method::GET, "/api/workspace/features", None).await;
    assert_eq!(status, StatusCode::OK, "{map}");
    assert_eq!(map["places"], "shown", "{map}");

    for (feature, state) in [("maps", "shown"), ("maps", "off")] {
        let (status, body) = set(&f, feature, state).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{feature} {state}: {body}");
    }
    let before = audit_rows(&f).len();
    let (status, view) = set(&f, "places", "tucked").await;
    assert_eq!(status, StatusCode::OK, "{view}");
    let places = row(&view, "places");
    assert_eq!(places["state"], "tucked");
    assert_eq!(places["kind"], "area");
    assert_eq!(places["default"], "shown");
    assert_eq!(
        audit_rows(&f)[before..],
        [("places".to_string(), "I".to_string())],
        "one audit row names the area"
    );

    let (status, view) = call_json(
        &f,
        f.ws.admin_uuid,
        Method::GET,
        "/api/admin/workspace/features",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{view}");
    let keys: Vec<&str> = view["features"]
        .as_array()
        .expect("features")
        .iter()
        .filter_map(|r| r["key"].as_str())
        .collect();
    assert_eq!(
        keys,
        [
            "sla",
            "projects",
            "assets",
            "docs",
            "sizes",
            "recurrence",
            "costs",
            "places"
        ]
    );
    let (_, map) = call_json(&f, f.agent, Method::GET, "/api/workspace/features", None).await;
    assert!(map.get("maps").is_none(), "{map}");
    assert_eq!(map["places"], "tucked", "{map}");
}

/// The resolver: no row is the default, a row wins, and it answers for the
/// workspace it is asked about, not the one the connection is pinned to.
#[actix_web::test]
async fn the_resolver_reads_rows_over_defaults_per_workspace() {
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let both = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let (a, b) = (both.a.workspace_id, both.b.workspace_id);
    run_in_workspace(&pool, REF, a, |c| {
        diesel::delete(backend::schema::workspace_features::table).execute(c)?;
        let map = features::resolve(c, a)?;
        assert_eq!(map.state(Feature::Sla), FeatureState::Shown, "no row is on");
        assert_eq!(map.state(Feature::Costs), FeatureState::Tucked);
        features::set_state(c, a, Feature::Docs, FeatureState::Tucked, None)
            .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))?;
        Ok(())
    })
    .expect("workspace A");
    run_in_workspace(&pool, REF, b, |c| {
        diesel::delete(backend::schema::workspace_features::table).execute(c)?;
        Ok(())
    })
    .expect("workspace B");

    let mut conn = pool.get().expect("conn");
    let (map_a, map_b) = backend::sync::session::with_actor_bypass_context::<
        _,
        diesel::result::Error,
    >(&mut conn, &ActorContext::system(REF), |c| {
        Ok((features::resolve(c, a)?, features::resolve(c, b)?))
    })
    .expect("resolve both");
    assert_eq!(map_a.state(Feature::Docs), FeatureState::Tucked);
    assert_eq!(
        map_b.state(Feature::Docs),
        FeatureState::Shown,
        "B made no choice"
    );
}

/// The bootstrap stream's meta header as `viewer` asks for it.
pub async fn bootstrap_meta(f: &Fixture, viewer: Uuid) -> Value {
    let uri = format!(
        "/api/sync/bootstrap?groups=workspace:{},user:{viewer}&schema=test",
        f.ws.workspace_id
    );
    let (status, body) = call(f, viewer, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "bootstrap: {body}");
    body.lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find_map(|l| l.get("__meta__").cloned())
        .expect("a meta header")
}

/// A delta page's capability flags.
pub async fn delta_capabilities(f: &Fixture, viewer: Uuid) -> Value {
    let uri = format!(
        "/api/sync/delta?from=0&limit=1&groups=workspace:{},user:{viewer}",
        f.ws.workspace_id
    );
    let (status, body) = call_json(f, viewer, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "delta: {body}");
    body["capabilities"].clone()
}

/// The shape rides the bootstrap meta and every delta, and `sla_enabled`,
/// which clients that predate the shape read, follows SLA's state.
#[actix_web::test]
async fn the_sync_meta_and_every_delta_carry_the_shape() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (status, _) = set(&f, "sla", "shown").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = set(&f, "assets", "tucked").await;
    assert_eq!(status, StatusCode::OK);

    let meta = bootstrap_meta(&f, f.agent).await;
    assert_eq!(meta["features"]["assets"], "tucked", "{meta}");
    assert_eq!(meta["features"]["sla"], "shown");
    assert_eq!(meta["sla_enabled"], true, "a policy exists and SLA is on");
    let caps = delta_capabilities(&f, f.agent).await;
    assert_eq!(caps["features"]["assets"], "tucked", "{caps}");
    assert_eq!(caps["sla_enabled"], true);

    let (status, _) = set(&f, "sla", "off").await;
    assert_eq!(status, StatusCode::OK);
    let caps = delta_capabilities(&f, f.agent).await;
    assert_eq!(caps["features"]["sla"], "off", "{caps}");
    assert_eq!(caps["sla_enabled"], false, "an older client hides SLA too");
    let meta = bootstrap_meta(&f, f.agent).await;
    assert_eq!(meta["sla_enabled"], false, "{meta}");
}
