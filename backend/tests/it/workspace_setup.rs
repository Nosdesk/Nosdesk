//! Setup's one read, `GET /api/admin/setup`: workspace admins only, scoped to
//! the workspace, and every line a fact the workspace's own rows hold. A new
//! workspace reads as untouched with nothing seen yet; mail arriving on a
//! channel, a ticket, a pending invite, the viewer's phone and the request
//! form each show up where the page reads them, and another workspace's
//! never do. New requests wait in Triage until a live rule assigns them, and
//! a routing rule that couldn't assign says so for a week. The workspace
//! part of the setup flow is stamped once, by its first admin, and every
//! workspace that existed before the stamp counts as set up.

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    Claims, NewActiveSession, NewChannel, NewChannelMessage, NewRule, NewTicket, RuleState,
    RuleTriggerKind, RuleUpdate, CHANNEL_DIRECTION_INBOUND, CHANNEL_DIRECTION_OUTBOUND,
    CHANNEL_PROVIDER_EMAIL_IMAP,
};
use backend::repository::rules::{self, ApplyContext, ApplySource};
use backend::repository::workflow_states;
use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
use backend::repository::{active_sessions, channels as channels_repo, push_devices};
use backend::sync::actor::ActorContext;
use backend::sync::session::run_in_workspace;

use crate::common::{self, TestPool, WorkspaceSeed};

const REF: &str = "test:workspace_setup";

struct Fixture {
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    agent: Uuid,
}

fn seed(db: &common::TestDb) -> Fixture {
    let pool = db.pool_with_size(4);
    let seeded = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let agent = common::insert_plain_user(&mut pool.get().expect("conn"), "Agent Ana");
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

async fn call(pool: &TestPool, ws: &WorkspaceSeed, viewer: Uuid) -> (StatusCode, Value) {
    send(
        pool,
        ws,
        viewer,
        http_test::TestRequest::get().uri("/api/admin/setup"),
    )
    .await
}

/// `POST /api/admin/setup/workspace-done` as `viewer`.
async fn mark_done(pool: &TestPool, ws: &WorkspaceSeed, viewer: Uuid) -> (StatusCode, Value) {
    send(
        pool,
        ws,
        viewer,
        http_test::TestRequest::post().uri("/api/admin/setup/workspace-done"),
    )
    .await
}

async fn send(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    viewer: Uuid,
    req: http_test::TestRequest,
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
            .service(web::scope("/api").configure(backend::handlers::workspace_setup::config)),
    )
    .await;
    let resp = http_test::call_service(&app, req.to_request()).await;
    let status = resp.status();
    let body = http_test::read_body(resp).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

async fn setup(f: &Fixture, ws: &WorkspaceSeed) -> Value {
    let (status, body) = call(&f.pool, ws, ws.admin_uuid).await;
    assert_eq!(status, StatusCode::OK, "GET: {body}");
    body
}

fn imap_channel(f: &Fixture, ws: &WorkspaceSeed, username: &str) -> i32 {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        channels_repo::create(
            c,
            NewChannel {
                provider: CHANNEL_PROVIDER_EMAIL_IMAP.to_string(),
                name: "Support mailbox".to_string(),
                enabled: true,
                config: json!({ "host": "imap.example.com", "username": username }),
            },
        )
    })
    .expect("create channel")
    .id
}

fn message(f: &Fixture, ws: &WorkspaceSeed, channel_id: i32, direction: &str, id: &str) {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        channels_repo::record_message(
            c,
            NewChannelMessage {
                channel_id,
                external_id: id.to_string(),
                direction: direction.to_string(),
                ticket_id: None,
                comment_id: None,
                in_reply_to: None,
                from_address: Some("jane@customer.example".to_string()),
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
    })
    .expect("record message");
}

#[actix_web::test]
async fn only_workspace_admins_read_setup() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let (status, _) = call(&f.pool, &f.ws, f.agent).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "an agent");
    let (status, _) = call(&f.pool, &f.ws, f.ws.member_uuid).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "a member");
    let (status, _) = call(&f.pool, &f.ws, f.ws.admin_uuid).await;
    assert_eq!(status, StatusCode::OK, "an admin");
}

