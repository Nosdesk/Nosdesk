//! A requester knows of themselves, the workspace's staff, and the people
//! the records they can see name; no one else (`repository::directory::roster`).
//!
//! The sync bootstrap, the delta and live stream, every people route a
//! requester can call and the mention names in their portal thread give the
//! same set. Someone added to one of their tickets joins it; staff still know
//! of everyone.
#![allow(clippy::expect_used)]

use std::collections::HashSet;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::handlers::portal::PortalContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, NewAsset, NewComment, NewTicket, SyncAggregate, SyncOp, UserUpdate};
use backend::sync::actor::ActorContext;
use backend::sync::session::{run_in_workspace, with_actor_context};
use backend::sync::visibility::{filter_actions, filter_actions_pinned, ActionView, SyncViewer};

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:requester_roster";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    /// The requester the tests read as.
    requester: Uuid,
    /// An agent who replied on the requester's ticket.
    agent: Uuid,
    /// An agent who has never touched the requester's tickets.
    quiet_agent: Uuid,
    /// Another requester, on none of the requester's tickets.
    other: Uuid,
    /// A requester with a ticket of their own, and its replier.
    stranger: Uuid,
    strangers_replier: Uuid,
    /// The requester's ticket.
    ticket: i32,
}

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let ws = common::seed_two_workspaces(&mut conn).a;
    let a = ws.workspace_id;
    let requester = ws.member_uuid;
    let agent = common::insert_plain_user(&mut conn, "Roster Agent");
    let quiet_agent = common::insert_plain_user(&mut conn, "Quiet Agent");
    let other = common::insert_plain_user(&mut conn, "Other Requester");
    let stranger = common::insert_plain_user(&mut conn, "Stranger Requester");
    let strangers_replier = common::insert_plain_user(&mut conn, "Strangers Replier");
    common::seat(&mut conn, a, agent, "agent");
    common::seat(&mut conn, a, quiet_agent, "agent");
    for who in [other, stranger, strangers_replier] {
        common::seat(&mut conn, a, who, "member");
    }

    let ticket = run_in_workspace(&pool, REF, a, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let ticket = |c: &mut backend::db::DbConnection, requester: Uuid, replier: Uuid| {
            let t: backend::models::Ticket = diesel::insert_into(backend::schema::tickets::table)
                .values(&NewTicket {
                    title: "Printer".to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(requester),
                    ..Default::default()
                })
                .get_result(c)?;
            diesel::insert_into(backend::schema::comments::table)
                .values(&NewComment {
                    content: "On it".to_string(),
                    ticket_id: t.id,
                    user_uuid: replier,
                    is_internal: false,
                    ..Default::default()
                })
                .execute(c)?;
            Ok::<_, diesel::result::Error>(t.id)
        };
        let mine = ticket(c, requester, agent)?;
        ticket(c, stranger, strangers_replier)?;
        Ok(mine)
    })
    .expect("tickets");

    Fixture {
        pool,
        ws,
        requester,
        agent,
        quiet_agent,
        other,
        stranger,
        strangers_replier,
        ticket,
    }
}

/// Call `uri` as `viewer`, with `body` as a JSON POST when given.
async fn call(f: &Fixture, viewer: Uuid, uri: &str, body: Option<Value>) -> (StatusCode, String) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{}@roster.test", viewer.simple()),
        platform_role: "user".to_string(),
        scope: "full".to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (chrono::Utc::now().timestamp() + 3600) as usize,
        iat: chrono::Utc::now().timestamp() as usize,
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
                    .configure(backend::handlers::sync::config)
                    .route("/users", web::get().to(backend::handlers::get_users))
                    .route(
                        "/users/paginated",
                        web::get().to(backend::handlers::get_paginated_users),
                    )
                    .route(
                        "/users/batch",
                        web::post().to(backend::handlers::get_users_batch),
                    )
                    .route(
                        "/users/{uuid}",
                        web::get().to(backend::handlers::get_user_by_uuid),
                    )
                    .route(
                        "/assets/{id}",
                        web::get().to(backend::handlers::assets::get_device_by_id),
                    )
                    .route(
                        "/groups/details/{uuid}",
                        web::get().to(backend::handlers::groups::get_group_details),
                    )
                    .route(
                        "/documentation/collections",
                        web::get()
                            .to(backend::handlers::documentation_collections::get_collections),
                    )
                    .route(
                        "/documentation/collections/{id}",
                        web::get().to(backend::handlers::documentation_collections::get_collection),
                    ),
            ),
    )
    .await;
    let req = match body {
        Some(body) => http_test::TestRequest::post().uri(uri).set_json(body),
        None => http_test::TestRequest::get().uri(uri),
    };
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8 body");
    (status, body)
}

