//! The workspace's regional settings on `/api/admin/regional`: never set on a
//! fresh workspace, saved and confirmed by workspace admins only, refused for
//! a language, zone, country or currency that isn't one, kept per workspace,
//! and read back with the effects the page states beside each row (open
//! tickets with a bare due date, the SLA calendar while SLA is on). The
//! currency an amount without one takes follows the resolver.

use actix_web::dev::Service;
use actix_web::http::{Method, StatusCode};
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use chrono::NaiveDate;
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{Claims, NewTicket, WorkflowStateCategory};
use backend::repository::workflow_states;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:regional_settings";
const URI: &str = "/api/admin/regional";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    agent: Uuid,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent");
    run_in_workspace(&pool, REF, seeded.a.workspace_id, |c| {
        add_membership(
            c,
            seeded.a.workspace_id,
            agent,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("add the agent");
    Fixture {
        pool,
        ws: seeded.a,
        other: seeded.b,
        agent,
    }
}

/// Call the regional settings as `viewer` in `ws`.
pub(crate) async fn call(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    viewer: Uuid,
    method: Method,
    body: Option<Value>,
) -> (StatusCode, Value) {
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
        workspace_id: ws.workspace_id,
        workspace_uuid: ws.workspace_uuid,
        slug: ws.slug.clone(),
        name: ws.slug.clone(),
        organisation_id: None,
        custom_domain: None,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(viewer, Some(corr)).with_workspace(ws.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(claims.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .service(web::scope("/api").configure(backend::handlers::regional::config)),
    )
    .await;
    let mut req = http_test::TestRequest::default().method(method).uri(URI);
    if let Some(body) = body {
        req = req.set_json(body);
    }
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    let body = serde_json::from_slice(&body).unwrap_or(Value::Null);
    (status, body)
}

async fn get(f: &Fixture, ws: &WorkspaceSeed) -> Value {
    let (status, body) = call(&f.pool, ws, ws.admin_uuid, Method::GET, None).await;
    assert_eq!(status, StatusCode::OK, "GET: {body}");
    body
}

async fn patch(f: &Fixture, viewer: Uuid, body: Value) -> (StatusCode, Value) {
    call(&f.pool, &f.ws, viewer, Method::PATCH, Some(body)).await
}

/// The currency an amount written without one takes in `ws`.
fn workspace_currency(f: &Fixture, ws: &WorkspaceSeed) -> Option<String> {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        backend::repository::site_settings::workspace_currency(c)
    })
    .expect("workspace currency")
}

#[actix_web::test]
async fn a_fresh_workspace_reads_as_never_set_and_suggests_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let r = get(&f, &f.ws).await;
    assert_eq!(r["confirmed_at"], Value::Null);
    assert_eq!(r["language"], json!("en-US"));
    assert_eq!(r["time_zone"], json!("UTC"));
    // Nobody chose en-US, so it names no country and no currency.
    assert_eq!(r["country"], Value::Null);
    assert_eq!(r["currency"], Value::Null);
    assert_eq!(workspace_currency(&f, &f.ws), None);

    let languages = r["options"]["languages"].as_array().expect("languages");
    assert!(languages.contains(&json!("en-US")) && languages.contains(&json!("nl-NL")));
    let countries = r["options"]["countries"].as_array().expect("countries");
    assert_eq!(countries.len(), 249);
    assert!(countries.contains(&json!({ "code": "AU", "currency": "AUD" })));
    assert!(r["options"]["currencies"]
        .as_array()
        .expect("currencies")
        .contains(&json!("JPY")));
}

#[actix_web::test]
async fn an_admin_saves_all_four_and_the_workspace_reads_them() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let (status, saved) = patch(
        &f,
        f.ws.admin_uuid,
        json!({
            "language": "en-AU",
            "time_zone": "Australia/Sydney",
            "country": "au",
            "currency": "aud",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["language"], json!("en-AU"));
    assert_eq!(saved["time_zone"], json!("Australia/Sydney"));
    assert_eq!(saved["country"], json!({ "code": "AU", "source": "set" }));
    assert_eq!(saved["currency"], json!({ "code": "AUD", "source": "set" }));
    assert_eq!(saved["confirmed_by"], json!(f.ws.admin_uuid));
    assert!(saved["confirmed_at"].is_string());

    let r = get(&f, &f.ws).await;
    assert_eq!(r["country"]["code"], json!("AU"));
    assert_eq!(r["time_zone"], json!("Australia/Sydney"));
    assert_eq!(workspace_currency(&f, &f.ws).as_deref(), Some("AUD"));

    // The other workspace keeps its own, still never set.
    let other = get(&f, &f.other).await;
    assert_eq!(other["confirmed_at"], Value::Null);
    assert_eq!(other["time_zone"], json!("UTC"));
    assert_eq!(other["country"], Value::Null);
    assert_eq!(workspace_currency(&f, &f.other), None);
}

#[actix_web::test]
async fn saving_nothing_confirms_and_the_resolver_takes_each_step() {
    let db = common::TestDb::new();
    let f = seed(&db);

    // An empty save confirms what Nosdesk started with; en-US now names the
    // United States, and its currency follows.
    let (status, saved) = patch(&f, f.ws.admin_uuid, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert!(saved["confirmed_at"].is_string());
    assert_eq!(saved["language"], json!("en-US"));
    assert_eq!(
        saved["country"],
        json!({ "code": "US", "source": "language" })
    );
    assert_eq!(
        saved["currency"],
        json!({ "code": "USD", "source": "country" })
    );

    // A chosen country comes before the language, and its currency follows.
    let (_, saved) = patch(&f, f.ws.admin_uuid, json!({ "country": "NZ" })).await;
    assert_eq!(saved["country"], json!({ "code": "NZ", "source": "set" }));
    assert_eq!(
        saved["currency"],
        json!({ "code": "NZD", "source": "country" })
    );
    assert_eq!(workspace_currency(&f, &f.ws).as_deref(), Some("NZD"));

    // A chosen currency comes before the country's.
    let (_, saved) = patch(&f, f.ws.admin_uuid, json!({ "currency": "EUR" })).await;
    assert_eq!(saved["currency"], json!({ "code": "EUR", "source": "set" }));
    assert_eq!(saved["country"]["code"], json!("NZ"));

    // Cleared, each falls back a step.
    let (_, saved) = patch(
        &f,
        f.ws.admin_uuid,
        json!({ "country": null, "currency": null, "language": "en-GB" }),
    )
    .await;
    assert_eq!(
        saved["country"],
        json!({ "code": "GB", "source": "language" })
    );
    assert_eq!(
        saved["currency"],
        json!({ "code": "GBP", "source": "country" })
    );
    // The asset settings suggest the same currency.
    let suggested: Option<String> = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::site_settings::get_site_settings(c)
    })
    .map(|s| {
        backend::services::regional::resolve(&s)
            .suggested_currency()
            .map(str::to_string)
    })
    .expect("settings");
    assert_eq!(suggested.as_deref(), Some("GBP"));
}

