//! A stored `user.*` event is the person's key; each reader sends their
//! current row, as the viewer may see it.
//!
//! A requester's delta and live stream carry a person only when their
//! bootstrap holds them, with exactly the fields it gives, no more. None of
//! them holds another requester on none of their tickets, until one of their
//! tickets names them (`repository::directory::roster`). A
//! person seated in two workspaces reads with the role of the workspace each
//! event was recorded in, when one batch holds both (the live stream's drain,
//! webhook delivery).
#![allow(clippy::expect_used)]

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use futures::StreamExt;
use serde_json::Value;
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::handlers::sse::{Envelope, SseEvent, SseState, SseStream};
use backend::handlers::sync::delta::ActionRow;
use backend::middleware::RequestContext;
use backend::models::{Claims, NewComment, NewTicket, NewUserEmail, SyncAggregate, UserUpdate};
use backend::schema::sync_actions;
use backend::services::webhooks::service::as_sent;
use backend::services::webhooks::WebhookService;
use backend::sync::actor::ActorContext;
use backend::sync::session::{run_in_workspace, with_actor_bypass_context};
use backend::sync::visibility::SyncViewer;

use crate::common::{self, TestPool, TwoWorkspaces, WorkspaceSeed};

const REF: &str = "test:sync_user_rows_per_viewer";

struct Fixture {
    pool: TestPool,
    ws: TwoWorkspaces,
    /// An agent in A and a member of B, who replied on the requester's ticket.
    pat: Uuid,
    /// Another of A's requesters, on none of the requester's tickets.
    other: Uuid,
    ticket: i32,
}

fn add_primary_email(conn: &mut backend::db::DbConnection, uuid: Uuid) {
    diesel::insert_into(backend::schema::user_emails::table)
        .values(&NewUserEmail {
            user_uuid: uuid,
            email: format!("{}@people.test", uuid.simple()),
            email_type: "personal".to_string(),
            is_primary: true,
            is_verified: true,
            source: None,
        })
        .execute(conn)
        .expect("insert primary email");
}

fn seed(db: &common::TestDb) -> Fixture {
    common::ensure_test_keyring();
    let pool = db.pool_with_size(4);
    let mut conn = pool.get().expect("conn");
    let ws = common::seed_two_workspaces(&mut conn);
    let (a, b) = (ws.a.workspace_id, ws.b.workspace_id);
    let pat = common::insert_plain_user(&mut conn, "Pat Two");
    common::seat(&mut conn, a, pat, "agent");
    common::seat(&mut conn, b, pat, "member");
    // Another of A's requesters, on none of the requester's tickets.
    let other = common::insert_plain_user(&mut conn, "Other Requester");
    common::seat(&mut conn, a, other, "member");
    for uuid in [ws.a.member_uuid, pat, other] {
        add_primary_email(&mut conn, uuid);
    }

    let ticket = run_in_workspace(&pool, REF, a, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        let ticket: backend::models::Ticket = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Printer".to_string(),
                workflow_state_id: state.id,
                requester_uuid: Some(ws.a.member_uuid),
                ..Default::default()
            })
            .get_result(c)?;
        diesel::insert_into(backend::schema::comments::table)
            .values(&NewComment {
                content: "On it".to_string(),
                ticket_id: ticket.id,
                user_uuid: pat,
                is_internal: false,
                ..Default::default()
            })
            .execute(c)?;
        Ok(ticket.id)
    })
    .expect("the requester's ticket");

    // Each change is recorded in every workspace that holds the person.
    with_actor_bypass_context(&mut conn, &ActorContext::system(REF), |c| {
        backend::sync::session::pin_workspace(c, a)?;
        for (who, name) in [(pat, "Pat Renamed"), (other, "Other Renamed")] {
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
            )?;
        }
        Ok::<_, diesel::result::Error>(())
    })
    .expect("rename");

    Fixture {
        pool,
        ws,
        pat,
        other,
        ticket,
    }
}

async fn get(f: &Fixture, seed: &WorkspaceSeed, viewer: Uuid, uri: &str) -> String {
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
        workspace_id: seed.workspace_id,
        workspace_uuid: seed.workspace_uuid,
        slug: seed.slug.clone(),
        name: seed.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(seed.workspace_id);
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
            .service(web::scope("/api").configure(backend::handlers::sync::config)),
    )
    .await;
    let resp =
        http_test::call_service(&app, http_test::TestRequest::get().uri(uri).to_request()).await;
    let status = resp.status();
    let body = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8 body");
    assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
    body
}

fn keys(v: &Value) -> BTreeSet<String> {
    v.as_object().expect("an object").keys().cloned().collect()
}