async fn ok(f: &Fixture, viewer: Uuid, uri: &str, body: Option<Value>) -> String {
    let (status, text) = call(f, viewer, uri, body).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {text}");
    text
}

fn uuids(rows: &[Value]) -> HashSet<Uuid> {
    rows.iter()
        .filter_map(|r| r["uuid"].as_str())
        .map(|u| Uuid::parse_str(u).expect("uuid"))
        .collect()
}

/// The people `viewer` learns of on each path: the bootstrap, `/users`,
/// `/users/paginated` (with its total), and `/users/batch` asked for
/// `asked`.
async fn known(f: &Fixture, viewer: Uuid, asked: &[Uuid]) -> Vec<(&'static str, HashSet<Uuid>)> {
    let body = ok(
        f,
        viewer,
        &format!(
            "/api/sync/bootstrap?groups=workspace:{},user:{viewer}&schema=test",
            f.ws.workspace_id
        ),
        None,
    )
    .await;
    let snapshot: Vec<Value> = body
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("bootstrap line"))
        .filter(|l: &Value| l["__model__"] == "user")
        .collect();

    let all: Vec<Value> =
        serde_json::from_str(&ok(f, viewer, "/api/users", None).await).expect("users json");

    let page: Value = serde_json::from_str(
        &ok(f, viewer, "/api/users/paginated?page=1&pageSize=100", None).await,
    )
    .expect("page json");
    let rows = page["data"].as_array().expect("data").clone();
    assert_eq!(
        page["total"].as_i64(),
        Some(rows.len() as i64),
        "the total counts only the people the page may list"
    );

    let batch: Vec<Value> = serde_json::from_str(
        &ok(
            f,
            viewer,
            "/api/users/batch",
            Some(json!({ "uuids": asked.iter().map(Uuid::to_string).collect::<Vec<_>>() })),
        )
        .await,
    )
    .expect("batch json");

    vec![
        ("bootstrap", uuids(&snapshot)),
        ("/users", uuids(&all)),
        ("/users/paginated", uuids(&rows)),
        ("/users/batch", uuids(&batch)),
    ]
}

#[actix_web::test]
async fn a_requester_knows_of_the_staff_and_the_people_on_their_tickets() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let everyone = [
        f.requester,
        f.ws.admin_uuid,
        f.agent,
        f.quiet_agent,
        f.other,
        f.stranger,
        f.strangers_replier,
    ];

    for (path, seen) in known(&f, f.requester, &everyone).await {
        for (who, why) in [
            (f.ws.admin_uuid, "the admin"),
            (f.agent, "the agent who replied"),
            (f.quiet_agent, "an agent who hasn't"),
        ] {
            assert!(seen.contains(&who), "{path}: {why} is staff: {seen:?}");
        }
        for (who, why) in [
            (f.other, "another requester"),
            (f.stranger, "a requester with a ticket of their own"),
            (f.strangers_replier, "a reply on a ticket they can't see"),
        ] {
            assert!(!seen.contains(&who), "{path}: {why}: {seen:?}");
        }
        assert!(seen.contains(&f.requester), "{path}: themselves");
    }
    // One person by key: someone they may not know of reads as a stranger.
    let (status, body) = call(&f, f.requester, &format!("/api/users/{}", f.other), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert!(!body.contains("Other Requester"), "{body}");
    ok(&f, f.requester, &format!("/api/users/{}", f.agent), None).await;

    // Staff know of everyone.
    for viewer in [f.agent, f.ws.admin_uuid] {
        for (path, seen) in known(&f, viewer, &everyone).await {
            for who in everyone {
                assert!(seen.contains(&who), "staff {path}: {who}: {seen:?}");
            }
        }
        ok(&f, viewer, &format!("/api/users/{}", f.other), None).await;
    }
}

