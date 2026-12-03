//! A workspace can show requesters no assets
//! (`site_settings.requester_asset_visibility`). Under `all`, the default, a
//! requester (workspace role `member`) gets the workspace's assets like staff
//! do. Under `none` they get no asset record anywhere: not in the sync
//! snapshot, the delta or the live stream, not on any asset route, and not
//! embedded in a ticket or their profile. Staff are unaffected. Switching back
//! brings the assets back.

use std::collections::HashSet;
use std::sync::Arc;

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use futures::StreamExt;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::handlers::sse::{Envelope, SseEvent, SseState, SseStream};
use backend::handlers::sync::delta::ActionRow;
use backend::middleware::RequestContext;
use backend::models::{AssetUpdate, Claims, NewAsset, NewTicket};
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::services::search::SearchService;
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;
use backend::sync::visibility::SyncViewer;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:requester_asset_visibility";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    admin: Uuid,
    agent: Uuid,
    member: Uuid,
    /// The member's laptop, linked to their ticket.
    asset: i32,
    ticket: i32,
    search: Arc<SearchService>,
    _search_dir: tempfile::TempDir,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(6);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let ws = seeded.a;
    let (admin, member) = (ws.admin_uuid, ws.member_uuid);
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent");
    let (asset, ticket) = run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        add_membership(
            c,
            ws.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )?;
        let asset = backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "Member laptop".to_string(),
                serial_number: Some("SN-REQ-VIS-1".to_string()),
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: Some(member),
                purchase_date: None,
                asset_tag: Some("TAG-REQ-VIS".to_string()),
                kind: "computer".to_string(),
                attributes: json!({}),
                quantity: None,
                unit: None,
                external_sync_source: None,
                low_stock_threshold: None,
                created_by: None,
                purchase_cost_minor: None,
                purchase_cost_currency: None,
            },
        )?
        .id;
        let state = backend::repository::workflow_states::default_state(c)?.id;
        let ticket: i32 = diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Laptop won't boot".to_string(),
                workflow_state_id: state,
                requester_uuid: Some(member),
                ..Default::default()
            })
            .returning(backend::schema::tickets::id)
            .get_result(c)?;
        backend::repository::tickets::add_device_to_ticket(c, ticket, asset)?;
        Ok::<_, diesel::result::Error>((asset, ticket))
    })
    .expect("seed asset and ticket");
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = Arc::new(SearchService::new(search_dir.path(), &pool).expect("init search"));
    Fixture {
        pool,
        ws,
        admin,
        agent,
        member,
        asset,
        ticket,
        search,
        _search_dir: search_dir,
    }
}

/// Call `uri` as `viewer` in the fixture's workspace.
async fn call(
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
            .app_data(web::Data::new(f.search.clone()))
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
                    .configure(backend::handlers::asset_settings::config)
                    .configure(backend::handlers::assets::config)
                    .configure(backend::handlers::search::config)
                    .service(
                        web::resource("/tickets/{id}")
                            .route(web::get().to(backend::handlers::get_ticket))
                            .route(web::patch().to(backend::handlers::update_ticket_partial)),
                    )
                    .route(
                        "/groups/{uuid}",
                        web::get().to(backend::handlers::groups::get_group_details),
                    )
                    .route(
                        "/tickets/{id}/asset-usage",
                        web::get().to(backend::handlers::asset_usage::list_for_ticket),
                    )
                    .route(
                        "/tickets/{id}/loans",
                        web::get().to(backend::handlers::asset_loans::list_for_ticket),
                    )
                    .route(
                        "/users/{uuid}/profile",
                        web::get().to(backend::handlers::users::get_user_profile_bundle),
                    ),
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

async fn get_json(f: &Fixture, viewer: Uuid, uri: &str) -> Value {
    let (status, body) = call(f, viewer, Method::GET, uri, None).await;
    assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
    serde_json::from_str(&body).unwrap_or_else(|_| panic!("GET {uri} json: {body}"))
}

async fn get_status(f: &Fixture, viewer: Uuid, uri: &str) -> StatusCode {
    call(f, viewer, Method::GET, uri, None).await.0
}

async fn set_visibility(f: &Fixture, viewer: Uuid, visibility: &str) -> StatusCode {
    call(
        f,
        viewer,
        Method::PUT,
        "/api/admin/asset-settings",
        Some(json!({ "requester_visibility": visibility })),
    )
    .await
    .0
}

/// The bootstrap snapshot as `viewer` asks for it, with the open ticket's
/// group: its `__meta__` header and its records.
async fn bootstrap(f: &Fixture, viewer: Uuid) -> (Value, Vec<Value>) {
    let uri = format!(
        "/api/sync/bootstrap?groups=workspace:{},user:{viewer},ticket:{}&schema=test",
        f.ws.workspace_id, f.ticket
    );
    let (status, body) = call(f, viewer, Method::GET, &uri, None).await;
    assert_eq!(status, StatusCode::OK, "bootstrap: {body}");
    let lines: Vec<Value> = body
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<Value>(l).expect("bootstrap line"))
        .collect();
    let meta = lines
        .iter()
        .find_map(|l| l.get("__meta__").cloned())
        .expect("a meta header");
    let rows = lines
        .into_iter()
        .filter(|row| row.get("__model__").is_some())
        .collect();
    (meta, rows)
}

/// The newest action in the workspace's feed.
fn newest_action(f: &Fixture) -> i64 {
    use backend::schema::sync_actions;
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sync_actions::table
            .select(diesel::dsl::max(sync_actions::sync_id))
            .first::<Option<i64>>(c)
    })
    .expect("newest action")
    .unwrap_or(0)
}

/// The delta from the start of the feed as `viewer` asks for it, once it
/// covers the newest action, and its capability flags.
async fn delta(f: &Fixture, viewer: Uuid) -> (Vec<Value>, Value) {
    let newest = newest_action(f);
    let uri = format!(
        "/api/sync/delta?from=0&limit=5000&groups=workspace:{},user:{viewer},ticket:{}",
        f.ws.workspace_id, f.ticket
    );
    let wait = common::FeedWait::new(newest);
    loop {
        let body = get_json(f, viewer, &uri).await;
        if body["last_sync_id"].as_i64().is_some_and(|id| id >= newest) {
            return (
                body["actions"].as_array().expect("actions").clone(),
                body["capabilities"].clone(),
            );
        }
        wait.pause().await;
    }
}

/// Every action recorded in the workspace, shaped as the live stream carries
/// them.
fn every_action(f: &Fixture) -> Vec<Value> {
    use backend::schema::sync_actions;
    let rows: Vec<ActionRow> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        sync_actions::table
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
            .load::<ActionRow>(c)
    })
    .expect("load actions");
    rows.iter()
        .map(|r| serde_json::to_value(r).expect("row json"))
        .collect()
}