fn about(row: &Value, who: Uuid) -> bool {
    row["aggregate"] == "user" && row["aggregate_id"] == who.to_string()
}

/// A's stored actions, as the live stream's drain hands them on: each
/// `user.*` row hydrated in its own workspace's terms.
fn drained_in_a(f: &Fixture) -> Vec<Value> {
    let a = f.ws.a.workspace_id;
    let rows: Vec<ActionRow> = run_in_workspace(&f.pool, REF, a, |c| {
        let mut rows: Vec<ActionRow> = sync_actions::table
            .filter(sync_actions::workspace_id.eq(a))
            .order(sync_actions::sync_id.asc())
            .select((
                sync_actions::sync_id,
                sync_actions::aggregate,
                sync_actions::aggregate_id,
                sync_actions::op,
                sync_actions::event_type,
                sync_actions::schema_version,
                sync_actions::data,
                sync_actions::groups,
                sync_actions::actor_uuid,
                sync_actions::actor_kind,
                sync_actions::actor_ref,
                sync_actions::correlation_id,
                sync_actions::causation_id,
                sync_actions::occurred_at,
                sync_actions::xid8,
            ))
            .load(c)?;
        backend::sync::user_rows::hydrate(
            c,
            rows.iter_mut()
                .map(|r| backend::sync::user_rows::Stored {
                    workspace_id: a,
                    aggregate: r.aggregate,
                    event_type: &r.event_type,
                    data: &mut r.data,
                })
                .collect(),
        )?;
        Ok(rows)
    })
    .expect("A's actions");
    rows.iter()
        .map(|r| serde_json::to_value(r).expect("row json"))
        .collect()
}

/// What `viewer`'s live stream in A sends of `actions`.
async fn streamed(f: &Fixture, viewer: Uuid, actions: Vec<Value>) -> Vec<Value> {
    let a = f.ws.a.workspace_id;
    let (sync_viewer, allowed) = run_in_workspace(&f.pool, REF, a, |c| {
        let user = backend::repository::users::get_user_by_uuid(&viewer, c)?;
        Ok::<_, diesel::result::Error>((
            SyncViewer::resolve(c, &user),
            backend::sync::groups::allowed_for_user(c, &user)?,
        ))
    })
    .expect("viewer");
    let registry =
        Arc::new(backend::services::connection_registry::ConnectionRegistry::with_limits(4, 16));
    let guard = registry.try_acquire((viewer, a)).expect("connection slot");
    let envelope = Envelope {
        id: 1,
        event: SseEvent::SyncActions {
            actions: Value::Array(actions),
            last_xid8: 0,
            last_sync_id: 0,
            timestamp: chrono::Utc::now(),
        },
        source_client_id: None,
    };
    let mut stream = SseStream::new(
        Vec::new(),
        vec![envelope],
        format!("people-{viewer}"),
        web::Data::new(SseState::new()),
        web::Data::new(f.pool.clone()),
        sync_viewer,
        Some(a),
        Arc::new(allowed.into_iter().collect::<HashSet<String>>()),
        guard,
        Uuid::nil(),
        None,
    );
    let frame = stream.next().await.expect("a frame").expect("frame bytes");
    let frame = String::from_utf8(frame.to_vec()).expect("utf8 frame");
    let data = frame
        .lines()
        .find_map(|l| l.strip_prefix("data: "))
        .expect("data line");
    let event: Value = serde_json::from_str(data).expect("frame json");
    event
        .get("actions")
        .or_else(|| event.get("data").and_then(|d| d.get("actions")))
        .unwrap_or_else(|| panic!("no actions in frame: {data}"))
        .as_array()
        .expect("actions")
        .clone()
}

