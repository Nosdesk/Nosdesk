//! The timeline's `field` source (R12): changes to an asset's own fields,
//! read from `audit_log`. A workspace admin on a credential that reads the
//! audit log gets one entry per write, its changes field by field in the
//! kind's order and titles, references named and a removed one unnamed;
//! an agent, a requester and an admin's narrowed token get none. A write
//! that only touched a timestamp, the stock on hand or the sync's
//! `last_sync_time` is no entry, rows past the audit horizon are absent,
//! entries take their place among the other sources, and pages
//! concatenate to the whole list. The export and the record card carry
//! them only when asked.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use chrono::{Duration, Utc};
use diesel::prelude::*;
use diesel::sql_types::{Integer, Text, Timestamptz};
use serde_json::{json, Value};
use uuid::Uuid;

use backend::db::DbConnection;
use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{AssetUpdate, Claims, NewAsset, UpdateSiteSettings};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{assets as asset_repo, site_settings};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:asset_timeline_fields";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    agent: Uuid,
    /// A dock of kind `dock`.
    asset: i32,
    /// Another asset a dock attribute can name.
    screen: i32,
    search: std::sync::Arc<backend::services::search::SearchService>,
    _search_dir: tempfile::TempDir,
}

fn in_ws<T>(f: &Fixture, op: impl FnOnce(&mut DbConnection) -> QueryResult<T>) -> T {
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, op).expect("run in the workspace")
}

fn new_asset(pool: &TestPool, ws: &WorkspaceSeed, name: &str, kind: &str) -> i32 {
    run_in_workspace(pool, REF, ws.workspace_id, |c| {
        asset_repo::create_device(
            c,
            NewAsset {
                name: name.to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: Some("Studio A".to_string()),
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: Some(format!("TAG-{name}")),
                kind: kind.to_string(),
                attributes: json!({}),
                quantity: None,
                unit: None,
                external_sync_source: None,
                low_stock_threshold: None,
                created_by: None,
                purchase_cost_minor: None,
                purchase_cost_currency: None,
            },
        )
    })
    .expect("seed asset")
    .id
}

/// Workspace A: an agent, requesters shown every asset, the currency AUD,
/// and a `dock` kind with a staff-only cost, an owner, a screen and a
/// colour, in that order.
fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn")).a;
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent");
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )?;
        site_settings::update_site_settings(
            c,
            UpdateSiteSettings {
                requester_asset_visibility: Some("all".to_string()),
                currency_code: Some(Some("AUD".to_string())),
                ..Default::default()
            },
        )
    })
    .expect("seed the agent and settings");
    diesel::sql_query(
        "INSERT INTO asset_kinds (slug, label, attribute_schema, field_order, sort_order, is_builtin, category, workspace_id)
         VALUES ('dock', 'Dock', $1::jsonb, ARRAY['cost', 'owner', 'screen', 'colour'], 500, false, 'physical', $2)
         ON CONFLICT (workspace_id, slug) DO UPDATE SET attribute_schema = EXCLUDED.attribute_schema",
    )
    .bind::<Text, _>(
        json!({
            "type": "object",
            "properties": {
                "colour": { "type": "string" },
                "screen": { "type": "string", "format": "asset-ref", "title": "Screen" },
                "owner": { "type": "string", "format": "user-uuid", "title": "Owner" },
                "cost": { "type": "object", "format": "money", "staffOnly": true, "title": "Replacement cost" }
            }
        })
        .to_string(),
    )
    .bind::<Integer, _>(ws.workspace_id)
    .execute(&mut pool.get().expect("conn"))
    .expect("seed the kind");
    let asset = new_asset(&pool, &ws, "DOCK-1", "dock");
    let screen = new_asset(&pool, &ws, "SCREEN-1", "dock");
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = std::sync::Arc::new(
        backend::services::search::SearchService::new(search_dir.path(), &pool).expect("search"),
    );
    Fixture {
        pool,
        ws,
        agent,
        asset,
        screen,
        search,
        _search_dir: search_dir,
    }
}