/// The rows of every recorded action that `viewer`'s live stream sends. The
/// stream is opened once; the setting is read per batch.
async fn stream_rows(f: &Fixture, viewer: Uuid) -> Vec<Value> {
    let (sync_viewer, allowed) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let user = backend::repository::users::get_user_by_uuid(&viewer, c)?;
        Ok::<_, diesel::result::Error>((
            SyncViewer::resolve(c, &user),
            backend::sync::groups::allowed_for_user(c, &user)?,
        ))
    })
    .expect("viewer");
    let registry =
        Arc::new(backend::services::connection_registry::ConnectionRegistry::with_limits(4, 16));
    let guard = registry
        .try_acquire((viewer, f.ws.workspace_id))
        .expect("connection slot");
    let envelope = Envelope {
        id: 1,
        event: SseEvent::SyncActions {
            actions: Value::Array(every_action(f)),
            last_xid8: 0,
            last_sync_id: 0,
            timestamp: chrono::Utc::now(),
        },
        source_client_id: None,
    };
    let mut stream = SseStream::new(
        Vec::new(),
        vec![envelope],
        format!("assets-{viewer}"),
        web::Data::new(SseState::new()),
        web::Data::new(f.pool.clone()),
        sync_viewer,
        Some(f.ws.workspace_id),
        Arc::new(allowed.into_iter().collect::<HashSet<String>>()),
        guard,
        // Re-checked only after 30s; the test is done long before.
        uuid::Uuid::nil(),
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

/// The record kinds about assets among `rows` (feed rows name an
/// `aggregate`, snapshot rows a `__model__`).
fn asset_kinds(rows: &[Value]) -> HashSet<String> {
    rows.iter()
        .filter_map(|r| {
            r.get("aggregate")
                .or_else(|| r.get("__model__"))
                .and_then(Value::as_str)
        })
        .filter(|k| matches!(*k, "asset" | "ticket_asset"))
        .map(str::to_string)
        .collect()
}

fn both_kinds() -> HashSet<String> {
    ["asset", "ticket_asset"].map(String::from).into()
}

fn ids(v: &Value) -> Vec<i64> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["id"].as_i64())
        .collect()
}

/// Everything a requester can reach about the asset, as `viewer` gets it:
/// whether they see it on every surface (`true`), or on none (`false`).
async fn assert_sees_assets(f: &Fixture, viewer: Uuid, who: &str, sees: bool) {
    let asset = f.asset;
    let want = |s: bool| if s { both_kinds() } else { HashSet::new() };

    let (meta, rows) = bootstrap(f, viewer).await;
    assert_eq!(meta["assets_visible"], json!(sees), "{who}: bootstrap flag");
    assert_eq!(asset_kinds(&rows), want(sees), "{who}: bootstrap rows");

    let (actions, capabilities) = delta(f, viewer).await;
    assert_eq!(
        capabilities["assets_visible"],
        json!(sees),
        "{who}: delta flag"
    );
    assert_eq!(asset_kinds(&actions), want(sees), "{who}: delta rows");

    let streamed = stream_rows(f, viewer).await;
    assert_eq!(
        asset_kinds(&streamed),
        want(sees),
        "{who}: live stream rows"
    );

    let all = get_json(f, viewer, "/api/assets").await;
    assert_eq!(ids(&all).contains(&(asset as i64)), sees, "{who}: /assets");
    let page = get_json(f, viewer, "/api/assets/paginated").await;
    assert_eq!(
        ids(&page["data"]).contains(&(asset as i64)),
        sees,
        "{who}: /assets/paginated"
    );
    let excluding = get_json(f, viewer, "/api/assets/paginated/excluding").await;
    assert_eq!(
        ids(&excluding["data"]).contains(&(asset as i64)),
        sees,
        "{who}: /assets/paginated/excluding"
    );
    let mine = get_json(f, viewer, &format!("/api/users/{}/assets", f.member)).await;
    assert_eq!(
        ids(&mine).contains(&(asset as i64)),
        sees,
        "{who}: /users/:uuid/assets"
    );
    let (status, export) = call(f, viewer, Method::GET, "/api/assets/export", None).await;
    assert_eq!(status, StatusCode::OK, "{who}: export");
    assert_eq!(export.contains("SN-REQ-VIS-1"), sees, "{who}: export rows");

    let expected = if sees {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    };
    for route in [
        "",
        "/record-card",
        "/timeline",
        "/lifecycle",
        "/loans",
        "/media",
        "/usage",
        "/audits",
    ] {
        let uri = format!("/api/assets/{asset}{route}");
        assert_eq!(
            get_status(f, viewer, &uri).await,
            expected,
            "{who}: GET {uri}"
        );
    }

    let ticket = get_json(f, viewer, &format!("/api/tickets/{}", f.ticket)).await;
    assert_eq!(
        ids(&ticket["devices"]).contains(&(asset as i64)),
        sees,
        "{who}: the ticket's devices"
    );
}

#[actix_web::test]
async fn requesters_see_assets_only_while_the_workspace_shows_them() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);

    // `all` by default: the requester sees their laptop everywhere.
    assert_sees_assets(&f, f.member, "member under all", true).await;
    let profile = get_json(
        &f,
        f.member,
        &format!("/api/users/{}/profile?include=devices,loans", f.member),
    )
    .await;
    assert_eq!(ids(&profile["devices"]), vec![f.asset as i64]);

    // Only a workspace admin changes it, and only to a known choice.
    assert_eq!(
        set_visibility(&f, f.member, "none").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        set_visibility(&f, f.agent, "none").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        set_visibility(&f, f.admin, "groups").await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(set_visibility(&f, f.admin, "none").await, StatusCode::OK);
    let saved = get_json(&f, f.admin, "/api/admin/asset-settings").await;
    assert_eq!(saved["requester_visibility"], json!("none"));

    // A change to the asset after the switch reaches staff only.
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::update_device(
            c,
            f.asset,
            AssetUpdate {
                location: Some(Some("Level 3".to_string())),
                ..Default::default()
            },
        )
    })
    .expect("update the asset");

    // `none`: nothing, on any path, including the asset on their own ticket
    // and the one they hold.
    assert_sees_assets(&f, f.member, "member under none", false).await;
    let profile = get_json(
        &f,
        f.member,
        &format!("/api/users/{}/profile?include=devices,loans", f.member),
    )
    .await;
    assert_eq!(profile["devices"], json!([]), "member's profile devices");
    assert_eq!(profile["loans"], json!([]), "member's profile loans");
    let usage = get_json(
        &f,
        f.member,
        &format!("/api/tickets/{}/asset-usage", f.ticket),
    )
    .await;
    assert_eq!(usage, json!([]));

    // Staff are unaffected.
    assert_sees_assets(&f, f.agent, "agent under none", true).await;
    assert_sees_assets(&f, f.admin, "admin under none", true).await;

    // Back to `all`: the assets come back.
    assert_eq!(set_visibility(&f, f.admin, "all").await, StatusCode::OK);
    assert_sees_assets(&f, f.member, "member back under all", true).await;
}