#[actix_web::test]
async fn someone_added_to_a_requesters_ticket_becomes_known() {
    let db = common::TestDb::new();
    let f = seed(&db);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::ticket_watchers::add_watcher(c, f.ticket, f.other, false)
    })
    .expect("watch");

    for (path, seen) in known(&f, f.requester, &[f.other, f.stranger]).await {
        assert!(seen.contains(&f.other), "{path}: the new watcher: {seen:?}");
        assert!(!seen.contains(&f.stranger), "{path}: {seen:?}");
    }
    ok(&f, f.requester, &format!("/api/users/{}", f.other), None).await;
}

/// A workspace that shows requesters its assets shows the devices, not who
/// holds them: an asset's user reaches a requester only as someone they
/// already know of.
#[actix_web::test]
async fn an_assets_user_is_named_only_when_the_requester_knows_of_them() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let a = f.ws.workspace_id;
    let asset = |holder: Uuid, name: &str| {
        let name = name.to_string();
        run_in_workspace(&f.pool, REF, a, move |c| {
            diesel::insert_into(backend::schema::assets::table)
                .values(&NewAsset {
                    name,
                    serial_number: None,
                    manufacturer: None,
                    model: None,
                    location: None,
                    notes: None,
                    primary_user_uuid: Some(holder),
                    purchase_date: None,
                    asset_tag: None,
                    kind: "computer".to_string(),
                    attributes: json!({}),
                    quantity: None,
                    unit: None,
                    external_sync_source: None,
                    low_stock_threshold: None,
                    created_by: None,
                })
                .returning(backend::schema::assets::id)
                .get_result::<i32>(c)
        })
        .expect("asset")
    };
    let others = asset(f.other, "Other's laptop");
    let agents = asset(f.agent, "Agent's laptop");

    for (path, seen) in known(&f, f.requester, &[f.other]).await {
        assert!(
            !seen.contains(&f.other),
            "{path}: the asset's user: {seen:?}"
        );
    }

    let detail = |id: i32| format!("/api/assets/{id}");
    let row: Value =
        serde_json::from_str(&ok(&f, f.requester, &detail(others), None).await).expect("asset");
    assert_eq!(row["name"], "Other's laptop", "the asset itself is shown");
    assert_eq!(
        row["primary_user_uuid"],
        json!(f.other.to_string()),
        "{row}"
    );
    assert!(row["primary_user"].is_null(), "no name for its user: {row}");
    assert!(!row.to_string().contains("Other Requester"), "{row}");

    let row: Value =
        serde_json::from_str(&ok(&f, f.requester, &detail(agents), None).await).expect("asset");
    assert_eq!(
        row["primary_user"]["name"], "Roster Agent",
        "staff are named: {row}"
    );

    let row: Value =
        serde_json::from_str(&ok(&f, f.agent, &detail(others), None).await).expect("asset");
    assert_eq!(
        row["primary_user"]["name"], "Other Requester",
        "staff see who holds it"
    );
}

type UserRow = (SyncAggregate, SyncOp, String, Value);

/// Renames `who` while pinned to the workspace, as an admin's edit does,
/// and returns the `user` rows the feed now holds about them.
fn rename(f: &Fixture, who: Uuid, name: &str) -> Vec<UserRow> {
    let a = f.ws.workspace_id;
    with_actor_context::<_, diesel::result::Error>(
        &mut f.pool.get().expect("conn"),
        &ActorContext::user(f.ws.admin_uuid, None).with_workspace(a),
        |c| {
            backend::repository::users::update_user(
                &who,
                UserUpdate {
                    name: Some(name.to_string()),
                    pronouns: None,
                    avatar_url: None,
                    banner_url: None,
                    avatar_thumb: None,
                    microsoft_uuid: None,
                    updated_at: None,
                },
                c,
                None,
            )
            .map(|_| ())
        },
    )
    .expect("rename");
    run_in_workspace(&f.pool, REF, a, |c| {
        use backend::schema::sync_actions::dsl as s;
        s::sync_actions
            .filter(s::workspace_id.eq(a))
            .filter(s::aggregate.eq(SyncAggregate::User))
            .filter(s::aggregate_id.eq(who.to_string()))
            .order(s::sync_id.asc())
            .select((s::aggregate, s::op, s::aggregate_id, s::data))
            .load(c)
    })
    .expect("user rows")
}