#[actix_web::test]
async fn a_requesters_delta_and_stream_carry_what_their_bootstrap_gives() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let a = &f.ws.a;
    let requester = a.member_uuid;
    let groups = format!(
        "workspace:{},user:{requester},ticket:{}",
        a.workspace_id, f.ticket
    );

    let body = get(
        &f,
        a,
        requester,
        &format!("/api/sync/bootstrap?groups={groups}&schema=test"),
    )
    .await;
    let snapshot: Vec<Value> = body
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("bootstrap line"))
        .filter(|l: &Value| l["__model__"] == "user")
        .collect();
    // Each person the snapshot holds, with the fields it gives them.
    let given: std::collections::HashMap<String, BTreeSet<String>> = snapshot
        .iter()
        .map(|u| {
            let mut k = keys(u);
            k.remove("__model__");
            (u["uuid"].as_str().expect("uuid").to_string(), k)
        })
        .collect();
    assert!(
        given.contains_key(&f.pat.to_string()),
        "the requester's bootstrap holds the agent on their ticket"
    );
    assert!(
        !given.contains_key(&f.other.to_string()),
        "the requester's bootstrap holds no requester on none of their tickets"
    );
    // Every hydrated person row is someone the snapshot holds, with exactly
    // the fields it gives them.
    let assert_as_bootstrapped = |what: &str, rows: &[Value]| {
        let mut people = 0;
        for row in rows.iter().filter(|r| {
            r["aggregate"] == "user"
                && r["event_type"] != "user.deleted"
                && r["data"].get("name").is_some()
        }) {
            let who = row["aggregate_id"].as_str().expect("id");
            let expected = given.get(who).unwrap_or_else(|| {
                panic!("{what}: {who} reached the requester but isn't in their bootstrap")
            });
            assert_eq!(&keys(&row["data"]), expected, "{what}: {}", row["data"]);
            people += 1;
        }
        assert!(people > 0, "{what}: no person rows");
    };

    let newest: i64 = run_in_workspace(&f.pool, REF, a.workspace_id, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .expect("newest")
    .unwrap_or(0);
    let wait = common::FeedWait::new(newest);
    let actions = loop {
        let body = get(
            &f,
            a,
            requester,
            &format!("/api/sync/delta?from=0&limit=5000&groups={groups}"),
        )
        .await;
        let page: Value = serde_json::from_str(&body).expect("delta json");
        if page["last_sync_id"].as_i64().is_some_and(|id| id >= newest) {
            break page["actions"].as_array().expect("actions").clone();
        }
        wait.pause().await;
    };
    assert!(
        actions
            .iter()
            .any(|r| about(r, f.pat) && r["data"]["name"] == "Pat Renamed"),
        "the delta carries the rename"
    );
    assert_as_bootstrapped("delta", &actions);
    assert!(
        !actions.iter().any(|r| about(r, f.other)),
        "the delta carries nothing of another requester"
    );

    let live = streamed(&f, requester, drained_in_a(&f)).await;
    assert!(
        live.iter()
            .any(|r| about(r, f.pat) && r["data"]["name"] == "Pat Renamed"),
        "the stream carries the rename"
    );
    assert_as_bootstrapped("live", &live);
    assert!(
        !live.iter().any(|r| about(r, f.other)),
        "the stream carries nothing of another requester"
    );

    // Staff know of everyone: the agent's snapshot and stream hold them.
    let body = get(
        &f,
        a,
        f.pat,
        &format!(
            "/api/sync/bootstrap?groups=workspace:{},user:{}&schema=test",
            a.workspace_id, f.pat
        ),
    )
    .await;
    assert!(
        body.lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .any(|l| l["__model__"] == "user" && l["uuid"] == f.other.to_string()),
        "the agent's bootstrap holds every requester"
    );
    let live = streamed(&f, f.pat, drained_in_a(&f)).await;
    assert!(
        live.iter()
            .any(|r| about(r, f.other) && r["data"]["name"] == "Other Renamed"),
        "the agent's stream carries another requester's rename"
    );
}