/// Staff get an asset's notes; anyone else doesn't. The asset list's
/// search finds an asset by its tag.
#[actix_web::test]
async fn asset_notes_are_staff_only_and_the_list_searches_tags() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::update_device(
            c,
            f.asset,
            AssetUpdate {
                notes: Some(Some("Spare charger in drawer 3".to_string())),
                ..Default::default()
            },
        )
    })
    .expect("set notes");

    let uri = format!("/api/assets/{}", f.asset);
    let staff = get_json(&f, f.agent, &uri).await;
    assert_eq!(staff["notes"], json!("Spare charger in drawer 3"));
    let requester = get_json(&f, f.member, &uri).await;
    assert!(requester.get("notes").is_none(), "{requester}");
    let list = get_json(&f, f.member, "/api/assets").await;
    assert!(
        list.as_array()
            .expect("list")
            .iter()
            .all(|a| a.get("notes").is_none()),
        "{list}"
    );

    let found = get_json(&f, f.agent, "/api/assets/paginated?search=TAG-REQ").await;
    assert_eq!(ids(&found["data"]), vec![f.asset as i64], "{found}");
}

/// The note text the embed test plants; a distinctive string so a body
/// search for it can't match anything else.
const NOTE: &str = "Staff only: spare charger in drawer 3";

/// `asset`'s notes as a response carries them: `None` when the key is
/// absent or null.
fn notes_of(asset: &Value) -> Option<&str> {
    asset.get("notes").and_then(Value::as_str)
}

/// The asset with `id` among `assets`.
fn asset_in(assets: &Value, id: i32) -> &Value {
    assets
        .as_array()
        .and_then(|a| a.iter().find(|x| x["id"].as_i64() == Some(id as i64)))
        .unwrap_or_else(|| panic!("asset {id} missing from {assets}"))
}

/// Every response that embeds a whole asset row (a ticket, a group, a
/// profile's devices and loans, the export) carries its notes to staff
/// only.
#[actix_web::test]
async fn asset_notes_stay_with_staff_where_an_asset_is_embedded() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let group_uuid = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::update_device(
            c,
            f.asset,
            AssetUpdate {
                notes: Some(Some(NOTE.to_string())),
                ..Default::default()
            },
        )?;
        let group = backend::repository::groups::create_group(
            c,
            backend::models::NewGroup {
                name: "Loaner pool".to_string(),
                description: None,
                color: None,
                created_by: Some(f.admin),
            },
        )?;
        backend::repository::groups::set_group_devices(c, group.id, vec![f.asset], None)?;
        Ok::<_, diesel::result::Error>(group.uuid)
    })
    .expect("set notes and group the asset");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::asset_loans::issue(
            c,
            backend::repository::asset_loans::IssueLoan {
                asset_id: f.asset,
                borrower_user_uuid: f.member,
                loaned_at: None,
                due_back: None,
                ticket_id: Some(f.ticket),
                notes: Some("Loan note for staff".to_string()),
                actor_uuid: Some(f.agent),
            },
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("loan the asset to the member");

    // (viewer, who, sees notes). The profile is self or workspace admin, so
    // the admin stands in for staff there.
    for (viewer, who, sees) in [(f.member, "member", false), (f.agent, "agent", true)] {
        let want = sees.then_some(NOTE);

        let ticket = get_json(&f, viewer, &format!("/api/tickets/{}", f.ticket)).await;
        assert_eq!(
            notes_of(asset_in(&ticket["devices"], f.asset)),
            want,
            "{who}: GET ticket"
        );

        let (status, body) = call(
            &f,
            viewer,
            Method::PATCH,
            &format!("/api/tickets/{}", f.ticket),
            Some(json!({ "title": format!("Laptop won't boot ({who})") })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{who}: PATCH ticket: {body}");
        let patched: Value = serde_json::from_str(&body).expect("patched ticket json");
        assert_eq!(
            notes_of(asset_in(&patched["devices"], f.asset)),
            want,
            "{who}: PATCH ticket"
        );

        let group = get_json(&f, viewer, &format!("/api/groups/{group_uuid}")).await;
        assert_eq!(
            notes_of(asset_in(&group["devices"], f.asset)),
            want,
            "{who}: group details"
        );

        let (status, csv) = call(&f, viewer, Method::GET, "/api/assets/export", None).await;
        assert_eq!(status, StatusCode::OK, "{who}: CSV export");
        let header = csv.lines().next().expect("CSV header");
        assert!(header.split(',').any(|c| c == "notes"), "{who}: {header}");
        assert!(csv.contains("SN-REQ-VIS-1"), "{who}: CSV rows: {csv}");
        assert_eq!(csv.contains(NOTE), sees, "{who}: CSV notes: {csv}");

        let json_export = get_json(&f, viewer, "/api/assets/export?format=json").await;
        assert_eq!(
            notes_of(asset_in(&json_export, f.asset)),
            want,
            "{who}: JSON export"
        );
    }

    for (viewer, who, sees) in [(f.member, "member", false), (f.admin, "admin", true)] {
        let profile = get_json(
            &f,
            viewer,
            &format!("/api/users/{}/profile?include=devices,loans", f.member),
        )
        .await;
        assert_eq!(
            notes_of(asset_in(&profile["devices"], f.asset)),
            sees.then_some(NOTE),
            "{who}: profile devices"
        );
        let loan = &profile["loans"][0];
        assert_eq!(
            notes_of(&loan["asset"]),
            sees.then_some(NOTE),
            "{who}: profile loan's asset"
        );
        assert_eq!(
            notes_of(loan),
            sees.then_some("Loan note for staff"),
            "{who}: profile loan's own notes"
        );
    }
}

/// Loan, usage and stock count notes reach staff only: on the ticket's loan
/// and usage lists, the asset's stock counts, and the loan and usage records
/// the sync delta and live stream carry. The ticket id stays on the synced
/// records, since the ticket panels key live updates on it.
#[actix_web::test]
async fn loan_usage_and_stock_count_notes_stay_with_staff() {
    use bigdecimal::BigDecimal;
    use std::str::FromStr;

    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    const LOAN_NOTE: &str = "Loan note: charger missing";
    const USAGE_NOTE: &str = "Usage note: two cables for the boardroom";
    const AUDIT_NOTE: &str = "Count note: shelf B miscounted";
    let stock = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let stock = backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "HDMI cables".to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: Some("TAG-REQ-STOCK".to_string()),
                kind: "material".to_string(),
                attributes: json!({}),
                quantity: Some(BigDecimal::from(20)),
                unit: Some("pcs".to_string()),
                external_sync_source: None,
                low_stock_threshold: None,
                created_by: None,
                purchase_cost_minor: None,
                purchase_cost_currency: None,
            },
        )?
        .id;
        backend::repository::asset_usage::record_event(
            c,
            backend::models::NewAssetUsage {
                asset_id: stock,
                ticket_id: Some(f.ticket),
                quantity_used: BigDecimal::from(2),
                unit: "pcs".to_string(),
                recorded_by: Some(f.agent),
                notes: Some(USAGE_NOTE.to_string()),
                event_kind: "usage".to_string(),
            },
        )?;
        backend::repository::asset_audits::record_audit(
            c,
            stock,
            BigDecimal::from_str("17").expect("decimal"),
            Some(AUDIT_NOTE.to_string()),
            Some(f.agent),
        )?;
        Ok::<_, diesel::result::Error>(stock)
    })
    .expect("seed stock, usage and a count");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::asset_loans::issue(
            c,
            backend::repository::asset_loans::IssueLoan {
                asset_id: f.asset,
                borrower_user_uuid: f.member,
                loaned_at: None,
                due_back: None,
                ticket_id: Some(f.ticket),
                notes: Some(LOAN_NOTE.to_string()),
                actor_uuid: Some(f.agent),
            },
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("loan the asset to the member");

    for (viewer, who, sees) in [(f.member, "member", false), (f.agent, "agent", true)] {
        let loans = get_json(&f, viewer, &format!("/api/tickets/{}/loans", f.ticket)).await;
        assert_eq!(
            notes_of(&loans[0]),
            sees.then_some(LOAN_NOTE),
            "{who}: ticket loans: {loans}"
        );

        let usage = get_json(
            &f,
            viewer,
            &format!("/api/tickets/{}/asset-usage", f.ticket),
        )
        .await;
        assert_eq!(
            notes_of(&usage[0]),
            sees.then_some(USAGE_NOTE),
            "{who}: ticket usage: {usage}"
        );

        let audits = get_json(&f, viewer, &format!("/api/assets/{stock}/audits")).await;
        assert_eq!(
            notes_of(&audits[0]),
            sees.then_some(AUDIT_NOTE),
            "{who}: stock counts: {audits}"
        );

        let (actions, _) = delta(&f, viewer).await;
        let streamed = stream_rows(&f, viewer).await;
        for (path, rows) in [("delta", &actions), ("live stream", &streamed)] {
            for (aggregate, note) in [("asset_loan", LOAN_NOTE), ("asset_usage", USAGE_NOTE)] {
                let row = rows
                    .iter()
                    .find(|r| r["aggregate"] == json!(aggregate))
                    .unwrap_or_else(|| panic!("{who}: no {aggregate} in the {path}"));
                assert_eq!(
                    notes_of(&row["data"]),
                    sees.then_some(note),
                    "{who}: {aggregate} in the {path}"
                );
                assert_eq!(
                    row["data"]["ticket_id"],
                    json!(f.ticket),
                    "{who}: {aggregate} in the {path} keeps its ticket"
                );
            }
        }
    }
}