#[actix_web::test]
async fn a_new_workspace_reads_untouched_with_nothing_seen_yet() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let s = setup(&f, &f.ws).await;

    assert_eq!(s["untouched"], json!(true));
    assert_eq!(s["email"]["addresses"], json!([]));
    assert_eq!(s["email"]["last_received_at"], Value::Null);
    assert_eq!(s["email"]["evidence"], json!("not_checked"));
    assert_eq!(s["email"]["sending_mode"], json!("fallback"));
    assert_eq!(
        s["email"]["new_mail_goes_to"],
        json!({ "kind": "triage", "trying_out": [] })
    );
    assert_eq!(s["notifications"]["evidence"], json!("not_checked"));
    // A new request reaches staff in the app and on a phone by default.
    let delivery = s["notifications"]["new_request_delivery"]
        .as_array()
        .expect("delivery");
    assert!(delivery.contains(&json!("in_app")), "{delivery:?}");
    assert!(delivery.contains(&json!("push")), "{delivery:?}");
    assert_eq!(s["mobile_app"]["devices"], json!([]));
    assert_eq!(s["team"]["pending_invites"], json!(0));
    assert_eq!(s["features"]["sla_on"], json!(false), "SLA starts off");
    assert_eq!(s["request_form"]["enabled"], json!(false));
    assert_eq!(s["portal_sign_in"]["providers"], json!([]));
    assert_eq!(s["imports"]["completed"], json!(0));
    assert_eq!(s["regional"]["confirmed_at"], Value::Null);
}

#[actix_web::test]
async fn mail_on_a_channel_is_seen_here_and_never_in_another_workspace() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let ours = imap_channel(&f, &f.ws, "help@brightspark.example");
    let theirs = imap_channel(&f, &f.other, "it@kestrelfreight.example");

    let s = setup(&f, &f.ws).await;
    let addresses = s["email"]["addresses"].as_array().expect("addresses");
    assert_eq!(addresses.len(), 1, "{addresses:?}");
    assert_eq!(addresses[0]["channel_id"], json!(ours));
    assert_eq!(addresses[0]["kind"], json!("imap"));
    assert_eq!(addresses[0]["address"], json!("help@brightspark.example"));
    assert_eq!(addresses[0]["last_received_at"], Value::Null);
    assert_eq!(
        s["email"]["evidence"],
        json!("not_checked"),
        "set up, nothing seen"
    );

    message(
        &f,
        &f.other,
        theirs,
        CHANNEL_DIRECTION_INBOUND,
        "<k1@kestrel.example>",
    );
    let s = setup(&f, &f.ws).await;
    assert_eq!(
        s["email"]["last_received_at"],
        Value::Null,
        "another workspace's mail"
    );

    message(
        &f,
        &f.ws,
        ours,
        CHANNEL_DIRECTION_INBOUND,
        "<b1@customer.example>",
    );
    message(
        &f,
        &f.ws,
        ours,
        CHANNEL_DIRECTION_OUTBOUND,
        "<r1@brightspark.example>",
    );
    let s = setup(&f, &f.ws).await;
    assert!(s["email"]["last_received_at"].is_string(), "{s}");
    assert_eq!(
        s["email"]["addresses"][0]["last_received_at"],
        s["email"]["last_received_at"]
    );
    assert!(s["email"]["last_sent_at"].is_string(), "{s}");
    assert_eq!(s["email"]["evidence"], json!("observed"));

    let other = setup(&f, &f.other).await;
    assert_eq!(other["email"]["addresses"][0]["channel_id"], json!(theirs));
    assert_eq!(other["email"]["last_sent_at"], Value::Null);
}

#[actix_web::test]
async fn the_team_counts_staff_and_waiting_invites_and_a_ticket_ends_untouched() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let s = setup(&f, &f.ws).await;
    // The admin and the agent; the plain member isn't staff.
    assert_eq!(s["team"]["staff_count"], json!(2));
    assert_eq!(s["notifications"]["staff"], json!(2));
    let named: Vec<&Value> = s["team"]["staff"]
        .as_array()
        .expect("staff")
        .iter()
        .map(|r| &r["uuid"])
        .collect();
    assert!(named.contains(&&json!(f.ws.admin_uuid.to_string())));
    assert!(named.contains(&&json!(f.agent.to_string())));

    let invited = common::insert_plain_user(&mut f.pool.get().expect("conn"), "Mia Tran");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        add_membership(
            c,
            f.ws.workspace_id,
            invited,
            "agent",
            SeatWriteAuthority::ControlPlane,
        )?;
        diesel::sql_query(
            "UPDATE workspace_members SET accepted_at = NULL \
             WHERE workspace_id = $1 AND user_uuid = $2",
        )
        .bind::<diesel::sql_types::Integer, _>(f.ws.workspace_id)
        .bind::<diesel::sql_types::Uuid, _>(invited)
        .execute(c)
    })
    .expect("invite");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        let state = workflow_states::default_state(c)?.id;
        diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: "Leaking tap".to_string(),
                workflow_state_id: state,
                ..Default::default()
            })
            .execute(c)
    })
    .expect("ticket");

    let s = setup(&f, &f.ws).await;
    assert_eq!(
        s["team"]["staff_count"],
        json!(2),
        "an invite isn't staff yet"
    );
    assert_eq!(s["team"]["pending_invites"], json!(1));
    assert!(s["team"]["oldest_invite_at"].is_string());
    assert_eq!(s["untouched"], json!(false));
    assert_eq!(setup(&f, &f.other).await["untouched"], json!(true));
}

