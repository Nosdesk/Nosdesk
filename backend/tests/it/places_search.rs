//! Places in search: every write to a site or a location inside it rewrites
//! the site's documents once it commits, so a rename shows in each
//! location's name path, a site turned residential loses its address, an
//! archived site and a deleted location drop out, and a restored site comes
//! back. A workspace reindex writes the same documents.

use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::Claims;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::services::search::{SearchQuery, SearchService};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:places_search";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    search: Arc<SearchService>,
    _dir: tempfile::TempDir,
}

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.runtime_pool(4);
    let admin = db.pool_with_size(2);
    let ws = common::seed_two_workspaces(&mut admin.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut admin.get().expect("conn"), "Search Agent");
    run_in_workspace(&admin, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("seat the agent");
    let dir = tempfile::tempdir().expect("index dir");
    let search = Arc::new(SearchService::new(dir.path(), &pool).expect("search index"));
    Fixture {
        pool,
        ws,
        agent,
        search,
        _dir: dir,
    }
}

/// `method uri` as the agent through the places routes, with the search
/// index the writes update: status and body.
async fn call(f: &Fixture, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let viewer = f.agent;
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
            .app_data(web::Data::new(Arc::clone(&f.search)))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::places::config)),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let raw = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    (status, serde_json::from_str(&raw).unwrap_or(Value::Null))
}

/// What the index holds for `q` in the workspace, before any reader's
/// filter: (document id, title, preview), sorted.
fn indexed(f: &Fixture, q: &str) -> Vec<(String, String, String)> {
    let query = SearchQuery {
        q: q.to_string(),
        limit: 50,
        types: Some("site,site_location".to_string()),
        sort: None,
        author: None,
    };
    let mut hits: Vec<(String, String, String)> = f
        .search
        .search(&query, true, f.ws.workspace_id as i64)
        .expect("search")
        .results
        .into_iter()
        .map(|r| (r.id, r.title, r.preview))
        .collect();
    hits.sort();
    hits
}

/// The ids and titles `q` finds, once the queued writes have committed:
/// polls until they read `want`.
async fn settles(f: &Fixture, q: &str, want: &[(String, &str)]) {
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(id, title)| (id.clone(), title.to_string()))
        .collect();
    let mut got = Vec::new();
    for _ in 0..50 {
        f.search.reload().expect("reload");
        got = indexed(f, q)
            .into_iter()
            .map(|(id, title, _)| (id, title))
            .collect::<Vec<_>>();
        if got == want {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("{q}: want {want:?}, got {got:?}");
}

fn site_doc(id: i64) -> String {
    format!("site-{id}")
}

fn location_doc(id: i64) -> String {
    format!("site_location-{id}")
}

#[actix_web::test]
async fn place_writes_rewrite_the_sites_documents() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let (status, site) = call(
        &f,
        Method::POST,
        "/api/places/sites",
        Some(json!({
            "name": "Wren Studio",
            "street": "5 Larch Rd",
            "city": "Elmhurst",
            "notes": "Buzz the loading door",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{site}");
    let site_id = site["id"].as_i64().expect("id");
    settles(&f, "Larch", &[(site_doc(site_id), "Wren Studio")]).await;
    assert!(indexed(&f, "loading").is_empty(), "notes stay out");

    // An outline of locations: each found by its name path.
    let (status, made) = call(
        &f,
        Method::POST,
        &format!("/api/places/sites/{site_id}/locations"),
        Some(json!({ "text": "Level 1\n  Edit suite" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    let level = made["locations"][0]["id"].as_i64().expect("level id");
    let suite = made["locations"][1]["id"].as_i64().expect("suite id");
    settles(
        &f,
        "suite",
        &[(location_doc(suite), "Wren Studio › Level 1 › Edit suite")],
    )
    .await;

    // A rename above a location shows in its path; so does the site's.
    let (status, _) = call(
        &f,
        Method::PATCH,
        &format!("/api/places/locations/{level}"),
        Some(json!({ "name": "Mezzanine" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    settles(
        &f,
        "suite",
        &[(location_doc(suite), "Wren Studio › Mezzanine › Edit suite")],
    )
    .await;
    let (status, _) = call(
        &f,
        Method::PATCH,
        &format!("/api/places/sites/{site_id}"),
        Some(json!({ "name": "Wren North" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    settles(
        &f,
        "suite",
        &[(location_doc(suite), "Wren North › Mezzanine › Edit suite")],
    )
    .await;

    // Turned residential, it is found by its name and no longer by its
    // address, which leaves every preview.
    let (status, _) = call(
        &f,
        Method::PATCH,
        &format!("/api/places/sites/{site_id}"),
        Some(json!({ "residential": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    settles(&f, "Larch", &[]).await;
    for (_, _, preview) in indexed(&f, "Wren") {
        assert_eq!(preview, "", "a home's address stays out of every preview");
    }
    let (status, _) = call(
        &f,
        Method::PATCH,
        &format!("/api/places/sites/{site_id}"),
        Some(json!({ "residential": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    settles(&f, "Larch", &[(site_doc(site_id), "Wren North")]).await;

    // Archived, the site and its locations drop out; restored, they're back.
    let (status, _) = call(
        &f,
        Method::POST,
        &format!("/api/places/sites/{site_id}/archive"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    settles(&f, "Wren", &[]).await;
    let (status, _) = call(
        &f,
        Method::POST,
        &format!("/api/places/sites/{site_id}/restore"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let mut everything = vec![
        (site_doc(site_id), "Wren North"),
        (location_doc(level), "Wren North › Mezzanine"),
        (location_doc(suite), "Wren North › Mezzanine › Edit suite"),
    ];
    everything.sort();
    settles(&f, "Wren", &everything).await;

    // A workspace reindex writes the same documents, and prunes none.
    let stats = f
        .search
        .reindex_workspace(f.ws.workspace_id)
        .expect("reindex")
        .expect("ran");
    assert_eq!((stats.indexed.sites, stats.indexed.site_locations), (1, 2));
    assert_eq!(stats.removed, 0);
    settles(&f, "Wren", &everything).await;

    // Deleting a location takes it and the ones inside it out.
    let (status, _) = call(
        &f,
        Method::DELETE,
        &format!("/api/places/locations/{level}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    settles(&f, "Wren", &[(site_doc(site_id), "Wren North")]).await;
}