#[actix_web::test]
async fn only_workspace_admins_read_or_change_them() {
    let db = common::TestDb::new();
    let f = seed(&db);

    for viewer in [f.agent, f.ws.member_uuid] {
        let (status, _) = call(&f.pool, &f.ws, viewer, Method::GET, None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "GET as {viewer}");
        let (status, _) = patch(&f, viewer, json!({ "time_zone": "Europe/Paris" })).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "PATCH as {viewer}");
    }
    // The other workspace's admin is no admin here.
    let (status, _) = patch(&f, f.other.admin_uuid, json!({ "country": "FR" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let r = get(&f, &f.ws).await;
    assert_eq!(r["confirmed_at"], Value::Null);
    assert_eq!(r["time_zone"], json!("UTC"));
}

#[actix_web::test]
async fn values_that_are_not_real_are_refused_and_save_nothing() {
    let db = common::TestDb::new();
    let f = seed(&db);

    for body in [
        json!({ "language": "de-DE" }),
        json!({ "language": "" }),
        json!({ "time_zone": "Pacific Standard Time" }),
        json!({ "time_zone": "Mars/Olympus_Mons" }),
        // Passes the column's shape check; no such country.
        json!({ "country": "ZZ" }),
        json!({ "country": "AUS" }),
        json!({ "currency": "ZZZ" }),
        json!({ "currency": "HRK" }),
        // A valid zone beside an invalid country saves neither.
        json!({ "time_zone": "Europe/Paris", "country": "XX" }),
        json!({ "locale": "en-AU" }),
    ] {
        let (status, resp) = patch(&f, f.ws.admin_uuid, body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {resp}");
    }
    let r = get(&f, &f.ws).await;
    assert_eq!(
        r["confirmed_at"],
        Value::Null,
        "a refused save confirms nothing"
    );
    assert_eq!(r["time_zone"], json!("UTC"));
}

fn ticket(
    f: &Fixture,
    ws: &WorkspaceSeed,
    due: Option<NaiveDate>,
    time: Option<chrono::NaiveTime>,
    closed: bool,
) {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        let state = if closed {
            workflow_states::first_in_category(c, WorkflowStateCategory::Done)?.id
        } else {
            workflow_states::default_state(c)?.id
        };
        diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Replace the switch".to_string(),
                workflow_state_id: state,
                due_date: due.map(|d| d.and_hms_opt(0, 0, 0).expect("midnight")),
                due_time: time,
                ..Default::default()
            })
            .execute(c)
    })
    .expect("seed ticket");
}

#[actix_web::test]
async fn the_effects_count_this_workspaces_open_bare_due_dates_and_name_the_sla_calendar() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let day = NaiveDate::from_ymd_opt(2036, 11, 21);
    let at = chrono::NaiveTime::from_hms_opt(14, 30, 0);

    ticket(&f, &f.ws, day, None, false);
    ticket(&f, &f.ws, day, None, false);
    // Not counted: a due time, no due date, closed, another workspace.
    ticket(&f, &f.ws, day, at, false);
    ticket(&f, &f.ws, None, None, false);
    ticket(&f, &f.ws, day, None, true);
    ticket(&f, &f.other, day, None, false);

    let r = get(&f, &f.ws).await;
    assert_eq!(r["effects"]["open_bare_due_dates"], json!(2));
    // A new workspace starts with SLA off.
    assert_eq!(r["effects"]["sla_calendar"], Value::Null);
    assert_eq!(
        get(&f, &f.other).await["effects"]["open_bare_due_dates"],
        json!(1)
    );

    // With SLA on, the line names the calendar SLA hours use.
    common::sla_on(&mut f.pool.get().expect("conn"), f.ws.workspace_id);
    let calendar: (String, String) = run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        backend::repository::sla_admin::default_calendar(c)
            .map(|c| c.map(|c| (c.name, c.timezone)).expect("a seeded calendar"))
    })
    .expect("calendar");
    let r = get(&f, &f.ws).await;
    assert_eq!(
        r["effects"]["sla_calendar"],
        json!({ "name": calendar.0, "time_zone": calendar.1 })
    );
    assert_eq!(
        get(&f, &f.other).await["effects"]["sla_calendar"],
        Value::Null
    );
}