#[actix_web::test]
async fn the_viewers_phone_and_the_request_form_show_where_the_page_reads_them() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let mut conn = f.pool.get().expect("conn");
    let sid = active_sessions::create_session(
        &mut conn,
        NewActiveSession {
            user_uuid: f.ws.admin_uuid,
            device_name: Some("iPhone (18.2)".into()),
            ip_address: None,
            user_agent: None,
            location: None,
            expires_at: (chrono::Utc::now() + chrono::Duration::hours(1)).naive_utc(),
            oidc_id_token: None,
            confirmed_at: None,
            provider_amr: None,
        },
        backend::models::ProvenBy::Account,
        None,
    )
    .expect("session")
    .session_id;
    drop(conn);
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        push_devices::register(
            c,
            f.ws.admin_uuid,
            sid,
            f.ws.workspace_id,
            "ios",
            "setup-test-token",
            None,
        )?;
        backend::repository::site_settings::get_site_settings(c)?;
        diesel::sql_query(
            "UPDATE site_settings SET guest_tickets_enabled = true WHERE workspace_id = $1",
        )
        .bind::<diesel::sql_types::Integer, _>(f.ws.workspace_id)
        .execute(c)
    })
    .expect("phone and form");

    let s = setup(&f, &f.ws).await;
    assert_eq!(s["mobile_app"]["devices"], json!(["ios"]));
    assert_eq!(s["request_form"]["enabled"], json!(true));

    // Another admin's view is their own: the phone is the first admin's.
    let second = common::insert_plain_user(&mut f.pool.get().expect("conn"), "Second Admin");
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        add_membership(
            c,
            f.ws.workspace_id,
            second,
            "admin",
            SeatWriteAuthority::ControlPlane,
        )
    })
    .expect("second admin");
    let (status, s) = call(&f.pool, &f.ws, second).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(s["mobile_app"]["devices"], json!([]));
}

/// A rule saved by `ws`'s admin straight through the repository.
fn rule(
    f: &Fixture,
    ws: &WorkspaceSeed,
    name: &str,
    kind: RuleTriggerKind,
    state: RuleState,
    priority: i32,
    actions: Value,
) -> i32 {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        rules::create(
            c,
            NewRule {
                workspace_id: ws.workspace_id,
                name: name.to_string(),
                description: None,
                trigger_kind: kind,
                trigger_config: json!({}),
                conditions: json!([]),
                actions,
                reads_set: Vec::new(),
                writes_set: Vec::new(),
                state,
                priority,
                created_by: Some(ws.admin_uuid),
            },
        )
    })
    .expect("save a rule")
    .id
}

fn set_state(f: &Fixture, ws: &WorkspaceSeed, id: i32, state: RuleState) {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        rules::update(
            c,
            id,
            RuleUpdate {
                state: Some(state),
                ..Default::default()
            },
        )
        .map_err(|e| match e {
            rules::WriteError::Db(e) => e,
            _ => diesel::result::Error::NotFound,
        })
    })
    .expect("change the rule's state");
}

fn assign_to_team(team: i32) -> Value {
    json!([{ "kind": "assign", "config": { "method": "group", "group_id": team } }])
}

fn team(f: &Fixture, ws: &WorkspaceSeed, name: &str) -> i32 {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        diesel::insert_into(backend::schema::groups::table)
            .values(backend::schema::groups::name.eq(name))
            .returning(backend::schema::groups::id)
            .get_result::<i32>(c)
    })
    .expect("team")
}

fn ticket(f: &Fixture, ws: &WorkspaceSeed, title: &str) -> i32 {
    run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
        let state = workflow_states::default_state(c)?.id;
        diesel::insert_into(backend::schema::tickets::table)
            .values(&NewTicket {
                title: title.to_string(),
                workflow_state_id: state,
                ..Default::default()
            })
            .returning(backend::schema::tickets::id)
            .get_result::<i32>(c)
    })
    .expect("ticket")
}

