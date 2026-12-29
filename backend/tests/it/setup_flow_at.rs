//! Whether someone has finished or left the setup flow is kept on their
//! account (`user_preferences.setup_flow_at`), not in a browser.
//!
//! A person created after the column landed starts with the flow pending,
//! and their own session says so. Their own update records it as done, with
//! the server's clock, and nobody else can record it for them. The migration
//! marks everyone who already exists as done, so an upgrade never sends
//! existing people through the flow.

#![allow(clippy::expect_used)]

use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::{web, App, HttpMessage};
use diesel::connection::SimpleConnection;
use diesel::prelude::*;
use serde_json::json;
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, User};
use backend::services::search::SearchService;
use backend::sync::actor::ActorContext;

use crate::common;

const WS: i32 = 1;
const UP: &str = include_str!("../../migrations/2026-12-29-000000_setup_flow_at/up.sql");

/// The backfill alone: the column it writes already exists in the test schema.
fn backfill() -> &'static str {
    let start = UP
        .find("ALTER TABLE public.user_preferences DISABLE TRIGGER")
        .expect("the backfill");
    &UP[start..]
}

fn person(conn: &mut PgConnection, name: &str, role: &str) -> User {
    let uuid = common::insert_plain_user(conn, name);
    common::seat(conn, WS, uuid, role);
    backend::schema::users::table
        .find(uuid)
        .first(conn)
        .expect("user row")
}

fn setup_flow_at(conn: &mut PgConnection, user: Uuid) -> Option<chrono::DateTime<chrono::Utc>> {
    use backend::schema::user_preferences as up;
    up::table
        .find(user)
        .select(up::setup_flow_at)
        .first(conn)
        .expect("preferences row")
}

/// A test server that runs every request as `caller`, who holds no platform
/// role, in workspace 1.
fn spawn(pool: &common::TestPool, caller: &User) -> actix_test::TestServer {
    let pool = pool.clone();
    let claims = Claims {
        sub: caller.uuid.to_string(),
        name: caller.name.clone(),
        email: String::new(),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (chrono::Utc::now().timestamp() + 3600) as usize,
        iat: chrono::Utc::now().timestamp() as usize,
        file_path: None,
    };
    let caller_uuid = caller.uuid;
    let search_dir = Arc::new(tempfile::tempdir().expect("search dir"));
    let search = Arc::new(SearchService::new(search_dir.path(), &pool).expect("init search"));
    actix_test::start(move || {
        let _keep = &search_dir;
        let claims = claims.clone();
        let corr = Uuid::now_v7();
        let actor = ActorContext::user(caller_uuid, Some(corr)).with_workspace(WS);
        let ws = WorkspaceContext {
            workspace_id: WS,
            workspace_uuid: Uuid::nil(),
            slug: "default".to_string(),
            name: "Default".to_string(),
            organisation_id: None,
            custom_domain: None,
        };
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(search.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(ws.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .route(
                "/users/{uuid}",
                web::put().to(backend::handlers::users::update_user_by_uuid),
            )
    })
}

#[actix_web::test]
async fn a_new_person_finishes_the_setup_flow_on_their_account() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let agent = person(&mut conn, "Agent", "agent");

    assert_eq!(setup_flow_at(&mut conn, agent.uuid), None);
    let me =
        backend::repository::user_helpers::get_self_with_primary_email(agent.clone(), &mut conn);
    assert_eq!(
        me.setup_flow_pending,
        Some(true),
        "their own session offers it"
    );
    let listed =
        backend::repository::user_helpers::get_user_with_primary_email(agent.clone(), &mut conn);
    assert_eq!(listed.setup_flow_pending, None, "nobody else is told");

    let srv = spawn(&pool, &agent);
    let before = chrono::Utc::now();
    let resp = awc::Client::new()
        .put(srv.url(&format!("/users/{}", agent.uuid)))
        .send_json(&json!({ "setup_flow_done": true }))
        .await
        .expect("send");
    assert!(resp.status().is_success(), "{}", resp.status());

    let at = setup_flow_at(&mut conn, agent.uuid).expect("recorded");
    assert!(
        at >= before - chrono::Duration::seconds(5),
        "the server's clock: {at}"
    );
    let me = backend::repository::user_helpers::get_self_with_primary_email(agent, &mut conn);
    assert_eq!(me.setup_flow_pending, Some(false), "never offered again");
}

#[actix_web::test]
async fn nobody_records_the_setup_flow_for_someone_else() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let admin = person(&mut conn, "Admin", "admin");
    let agent = person(&mut conn, "Agent", "agent");

    let srv = spawn(&pool, &admin);
    let resp = awc::Client::new()
        .put(srv.url(&format!("/users/{}", agent.uuid)))
        .send_json(&json!({ "setup_flow_done": true }))
        .await
        .expect("send");
    assert_eq!(resp.status(), 403);
    assert_eq!(
        setup_flow_at(&mut conn, agent.uuid),
        None,
        "nothing applied"
    );

    // `false` records nothing, even for oneself.
    let srv = spawn(&pool, &agent);
    let resp = awc::Client::new()
        .put(srv.url(&format!("/users/{}", agent.uuid)))
        .send_json(&json!({ "setup_flow_done": false }))
        .await
        .expect("send");
    assert!(resp.status().is_success(), "{}", resp.status());
    assert_eq!(setup_flow_at(&mut conn, agent.uuid), None);
}

#[test]
fn the_migration_marks_everyone_who_exists_as_done() {
    let db = common::TestDb::new();
    let mut conn = db.conn();
    let first = person(&mut conn, "First", "owner");
    let second = person(&mut conn, "Second", "member");
    assert_eq!(setup_flow_at(&mut conn, first.uuid), None);

    conn.batch_execute(backfill()).expect("run the backfill");

    // The row's own creation time, never the clock: an upgrade in place and
    // an upgrade restore of the same backup must give the same rows.
    for who in [first.uuid, second.uuid] {
        let created: chrono::DateTime<chrono::Utc> = backend::schema::user_preferences::table
            .find(who)
            .select(backend::schema::user_preferences::created_at)
            .first(&mut conn)
            .expect("preferences row");
        assert_eq!(setup_flow_at(&mut conn, who), Some(created));
    }

    // Someone created afterwards starts with the flow still to come.
    let later = person(&mut conn, "Later", "agent");
    assert_eq!(setup_flow_at(&mut conn, later.uuid), None);
}