/// `method uri` as `viewer` on a credential of `scope`.
async fn call_scoped(
    f: &Fixture,
    viewer: Uuid,
    scope: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, String) {
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Viewer".to_string(),
        email: format!("{viewer}@example.com"),
        platform_role: "user".to_string(),
        scope: scope.to_string(),
        sid: None,
        workspace_uuid: None,
        exp: (Utc::now().timestamp() + 3600) as usize,
        iat: Utc::now().timestamp() as usize,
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
            .app_data(web::Data::new(common::test_storage()))
            .app_data(web::Data::new(f.search.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::assets::config)),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(uri);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// An edit of the asset as the admin, through `PUT /assets/{id}`.
async fn edit(f: &Fixture, body: Value) {
    let uri = format!("/api/assets/{}", f.asset);
    let (status, text) =
        call_scoped(f, f.ws.admin_uuid, "full", Method::PUT, &uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
}

/// A timeline page as `viewer` reads it on `scope`.
async fn timeline(f: &Fixture, viewer: Uuid, scope: &str, query: &str) -> Value {
    let uri = format!("/api/assets/{}/timeline?{query}", f.asset);
    let (status, body) = call_scoped(f, viewer, scope, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    serde_json::from_str(&body).expect("a JSON page")
}

fn entries(page: &Value) -> Vec<Value> {
    page["entries"].as_array().expect("entries").clone()
}

fn of_source(page: &Value, source: &str) -> Vec<Value> {
    entries(page)
        .into_iter()
        .filter(|e| e["source"] == source)
        .collect()
}

/// The fields an entry changed, in order.
fn fields(entry: &Value) -> Vec<String> {
    entry["data"]["changes"]
        .as_array()
        .expect("changes")
        .iter()
        .map(|c| c["field"].as_str().expect("field").to_string())
        .collect()
}

/// A write as the Microsoft sync makes one: through the repository, as the
/// sync does, with no person behind it.
fn sync_write(f: &Fixture, update: AssetUpdate) {
    in_ws(f, |c| asset_repo::update_device(c, f.asset, update));
}

/// An `audit_log` row for an edit of the asset's location at `occurred_at`,
/// as the trigger writes one.
fn audit_row_at(f: &Fixture, occurred_at: chrono::DateTime<Utc>, before: &str, after: &str) {
    diesel::sql_query(
        "INSERT INTO audit_log (table_name, pk_text, op, before_jsonb, after_jsonb, changed_cols, \
           actor_uuid, occurred_at, workspace_id) \
         VALUES ('assets', $1, 'U', jsonb_build_object('kind', 'dock', 'location', $2::text), \
           jsonb_build_object('kind', 'dock', 'location', $3::text), ARRAY['location'], NULL, $4, $5)",
    )
    .bind::<Text, _>(f.asset.to_string())
    .bind::<Text, _>(before)
    .bind::<Text, _>(after)
    .bind::<Timestamptz, _>(occurred_at)
    .bind::<Integer, _>(f.ws.workspace_id)
    .execute(&mut f.pool.get().expect("conn"))
    .expect("an audit row");
}

#[actix_web::test]
async fn an_admin_reads_each_write_field_by_field_and_no_one_else_does() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let member = f.ws.member_uuid;

    edit(&f, json!({ "location": "Studio B", "notes": "Loose port" })).await;
    edit(
        &f,
        json!({
            "attributes": {
                "colour": "Black",
                "owner": member.to_string(),
                "screen": f.screen.to_string(),
                "cost": { "amount": "250" }
            },
            "purchase_cost": { "amount": "1250.50" }
        }),
    )
    .await;
    // The sync rewrites its own time and the stock count moves: neither is
    // a change of the asset's fields.
    sync_write(
        &f,
        AssetUpdate {
            attributes: Some(json!({
                "colour": "Black",
                "owner": member.to_string(),
                "screen": f.screen.to_string(),
                "cost": { "amount": "250.00", "currency": "AUD" },
                "last_sync_time": "2026-11-30T01:00:00Z"
            })),
            ..Default::default()
        },
    );
    sync_write(
        &f,
        AssetUpdate {
            quantity: Some(Some(bigdecimal::BigDecimal::from(3))),
            ..Default::default()
        },
    );
    // The screen it names goes, which leaves its reference unnamed.
    in_ws(&f, |c| {
        diesel::delete(backend::schema::assets::table.find(f.screen)).execute(c)
    });

    let admin = timeline(&f, f.ws.admin_uuid, "full", "sources=field").await;
    let changes = of_source(&admin, "field");
    assert_eq!(changes.len(), 2, "{admin}");
    // Newest first: the attributes, then the location and notes.
    assert_eq!(
        fields(&changes[0]),
        vec!["purchase_cost", "cost", "owner", "screen", "colour"],
        "the cost first among the columns, the attributes in the kind's order"
    );
    assert_eq!(fields(&changes[1]), vec!["location", "notes"]);
    let first = &changes[0]["data"];
    assert_eq!(
        first["changes"][0],
        json!({
            "field": "purchase_cost", "attribute": false, "label": null, "format": "money",
            "before": null, "after": { "amount": "1250.50", "currency": "AUD" }
        })
    );
    assert_eq!(first["changes"][1]["label"], "Replacement cost");
    assert_eq!(first["changes"][2]["format"], "user");
    assert_eq!(first["changes"][3]["format"], "asset");
    assert_eq!(first["changes"][4]["label"], Value::Null);
    // The owner is named; the deleted screen is not, which reads as removed.
    assert!(
        first["names"]["users"][member.to_string()].is_string(),
        "{first}"
    );
    assert_eq!(first["names"]["assets"], json!({}), "{first}");
    assert_eq!(
        changes[1]["data"]["changes"][0],
        json!({
            "field": "location", "attribute": false, "label": null, "format": "text",
            "before": "Studio A", "after": "Studio B"
        })
    );
    assert_eq!(changes[1]["actor_uuid"], json!(f.ws.admin_uuid));
    assert!(admin["field_history_from"].is_string(), "{admin}");

    // An agent, a requester, a platform admin with an agent's seat here,
    // and the admin on a token narrowed to assets get no field entry,
    // staff-only value or not, and no horizon: the audit log's own gate.
    let platform_admin = common::insert_plain_user(&mut f.pool.get().expect("conn"), "Platform");
    diesel::sql_query("UPDATE users SET platform_role = 'platform_admin' WHERE uuid = $1")
        .bind::<diesel::sql_types::Uuid, _>(platform_admin)
        .execute(&mut f.pool.get().expect("conn"))
        .expect("make a platform admin");
    in_ws(&f, |c| {
        add_membership(
            c,
            f.ws.workspace_id,
            platform_admin,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    });
    for (viewer, scope, who) in [
        (f.agent, "full", "agent"),
        (member, "full", "member"),
        (platform_admin, "full", "platform admin with an agent seat"),
        (f.ws.admin_uuid, "assets:read", "admin's assets:read token"),
    ] {
        for query in ["sources=field", ""] {
            let page = timeline(&f, viewer, scope, query).await;
            assert!(
                of_source(&page, "field").is_empty(),
                "{who} {query}: {page}"
            );
            assert!(page.get("field_history_from").is_none(), "{who}: {page}");
            assert!(!page.to_string().contains("1250.50"), "{who}: {page}");
        }
    }

    // The export carries them only when asked, and the record card never.
    let export = |query: &'static str| {
        let f = &f;
        async move {
            let (status, body) = call_scoped(
                f,
                f.ws.admin_uuid,
                "full",
                Method::GET,
                &format!("/api/assets/export?scope=timeline&format=json{query}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            serde_json::from_str::<Value>(&body).expect("json rows")
        }
    };
    let sources = |rows: &Value| -> Vec<String> {
        rows.as_array()
            .expect("rows")
            .iter()
            .map(|r| r["source"].as_str().expect("source").to_string())
            .collect()
    };
    assert!(!sources(&export("").await).contains(&"field".to_string()));
    let asked = export("&sources=field").await;
    assert_eq!(sources(&asked), vec!["field", "field"], "{asked}");
    assert_eq!(asked[1]["summary"], "location, notes");
    let (status, card) = call_scoped(
        &f,
        f.ws.admin_uuid,
        "full",
        Method::GET,
        &format!("/api/assets/{}/record-card", f.asset),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!card.contains(",field,"), "{card}");
}

/// Field entries take their place among the other sources by when they
/// happened, and pages of any size concatenate to the whole list.
#[actix_web::test]
async fn field_entries_sit_in_order_among_the_rest_and_page_stably() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    edit(&f, json!({ "location": "Studio B" })).await;
    let uri = format!("/api/assets/{}/lifecycle", f.asset);
    let (status, body) = call_scoped(
        &f,
        f.ws.admin_uuid,
        "full",
        Method::POST,
        &uri,
        Some(json!({ "to_status": "in_repair", "reason": "Loose port" })),
    )
    .await;
    assert!(status.is_success(), "{body}");
    edit(&f, json!({ "location": "Bench" })).await;
    edit(&f, json!({ "name": "DOCK-1B" })).await;

    let whole = timeline(&f, f.ws.admin_uuid, "full", "limit=200").await;
    let listed = entries(&whole);
    let sources: Vec<&str> = listed
        .iter()
        .map(|e| e["source"].as_str().expect("source"))
        .collect();
    assert_eq!(
        sources,
        vec!["field", "field", "status", "field", "marker"],
        "{whole}"
    );
    let all: Vec<String> = entries(&whole)
        .iter()
        .map(|e| e["key"].as_str().expect("key").to_string())
        .collect();
    for size in [1, 2, 3] {
        let mut seen = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut query = format!("limit={size}");
            if let Some(c) = &cursor {
                query.push_str(&format!("&before={}", urlencoding::encode(c)));
            }
            let page = timeline(&f, f.ws.admin_uuid, "full", &query).await;
            seen.extend(
                entries(&page)
                    .iter()
                    .map(|e| e["key"].as_str().expect("key").to_string()),
            );
            match page["next_cursor"].as_str() {
                Some(next) => cursor = Some(next.to_string()),
                None => break,
            }
        }
        assert_eq!(seen, all, "pages of {size}");
    }
}

/// The source goes back as far as the audit log keeps rows: an older row
/// still waiting for its partition to be dropped is not read.
#[actix_web::test]
async fn rows_past_the_audit_horizon_are_absent() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let days = i64::from(backend::repository::audit_log::retention_days());
    audit_row_at(&f, Utc::now() - Duration::days(days + 30), "Old A", "Old B");
    audit_row_at(
        &f,
        Utc::now() - Duration::days(days - 30),
        "Kept A",
        "Kept B",
    );

    let page = timeline(&f, f.ws.admin_uuid, "full", "sources=field").await;
    let changes = of_source(&page, "field");
    assert_eq!(changes.len(), 1, "{page}");
    assert_eq!(changes[0]["data"]["changes"][0]["after"], "Kept B");
    let from: chrono::DateTime<Utc> =
        serde_json::from_value(page["field_history_from"].clone()).expect("a moment");
    let expected = Utc::now() - Duration::days(days);
    assert!((from - expected).num_minutes().abs() < 5, "{from}");
}

/// The timeline export reads at most a cap of field changes; past it, it
/// asks for a narrower window rather than reading them all.
#[actix_web::test]
async fn an_export_of_more_field_changes_than_the_cap_asks_for_a_window() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    // 10,001 location edits, a minute apart, ending yesterday.
    diesel::sql_query(
        "INSERT INTO audit_log (table_name, pk_text, op, before_jsonb, after_jsonb, changed_cols, \
           occurred_at, workspace_id) \
         SELECT 'assets', $1, 'U', jsonb_build_object('kind', 'dock', 'location', 'A' || n), \
           jsonb_build_object('kind', 'dock', 'location', 'B' || n), ARRAY['location'], \
           now() - interval '1 day' - make_interval(mins => n), $2 \
         FROM generate_series(1, 10001) AS n",
    )
    .bind::<Text, _>(f.asset.to_string())
    .bind::<Integer, _>(f.ws.workspace_id)
    .execute(&mut f.pool.get().expect("conn"))
    .expect("audit rows");
    let export = |query: String| {
        let f = &f;
        async move {
            call_scoped(
                f,
                f.ws.admin_uuid,
                "full",
                Method::GET,
                &format!("/api/assets/export?scope=timeline&format=json&sources=field{query}"),
                None,
            )
            .await
        }
    };
    let (status, body) = export(String::new()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("narrow it with from and to"), "{body}");
    // The newest two days' fit.
    let to = (Utc::now() - Duration::days(1)).date_naive();
    let from = to - Duration::days(1);
    let (status, body) = export(format!("&from={from}&to={to}")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let rows: Value = serde_json::from_str(&body).expect("rows");
    assert!(!rows.as_array().expect("rows").is_empty());
}