/// An asset's lifecycle reaches anyone but staff as what the status was, what
/// it became and when: no reason, actor, ticket or metadata (repair vendor,
/// RMA). That holds on the timeline, the record card, the history export and
/// the inventory list's newest event. Lifecycle records in the sync delta and
/// live stream go to staff only.
#[actix_web::test]
async fn lifecycle_reasons_actors_and_metadata_stay_with_staff() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    const REASON: &str = "Reason: hinge cracked, depot repair";
    const VENDOR: &str = "Depot Vendor Pty";
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::asset_lifecycle::transition(
            c,
            backend::repository::asset_lifecycle::TransitionInput {
                asset_id: f.asset,
                to_status: "in_repair".to_string(),
                to_status_id: None,
                reason: Some(REASON.to_string()),
                ticket_id: Some(f.ticket),
                metadata: json!({ "vendor": VENDOR, "rma": "RMA-42" }),
                actor_uuid: Some(f.agent),
                disposal: None,
                record: None,
                complete_record: None,
                places: None,
            },
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("send the asset for repair");

    for (viewer, who, sees) in [(f.member, "member", false), (f.agent, "agent", true)] {
        let timeline = get_json(&f, viewer, &format!("/api/assets/{}/lifecycle", f.asset)).await;
        let event = timeline
            .as_array()
            .and_then(|events| events.iter().find(|e| e["to_status"] == "in_repair"))
            .unwrap_or_else(|| panic!("{who}: no repair event: {timeline}"));
        assert_eq!(event["from_status"], "in_service", "{who}: timeline from");
        assert!(event["occurred_at"].is_string(), "{who}: timeline time");
        if sees {
            assert_eq!(event["reason"], REASON, "{who}: timeline reason");
            assert_eq!(event["actor_uuid"], f.agent.to_string(), "{who}");
            assert_eq!(event["ticket_id"], json!(f.ticket), "{who}");
            assert_eq!(event["metadata"]["vendor"], VENDOR, "{who}");
        } else {
            assert!(event["reason"].is_null(), "{who}: timeline reason: {event}");
            assert!(event["actor_uuid"].is_null(), "{who}: timeline actor");
            assert!(event["ticket_id"].is_null(), "{who}: timeline ticket");
            assert_eq!(event["metadata"], json!({}), "{who}: timeline metadata");
        }

        let (status, card) = call(
            &f,
            viewer,
            Method::GET,
            &format!("/api/assets/{}/record-card", f.asset),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{who}: record card");
        let (status, history) = call(
            &f,
            viewer,
            Method::GET,
            "/api/assets/export?scope=history&format=json",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{who}: history export");
        for (path, body) in [("record card", &card), ("history export", &history)] {
            assert!(body.contains("in_repair"), "{who}: {path} lists the event");
            for secret in [REASON, VENDOR, &f.agent.to_string()] {
                assert_eq!(body.contains(secret), sees, "{who}: {path} and {secret:?}");
            }
        }

        let page = get_json(&f, viewer, "/api/assets/paginated").await;
        let latest = &asset_in(&page["data"], f.asset)["latest_lifecycle"];
        assert_eq!(latest["to_status"], "in_repair", "{who}: list row");
        assert_eq!(latest["reason"].as_str(), sees.then_some(REASON), "{who}");
        assert_eq!(
            latest["actor_uuid"].as_str().map(str::to_string),
            sees.then(|| f.agent.to_string()),
            "{who}: list row actor"
        );

        let (actions, _) = delta(&f, viewer).await;
        let streamed = stream_rows(&f, viewer).await;
        for (path, rows) in [("delta", &actions), ("live stream", &streamed)] {
            let lifecycle = rows
                .iter()
                .filter(|r| r["aggregate"] == "asset_lifecycle_event")
                .count();
            assert_eq!(
                lifecycle > 0,
                sees,
                "{who}: lifecycle records in the {path}"
            );
        }
    }
}

/// A disposal record reaches anyone but staff as that the asset was disposed,
/// when, how it was sanitised and whether it held data. The notes, the ITAD
/// vendor, the certificate and who recorded it stay with staff, and so does
/// the list of past ITAD vendors. The record card carries the disposal
/// detail to staff alone, and the history export to nobody.
#[actix_web::test]
async fn disposal_notes_vendor_and_actor_stay_with_staff() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    const NOTES: &str = "Disposal note: wiped twice, drive shredded";
    const VENDOR: &str = "Shred Vendor Pty";
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::asset_lifecycle::transition(
            c,
            backend::repository::asset_lifecycle::TransitionInput {
                asset_id: f.asset,
                to_status: "disposed".to_string(),
                to_status_id: None,
                reason: None,
                ticket_id: None,
                metadata: json!({}),
                actor_uuid: Some(f.agent),
                disposal: Some(backend::repository::asset_lifecycle::DisposalInput {
                    sanitization_method: "destroy".to_string(),
                    data_bearing: true,
                    certificate_file_id: None,
                    itad_vendor: Some(VENDOR.to_string()),
                    notes: Some(NOTES.to_string()),
                }),
                record: None,
                complete_record: None,
                places: None,
            },
        )
        .map_err(|e| diesel::result::Error::QueryBuilderError(format!("{e:?}").into()))
    })
    .expect("dispose of the asset");

    for (viewer, who, sees) in [(f.member, "member", false), (f.agent, "agent", true)] {
        let disposal = get_json(&f, viewer, &format!("/api/assets/{}/disposal", f.asset)).await;
        assert_eq!(disposal["asset_id"], json!(f.asset), "{who}: {disposal}");
        assert_eq!(disposal["sanitization_method"], "destroy", "{who}");
        assert_eq!(disposal["data_bearing"], true, "{who}");
        assert!(disposal["occurred_at"].is_string(), "{who}: disposal time");
        assert_eq!(disposal["notes"].as_str(), sees.then_some(NOTES), "{who}");
        assert_eq!(
            disposal["itad_vendor"].as_str(),
            sees.then_some(VENDOR),
            "{who}"
        );
        assert_eq!(
            disposal["actor_uuid"].as_str().map(str::to_string),
            sees.then(|| f.agent.to_string()),
            "{who}: disposal actor"
        );
        assert!(disposal["certificate_file_id"].is_null(), "{who}");

        let vendors = get_json(&f, viewer, "/api/assets/itad-vendors").await;
        assert_eq!(
            vendors,
            if sees { json!([VENDOR]) } else { json!([]) },
            "{who}: past ITAD vendors"
        );

        // The record card is the timeline, which folds the disposal into
        // its status change as the viewer may see it; the history export
        // carries no disposal detail.
        for (uri, carries) in [
            (format!("/api/assets/{}/record-card", f.asset), sees),
            (
                "/api/assets/export?scope=history&format=json".to_string(),
                false,
            ),
        ] {
            let (status, body) = call(&f, viewer, Method::GET, &uri, None).await;
            assert_eq!(status, StatusCode::OK, "{who}: {uri}");
            assert!(body.contains("disposed"), "{who}: {uri} lists the disposal");
            assert_eq!(body.contains(NOTES), carries, "{who}: {uri} and the notes");
            assert_eq!(
                body.contains(VENDOR),
                carries,
                "{who}: {uri} and the vendor"
            );
        }
    }
}

