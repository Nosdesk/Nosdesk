//! Setup's one read, `GET /api/admin/setup`: workspace admins only, scoped to
//! the workspace, and every line a fact the workspace's own rows hold. A new
//! workspace reads as untouched with nothing seen yet; mail arriving on a
//! channel, a ticket, a pending invite, the viewer's phone and the request
//! form each show up where the page reads them, and another workspace's
//! never do.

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
    Claims, NewActiveSession, NewChannel, NewChannelMessage, NewTicket, CHANNEL_DIRECTION_INBOUND,
    CHANNEL_DIRECTION_OUTBOUND, CHANNEL_PROVIDER_EMAIL_IMAP,
};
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
    let req = http_test::TestRequest::get().uri("/api/admin/setup");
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
    assert_eq!(s["email"]["new_mail_goes_to"], json!({ "kind": "triage" }));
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