/// Whether `viewer`'s sessions receive any of `rows`, through the read-side
/// filter the delta runs on its request connection and the live stream runs
/// on a pinned pool connection. The two must agree.
fn delivered(f: &Fixture, viewer: Uuid, rows: &[UserRow]) -> bool {
    let a = f.ws.workspace_id;
    let views: Vec<ActionView> = rows
        .iter()
        .map(|(agg, op, id, data)| ActionView::from_row(*agg, *op, id, data, &[]))
        .collect();
    let (viewer, delta) = with_actor_context::<_, diesel::result::Error>(
        &mut f.pool.get().expect("conn"),
        &ActorContext::user(viewer, None).with_workspace(a),
        |c| {
            let me = backend::repository::users::get_user_by_uuid(&viewer, c)?;
            let viewer = SyncViewer::resolve(c, &me);
            let keep = filter_actions(c, &viewer, &views, |v: &ActionView| v.clone());
            Ok((viewer, keep))
        },
    )
    .expect("delta filter");
    let live = filter_actions_pinned(&f.pool, a, &viewer, &views, |v: &ActionView| v.clone());
    assert_eq!(delta, live, "the delta and the live stream agree");
    assert!(!rows.is_empty(), "the rename is recorded");
    delta.into_iter().any(|keep| keep)
}

/// A change to someone reaches a requester's delta and live stream only when
/// they may know of that person: staff and the people on their tickets, not
/// another requester, until one of their tickets names them. Staff receive
/// every change.
#[actix_web::test]
async fn a_requesters_feed_carries_only_the_people_they_know_of() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let others = rename(&f, f.other, "Other Renamed");
    let agents = rename(&f, f.quiet_agent, "Quiet Renamed");
    let strangers_replier = rename(&f, f.strangers_replier, "Replier Renamed");

    assert!(!delivered(&f, f.requester, &others), "another requester");
    assert!(
        !delivered(&f, f.requester, &strangers_replier),
        "a reply on a ticket they can't see"
    );
    assert!(delivered(&f, f.requester, &agents), "the staff");
    for rows in [&others, &agents, &strangers_replier] {
        assert!(delivered(&f, f.agent, rows), "staff receive every change");
    }

    // Once their ticket names the other requester, the changes reach them.
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::ticket_watchers::add_watcher(c, f.ticket, f.other, false)
    })
    .expect("watch");
    let others = rename(&f, f.other, "Other Watching");
    assert!(delivered(&f, f.requester, &others), "the new watcher");
}

