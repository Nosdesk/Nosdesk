//! The MCP endpoint, driven over HTTP through the real auth funnel with real
//! API tokens: the handshake, each tool, and the refusals. A tool runs as the
//! token's holder in the token's workspace, so it sees what they see in the
//! app and nothing more.

use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::middleware::from_fn;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::models::{NewComment, NewTicket, Ticket};
use backend::services::outbound_email::OutboundEmailResolver;
use backend::services::search::SearchService;
use backend::sync::session::run_in_workspace;
use backend::utils::storage::{create_storage, Storage, StorageConfig};

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:mcp_server";

fn context(seed: &WorkspaceSeed) -> WorkspaceContext {
    WorkspaceContext {
        workspace_id: seed.workspace_id,
        workspace_uuid: seed.workspace_uuid,
        slug: seed.slug.clone(),
        name: seed.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    }
}

/// A token for `user`, bound to `seed`'s workspace, with `scopes`.
fn token(pool: &TestPool, seed: &WorkspaceSeed, user: Uuid, scopes: &[&str]) -> String {
    let mut conn = pool.get().expect("conn");
    let holder =
        backend::repository::users::get_user_by_uuid(&user, &mut conn).expect("load holder");
    let raw = common::mint_scoped_api_token(&mut conn, &holder, "mcp", scopes);
    diesel::sql_query("UPDATE api_tokens SET workspace_id = $1 WHERE token_hash = $2")
        .bind::<diesel::sql_types::Integer, _>(seed.workspace_id)
        .bind::<diesel::sql_types::Text, _>(backend::repository::api_tokens::hash_token(&raw))
        .execute(&mut conn)
        .expect("bind the token to its workspace");
    raw
}

fn ticket(pool: &TestPool, ws: i32, title: &str, requester: Option<Uuid>) -> Ticket {
    run_in_workspace(pool, REF, ws, |c| {
        let state = backend::repository::workflow_states::default_state(c)?;
        diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: title.to_string(),
                workflow_state_id: state.id,
                requester_uuid: requester,
                ..Default::default()
            })
            .get_result(c)
    })
    .expect("insert ticket")
}

fn comment(pool: &TestPool, ws: i32, ticket: &Ticket, author: Uuid, text: &str, internal: bool) {
    run_in_workspace(pool, REF, ws, |c| {
        backend::repository::comments::create_comment(
            c,
            NewComment {
                content: format!("<p>{text}</p>"),
                ticket_id: ticket.id,
                user_uuid: author,
                is_internal: internal,
                ..Default::default()
            },
            None,
        )
    })
    .expect("insert comment");
}

struct Harness {
    pool: TestPool,
    search: Arc<SearchService>,
    storage: Arc<dyn Storage>,
    /// None leaves the comment handler's mail resolver out, so adding a
    /// comment fails after a ticket is created.
    resolver: Option<Arc<OutboundEmailResolver>>,
    /// Some mounts the route with its per-token quota.
    limiter: Option<web::Data<backend::middleware::RequestLimiter>>,
    _dirs: (tempfile::TempDir, tempfile::TempDir),
}

impl Harness {
    fn new(pool: TestPool) -> Self {
        let search_dir = tempfile::tempdir().expect("search dir");
        let storage_dir = tempfile::tempdir().expect("storage dir");
        let search = Arc::new(SearchService::new(search_dir.path(), &pool).expect("init search"));
        let storage = create_storage(StorageConfig::Local {
            base_path: storage_dir.path().to_string_lossy().into_owned(),
        });
        let resolver = Arc::new(OutboundEmailResolver::new(pool.clone(), None));
        Self {
            pool,
            search,
            storage,
            resolver: Some(resolver),
            limiter: None,
            _dirs: (search_dir, storage_dir),
        }
    }

    /// POST `body` to `/api/mcp` at `seed`'s origin with `bearer`, through the
    /// real auth middleware. The status, and the body when there is one.
    async fn post(
        &self,
        seed: &WorkspaceSeed,
        bearer: Option<&str>,
        body: Value,
    ) -> (StatusCode, Value) {
        let headers: Vec<(&str, String)> = bearer
            .map(|b| vec![("Authorization", format!("Bearer {b}"))])
            .unwrap_or_default();
        self.send(seed, &headers, body.to_string().into_bytes())
            .await
    }