/// The attributes a kind marks `staffOnly` reach staff only: not a
/// requester's asset routes, ticket, profile or export, nor their sync
/// snapshot, delta or live stream, the calendar, a ticket card's OS, the
/// warranty filter or search. Nor do values the kind no longer declares, or
/// any value of an asset whose kind is gone. The kind's other attributes
/// reach them.
#[actix_web::test]
async fn staff_only_attributes_reach_staff_only() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    diesel::sql_query(
        "INSERT INTO asset_kinds (slug, label, attribute_schema, sort_order, is_builtin, category, workspace_id)
         VALUES ('computer', 'Computer', $1::jsonb, 500, false, 'it', $2)
         ON CONFLICT (workspace_id, slug) DO UPDATE SET attribute_schema = EXCLUDED.attribute_schema",
    )
    .bind::<diesel::sql_types::Text, _>(
        json!({
            "type": "object",
            "properties": {
                "cost": { "type": "object", "format": "money", "staffOnly": true },
                "colour": { "type": "string" },
                "code": { "type": "string", "staffOnly": true },
                "operating_system": { "type": "string", "staffOnly": true },
                "warranty_status": { "type": "string", "staffOnly": true },
                "warranty_end_date": { "type": "string", "format": "date", "staffOnly": true }
            }
        })
        .to_string(),
    )
    .bind::<diesel::sql_types::Integer, _>(f.ws.workspace_id)
    .execute(&mut f.pool.get().expect("conn"))
    .expect("seed the kind");
    let attributes = json!({
        "cost": { "amount": "1999.95", "currency": "AUD" },
        "colour": "Graphite",
        "code": "ZQXSECRET",
        "operating_system": "Windows 11",
        "warranty_status": "Active",
        "warranty_end_date": "2030-01-15",
        "retired_field": "left behind"
    });
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::update_device(
            c,
            f.asset,
            AssetUpdate {
                attributes: Some(attributes.clone()),
                ..Default::default()
            },
        )
    })
    .expect("set attributes");

    let only_colour = json!({ "colour": "Graphite" });
    let asset_attributes = |rows: &[Value]| -> Vec<Value> {
        rows.iter()
            .filter(|r| r.get("aggregate").or_else(|| r.get("__model__")) == Some(&json!("asset")))
            .map(|r| r.get("data").unwrap_or(r)["attributes"].clone())
            .filter(|a| !a.is_null())
            .collect()
    };

    for (viewer, who, want) in [
        (f.member, "member", &only_colour),
        (f.agent, "agent", &attributes),
    ] {
        let one = get_json(&f, viewer, &format!("/api/assets/{}", f.asset)).await;
        assert_eq!(&one["attributes"], want, "{who}: GET /assets/:id");
        let page = get_json(&f, viewer, "/api/assets/paginated").await;
        assert_eq!(&page["data"][0]["attributes"], want, "{who}: paginated");
        let all = get_json(&f, viewer, "/api/assets").await;
        assert_eq!(&all[0]["attributes"], want, "{who}: /assets");
        let ticket = get_json(&f, viewer, &format!("/api/tickets/{}", f.ticket)).await;
        assert_eq!(&ticket["devices"][0]["attributes"], want, "{who}: ticket");
        let profile = get_json(
            &f,
            viewer,
            &format!("/api/users/{}/profile?include=devices", f.member),
        )
        .await;
        assert_eq!(&profile["devices"][0]["attributes"], want, "{who}: profile");
        let (status, export) = call(
            &f,
            viewer,
            Method::GET,
            "/api/assets/export?format=json",
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{who}: export");
        assert_eq!(
            export.contains("1999.95"),
            viewer == f.agent,
            "{who}: export: {export}"
        );

        let (_, rows) = bootstrap(&f, viewer).await;
        assert_eq!(
            asset_attributes(&rows),
            vec![want.clone()],
            "{who}: bootstrap"
        );
        let (actions, _) = delta(&f, viewer).await;
        let seen = asset_attributes(&actions);
        assert_eq!(seen.last(), Some(want), "{who}: delta");
        assert!(
            seen.iter().all(|a| a.get("cost").is_none()) || viewer == f.agent,
            "{who}: delta"
        );
        let streamed = asset_attributes(&stream_rows(&f, viewer).await);
        assert_eq!(streamed.last(), Some(want), "{who}: live stream");
        assert!(
            streamed.iter().all(|a| a.get("cost").is_none()) || viewer == f.agent,
            "{who}: live stream"
        );
    }

    // The calendar's warranty date, the warranty filter and a ticket card's
    // OS read the attributes directly; a requester gets none of them.
    let overlay_uri = "/api/assets/calendar-overlay?start=2030-01-01&end=2030-02-01";
    let in_overlay = |v: &Value| {
        v.as_array()
            .into_iter()
            .flatten()
            .any(|e| e["device_id"] == json!(f.asset))
    };
    assert!(in_overlay(&get_json(&f, f.agent, overlay_uri).await));
    assert!(!in_overlay(&get_json(&f, f.member, overlay_uri).await));
    let expired = "/api/assets/paginated?warranty=expired";
    assert_eq!(
        ids(&get_json(&f, f.agent, expired).await["data"]),
        Vec::<i64>::new()
    );
    // Agents see it isn't expired; a requester's filter reads only the kinds
    // that show them the status, which this one doesn't.
    let active = "/api/assets/paginated?warranty=active";
    assert_eq!(
        ids(&get_json(&f, f.agent, active).await["data"]),
        vec![f.asset as i64]
    );
    assert_eq!(
        ids(&get_json(&f, f.member, active).await["data"]),
        Vec::<i64>::new(),
        "member: a status they don't get isn't read"
    );
    let card_os = |rows: &[Value]| -> Value {
        rows.iter()
            .find(|r| r["__model__"] == "ticket" && r["id"] == json!(f.ticket))
            .map(|r| r["affected_devices"]["first"]["os"].clone())
            .unwrap_or(Value::Null)
    };
    assert_eq!(
        card_os(&bootstrap(&f, f.agent).await.1),
        json!("Windows 11")
    );
    assert_eq!(card_os(&bootstrap(&f, f.member).await.1), Value::Null);

    // Staff-only values aren't indexed, and a requester's count is of what
    // they get.
    let stored = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::get_device_by_id(c, f.asset)
    })
    .expect("the asset");
    f.search.index_device(&stored).expect("index the asset");
    f.search.commit().expect("commit the index");
    f.search.reload().expect("read the commit");
    let found = get_json(&f, f.agent, "/api/search?q=Graphite").await;
    assert!(
        found["results"]
            .as_array()
            .expect("results")
            .iter()
            .any(|r| r["entity_type"] == "device" && r["entity_id"] == json!(f.asset)),
        "agent finds the asset: {found}"
    );
    let secret = get_json(&f, f.agent, "/api/search?q=ZQXSECRET").await;
    assert_eq!(secret["total"], json!(0), "{secret}");
    let member = get_json(&f, f.member, "/api/search?q=Graphite").await;
    assert_eq!(member["total"], json!(0), "{member}");
    assert_eq!(member["results"], json!([]));

    // Sorting by it would give its order away: a requester's list keeps
    // its default order, by name.
    let dearer = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "Aardvark rig".to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: None,
                kind: "computer".to_string(),
                attributes: json!({ "cost": { "amount": "5000.00", "currency": "AUD" } }),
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
    .expect("a dearer asset")
    .id;
    let uri = "/api/assets/paginated?sortField=attr:cost&sortDirection=asc";
    let by_cost = ids(&get_json(&f, f.agent, uri).await["data"]);
    assert_eq!(
        by_cost,
        vec![f.asset as i64, dearer as i64],
        "agent: by cost"
    );
    let by_name = ids(&get_json(&f, f.member, uri).await["data"]);
    assert_eq!(
        by_name,
        vec![dearer as i64, f.asset as i64],
        "member: by name"
    );

    // An asset whose kind is gone shows a requester no attributes.
    let orphan = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "Orphan".to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: None,
                kind: "kind_since_deleted".to_string(),
                attributes: json!({ "colour": "Teal" }),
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
    .expect("an orphan")
    .id;
    let uri = format!("/api/assets/{orphan}");
    assert_eq!(get_json(&f, f.member, &uri).await["attributes"], json!({}));
    assert_eq!(
        get_json(&f, f.agent, &uri).await["attributes"],
        json!({ "colour": "Teal" })
    );
}

