//! An asset's purchase cost (asset foundations B6): written over REST as
//! `{ amount, currency? }`, the workspace currency filling the code, read as
//! `{ amount, currency, amount_minor }`, set and cleared as one pair, and
//! refused when it isn't money; one unit's cost on a stock-tracked asset,
//! never scaled; settable on a synced asset, which the sync doesn't own; in
//! the sync payload; and through the importer and the export, which reads
//! back unchanged. What a requester gets of it is in
//! `requester_asset_visibility`, the archive's in `portability_round_trip`.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use diesel::sql_types::{Integer, Text};
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, UpdateSiteSettings};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};
use crate::imports_assets::import_workspace;
use crate::imports_attributes::{checked, commit, errors, id_of};

const REF: &str = "test:asset_purchase_cost";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    search: std::sync::Arc<backend::services::search::SearchService>,
    _search_dir: tempfile::TempDir,
}

/// Workspace A, its currency AUD.
fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let ws = import_workspace(&pool);
    run_in_workspace(&pool, REF, ws.workspace_id, |c| {
        backend::repository::site_settings::update_site_settings(
            c,
            UpdateSiteSettings {
                currency_code: Some(Some("AUD".to_string())),
                ..Default::default()
            },
        )
    })
    .expect("workspace currency");
    let search_dir = tempfile::tempdir().expect("search dir");
    let search = std::sync::Arc::new(
        backend::services::search::SearchService::new(search_dir.path(), &pool).expect("search"),
    );
    Fixture {
        pool,
        ws,
        search,
        _search_dir: search_dir,
    }
}

/// `method uri` with `body`, as the workspace admin.
async fn call(f: &Fixture, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let viewer = f.ws.admin_uuid;
    let claims = Claims {
        sub: viewer.to_string(),
        name: "Admin".to_string(),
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
    let parsed = serde_json::from_slice(&body)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&body).into_owned()));
    (status, parsed)
}

#[derive(QueryableByName, Debug, PartialEq)]
struct CostRow {
    #[diesel(sql_type = diesel::sql_types::Nullable<diesel::sql_types::BigInt>)]
    minor: Option<i64>,
    #[diesel(sql_type = diesel::sql_types::Nullable<Text>)]
    currency: Option<String>,
}

/// The stored pair.
fn stored(f: &Fixture, id: i32) -> (Option<i64>, Option<String>) {
    let row: CostRow = diesel::sql_query(
        "SELECT purchase_cost_minor AS minor, purchase_cost_currency::text AS currency \
         FROM assets WHERE id = $1",
    )
    .bind::<Integer, _>(id)
    .get_result(&mut f.pool.get().expect("conn"))
    .expect("read the cost");
    (row.minor, row.currency)
}

fn stored_by_tag(f: &Fixture, tag: &str) -> (Option<i64>, Option<String>) {
    #[derive(QueryableByName)]
    struct Id {
        #[diesel(sql_type = Integer)]
        id: i32,
    }
    let id: Id = diesel::sql_query("SELECT id FROM assets WHERE asset_tag = $1")
        .bind::<Text, _>(tag)
        .get_result(&mut f.pool.get().expect("conn"))
        .unwrap_or_else(|e| panic!("asset {tag}: {e}"));
    stored(f, id.id)
}

async fn create(f: &Fixture, body: Value) -> (StatusCode, Value) {
    call(f, Method::POST, "/api/assets", Some(body)).await
}

async fn put(f: &Fixture, id: i32, body: Value) -> (StatusCode, Value) {
    call(f, Method::PUT, &format!("/api/assets/{id}"), Some(body)).await
}