    /// POST raw `body` with `headers`. The status, and the body when there is
    /// one.
    async fn send(
        &self,
        seed: &WorkspaceSeed,
        headers: &[(&str, String)],
        body: Vec<u8>,
    ) -> (StatusCode, Value) {
        let workspace = context(seed);
        let resolver = self.resolver.clone();
        let limiter = self.limiter.clone();
        let app = http_test::init_service(
            App::new()
                .app_data(web::Data::new(self.pool.clone()))
                .app_data(web::Data::new(self.search.clone()))
                .app_data(web::Data::new(self.storage.clone()))
                .configure(move |cfg| {
                    if let Some(resolver) = resolver {
                        cfg.app_data(web::Data::new(resolver));
                    }
                })
                .service(
                    web::scope("/api")
                        .wrap(from_fn(backend::middleware::dual_auth_middleware))
                        .wrap_fn(move |req, srv| {
                            req.extensions_mut().insert(workspace.clone());
                            srv.call(req)
                        })
                        .configure(move |cfg| match limiter {
                            Some(limiter) => backend::handlers::mcp::config_limited(limiter)(cfg),
                            None => backend::handlers::mcp::config(cfg),
                        }),
                ),
        )
        .await;
        let mut req = http_test::TestRequest::post()
            .uri("/api/mcp")
            .insert_header(("Accept", "application/json, text/event-stream"))
            .insert_header(("Content-Type", "application/json"))
            .peer_addr("203.0.113.9:4000".parse().expect("addr"))
            .set_payload(body);
        for (name, value) in headers {
            req = req.insert_header((*name, value.clone()));
        }
        match http_test::try_call_service(&app, req.to_request()).await {
            Ok(resp) => {
                let status = resp.status();
                let bytes = http_test::read_body(resp).await;
                (
                    status,
                    serde_json::from_slice(&bytes).unwrap_or(Value::Null),
                )
            }
            Err(e) => {
                let resp = e.error_response();
                let status = resp.status();
                let bytes = actix_web::body::to_bytes(resp.into_body())
                    .await
                    .unwrap_or_default();
                (
                    status,
                    serde_json::from_slice(&bytes).unwrap_or(Value::Null),
                )
            }
        }
    }

    async fn rpc(&self, seed: &WorkspaceSeed, bearer: &str, method: &str, params: Value) -> Value {
        let (status, body) = self
            .post(
                seed,
                Some(bearer),
                json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{method}: {body}");
        body
    }

    /// A tool call's structured result, and whether it was an error.
    async fn call(
        &self,
        seed: &WorkspaceSeed,
        bearer: &str,
        tool: &str,
        args: Value,
    ) -> (bool, Value) {
        let body = self
            .rpc(
                seed,
                bearer,
                "tools/call",
                json!({ "name": tool, "arguments": args }),
            )
            .await;
        let result = &body["result"];
        assert!(result.is_object(), "{tool}: {body}");
        (
            result["isError"] == Value::Bool(true),
            result["structuredContent"].clone(),
        )
    }

    async fn ok(&self, seed: &WorkspaceSeed, bearer: &str, tool: &str, args: Value) -> Value {
        let (is_error, value) = self.call(seed, bearer, tool, args).await;
        assert!(!is_error, "{tool} failed: {value}");
        value
    }

    async fn refused(&self, seed: &WorkspaceSeed, bearer: &str, tool: &str, args: Value) -> String {
        let (is_error, value) = self.call(seed, bearer, tool, args).await;
        assert!(is_error, "{tool} should have been refused: {value}");
        value["error"]["kind"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn index(&self, ticket: &Ticket) {
        self.search
            .index_ticket(ticket, None)
            .expect("index ticket");
    }

    fn index_comments(&self, ws: i32, ticket: &Ticket) {
        let comments = run_in_workspace(&self.pool, REF, ws, |c| {
            backend::repository::comments::get_comments_by_ticket_id(
                c,
                ticket.id,
                backend::repository::ticket_visibility::CommentAudience::All,
            )
        })
        .expect("load comments");
        for c in &comments {
            self.search
                .index_comment(c, &ticket.title)
                .expect("index comment");
        }
    }

    fn commit(&self) {
        self.search.commit().expect("commit");
        self.search.reload().expect("reload");
    }
}

fn setup() -> (common::TestDb, Harness, common::TwoWorkspaces) {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(6);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    (db, Harness::new(pool), seeded)
}

#[actix_web::test]
async fn the_handshake_lists_the_tools_a_token_may_call() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let reader = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let writer = token(&h.pool, a, a.admin_uuid, &["mcp:write"]);

    let init = h
        .rpc(
            a,
            &reader,
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" }
            }),
        )
        .await;
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "nosdesk");
    assert!(init["result"]["capabilities"]["tools"].is_object());

    // The initialized notification is accepted with no body.
    let (status, _) = h
        .post(
            a,
            Some(&reader),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);

    let names = |body: &Value| -> Vec<String> {
        body["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .map(|t| t["name"].as_str().unwrap_or_default().to_string())
            .collect()
    };
    let read_tools = names(&h.rpc(a, &reader, "tools/list", json!({})).await);
    assert_eq!(
        read_tools,
        [
            "search",
            "get_ticket",
            "list_my_tickets",
            "get_documentation"
        ]
    );
    let all_tools = names(&h.rpc(a, &writer, "tools/list", json!({})).await);
    for write in ["add_internal_note", "update_ticket", "create_ticket"] {
        assert!(
            all_tools.iter().any(|t| t == write),
            "{write} listed for a writer"
        );
    }

    let unknown = h.rpc(a, &reader, "resources/list", json!({})).await;
    assert_eq!(unknown["error"]["code"], -32601);
}