/// Run `rule_id` on `ticket` as the engine does when a request arrives.
fn run_on_arrival(pool: &TestPool, ws: &WorkspaceSeed, rule_id: i32, ticket: i32) {
    let mut actor =
        ActorContext::system(format!("rules_engine:{rule_id}")).with_workspace(ws.workspace_id);
    actor.correlation_id = Some(Uuid::now_v7());
    let _ = rules::run_rule_on_ticket(
        &mut pool.get().expect("conn"),
        ApplyContext::new(&actor, rule_id, ticket, ApplySource::Event),
    );
}

fn goes_to(s: &Value) -> &Value {
    &s["email"]["new_mail_goes_to"]
}

#[actix_web::test]
async fn new_requests_wait_in_triage_until_a_live_rule_assigns_them() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let facilities = team(&f, &f.ws, "Facilities");
    let created = RuleTriggerKind::TicketCreated;

    // None of these assigns the next new request.
    rule(
        &f,
        &f.ws,
        "Tag printers",
        created,
        RuleState::Live,
        10,
        json!([{ "kind": "set_priority", "config": { "priority": "high" } }]),
    );
    rule(
        &f,
        &f.ws,
        "Draft",
        created,
        RuleState::Draft,
        10,
        assign_to_team(facilities),
    );
    rule(
        &f,
        &f.ws,
        "Paused",
        created,
        RuleState::Paused,
        10,
        assign_to_team(facilities),
    );
    rule(
        &f,
        &f.ws,
        "On update",
        RuleTriggerKind::TicketUpdated,
        RuleState::Live,
        10,
        assign_to_team(facilities),
    );
    let archived = rule(
        &f,
        &f.ws,
        "Archived",
        created,
        RuleState::Live,
        10,
        assign_to_team(facilities),
    );
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        rules::archive(c, archived, chrono::Utc::now()).map_err(|_| diesel::result::Error::NotFound)
    })
    .expect("archive");
    let theirs = team(&f, &f.other, "Dispatch");
    rule(
        &f,
        &f.other,
        "Route to dispatch",
        created,
        RuleState::Live,
        10,
        assign_to_team(theirs),
    );
    // A rule in dry run is trying out, not routing.
    let trying = rule(
        &f,
        &f.ws,
        "Try routing",
        created,
        RuleState::DryRun,
        10,
        assign_to_team(facilities),
    );

    let s = setup(&f, &f.ws).await;
    assert_eq!(
        goes_to(&s),
        &json!({ "kind": "triage", "trying_out": [{ "id": trying, "name": "Try routing" }] })
    );

    // Two live rules route, named in the order they run.
    let rest = rule(
        &f,
        &f.ws,
        "Route the rest",
        created,
        RuleState::Live,
        20,
        assign_to_team(facilities),
    );
    let printers = rule(
        &f,
        &f.ws,
        "Route printers to Facilities",
        created,
        RuleState::Live,
        5,
        json!([
            { "kind": "add_tags", "config": { "tag_ids": [] } },
            { "kind": "assign", "config": { "method": "direct", "user_uuid": f.agent } }
        ]),
    );
    let s = setup(&f, &f.ws).await;
    assert_eq!(
        goes_to(&s),
        &json!({
            "kind": "rules",
            "rules": [
                { "id": printers, "name": "Route printers to Facilities", "failed_recently": null },
                { "id": rest, "name": "Route the rest", "failed_recently": null },
            ],
            "trying_out": [{ "id": trying, "name": "Try routing" }],
        })
    );
    assert_eq!(
        goes_to(&setup(&f, &f.other).await)["rules"][0]["name"],
        json!("Route to dispatch")
    );

    // Turn them off and new requests wait in Triage again.
    set_state(&f, &f.ws, printers, RuleState::Paused);
    set_state(&f, &f.ws, rest, RuleState::Draft);
    let s = setup(&f, &f.ws).await;
    assert_eq!(goes_to(&s)["kind"], json!("triage"));
}