#[actix_web::test]
async fn a_purchase_cost_is_written_read_and_cleared_as_money() {
    let db = common::TestDb::new();
    let f = seed(&db);

    // The workspace currency fills a missing code; the amount is written
    // to the currency's exponent.
    let (status, body) = create(
        &f,
        json!({ "name": "Camera", "kind": "generic", "purchase_cost": { "amount": "1250.5" } }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(
        body["purchase_cost"],
        json!({ "amount": "1250.50", "currency": "AUD", "amount_minor": 125_050 })
    );
    let id = body["id"].as_i64().expect("id") as i32;
    assert_eq!(stored(&f, id), (Some(125_050), Some("AUD".into())));

    // Without one: null, as a read says it.
    let (_, plain) = create(&f, json!({ "name": "Dock", "kind": "generic" })).await;
    assert_eq!(plain["purchase_cost"], Value::Null);

    // Its own code, and a read's shape sent back unchanged.
    let (status, body) = put(
        &f,
        id,
        json!({ "purchase_cost": { "amount": "3000", "currency": "jpy" } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(stored(&f, id), (Some(3000), Some("JPY".into())));
    let echoed = body["purchase_cost"].clone();
    let (status, body) = put(&f, id, json!({ "purchase_cost": echoed })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(stored(&f, id), (Some(3000), Some("JPY".into())));

    // A write that leaves it out keeps it; null clears the pair. The other
    // fields read through the same body as before: a number, and a null
    // that clears.
    let (status, body) = put(&f, id, json!({ "location": "Studio B", "quantity": 4 })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["location"], "Studio B");
    assert_eq!(body["quantity"], "4.000");
    assert_eq!(stored(&f, id), (Some(3000), Some("JPY".into())));
    let (status, body) = put(&f, id, json!({ "location": null })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["location"], Value::Null);
    assert_eq!(stored(&f, id), (Some(3000), Some("JPY".into())));
    let (status, body) = put(&f, id, json!({ "purchase_cost": null })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["purchase_cost"], Value::Null);
    assert_eq!(stored(&f, id), (None, None));

    // The raw columns aren't writable through the body.
    let (status, _) = put(
        &f,
        id,
        json!({ "purchase_cost_minor": 5, "purchase_cost_currency": "USD" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stored(&f, id), (None, None));
    let (status, body) = create(
        &f,
        json!({ "name": "Raw", "kind": "generic", "purchase_cost_minor": 5, "purchase_cost_currency": "USD" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["purchase_cost"], Value::Null);
}

#[actix_web::test]
async fn a_purchase_cost_that_isnt_money_is_refused() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (_, body) = create(&f, json!({ "name": "Camera", "kind": "generic" })).await;
    let id = body["id"].as_i64().expect("id") as i32;

    for (cost, says) in [
        (json!({ "amount": "12.345" }), "purchase_cost"),
        (json!({ "amount": "-5.00" }), "0 or more"),
        (json!({ "amount": "5", "currency": "ZZZ" }), "ZZZ"),
        (json!({ "amount": 1.5 }), "decimal string"),
        (json!({ "currency": "AUD" }), "amount"),
        (json!("1250.50"), "must be an object"),
    ] {
        let (status, body) = put(&f, id, json!({ "purchase_cost": cost.clone() })).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{cost}: {body}");
        assert!(body.to_string().contains(says), "{cost}: {body}");
        let (status, body) = create(
            &f,
            json!({ "name": "Refused", "kind": "generic", "purchase_cost": cost.clone() }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "create {cost}: {body}");
    }
    assert_eq!(stored(&f, id), (None, None));

    // The database keeps the pair together and the amount from going
    // negative, whatever writes it.
    for sql in [
        "UPDATE assets SET purchase_cost_minor = 100 WHERE id = $1",
        "UPDATE assets SET purchase_cost_currency = 'AUD' WHERE id = $1",
        "UPDATE assets SET purchase_cost_minor = -1, purchase_cost_currency = 'AUD' WHERE id = $1",
        "UPDATE assets SET purchase_cost_minor = 1, purchase_cost_currency = 'aud' WHERE id = $1",
    ] {
        let refused = diesel::sql_query(sql)
            .bind::<Integer, _>(id)
            .execute(&mut f.pool.get().expect("conn"));
        assert!(refused.is_err(), "{sql} was let through");
    }
}

/// On a stock-tracked asset the cost is one unit's: it is stored, read and
/// exported as given, never multiplied by the quantity.
#[actix_web::test]
async fn a_stock_tracked_assets_cost_is_one_units() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (status, body) = create(
        &f,
        json!({
            "name": "SSDs", "kind": "generic", "asset_tag": "SSD-1",
            "quantity": "50", "unit": "pcs",
            "purchase_cost": { "amount": "80.00" }
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["purchase_cost"]["amount"], "80.00");
    assert_eq!(body["quantity"], "50.000");
    let (status, csv) = call(&f, Method::GET, "/api/assets/export?format=csv", None).await;
    assert_eq!(status, StatusCode::OK);
    let csv = csv.as_str().expect("csv text");
    let row = csv
        .lines()
        .find(|l| l.contains("SSD-1"))
        .unwrap_or_else(|| panic!("no SSD row: {csv}"));
    assert!(row.ends_with(",80.00,AUD,,,,"), "{row}");
}

/// The sync owns a synced asset's columns, not its purchase cost: a PUT
/// sets it there, as it sets the manager.
#[actix_web::test]
async fn a_synced_asset_takes_a_purchase_cost() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let id: i32 = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        use backend::schema::assets;
        diesel::insert_into(assets::table)
            .values((
                assets::name.eq("Intune laptop"),
                assets::kind.eq("generic"),
                assets::external_sync_source.eq("intune"),
                assets::workspace_id.eq(f.ws.workspace_id),
            ))
            .returning(assets::id)
            .get_result(c)
    })
    .expect("a synced asset");
    let (status, body) = put(
        &f,
        id,
        json!({ "name": "Renamed", "purchase_cost": { "amount": "1999.95" } }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["name"], "Intune laptop", "the sync's column stays");
    assert_eq!(stored(&f, id), (Some(199_995), Some("AUD".into())));
}

/// Every write of the cost reaches clients in the asset's sync payload.
#[actix_web::test]
async fn the_sync_payload_carries_the_purchase_cost() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (_, body) = create(
        &f,
        json!({ "name": "Camera", "kind": "generic", "purchase_cost": { "amount": "10" } }),
    )
    .await;
    let id = body["id"].as_i64().expect("id");
    put(&f, id as i32, json!({ "purchase_cost": null })).await;
    let payloads: Vec<Value> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        use backend::schema::sync_actions;
        sync_actions::table
            .filter(sync_actions::aggregate_id.eq(id.to_string()))
            .filter(sync_actions::event_type.like("asset.%"))
            .order(sync_actions::sync_id.asc())
            .select(sync_actions::data)
            .load::<Value>(c)
    })
    .expect("the asset's actions");
    let costs: Vec<Value> = payloads
        .iter()
        .map(|p| p["purchase_cost"].clone())
        .collect();
    assert_eq!(
        costs,
        vec![
            json!({ "amount": "10.00", "currency": "AUD", "amount_minor": 1000 }),
            Value::Null
        ]
    );
}

const COST_MAPPING: &[(&str, &str)] = &[
    ("Name", "name"),
    ("Tag", "asset_tag"),
    ("Cost", "asset:purchase_cost"),
    ("Currency", "asset:purchase_currency"),
];

/// The importer reads a cost cell as money: a bare amount in the currency
/// column's code, else the asset's, else the workspace's; the code written
/// in the cell; a decimal comma under that mark. A code that disagrees with
/// the column, an amount below zero and a code it can't read are row
/// errors, so a cost never lands in a currency the file didn't name; a
/// matching cost writes nothing. A synced asset takes its cost, which the
/// sync doesn't own.
#[actix_web::test]
async fn the_importer_reads_a_purchase_cost_in_its_currency() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let options = json!({ "default_kind": "generic" });
    let job = checked(
        &f.pool,
        &f.ws,
        "Name,Tag,Cost,Currency\n\
         Bare,C-1,1250.5,\n\
         Coded,C-2,USD 80,\n\
         Column,C-3,99,NZD\n\
         Clash,C-4,USD 5,NZD\n\
         Negative,C-5,-1,\n\
         Unknown,C-6,5,EURO\n\
         Blank,C-7,,\n",
        COST_MAPPING,
        options.clone(),
    )
    .await;
    let found = errors(&job);
    let rows_with = |column: &str| -> Vec<u64> {
        found
            .iter()
            .filter(|(_, c, _)| c.as_deref() == Some(column))
            .map(|(r, _, _)| *r)
            .collect()
    };
    assert_eq!(rows_with("asset:purchase_cost"), vec![5, 6], "{found:?}");
    assert!(
        found.iter().any(|(row, _, message)| *row == 5
            && message == "'USD 5' is in USD; the purchase currency column says NZD"),
        "{found:?}"
    );
    assert_eq!(rows_with("asset:purchase_currency"), vec![7], "{found:?}");
    assert_eq!(found.len(), 3, "{found:?}");
    commit(&f.pool, &f.ws, &id_of(&job)).await;
    assert_eq!(
        stored_by_tag(&f, "C-1"),
        (Some(125_050), Some("AUD".into()))
    );
    assert_eq!(stored_by_tag(&f, "C-2"), (Some(8000), Some("USD".into())));
    assert_eq!(stored_by_tag(&f, "C-3"), (Some(9900), Some("NZD".into())));
    assert_eq!(stored_by_tag(&f, "C-7"), (None, None));
    // The refused rows wrote nothing.
    for tag in ["C-4", "C-5", "C-6"] {
        let n: i64 = diesel::select(diesel::dsl::sql::<diesel::sql_types::BigInt>(&format!(
            "(SELECT count(*) FROM assets WHERE asset_tag = '{tag}')"
        )))
        .get_result(&mut f.pool.get().expect("conn"))
        .expect("count");
        assert_eq!(n, 0, "{tag}");
    }
    diesel::sql_query(
        "INSERT INTO assets (name, kind, asset_tag, external_sync_source, workspace_id) \
         VALUES ('Synced', 'generic', 'S-1', 'intune', $1)",
    )
    .bind::<Integer, _>(f.ws.workspace_id)
    .execute(&mut f.pool.get().expect("conn"))
    .expect("a synced asset");

    // An update: a bare amount stays in the asset's currency, a blank cell
    // leaves the cost, a decimal comma reads under that mark, and the same
    // cost is no change.
    let job = checked(
        &f.pool,
        &f.ws,
        "Name,Tag,Cost,Currency\n\
         Bare,C-1,\"1 300,25\",\n\
         Coded,C-2,90,\n\
         Column,C-3,,\n\
         Blank,C-7,\"NZD 99,00\",\n\
         Synced,S-1,\"12,50\",\n",
        COST_MAPPING,
        json!({ "default_kind": "generic", "decimal": "," }),
    )
    .await;
    assert_eq!(errors(&job), vec![], "{job}");
    assert_eq!(job["summary"]["would_update"], 4, "{job}");
    assert_eq!(job["summary"]["unchanged"], 1, "{job}");
    commit(&f.pool, &f.ws, &id_of(&job)).await;
    assert_eq!(
        stored_by_tag(&f, "C-1"),
        (Some(130_025), Some("AUD".into()))
    );
    assert_eq!(stored_by_tag(&f, "C-2"), (Some(9000), Some("USD".into())));
    assert_eq!(stored_by_tag(&f, "C-3"), (Some(9900), Some("NZD".into())));
    assert_eq!(stored_by_tag(&f, "C-7"), (Some(9900), Some("NZD".into())));
    assert_eq!(stored_by_tag(&f, "S-1"), (Some(1250), Some("AUD".into())));
}

/// The export's cost columns name the amount and its code, and the export
/// read back changes nothing.
#[actix_web::test]
async fn the_exports_purchase_cost_reads_back_unchanged() {
    let db = common::TestDb::new();
    let f = seed(&db);
    for (tag, cost) in [
        ("E-1", json!({ "amount": "1250.50" })),
        ("E-2", json!({ "amount": "3000", "currency": "JPY" })),
    ] {
        let (status, body) = create(
            &f,
            json!({ "name": tag, "kind": "generic", "asset_tag": tag, "purchase_cost": cost }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    let (status, csv) = call(&f, Method::GET, "/api/assets/export?format=csv", None).await;
    assert_eq!(status, StatusCode::OK);
    let csv = csv.as_str().expect("csv text").to_string();
    let header = csv.lines().next().expect("header");
    assert!(
        header.ends_with(
            ",status,attributes,status_label,purchase_cost,purchase_currency,\
             site,site_location,usual_site,usual_site_location"
        ),
        "{header}"
    );
    let line = |tag: &str| {
        csv.lines()
            .find(|l| l.starts_with(&format!("{tag},")))
            .unwrap_or_else(|| panic!("no {tag}: {csv}"))
            .to_string()
    };
    // The place columns follow, blank for an asset at no site.
    assert!(line("E-1").ends_with(",1250.50,AUD,,,,"), "{}", line("E-1"));
    assert!(line("E-2").ends_with(",3000,JPY,,,,"), "{}", line("E-2"));

    // The JSON snapshot gives the cost as the API does, not as columns.
    let (status, rows) = call(&f, Method::GET, "/api/assets/export?format=json", None).await;
    assert_eq!(status, StatusCode::OK);
    let e1 = rows
        .as_array()
        .expect("rows")
        .iter()
        .find(|r| r["asset_tag"] == "E-1")
        .expect("E-1")
        .clone();
    assert_eq!(
        e1["purchase_cost"],
        json!({ "amount": "1250.50", "currency": "AUD", "amount_minor": 125_050 })
    );
    assert!(e1.get("purchase_cost_minor").is_none(), "{e1}");
    assert!(e1.get("purchase_cost_currency").is_none(), "{e1}");

    // The export imports back into the asset's own cost (imports_mapping
    // checks the suggestion) and matches.
    let headers: Vec<&str> = header.split(',').collect();
    let mapping: Vec<(&str, &str)> = [
        ("name", "name"),
        ("asset_tag", "asset_tag"),
        ("purchase_cost", "asset:purchase_cost"),
        ("purchase_currency", "asset:purchase_currency"),
    ]
    .into_iter()
    .filter(|(h, _)| headers.contains(h))
    .collect();
    assert_eq!(mapping.len(), 4, "{header}");
    let job = checked(
        &f.pool,
        &f.ws,
        &csv,
        &mapping,
        json!({ "default_kind": "generic" }),
    )
    .await;
    assert_eq!(errors(&job), vec![], "{job}");
    assert_eq!(job["summary"]["unchanged"], 2, "{job}");
}