#[actix_web::test]
async fn the_endpoint_takes_only_a_live_token_with_an_mcp_scope() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });

    let (status, _) = h.post(a, None, ping.clone()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "no credential");

    // A token scoped to tickets alone doesn't reach MCP.
    let tickets_only = token(&h.pool, a, a.admin_uuid, &["tickets:write"]);
    let (status, _) = h.post(a, Some(&tickets_only), ping.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "no mcp scope");

    // A revoked token stops at the next call.
    let reader = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let (status, _) = h.post(a, Some(&reader), ping.clone()).await;
    assert_eq!(status, StatusCode::OK);
    diesel::sql_query("UPDATE api_tokens SET revoked_at = now() WHERE token_hash = $1")
        .bind::<diesel::sql_types::Text, _>(backend::repository::api_tokens::hash_token(&reader))
        .execute(&mut h.pool.get().expect("conn"))
        .expect("revoke");
    let (status, _) = h.post(a, Some(&reader), ping.clone()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "revoked");

    // A token bound to B is refused at A's origin.
    let b = &seeded.b;
    let b_token = token(&h.pool, b, b.admin_uuid, &["mcp:read"]);
    let (status, _) = h.post(a, Some(&b_token), ping).await;
    assert_ne!(status, StatusCode::OK, "another workspace's token");
}

/// What the auth funnel answers a credential without an MCP scope.
const MCP_SCOPE_REFUSAL: &str =
    "The MCP endpoint needs a token with the mcp:read or mcp:write scope";

/// The API and MCP are separate permission models: `full` is the whole API
/// and no MCP, and only an explicit MCP scope opens the endpoint.
#[actix_web::test]
async fn mcp_takes_an_explicit_mcp_scope_and_full_is_not_one() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let t = ticket(&h.pool, a.workspace_id, "Monitor flickers", None);
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });

    // A full token, as every token minted before MCP carries, is refused.
    let full = token(&h.pool, a, a.admin_uuid, &["full"]);
    let (status, body) = h.post(a, Some(&full), ping.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "full token: {body}");
    assert_eq!(body["error"], MCP_SCOPE_REFUSAL, "full token");
    assert_eq!(body["code"], "FORBIDDEN", "full token");
    // So is a read-everything token.
    let star = token(&h.pool, a, a.admin_uuid, &["*:read"]);
    let (status, body) = h.post(a, Some(&star), ping.clone()).await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "read-everything token: {body}"
    );

    // mcp:read reads.
    let reader = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let read = h
        .ok(
            a,
            &reader,
            "get_ticket",
            json!({ "ticket_number": t.number }),
        )
        .await;
    assert_eq!(read["title"], "Monitor flickers", "{read}");

    // mcp:write writes.
    let writer = token(&h.pool, a, a.admin_uuid, &["mcp:write"]);
    h.ok(
        a,
        &writer,
        "add_internal_note",
        json!({ "ticket_number": t.number, "text": "Swapped the cable" }),
    )
    .await;

    // full beside mcp:write reads and writes through MCP.
    let both = token(&h.pool, a, a.admin_uuid, &["full", "mcp:write"]);
    let read = h
        .ok(a, &both, "get_ticket", json!({ "ticket_number": t.number }))
        .await;
    assert_eq!(read["title"], "Monitor flickers", "{read}");
    h.ok(
        a,
        &both,
        "add_internal_note",
        json!({ "ticket_number": t.number, "text": "Still flickers" }),
    )
    .await;

    let notes = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::comments::get_comments_by_ticket_id(
            c,
            t.id,
            backend::repository::ticket_visibility::CommentAudience::All,
        )
    })
    .expect("load comments");
    assert_eq!(notes.len(), 2, "both writers added a note");
}