/// In a workspace with the built-in kinds, most of which declare no
/// attributes, a requester's warranty filter and attribute sort still work:
/// they read the kinds that show the key.
#[actix_web::test]
async fn a_requesters_warranty_filter_and_sort_work_with_the_built_in_kinds() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let other = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::asset_kinds::seed_defaults_if_empty(c, None)?;
        backend::repository::assets::update_device(
            c,
            f.asset,
            AssetUpdate {
                kind: Some("laptop".to_string()),
                attributes: Some(json!({ "warranty_status": "Expired" })),
                ..Default::default()
            },
        )?;
        backend::repository::assets::create_device(
            c,
            NewAsset {
                name: "Zed laptop".to_string(),
                serial_number: None,
                manufacturer: None,
                model: None,
                location: None,
                notes: None,
                primary_user_uuid: None,
                purchase_date: None,
                asset_tag: None,
                kind: "laptop".to_string(),
                attributes: json!({ "warranty_status": "Active" }),
                quantity: None,
                unit: None,
                external_sync_source: None,
                low_stock_threshold: None,
                created_by: None,
                purchase_cost_minor: None,
                purchase_cost_currency: None,
            },
        )
        .map(|a| a.id)
    })
    .expect("seed the laptops");

    for (viewer, who) in [(f.member, "member"), (f.agent, "agent")] {
        let expired = get_json(&f, viewer, "/api/assets/paginated?warranty=expired").await;
        assert_eq!(ids(&expired["data"]), vec![f.asset as i64], "{who}: filter");
        assert_eq!(expired["total"], json!(1), "{who}: total");
        let sorted = get_json(
            &f,
            viewer,
            "/api/assets/paginated?sortField=attr:warranty_status&sortDirection=asc",
        )
        .await;
        assert_eq!(
            ids(&sorted["data"]),
            vec![other as i64, f.asset as i64],
            "{who}: sort"
        );
    }
}