#[actix_web::test]
async fn a_routing_rule_that_couldnt_assign_says_so_for_a_week() {
    let db = common::TestDb::new();
    let f = seed(&db);
    let runtime = db.runtime_pool(2);
    let created = RuleTriggerKind::TicketCreated;
    let empty = team(&f, &f.ws, "Facilities");
    let printers = rule(
        &f,
        &f.ws,
        "Route printers to Facilities",
        created,
        RuleState::Live,
        10,
        assign_to_team(empty),
    );
    // The plain member is a requester, who can't be assigned tickets.
    let member = rule(
        &f,
        &f.ws,
        "Give it to Sam",
        created,
        RuleState::Live,
        20,
        json!([{ "kind": "assign", "config": { "method": "direct", "user_uuid": f.ws.member_uuid } }]),
    );
    let quiet = rule(
        &f,
        &f.ws,
        "Route to Ana",
        created,
        RuleState::Live,
        30,
        json!([
            { "kind": "assign", "config": { "method": "direct", "user_uuid": f.agent } }
        ]),
    );

    let (one, two, three) = (
        ticket(&f, &f.ws, "Printer jammed"),
        ticket(&f, &f.ws, "Toner low"),
        ticket(&f, &f.ws, "Scanner offline"),
    );
    for t in [one, two, three] {
        run_on_arrival(&runtime, &f.ws, printers, t);
    }
    // A second failure on the same request counts it once.
    run_on_arrival(&runtime, &f.ws, printers, one);
    run_on_arrival(&runtime, &f.ws, member, two);

    let s = setup(&f, &f.ws).await;
    let rules = goes_to(&s)["rules"].as_array().expect("rules").clone();
    assert_eq!(rules.len(), 3, "{rules:?}");
    assert_eq!(rules[0]["id"], json!(printers));
    assert_eq!(
        rules[0]["failed_recently"],
        json!({ "count": 3, "reason": "no_assignable_team_member" })
    );
    assert_eq!(
        rules[1]["failed_recently"],
        json!({ "count": 1, "reason": "ineligible_assignee" })
    );
    assert_eq!(rules[2]["id"], json!(quiet));
    assert_eq!(rules[2]["failed_recently"], Value::Null);

    // A week on, the failures are history: Rule activity keeps them.
    run_in_workspace(&f.pool, REF, f.ws.workspace_id, |c| {
        diesel::sql_query(
            "UPDATE rule_applications SET applied_at = now() - interval '8 days' \
             WHERE workspace_id = $1",
        )
        .bind::<diesel::sql_types::Integer, _>(f.ws.workspace_id)
        .execute(c)
    })
    .expect("age the failures");
    let s = setup(&f, &f.ws).await;
    for r in goes_to(&s)["rules"].as_array().expect("rules") {
        assert_eq!(r["failed_recently"], Value::Null, "{r}");
    }
}

#[actix_web::test]
async fn the_first_admin_marks_the_workspace_set_up_once_and_nobody_else_can() {
    let db = common::TestDb::new();
    let f = seed(&db);

    let s = setup(&f, &f.ws).await;
    assert_eq!(
        s["workspace_setup_at"],
        Value::Null,
        "a new workspace isn't"
    );

    let (status, _) = mark_done(&f.pool, &f.ws, f.agent).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "an agent can't");
    assert_eq!(setup(&f, &f.ws).await["workspace_setup_at"], Value::Null);

    let (status, first) = mark_done(&f.pool, &f.ws, f.ws.admin_uuid).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let stamp = first["workspace_setup_at"].clone();
    assert!(stamp.is_string(), "{first}");
    assert_eq!(setup(&f, &f.ws).await["workspace_setup_at"], stamp);

    // A second admin, or the same one again, keeps the first stamp.
    let (status, again) = mark_done(&f.pool, &f.ws, f.ws.admin_uuid).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["workspace_setup_at"], stamp);

    // Another workspace is its own.
    assert_eq!(setup(&f, &f.other).await["workspace_setup_at"], Value::Null);
}

const UP: &str = include_str!("../../migrations/2026-12-30-000000_workspace_setup_at/up.sql");

#[test]
fn every_workspace_that_exists_when_the_column_lands_counts_as_set_up() {
    use diesel::connection::SimpleConnection;
    let db = common::TestDb::new();
    let f = seed(&db);
    // Both workspaces have their settings row before the backfill runs.
    for ws in [&f.ws, &f.other] {
        run_in_workspace(&f.pool, REF, ws.workspace_id, |c| {
            backend::repository::site_settings::get_site_settings(c).map(|_| ())
        })
        .expect("settings row");
    }
    let start = UP
        .find("ALTER TABLE public.site_settings DISABLE TRIGGER")
        .expect("the backfill");
    let mut conn = db.conn();
    conn.batch_execute(&UP[start..]).expect("run the backfill");

    use backend::schema::site_settings as ss;
    let rows: Vec<(
        chrono::DateTime<chrono::Utc>,
        Option<chrono::DateTime<chrono::Utc>>,
    )> = ss::table
        .select((ss::created_at, ss::workspace_setup_at))
        .load(&mut conn)
        .expect("settings rows");
    assert!(rows.len() >= 2, "{rows:?}");
    for (created, stamp) in rows {
        // The row's creation time, never the clock, so an upgrade in place
        // and an upgrade restore give the same rows.
        assert_eq!(stamp, Some(created));
    }
}