#[actix_web::test]
async fn a_read_token_is_refused_every_write() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let t = ticket(&h.pool, a.workspace_id, "Printer jammed", None);
    let reader = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    for (tool, args) in [
        (
            "add_internal_note",
            json!({ "ticket_number": t.number, "text": "x" }),
        ),
        (
            "update_ticket",
            json!({ "ticket_number": t.number, "priority": "high" }),
        ),
        ("create_ticket", json!({ "title": "x" })),
    ] {
        assert_eq!(
            h.refused(a, &reader, tool, args).await,
            "not_permitted",
            "{tool}"
        );
    }
    // Nothing was written.
    let notes = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::comments::get_comments_by_ticket_id(
            c,
            t.id,
            backend::repository::ticket_visibility::CommentAudience::All,
        )
    })
    .expect("load comments");
    assert!(notes.is_empty());
}

#[actix_web::test]
async fn get_ticket_reads_by_number_within_the_tokens_workspace() {
    let (_db, h, seeded) = setup();
    let (a, b) = (&seeded.a, &seeded.b);
    let mine = ticket(
        &h.pool,
        a.workspace_id,
        "VPN drops at lunch",
        Some(a.member_uuid),
    );
    comment(
        &h.pool,
        a.workspace_id,
        &mine,
        a.admin_uuid,
        "Router firmware is old",
        true,
    );
    comment(
        &h.pool,
        a.workspace_id,
        &mine,
        a.member_uuid,
        "Still dropping today",
        false,
    );
    // B has more tickets than A, so B's numbers run past A's.
    for title in ["B one", "B two", "B secret three"] {
        ticket(&h.pool, b.workspace_id, title, None);
    }

    let staff = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let got = h
        .ok(
            a,
            &staff,
            "get_ticket",
            json!({ "ticket_number": format!("#{}", mine.number) }),
        )
        .await;
    assert_eq!(got["title"], "VPN drops at lunch");
    assert_eq!(got["ticket_number"], mine.number);
    assert!(got["status"]["name"].is_string());
    let comments = got["comments"].as_array().expect("comments");
    assert_eq!(comments.len(), 2);
    assert!(comments.iter().any(|c| c["internal_note"] == true
        && c["text"].as_str().unwrap_or_default().contains("firmware")));

    // B's third ticket has no counterpart in A: not found, and B's title
    // never appears.
    let kind = h
        .refused(a, &staff, "get_ticket", json!({ "ticket_number": 3 }))
        .await;
    assert_eq!(kind, "not_found");
}

#[actix_web::test]
async fn a_requesters_token_is_refused_at_the_door() {
    // MCP is an agent surface: a requester's token, even with mcp:write,
    // reaches no tool, so it reads no staff ticket and no internal note and
    // writes nothing.
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let theirs = ticket(
        &h.pool,
        a.workspace_id,
        "Laptop charger",
        Some(a.member_uuid),
    );
    comment(
        &h.pool,
        a.workspace_id,
        &theirs,
        a.admin_uuid,
        "Charger is on backorder",
        true,
    );
    let requester = token(&h.pool, a, a.member_uuid, &["mcp:write"]);
    for body in [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": "get_ticket", "arguments": { "ticket_number": theirs.number } } }),
        json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "add_internal_note",
                            "arguments": { "ticket_number": theirs.number, "text": "let me in" } } }),
    ] {
        let (status, answer) = h.post(a, Some(&requester), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
        assert!(!answer.to_string().contains("backorder"));
    }
    let comments = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::comments::get_comments_by_ticket_id(
            c,
            theirs.id,
            backend::repository::ticket_visibility::CommentAudience::All,
        )
    })
    .expect("load comments");
    assert_eq!(comments.len(), 1, "no note was added");
}