/// The purchase cost is staff only: a requester in a workspace that shows
/// them its assets never gets it, on a route, embedded in a ticket or a
/// profile, in the export, or through the sync snapshot, delta or stream.
#[actix_web::test]
async fn the_purchase_cost_reaches_staff_only() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::assets::update_device(
            c,
            f.asset,
            AssetUpdate {
                purchase_cost_minor: Some(Some(199_995)),
                purchase_cost_currency: Some(Some("AUD".to_string())),
                ..Default::default()
            },
        )
    })
    .expect("set the purchase cost");
    let cost = json!({ "amount": "1999.95", "currency": "AUD", "amount_minor": 199_995 });

    // The sync rows about the asset, as each surface gives them.
    let asset_rows = |rows: &[Value]| -> Vec<Value> {
        rows.iter()
            .filter(|r| r.get("aggregate").or_else(|| r.get("__model__")) == Some(&json!("asset")))
            .map(|r| r.get("data").unwrap_or(r).clone())
            .filter(|d| d.get("name").is_some())
            .collect()
    };

    for (viewer, who, staff) in [(f.member, "member", false), (f.agent, "agent", true)] {
        let one = get_json(&f, viewer, &format!("/api/assets/{}", f.asset)).await;
        let page = get_json(&f, viewer, "/api/assets/paginated").await;
        let all = get_json(&f, viewer, "/api/assets").await;
        for (route, asset) in [
            ("GET /assets/:id", &one),
            ("paginated", &page["data"][0]),
            ("/assets", &all[0]),
        ] {
            if staff {
                assert_eq!(asset["purchase_cost"], cost, "{who}: {route}");
            } else {
                assert!(
                    asset.get("purchase_cost").is_none(),
                    "{who}: {route}: {asset}"
                );
            }
        }
        // Embedded rows carry the columns, blank for a requester.
        let ticket = get_json(&f, viewer, &format!("/api/tickets/{}", f.ticket)).await;
        let profile = get_json(
            &f,
            viewer,
            &format!("/api/users/{}/profile?include=devices", f.member),
        )
        .await;
        for (route, asset) in [
            ("ticket", &ticket["devices"][0]),
            ("profile", &profile["devices"][0]),
        ] {
            // One wire shape: the cost as REST, sync and export give it.
            let want = if staff { cost.clone() } else { Value::Null };
            assert_eq!(asset["purchase_cost"], want, "{who}: {route}: {asset}");
            assert!(asset.get("purchase_cost_minor").is_none(), "{who}: {route}");
        }
        for format in ["json", "csv"] {
            let (status, export) = call(
                &f,
                viewer,
                Method::GET,
                &format!("/api/assets/export?format={format}"),
                None,
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{who}: export {format}");
            let carries = export.contains("199995") || export.contains("1999.95");
            assert_eq!(carries, staff, "{who}: export {format}: {export}");
            assert!(!export.contains("purchase_cost_minor"), "{who}: {format}");
        }
        let csv = call(
            &f,
            viewer,
            Method::GET,
            "/api/assets/export?format=csv",
            None,
        )
        .await
        .1;
        assert!(
            csv.lines()
                .next()
                .is_some_and(|h| h.contains("status_label,purchase_cost,purchase_currency,")),
            "{who}: the columns stay, blank for a requester: {csv}"
        );

        let want = if staff { cost.clone() } else { Value::Null };
        let (_, rows) = bootstrap(&f, viewer).await;
        let snapshot = asset_rows(&rows);
        assert!(!snapshot.is_empty(), "{who}: bootstrap has the asset");
        for row in &snapshot {
            assert_eq!(
                row.get("purchase_cost").cloned().unwrap_or(Value::Null),
                want,
                "{who}: bootstrap"
            );
        }
        let (actions, _) = delta(&f, viewer).await;
        let seen = asset_rows(&actions);
        assert_eq!(
            seen.last()
                .and_then(|r| r.get("purchase_cost"))
                .cloned()
                .unwrap_or(Value::Null),
            want,
            "{who}: delta"
        );
        assert!(
            staff || seen.iter().all(|r| r.get("purchase_cost").is_none()),
            "{who}: delta"
        );
        let streamed = asset_rows(&stream_rows(&f, viewer).await);
        assert_eq!(
            streamed
                .last()
                .and_then(|r| r.get("purchase_cost"))
                .cloned()
                .unwrap_or(Value::Null),
            want,
            "{who}: live stream"
        );
        assert!(
            staff || streamed.iter().all(|r| r.get("purchase_cost").is_none()),
            "{who}: live stream"
        );
    }
}

/// The ids of the asset records among `rows` that `kind` names: feed rows
/// sent whole (`op` not a delete) and snapshot rows. A `ticket_asset` names
/// its asset.
fn record_ids(rows: &[Value], kind: &str) -> HashSet<i64> {
    rows.iter()
        .filter(|r| {
            r.get("aggregate")
                .or_else(|| r.get("__model__"))
                .and_then(Value::as_str)
                == Some(kind)
                && r.get("op").and_then(Value::as_str) != Some("D")
        })
        .filter_map(|r| {
            let row = r.get("data").unwrap_or(r);
            row.get(if kind == "ticket_asset" {
                "asset_id"
            } else {
                "id"
            })
            .and_then(Value::as_i64)
        })
        .collect()
}

/// The assets a client holds after applying feed `rows` in order: a row
/// sent whole adds one, a delete takes it away.
fn final_assets(rows: &[Value]) -> HashSet<i64> {
    let mut held = HashSet::new();
    for r in rows {
        if r.get("aggregate").and_then(Value::as_str) != Some("asset") {
            continue;
        }
        let Some(id) = r["data"]["id"].as_i64() else {
            continue;
        };
        if r.get("op").and_then(Value::as_str) == Some("D") {
            held.remove(&id);
        } else {
            held.insert(id);
        }
    }
    held
}

/// The ids of the assets `rows` sends as deletes.
fn deleted_assets(rows: &[Value]) -> HashSet<i64> {
    rows.iter()
        .filter(|r| {
            r.get("aggregate").and_then(Value::as_str) == Some("asset")
                && r.get("op").and_then(Value::as_str) == Some("D")
        })
        .filter_map(|r| r["data"]["id"].as_i64())
        .collect()
}

/// A second and third laptop for the member, beside the fixture's, each on
/// their ticket: one owned by `owner`, one the workspace's own.
fn more_laptops(f: &Fixture, owner: i32) -> (i32, i32) {
    use backend::repository::places::{clients, PlaceReader};
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let mut ids = Vec::new();
        for (name, serial) in [("Bolt laptop", "SN-BOLT-1"), ("Own laptop", "SN-OWN-1")] {
            let id = backend::repository::assets::create_device(
                c,
                NewAsset {
                    name: name.to_string(),
                    serial_number: Some(serial.to_string()),
                    manufacturer: None,
                    model: None,
                    location: None,
                    notes: None,
                    primary_user_uuid: Some(f.member),
                    purchase_date: None,
                    asset_tag: None,
                    kind: "computer".to_string(),
                    attributes: json!({}),
                    quantity: None,
                    unit: None,
                    external_sync_source: None,
                    low_stock_threshold: None,
                    created_by: None,
                    purchase_cost_minor: None,
                    purchase_cost_currency: None,
                },
            )?
            .id;
            backend::repository::tickets::add_device_to_ticket(c, f.ticket, id)?;
            ids.push(id);
        }
        clients::set_asset_client(c, &PlaceReader::Staff, ids[0], Some(owner)).map_err(
            |e| match e {
                backend::repository::places::PlaceError::Db(e) => e,
                other => panic!("own the laptop: {other:?}"),
            },
        )?;
        Ok::<_, diesel::result::Error>((ids[0], ids[1]))
    })
    .expect("more laptops")
}