/// An agent's public reply on the requester's ticket mentions an agent and
/// another requester. In the requester's portal thread the agent reads by
/// name and the other requester reads "@Someone", with no name or photo of
/// theirs; the mention keeps its key.
#[actix_web::test]
async fn a_portal_reply_names_only_the_people_the_reader_knows_of() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let a = f.ws.workspace_id;
    let mention = |who: Uuid, name: &str| {
        format!(
            r#"<span data-mention="true" data-uuid="{who}" data-name="{name}" data-avatar-url="/uploads/{name}.png" class="mention-chip" contenteditable="false">@{name}</span>"#
        )
    };
    let content = format!(
        "<p>{} and {} can you both look?</p>",
        mention(f.quiet_agent, "Quiet Agent"),
        mention(f.other, "Other Requester"),
    );
    run_in_workspace(&f.pool, REF, a, |c| {
        diesel::insert_into(backend::schema::comments::table)
            .values(&NewComment {
                content: content.clone(),
                ticket_id: f.ticket,
                user_uuid: f.agent,
                is_internal: false,
                ..Default::default()
            })
            .execute(c)
    })
    .expect("reply");

    let workspace = WorkspaceContext {
        workspace_id: a,
        workspace_uuid: f.ws.workspace_uuid,
        slug: f.ws.slug.clone(),
        name: f.ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let portal = PortalContext {
        user_uuid: f.requester,
        workspace_id: a,
        workspace_uuid: f.ws.workspace_uuid,
        scope: backend::handlers::portal::PortalScope::Full,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(f.requester, Some(corr)).with_workspace(a);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(f.pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(portal.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .route(
                "/api/portal/tickets/{id}",
                web::get().to(backend::handlers::portal::get_my_ticket),
            ),
    )
    .await;
    let resp = http_test::call_service(
        &app,
        http_test::TestRequest::get()
            .uri(&format!("/api/portal/tickets/{}", f.ticket))
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
    assert!(
        body.contains("@Quiet Agent"),
        "the staff read by name: {body}"
    );
    assert!(body.contains("@Someone"), "{body}");
    assert!(!body.contains("Other Requester"), "{body}");
    assert!(
        !body.contains("/uploads/Other"),
        "no photo of theirs: {body}"
    );
    assert!(
        body.contains(&f.other.to_string()),
        "the mention keeps its key"
    );
}

/// A group's members and the people a collection is open to reach a
/// requester only as people they know of: the staff, not another requester.
#[actix_web::test]
async fn group_members_and_collection_access_name_only_the_people_they_know_of() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let a = f.ws.workspace_id;
    let (group_uuid, collection_id) = run_in_workspace(&f.pool, REF, a, |c| {
        let group = backend::repository::groups::create_group(
            c,
            backend::models::NewGroup {
                name: "Level 3".to_string(),
                description: None,
                color: None,
                created_by: None,
            },
        )?;
        backend::repository::groups::set_group_members(
            c,
            group.id,
            vec![f.requester, f.quiet_agent, f.other],
            None,
        )?;
        let collection = backend::repository::documentation_collections::create_collection_open_to(
            c,
            backend::models::NewDocumentationCollection {
                uuid: Uuid::now_v7(),
                name: "Level 3 guides".to_string(),
                slug: "level-3-guides".to_string(),
                description: None,
                icon: None,
                color: None,
                is_system: false,
                created_by: None,
            },
            true,
            Vec::new(),
            vec![f.requester, f.quiet_agent, f.other],
            None,
        )?;
        Ok::<_, diesel::result::Error>((group.uuid, collection.id))
    })
    .expect("group and collection");

    let members = |body: &str, field: &str| -> HashSet<Uuid> {
        let v: Value = serde_json::from_str(body).expect("json");
        uuids(v[field].as_array().expect("people"))
    };
    let group = format!("/api/groups/details/{group_uuid}");
    let collection = format!("/api/documentation/collections/{collection_id}");

    let seen = members(&ok(&f, f.requester, &group, None).await, "members");
    assert!(
        seen.contains(&f.quiet_agent) && seen.contains(&f.requester),
        "{seen:?}"
    );
    assert!(
        !seen.contains(&f.other),
        "another requester in the group: {seen:?}"
    );

    let seen = members(
        &ok(&f, f.requester, &collection, None).await,
        "visible_to_users",
    );
    assert!(seen.contains(&f.quiet_agent), "{seen:?}");
    assert!(
        !seen.contains(&f.other),
        "another requester it is open to: {seen:?}"
    );
    let list: Vec<Value> =
        serde_json::from_str(&ok(&f, f.requester, "/api/documentation/collections", None).await)
            .expect("collections");
    let listed = list
        .iter()
        .find(|c| c["id"] == json!(collection_id))
        .expect("the collection is listed");
    let seen = uuids(listed["visible_to_users"].as_array().expect("people"));
    assert!(!seen.contains(&f.other), "the list: {seen:?}");

    // Staff see everyone in both.
    let seen = members(&ok(&f, f.agent, &group, None).await, "members");
    assert!(seen.contains(&f.other), "{seen:?}");
    let seen = members(
        &ok(&f, f.ws.admin_uuid, &collection, None).await,
        "visible_to_users",
    );
    assert!(seen.contains(&f.other), "{seen:?}");
}