#[actix_web::test]
async fn list_my_tickets_lists_the_holders_assigned_tickets() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let mine = ticket(&h.pool, a.workspace_id, "Assigned to me", None);
    let _other = ticket(&h.pool, a.workspace_id, "Nobody's yet", None);
    let writer = token(&h.pool, a, a.admin_uuid, &["mcp:write"]);
    h.ok(
        a,
        &writer,
        "update_ticket",
        json!({ "ticket_number": mine.number, "assignee": "me" }),
    )
    .await;
    let listed = h
        .ok(
            a,
            &writer,
            "list_my_tickets",
            json!({ "relation": "assigned" }),
        )
        .await;
    let numbers: Vec<i64> = listed["tickets"]
        .as_array()
        .expect("tickets")
        .iter()
        .filter_map(|t| t["ticket_number"].as_i64())
        .collect();
    assert_eq!(numbers, [i64::from(mine.number)], "{listed}");
    assert_eq!(listed["total"], 1);
}

#[actix_web::test]
async fn search_finds_tickets_and_internal_notes_in_the_workspace() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let theirs = ticket(
        &h.pool,
        a.workspace_id,
        "Keyboard sticky keys",
        Some(a.member_uuid),
    );
    let hidden = ticket(&h.pool, a.workspace_id, "Keyboard order for finance", None);
    comment(
        &h.pool,
        a.workspace_id,
        &theirs,
        a.admin_uuid,
        "zebracable vendor quote",
        true,
    );
    h.index(&theirs);
    h.index(&hidden);
    h.index_comments(a.workspace_id, &theirs);
    h.commit();

    let staff = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let found = h
        .ok(a, &staff, "search", json!({ "query": "keyboard" }))
        .await;
    let numbers: Vec<i64> = found["results"]
        .as_array()
        .expect("results")
        .iter()
        .filter_map(|r| r["ticket_number"].as_i64())
        .collect();
    assert!(numbers.contains(&i64::from(theirs.number)), "{found}");
    assert!(numbers.contains(&i64::from(hidden.number)), "{found}");
    let note = h
        .ok(a, &staff, "search", json!({ "query": "zebracable" }))
        .await;
    assert_eq!(note["results"][0]["internal_note"], true, "{note}");
}