/// Someone added to a requester's ticket (a watcher, as a Cc is) joins what
/// the requester knows of: their snapshot holds them, and their changes reach
/// the delta and the live stream.
#[actix_web::test]
async fn someone_added_to_a_requesters_ticket_reaches_their_feed() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let a = &f.ws.a;
    let requester = a.member_uuid;
    run_in_workspace(&f.pool, REF, a.workspace_id, |c| {
        backend::repository::ticket_watchers::add_watcher(c, f.ticket, f.other, false)
    })
    .expect("watch");
    with_actor_bypass_context(
        &mut f.pool.get().expect("conn"),
        &ActorContext::system(REF),
        |c| {
            backend::sync::session::pin_workspace(c, a.workspace_id)?;
            backend::repository::users::update_user(
                &f.other,
                UserUpdate {
                    name: Some("Other Watching".to_string()),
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
        },
    )
    .expect("rename the watcher");

    let groups = format!(
        "workspace:{},user:{requester},ticket:{}",
        a.workspace_id, f.ticket
    );
    let body = get(
        &f,
        a,
        requester,
        &format!("/api/sync/bootstrap?groups={groups}&schema=test"),
    )
    .await;
    assert!(
        body.lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .any(|l| l["__model__"] == "user"
                && l["uuid"] == f.other.to_string()
                && l["name"] == "Other Watching"),
        "the snapshot holds the new watcher"
    );

    let newest: i64 = run_in_workspace(&f.pool, REF, a.workspace_id, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .expect("newest")
    .unwrap_or(0);
    let wait = common::FeedWait::new(newest);
    let actions = loop {
        let body = get(
            &f,
            a,
            requester,
            &format!("/api/sync/delta?from=0&limit=5000&groups={groups}"),
        )
        .await;
        let page: Value = serde_json::from_str(&body).expect("delta json");
        if page["last_sync_id"].as_i64().is_some_and(|id| id >= newest) {
            break page["actions"].as_array().expect("actions").clone();
        }
        wait.pause().await;
    };
    assert!(
        actions
            .iter()
            .any(|r| about(r, f.other) && r["data"]["name"] == "Other Watching"),
        "the delta carries the watcher's rename"
    );
    let live = streamed(&f, requester, drained_in_a(&f)).await;
    assert!(
        live.iter()
            .any(|r| about(r, f.other) && r["data"]["name"] == "Other Watching"),
        "the stream carries the watcher's rename"
    );
}

/// One batch holds the person's changes in both workspaces: the live
/// stream's drain and the webhook outbox read across workspaces. Each row
/// reads with the role of its own workspace.
#[test]
fn a_person_in_two_workspaces_reads_with_each_events_role() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (a, b) = (f.ws.a.workspace_id, f.ws.b.workspace_id);
    for ws in [a, b] {
        run_in_workspace(&f.pool, REF, ws, |c| {
            backend::repository::webhooks::create_webhook(
                c,
                "people".to_string(),
                "https://example.invalid/people".to_string(),
                "whsec_people".to_string(),
                vec!["user.updated".to_string()],
                None,
                None,
            )
        })
        .expect("webhook");
    }
    common::seat(&mut f.pool.get().expect("conn"), b, f.pat, "member");
    with_actor_bypass_context(
        &mut f.pool.get().expect("conn"),
        &ActorContext::system(REF),
        |c| {
            backend::sync::session::pin_workspace(c, b)?;
            backend::repository::users::update_user(
                &f.pat,
                UserUpdate {
                    name: Some("Pat Again".to_string()),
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
        },
    )
    .expect("rename again");

    // The live stream's drain: one read across workspaces, each row in its
    // own workspace's terms.
    let mut rows: Vec<(i32, String, Value)> = with_actor_bypass_context(
        &mut f.pool.get().expect("conn"),
        &ActorContext::system(REF),
        |c| {
            let mut rows: Vec<(i32, String, Value)> = sync_actions::table
                .filter(sync_actions::aggregate.eq(SyncAggregate::User))
                .filter(sync_actions::aggregate_id.eq(f.pat.to_string()))
                .filter(sync_actions::event_type.eq("user.updated"))
                .order(sync_actions::sync_id.asc())
                .select((
                    sync_actions::workspace_id,
                    sync_actions::event_type,
                    sync_actions::data,
                ))
                .load(c)?;
            backend::sync::user_rows::hydrate(
                c,
                rows.iter_mut()
                    .map(|(ws, event_type, data)| backend::sync::user_rows::Stored {
                        workspace_id: *ws,
                        aggregate: SyncAggregate::User,
                        event_type,
                        data,
                    })
                    .collect(),
            )?;
            Ok::<_, diesel::result::Error>(rows)
        },
    )
    .expect("drained rows");
    rows.sort_by_key(|(ws, _, _)| *ws);
    let seen: BTreeSet<i32> = rows.iter().map(|(ws, _, _)| *ws).collect();
    assert_eq!(
        seen,
        BTreeSet::from([a, b]),
        "one batch with both workspaces"
    );
    for (ws, _, data) in &rows {
        let role = if *ws == a { "agent" } else { "member" };
        assert_eq!(data["workspace_role"], role, "workspace {ws}: {data}");
    }

    // Webhook delivery: one drain over both workspaces' outbox rows, each
    // attempt sent in its webhook's workspace.
    let (tasks, _) = with_actor_bypass_context(
        &mut f.pool.get().expect("conn"),
        &ActorContext::system(REF),
        WebhookService::drain_batch_txn,
    )
    .expect("drain");
    let mut by_workspace: BTreeSet<i32> = BTreeSet::new();
    for task in tasks
        .iter()
        .filter(|t| t.payload.data["uuid"] == f.pat.to_string())
    {
        let sent = run_in_workspace(&f.pool, REF, task.workspace_id, |c| {
            as_sent(c, task.workspace_id, &task.payload)
        })
        .expect("as sent");
        let role = if task.workspace_id == a {
            "agent"
        } else {
            "member"
        };
        assert_eq!(
            sent.data["workspace_role"], role,
            "webhook in workspace {}: {}",
            task.workspace_id, sent.data
        );
        by_workspace.insert(task.workspace_id);
    }
    assert_eq!(by_workspace, BTreeSet::from([a, b]));
}