/// Requester asset visibility `client` (location 1.2, P16): a requester sees
/// the assets their client owns, and no other, on every path. The member
/// belongs to Acme, whose laptop is the fixture's; Bolt's laptop and the
/// workspace's own are on the same ticket and held by the same member. The
/// snapshot, delta and live stream send Acme's laptop and its link, and send
/// the other two as deletes naming only their ids; every asset route lists
/// Acme's alone and answers 404 for the others; the ticket embeds Acme's
/// alone. Staff are unaffected. A member in no client sees none, and a
/// member moved to Bolt is told the assets they get changed.
#[actix_web::test]
async fn requesters_see_their_clients_assets_under_client() {
    use backend::models::ClientSource;
    use backend::repository::places::clients::{self, ClientInput};
    use backend::repository::places::{PlaceError, PlaceReader};
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let f = seed(&db);
    let staff = PlaceReader::Staff;
    let unplace = |e: PlaceError| match e {
        PlaceError::Db(e) => e,
        other => panic!("{other:?}"),
    };
    let (acme, bolt) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let made = |c: &mut backend::db::DbConnection, name: &str| {
            clients::create(
                c,
                &staff,
                ClientInput {
                    name: name.into(),
                    ..Default::default()
                },
            )
            .map(|client| client.id)
            .map_err(unplace)
        };
        let acme = made(c, "Acme Freight")?;
        let bolt = made(c, "Bolt Logistics")?;
        clients::set_person_client(c, &staff, f.member, Some(acme), ClientSource::Manual)
            .map_err(unplace)?;
        clients::set_asset_client(c, &staff, f.asset, Some(acme)).map_err(unplace)?;
        Ok::<_, diesel::result::Error>((acme, bolt))
    })
    .expect("clients");
    let (boltish, own) = more_laptops(&f, bolt);
    let (mine, others) = (
        HashSet::from([i64::from(f.asset)]),
        HashSet::from([i64::from(boltish), i64::from(own)]),
    );
    let every: HashSet<i64> = mine.union(&others).copied().collect();

    assert_eq!(set_visibility(&f, f.admin, "client").await, StatusCode::OK);
    let saved = get_json(&f, f.admin, "/api/admin/asset-settings").await;
    assert_eq!(saved["requester_visibility"], json!("client"));

    // Sync: the snapshot, the delta and the live stream.
    let (meta, rows) = bootstrap(&f, f.member).await;
    assert_eq!(meta["assets_visible"], json!(true));
    assert_eq!(meta["assets_scope"], json!(format!("client:{acme}")));
    assert_eq!(record_ids(&rows, "asset"), mine, "bootstrap assets");
    assert_eq!(record_ids(&rows, "ticket_asset"), mine, "bootstrap links");
    let (actions, capabilities) = delta(&f, f.member).await;
    assert_eq!(
        capabilities["assets_scope"],
        json!(format!("client:{acme}"))
    );
    assert_eq!(record_ids(&actions, "asset"), mine, "delta assets");
    assert_eq!(final_assets(&actions), mine, "delta leaves Acme's alone");
    assert_eq!(record_ids(&actions, "ticket_asset"), mine, "delta links");
    assert!(
        deleted_assets(&actions).is_superset(&others),
        "delta retracts the others"
    );
    let text = serde_json::to_string(&actions).expect("json");
    assert!(
        !text.contains("SN-BOLT-1") && !text.contains("SN-OWN-1"),
        "{text}"
    );
    let streamed = stream_rows(&f, f.member).await;
    assert_eq!(record_ids(&streamed, "asset"), mine, "live assets");
    assert_eq!(final_assets(&streamed), mine, "live leaves Acme's alone");
    assert_eq!(record_ids(&streamed, "ticket_asset"), mine, "live links");
    assert!(
        deleted_assets(&streamed).is_superset(&others),
        "live retracts the others"
    );

    // REST: lists, one asset's routes, the ticket's devices, the export.
    let all = get_json(&f, f.member, "/api/assets").await;
    assert_eq!(ids(&all).into_iter().collect::<HashSet<_>>(), mine);
    let page = get_json(&f, f.member, "/api/assets/paginated").await;
    assert_eq!(ids(&page["data"]).into_iter().collect::<HashSet<_>>(), mine);
    assert_eq!(page["total"], json!(1), "the total counts what's shown");
    let excluding = get_json(&f, f.member, "/api/assets/paginated/excluding").await;
    assert_eq!(
        ids(&excluding["data"]).into_iter().collect::<HashSet<_>>(),
        mine
    );
    let held = get_json(&f, f.member, &format!("/api/users/{}/assets", f.member)).await;
    assert_eq!(ids(&held).into_iter().collect::<HashSet<_>>(), mine);
    let profile = get_json(
        &f,
        f.member,
        &format!("/api/users/{}/profile?include=devices", f.member),
    )
    .await;
    assert_eq!(
        ids(&profile["devices"]).into_iter().collect::<HashSet<_>>(),
        mine
    );
    let ticket = get_json(&f, f.member, &format!("/api/tickets/{}", f.ticket)).await;
    assert_eq!(
        ids(&ticket["devices"]).into_iter().collect::<HashSet<_>>(),
        mine
    );
    let (_, export) = call(&f, f.member, Method::GET, "/api/assets/export", None).await;
    assert!(export.contains("SN-REQ-VIS-1"), "{export}");
    assert!(
        !export.contains("SN-BOLT-1") && !export.contains("SN-OWN-1"),
        "{export}"
    );
    for (asset, want) in [
        (f.asset, StatusCode::OK),
        (boltish, StatusCode::NOT_FOUND),
        (own, StatusCode::NOT_FOUND),
    ] {
        for route in [
            "",
            "/record-card",
            "/timeline",
            "/lifecycle",
            "/loans",
            "/media",
            "/usage",
            "/audits",
        ] {
            let uri = format!("/api/assets/{asset}{route}");
            assert_eq!(get_status(&f, f.member, &uri).await, want, "GET {uri}");
        }
    }

    // Staff see every asset.
    let all = get_json(&f, f.agent, "/api/assets").await;
    assert_eq!(ids(&all).into_iter().collect::<HashSet<_>>(), every);
    let (meta, rows) = bootstrap(&f, f.agent).await;
    assert_eq!(meta["assets_scope"], json!("all"));
    assert_eq!(record_ids(&rows, "asset"), every);

    // Moved to Bolt, the member gets Bolt's laptop instead, and the scope
    // says so; in no client, none.
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        clients::set_person_client(c, &staff, f.member, Some(bolt), ClientSource::Manual)
            .map_err(unplace)
    })
    .expect("to Bolt");
    let (meta, rows) = bootstrap(&f, f.member).await;
    assert_eq!(meta["assets_scope"], json!(format!("client:{bolt}")));
    assert_eq!(
        record_ids(&rows, "asset"),
        HashSet::from([i64::from(boltish)])
    );
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        clients::set_person_client(c, &staff, f.member, None, ClientSource::Manual).map_err(unplace)
    })
    .expect("to no client");
    let (meta, rows) = bootstrap(&f, f.member).await;
    assert_eq!(meta["assets_visible"], json!(false));
    assert_eq!(meta["assets_scope"], json!("none"));
    assert_eq!(record_ids(&rows, "asset"), HashSet::new());
    assert_eq!(
        get_status(&f, f.member, &format!("/api/assets/{}", f.asset)).await,
        StatusCode::NOT_FOUND
    );
}