#[actix_web::test]
async fn writes_land_as_the_holder_through_mcp_and_are_audited() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let t = ticket(
        &h.pool,
        a.workspace_id,
        "Wifi in the warehouse",
        Some(a.member_uuid),
    );
    let writer = token(&h.pool, a, a.admin_uuid, &["mcp:write"]);

    let note = h
        .ok(
            a,
            &writer,
            "add_internal_note",
            json!({ "ticket_number": t.number, "text": "Access point on **level 2** replaced" }),
        )
        .await;
    assert_eq!(note["internal_note"], true);
    let saved = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::comments::get_comments_by_ticket_id(
            c,
            t.id,
            backend::repository::ticket_visibility::CommentAudience::All,
        )
    })
    .expect("load comments");
    assert_eq!(saved.len(), 1);
    assert!(saved[0].is_internal, "a note through MCP is internal");
    assert_eq!(saved[0].user_uuid, a.admin_uuid);
    // The note itself says so, and not with which token: the history that
    // does is pruned.
    assert_eq!(saved[0].via.as_deref(), Some("mcp"));

    // The same person writing it themselves is told apart.
    let own = ticket(&h.pool, a.workspace_id, "By hand", Some(a.member_uuid));
    comment(&h.pool, a.workspace_id, &own, a.admin_uuid, "Mine", true);
    let by_hand = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::comments::get_comments_by_ticket_id(
            c,
            own.id,
            backend::repository::ticket_visibility::CommentAudience::All,
        )
    })
    .expect("load comments");
    assert_eq!(by_hand[0].via, None);

    let updated = h
        .ok(
            a,
            &writer,
            "update_ticket",
            json!({ "ticket_number": t.number, "priority": "high", "assignee": "me" }),
        )
        .await;
    assert_eq!(updated["priority"], "high");
    assert_eq!(updated["assignee"]["uuid"], a.admin_uuid.to_string());

    let kind = h
        .refused(
            a,
            &writer,
            "update_ticket",
            json!({ "ticket_number": t.number, "status": "No such state" }),
        )
        .await;
    assert_eq!(kind, "invalid_input");

    // A status by the workspace's own name.
    let state_name = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::workflow_states::list_all(c)
    })
    .expect("states")
    .into_iter()
    .find(|s| s.archived_at.is_none() && !s.is_default)
    .expect("a second state")
    .name;
    let moved = h
        .ok(
            a,
            &writer,
            "update_ticket",
            json!({ "ticket_number": t.number, "status": state_name.to_uppercase() }),
        )
        .await;
    assert_eq!(moved["status"]["name"], state_name);

    let created = h
        .ok(
            a,
            &writer,
            "create_ticket",
            json!({ "title": "Site visit: replace UPS", "description": "Bring the spare", "priority": "medium" }),
        )
        .await;
    let number = created["ticket_number"].as_i64().expect("a number");
    let got = h
        .ok(a, &writer, "get_ticket", json!({ "ticket_number": number }))
        .await;
    assert_eq!(got["title"], "Site visit: replace UPS");
    assert_eq!(got["requester"]["uuid"], a.admin_uuid.to_string());
    assert_eq!(got["comments"][0]["internal_note"], true);

    // The writes say they came through MCP with this token, and every call
    // is in the audit trail with no argument text.
    let token_uuid: Uuid = backend::schema::api_tokens::table
        .filter(
            backend::schema::api_tokens::token_hash
                .eq(backend::repository::api_tokens::hash_token(&writer)),
        )
        .select(backend::schema::api_tokens::uuid)
        .first(&mut h.pool.get().expect("conn"))
        .expect("token uuid");
    let marker = format!("mcp:{token_uuid}");
    let (refs, audits) = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        use backend::schema::sync_actions::dsl as s;
        let refs: Vec<(String, Option<String>)> = s::sync_actions
            .filter(s::event_type.eq_any(["comment.created", "ticket.updated"]))
            .filter(s::actor_kind.eq("user"))
            .select((s::event_type, s::actor_ref))
            .load(c)?;
        let audits: Vec<Value> = s::sync_actions
            .filter(s::event_type.eq("data.mcp.tool_called"))
            .select(s::data)
            .load(c)?;
        Ok::<_, diesel::result::Error>((refs, audits))
    })
    .expect("load events");
    assert!(!refs.is_empty());
    for (event, actor_ref) in &refs {
        assert_eq!(actor_ref.as_deref(), Some(marker.as_str()), "{event}");
    }
    assert!(audits.len() >= 6, "{audits:?}");
    assert!(audits
        .iter()
        .all(|d| d["token_uuid"] == token_uuid.to_string()));
    assert!(audits
        .iter()
        .any(|d| d["tool"] == "update_ticket" && d["outcome"] == "invalid_input"));
    let text = Value::Array(audits).to_string();
    assert!(!text.contains("level 2") && !text.contains("UPS"), "{text}");
}

fn page(
    pool: &TestPool,
    ws: i32,
    title: &str,
    author: Uuid,
    only_for: Option<Uuid>,
) -> (i32, String) {
    use backend::models::{DocumentationStatus, NewDocumentationPage};
    use backend::schema::documentation_pages;
    let slug = format!(
        "{}-{}",
        title.to_lowercase().replace(' ', "-"),
        &Uuid::new_v4().simple().to_string()[..6]
    );
    let id = run_in_workspace(pool, REF, ws, |c| {
        let id: i32 = diesel::insert_into(documentation_pages::table)
            .values(&NewDocumentationPage {
                uuid: Uuid::new_v4(),
                title: title.to_string(),
                slug: slug.clone(),
                icon: None,
                cover_image: None,
                status: DocumentationStatus::Published,
                created_by: author,
                last_edited_by: author,
                parent_id: None,
                display_order: None,
                is_public: false,
                is_template: false,
                yjs_state_vector: None,
                yjs_document: None,
                yjs_client_id: None,
                has_unsaved_changes: false,
            })
            .returning(documentation_pages::id)
            .get_result(c)?;
        if let Some(user) = only_for {
            backend::repository::set_page_visibility(c, id, vec![], vec![user], None)?;
        }
        Ok::<_, diesel::result::Error>(id)
    })
    .expect("insert page");
    (id, slug)
}

#[actix_web::test]
async fn get_documentation_follows_page_access() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let (open, open_slug) = page(&h.pool, a.workspace_id, "Printer guide", a.admin_uuid, None);
    // Restricted to the admin by a direct grant: another agent can't open it.
    let (hidden, hidden_slug) = page(
        &h.pool,
        a.workspace_id,
        "Payroll runbook",
        a.admin_uuid,
        Some(a.admin_uuid),
    );

    // An agent with no grant on the restricted page.
    let outsider = {
        let mut conn = h.pool.get().expect("conn");
        common::insert_plain_user(&mut conn, "Outsider Agent")
    };
    run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        backend::repository::workspaces::add_membership(
            c,
            a.workspace_id,
            outsider,
            "agent",
            backend::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("seat the outsider");
    let member = token(&h.pool, a, outsider, &["mcp:read"]);
    let got = h
        .ok(a, &member, "get_documentation", json!({ "page_id": open }))
        .await;
    assert_eq!(got["title"], "Printer guide");
    let got = h
        .ok(
            a,
            &member,
            "get_documentation",
            json!({ "slug": open_slug }),
        )
        .await;
    assert_eq!(got["page_id"], open);
    for args in [json!({ "page_id": hidden }), json!({ "slug": hidden_slug })] {
        assert_eq!(
            h.refused(a, &member, "get_documentation", args).await,
            "not_found"
        );
    }

    let admin = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let got = h
        .ok(a, &admin, "get_documentation", json!({ "page_id": hidden }))
        .await;
    assert_eq!(got["title"], "Payroll runbook");
    assert_eq!(
        h.refused(a, &admin, "get_documentation", json!({})).await,
        "invalid_input"
    );
}

#[actix_web::test]
async fn a_session_is_not_an_api_token() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let admin = backend::repository::users::get_user_by_uuid(
        &a.admin_uuid,
        &mut h.pool.get().expect("conn"),
    )
    .expect("load admin");
    let jwt = common::session_bearer(&h.pool, &admin);
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" })
        .to_string()
        .into_bytes();

    // The app's session JWT as a bearer, as the mobile app sends it.
    let (status, body) = h
        .send(
            a,
            &[("Authorization", format!("Bearer {jwt}"))],
            ping.clone(),
        )
        .await;
    // The session authenticated; its `full` scope isn't an MCP scope.
    assert_eq!(status, StatusCode::FORBIDDEN, "session bearer: {body}");
    assert_eq!(body["error"], MCP_SCOPE_REFUSAL, "session bearer");
    // The browser's session cookie.
    let (status, body) = h
        .send(a, &[("Cookie", format!("access_token={jwt}"))], ping)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "session cookie: {body}");
    assert_eq!(body["error"], MCP_SCOPE_REFUSAL, "session cookie");
}

#[actix_web::test]
async fn each_token_has_its_own_quota() {
    let Ok(redis) = std::env::var("TEST_REDIS_URL") else {
        return;
    };
    let (_db, mut h, seeded) = setup();
    let a = &seeded.a;
    h.limiter = Some(web::Data::new(
        backend::middleware::RequestLimiter::build(
            "mcp",
            &redis,
            3,
            std::time::Duration::from_secs(60),
            backend::handlers::mcp::rate_limit_key,
        )
        .expect("limiter"),
    ));
    let busy = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let other = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    for n in 1..=3 {
        let (status, _) = h.post(a, Some(&busy), ping.clone()).await;
        assert_eq!(status, StatusCode::OK, "call {n}");
    }
    let (status, _) = h.post(a, Some(&busy), ping.clone()).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "call 4");
    // Another token from the same address still has its allowance.
    let (status, _) = h.post(a, Some(&other), ping).await;
    assert_eq!(status, StatusCode::OK, "another token");
}

#[actix_web::test]
async fn create_ticket_reports_the_ticket_when_its_description_fails() {
    let (_db, mut h, seeded) = setup();
    let a = &seeded.a;
    // Without the mail resolver the comment handler can't run, so the
    // description fails after the ticket commits.
    h.resolver = None;
    let writer = token(&h.pool, a, a.admin_uuid, &["mcp:write"]);
    let created = h
        .ok(
            a,
            &writer,
            "create_ticket",
            json!({ "title": "Badge reader offline", "description": "Front door" }),
        )
        .await;
    let number = created["ticket_number"].as_i64().expect("a ticket number");
    assert_eq!(created["description_saved"], false, "{created}");
    assert!(created["warning"]
        .as_str()
        .is_some_and(|w| w.contains(&format!("#{number}"))));
    let count: i64 = run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
        use backend::schema::tickets::dsl as t;
        t::tickets
            .filter(t::title.eq("Badge reader offline"))
            .count()
            .get_result(c)
    })
    .expect("count");
    assert_eq!(count, 1);
}

#[actix_web::test]
async fn the_protocol_version_header_and_batches() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let reader = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let auth = ("Authorization", format!("Bearer {reader}"));
    let ping = |id: i64| json!({ "jsonrpc": "2.0", "id": id, "method": "ping" });

    // A 2024-11-05 client negotiates its own revision.
    let init = h
        .rpc(
            a,
            &reader,
            "initialize",
            json!({ "protocolVersion": "2024-11-05", "capabilities": {},
                    "clientInfo": { "name": "old", "version": "1" } }),
        )
        .await;
    assert_eq!(init["result"]["protocolVersion"], "2024-11-05");

    // A known header is fine; an unknown one is refused.
    let (status, _) = h
        .send(
            a,
            &[auth.clone(), ("MCP-Protocol-Version", "2025-06-18".into())],
            ping(1).to_string().into_bytes(),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = h
        .send(
            a,
            &[auth.clone(), ("MCP-Protocol-Version", "1999-01-01".into())],
            ping(1).to_string().into_bytes(),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], -32600);

    // Unparseable and malformed messages are 400 with a JSON-RPC error.
    let (status, body) = h
        .send(a, std::slice::from_ref(&auth), b"{nope".to_vec())
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], -32700);
    let (status, body) = h
        .send(
            a,
            std::slice::from_ref(&auth),
            br#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#.to_vec(),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], -32600);

    // A batch from a client before 2025-06-18: each request answered, the
    // notification not, a bad entry with its own error.
    let batch = json!([
        ping(1),
        { "jsonrpc": "2.0", "method": "notifications/initialized" },
        { "jsonrpc": "2.0", "id": 2, "method": "tools/call",
          "params": { "name": "search", "arguments": { "query": "x" } } },
        7
    ])
    .to_string()
    .into_bytes();
    let (status, body) = h.send(a, std::slice::from_ref(&auth), batch.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let answers = body.as_array().expect("a batch answer");
    assert_eq!(answers.len(), 3, "{body}");
    assert_eq!(answers[0]["id"], 1);
    assert_eq!(answers[1]["id"], 2);
    assert!(answers[1]["result"].is_object());
    assert_eq!(answers[2]["error"]["code"], -32600);
    // A batch past the cap runs none of its messages.
    let long = serde_json::Value::Array((0..11).map(ping).collect())
        .to_string()
        .into_bytes();
    let (status, body) = h.send(a, std::slice::from_ref(&auth), long).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["error"]["code"], -32600);
    // A body past the limit isn't read.
    let (status, _) = h
        .send(a, std::slice::from_ref(&auth), vec![b' '; 256 * 1024 + 1])
        .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    // A client on 2025-06-18 or later may not batch.
    let (status, _) = h
        .send(
            a,
            &[auth.clone(), ("MCP-Protocol-Version", "2025-06-18".into())],
            batch,
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    // A batch of notifications alone is accepted with no body.
    let (status, _) = h
        .send(
            a,
            &[auth],
            json!([{ "jsonrpc": "2.0", "method": "notifications/initialized" }])
                .to_string()
                .into_bytes(),
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

#[actix_web::test]
async fn a_call_to_an_unknown_tool_is_audited_without_its_name() {
    let (_db, h, seeded) = setup();
    let a = &seeded.a;
    let reader = token(&h.pool, a, a.admin_uuid, &["mcp:read"]);
    let body = h
        .rpc(
            a,
            &reader,
            "tools/call",
            json!({ "name": "drop_all_tables_probe", "arguments": {} }),
        )
        .await;
    assert_eq!(body["error"]["code"], -32602);
    let body = h
        .rpc(a, &reader, "tools/call", json!({ "arguments": {} }))
        .await;
    assert_eq!(body["error"]["code"], -32602);

    let rows: Vec<(Value, Vec<Option<String>>)> =
        run_in_workspace(&h.pool, REF, a.workspace_id, |c| {
            use backend::schema::sync_actions::dsl as s;
            s::sync_actions
                .filter(s::event_type.eq("data.mcp.tool_called"))
                .select((s::data, s::groups))
                .load(c)
        })
        .expect("load audit");
    assert_eq!(rows.len(), 2, "{rows:?}");
    for (data, groups) in &rows {
        assert_eq!(data["tool"], "unknown");
        assert_eq!(data["outcome"], "unknown_tool");
        assert!(!data.to_string().contains("drop_all_tables_probe"));
        // Kept out of every client's sync feed and webhooks.
        assert!(groups.is_empty(), "{groups:?}");
    }
}
