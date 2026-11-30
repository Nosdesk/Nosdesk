//! The sole trader's journey, end to end.
//!
//! A plumber runs his business from the iOS app. He owns the workspace and is
//! its only tech. His mail provider forwards his mailbox into an
//! `email_forward` channel, and the workspace sends from its support address.
//! For a month in production:
//!
//! - a customer's mail opened a ticket he never saw (unassigned, in Backlog,
//!   untriaged, under a default list that showed his own finished work);
//! - nothing told him a new ticket had arrived;
//! - our own notification mail, forwarded back from his mailbox, opened
//!   tickets for a "requester" at our own address, and status changes on
//!   those mailed it again.
//!
//! Every message here goes through the real paths: inbound mail through the
//! channel pipeline exactly as the inbound webhook feeds it (token to
//! channel, `EmailForwardAdapter`, the system ingest actor), notifications
//! through the outbox dispatcher and the registered in-app, push and email
//! channels, and outbound mail through the queue worker to a local SMTP
//! server that keeps the bytes. What comes back in is those bytes.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use actix_web::dev::Service;
use actix_web::http::StatusCode;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use async_trait::async_trait;
use diesel::prelude::*;
use serde_json::{json, Value};
use tokio::sync::RwLock;
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::middleware::RequestContext;
use backend::models::{
    Channel, Claims, NewActiveSession, NewChannel, NewUserEmail, Ticket, TicketUpdate,
    WorkflowStateCategory, CHANNEL_PROVIDER_EMAIL_FORWARD,
};
use backend::repository::{
    active_sessions, channels as channels_repo, inbound_addresses, push_devices, tickets,
    workflow_states,
};
use backend::services::channels::email_forward::EmailForwardAdapter;
use backend::services::channels::email_imap::parse_rfc822_into_inbound_message;
use backend::services::channels::pipeline::{self, PipelineContext, PipelineOutcome};
use backend::services::channels::InboundEvent;
use backend::services::email_queue::circuit::CircuitBreakerRegistry;
use backend::services::notifications::channels::email::EmailChannel;
use backend::services::notifications::channels::in_app::InAppChannel;
use backend::services::notifications::channels::push::{
    PushChannel, PushOutcome, PushPayload, PushSender, PushTarget,
};
use backend::services::notifications::outbox::Dispatcher;
use backend::services::notifications::NotificationService;
use backend::services::outbound_email::OutboundEmailResolver;
use backend::sync::actor::ActorContext;
use backend::sync::session::{
    background_run, elevate_session_role, reset_session_role, run_in_workspace,
    with_actor_bypass_context, with_actor_context,
};
use backend::utils::email::{EmailConfig, EmailService, SmtpSecurity};

use crate::common::{self, TestDb, TestPool, WorkspaceSeed};

const REF: &str = "test:sole_trader_journey";
/// The address the workspace sends from.
const OURS: &str = "support@plumbing.example";
/// The owner's own mailbox. It forwards everything into the channel.
const OWNER: &str = "dave@plumbing.example";
const CUSTOMER: &str = "mrs.jones@customer.example";
const BASE: &str = "https://plumbing.example";

// ---------- A mail server that keeps what it is sent ----------

/// One message the sink accepted: who it was for and its bytes.
#[derive(Clone, Debug)]
struct Sent {
    to: Vec<String>,
    raw: String,
}

impl Sent {
    /// Whether the message carries an `Auto-Submitted` header (our automatic
    /// acknowledgement does; notification mail does not).
    fn auto_submitted(&self) -> bool {
        let head = self.raw.split("\r\n\r\n").next().unwrap_or_default();
        head.lines()
            .any(|l| l.to_ascii_lowercase().starts_with("auto-submitted:"))
    }

    /// The decoded `Subject` header.
    fn subject(&self) -> String {
        let parsed = mailparse::parse_mail(self.raw.as_bytes()).expect("parse sent mail");
        parsed
            .headers
            .iter()
            .find(|h| h.get_key_ref().eq_ignore_ascii_case("subject"))
            .map(|h| h.get_value())
            .unwrap_or_default()
    }

    /// Every decoded text part of the message, joined.
    fn text(&self) -> String {
        fn collect(part: &mailparse::ParsedMail<'_>, out: &mut String) {
            if part.subparts.is_empty() {
                if part.ctype.mimetype.starts_with("text/") {
                    out.push_str(&part.get_body().unwrap_or_default());
                    out.push('\n');
                }
            } else {
                for sub in &part.subparts {
                    collect(sub, out);
                }
            }
        }
        let parsed = mailparse::parse_mail(self.raw.as_bytes()).expect("parse sent mail");
        let mut out = String::new();
        collect(&parsed, &mut out);
        out
    }

    /// The decoded `From` header.
    fn sender(&self) -> String {
        let parsed = mailparse::parse_mail(self.raw.as_bytes()).expect("parse sent mail");
        parsed
            .headers
            .iter()
            .find(|h| h.get_key_ref().eq_ignore_ascii_case("from"))
            .map(|h| h.get_value())
            .unwrap_or_default()
    }
}

/// An SMTP server on a local port that accepts every message and keeps it.
struct Sink {
    port: u16,
    sent: Arc<Mutex<Vec<Sent>>>,
}

impl Sink {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the sink");
        let port = listener.local_addr().expect("sink address").port();
        let sent = Arc::new(Mutex::new(Vec::new()));
        let kept = sent.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { return };
                let kept = kept.clone();
                std::thread::spawn(move || {
                    let _ = serve(stream, &kept);
                });
            }
        });
        Self { port, sent }
    }

    fn all(&self) -> Vec<Sent> {
        self.sent.lock().expect("sink lock").clone()
    }

    /// Notification mail (not the automatic acknowledgement) sent to `to`.
    fn notifications_to(&self, to: &str) -> Vec<Sent> {
        self.all()
            .into_iter()
            .filter(|m| m.to.iter().any(|r| r.eq_ignore_ascii_case(to)))
            .filter(|m| !m.auto_submitted())
            .collect()
    }
}

fn serve(stream: std::net::TcpStream, kept: &Mutex<Vec<Sent>>) -> std::io::Result<()> {
    let mut out = stream.try_clone()?;
    let mut lines = BufReader::new(stream);
    out.write_all(b"220 sink ESMTP\r\n")?;
    let mut to = Vec::new();
    let mut line = String::new();
    loop {
        line.clear();
        if lines.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let command = line.trim_end().to_ascii_uppercase();
        if command.starts_with("EHLO") || command.starts_with("HELO") {
            out.write_all(b"250 sink\r\n")?;
        } else if command.starts_with("RCPT TO:") {
            to.push(
                line.trim_end()["RCPT TO:".len()..]
                    .trim()
                    .trim_matches(['<', '>'])
                    .to_string(),
            );
            out.write_all(b"250 OK\r\n")?;
        } else if command == "DATA" {
            out.write_all(b"354 go ahead\r\n")?;
            let mut raw = String::new();
            loop {
                line.clear();
                if lines.read_line(&mut line)? == 0 || line.trim_end() == "." {
                    break;
                }
                // Undo SMTP dot-stuffing.
                let l = line.strip_prefix('.').unwrap_or(&line);
                raw.push_str(l.trim_end_matches(['\r', '\n']));
                raw.push_str("\r\n");
            }
            kept.lock().expect("sink lock").push(Sent {
                to: std::mem::take(&mut to),
                raw,
            });
            out.write_all(b"250 queued\r\n")?;
        } else if command == "QUIT" {
            out.write_all(b"221 bye\r\n")?;
            return Ok(());
        } else {
            out.write_all(b"250 OK\r\n")?;
        }
    }
}

// ---------- A phone that keeps what it is pushed ----------

/// A configured push sender that delivers to every device and keeps what
/// it was asked to send.
#[derive(Default)]
struct Phone {
    pushed: Mutex<Vec<(Vec<String>, PushPayload)>>,
}

#[async_trait]
impl PushSender for Phone {
    fn is_configured(&self) -> bool {
        true
    }
    fn name(&self) -> &'static str {
        "test-phone"
    }
    async fn send(&self, targets: &[PushTarget], payload: &PushPayload) -> PushOutcome {
        self.pushed.lock().expect("phone lock").push((
            targets.iter().map(|t| t.token.clone()).collect(),
            payload.clone(),
        ));
        PushOutcome {
            sent: targets.len(),
            ..Default::default()
        }
    }
}

// ---------- The plumber's workspace ----------

/// Workspace A of the two-workspace fixture, with its admin seated as the
/// owner and the only staff member (the other seat is a requester-role
/// member). He has a verified address, the iOS app signed in on his phone
/// and a forwarding channel. The workspace sends from [`OURS`].
struct Shop {
    db: TestDb,
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    owner: Uuid,
    channel: Channel,
    /// The forwarding token the channel's address carries.
    token: String,
    sink: Sink,
    resolver: Arc<OutboundEmailResolver>,
    phone: Arc<Phone>,
    /// Stops the notification dispatcher when the test ends.
    _dispatcher: tokio_util::sync::DropGuard,
}

impl Shop {
    fn new() -> Self {
        common::ensure_test_keyring();
        let db = TestDb::new();
        let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
        let ws = seeded.a;
        let owner = ws.admin_uuid;
        {
            let mut c = db.conn();
            common::seat(&mut c, ws.workspace_id, owner, "owner");
            diesel::update(backend::schema::users::table.find(owner))
                .set(backend::schema::users::name.eq("Dave Plumber"))
                .execute(&mut c)
                .expect("name the owner");
            diesel::insert_into(backend::schema::user_emails::table)
                .values(&NewUserEmail {
                    user_uuid: owner,
                    email: OWNER.into(),
                    email_type: "personal".into(),
                    is_primary: true,
                    is_verified: true,
                    source: None,
                })
                .execute(&mut c)
                .expect("the owner's address");
        }
        let pool = db.runtime_pool(6);

        // The iOS app signed in on his phone registers its push token.
        {
            let mut c = pool.get().expect("conn");
            let session = active_sessions::create_session(
                &mut c,
                NewActiveSession {
                    user_uuid: owner,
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
            let actor = ActorContext::system(REF).with_workspace(ws.workspace_id);
            with_actor_bypass_context::<_, diesel::result::Error>(&mut c, &actor, |c| {
                push_devices::register(
                    c,
                    owner,
                    session,
                    ws.workspace_id,
                    "ios",
                    "daves-iphone",
                    None,
                )
            })
            .expect("register the phone");
        }

        let sink = Sink::start();
        let mail = Arc::new(EmailService::new(EmailConfig {
            smtp_host: "127.0.0.1".into(),
            smtp_port: sink.port,
            smtp_username: String::new(),
            smtp_password: String::new(),
            from_name: "Dave's Plumbing".into(),
            from_email: OURS.into(),
            enabled: true,
            security: SmtpSecurity::Plaintext,
        }));
        let resolver = Arc::new(OutboundEmailResolver::new(pool.clone(), Some(mail.clone())));

        // The forwarding channel, created as the channels handler creates
        // one: the channel row and its generated address in one transaction.
        let (channel, token) = as_owner(&pool, &ws, owner, |c| {
            let channel = channels_repo::create(
                c,
                NewChannel {
                    provider: CHANNEL_PROVIDER_EMAIL_FORWARD.into(),
                    name: "Dave's mailbox".into(),
                    enabled: true,
                    config: json!({}),
                },
            )?;
            let address = inbound_addresses::create_for_channel(c, channel.id)?;
            Ok((channel, address.token))
        });

        // The notification service as startup wires it: in-app, email and
        // push channels, and the outbox dispatcher that feeds it.
        let type_ids = Arc::new(RwLock::new(HashMap::new()));
        let notifications = Arc::new(NotificationService::new(pool.clone(), type_ids.clone()));
        notifications.register_channel(Arc::new(InAppChannel::new()));
        notifications.register_channel(Arc::new(EmailChannel::new(
            mail,
            pool.clone(),
            BASE.into(),
            type_ids,
        )));
        let phone = Arc::new(Phone::default());
        notifications.register_channel(Arc::new(PushChannel::new(pool.clone(), phone.clone())));
        let shutdown = tokio_util::sync::CancellationToken::new();
        Dispatcher::spawn(pool.clone(), notifications, None, shutdown.clone());

        Self {
            db,
            pool,
            ws,
            other: seeded.b,
            owner,
            channel,
            token,
            sink,
            resolver,
            phone,
            _dispatcher: shutdown.drop_guard(),
        }
    }

    /// Mail arriving for the channel's forwarding address, run as the
    /// inbound webhook runs it once SES has delivered and S3 handed over the
    /// bytes: the token resolves to the channel across workspaces, and the
    /// message goes through the pipeline pinned to that workspace as the
    /// system ingest actor, with the pool and resolver in context.
    async fn arrives(&self, raw: &str) -> PipelineOutcome {
        let token = self.token.clone();
        let address = background_run(&self.pool, "inbound:resolve_token", move |c| {
            inbound_addresses::find_active_by_token(c, &token)
        })
        .expect("resolve the token")
        .expect("the token is active");

        let mut msg = parse_rfc822_into_inbound_message(raw.as_bytes(), None).expect("parse");
        msg.raw_bytes = Some(raw.as_bytes().to_vec());

        let mut conn = self.pool.get().expect("conn");
        let actor = ActorContext::system("inbound:ingest").with_workspace(address.workspace_id);
        elevate_session_role(&mut conn, &actor).expect("elevate");
        let channel = channels_repo::find(&mut conn, address.channel_id).expect("channel");
        let ctx = PipelineContext {
            resolver: Some(self.resolver.clone()),
            pool: Some(self.pool.clone()),
            ..PipelineContext::bare()
        };
        let outcome = pipeline::process_event(
            &EmailForwardAdapter::new(channel.id),
            &channel,
            InboundEvent::MessageReceived(msg),
            &mut conn,
            &ctx,
        )
        .await;
        reset_session_role(&mut conn);
        outcome.expect("ingest")
    }

    fn run<T>(&self, f: impl FnOnce(&mut backend::db::DbConnection) -> QueryResult<T>) -> T {
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, f).expect("in the workspace")
    }

    fn ticket(&self, id: i32) -> Ticket {
        self.run(|c| tickets::get_ticket_by_id(c, id))
    }

    /// The owner changes `ticket`, as the app does on his behalf.
    fn owner_updates(&self, ticket: i32, update: TicketUpdate) {
        as_owner(&self.pool, &self.ws, self.owner, |c| {
            tickets::update_ticket_partial(c, ticket, update, None).map_err(Into::into)
        });
    }

    /// An automation (a system actor, not the owner) assigns `ticket` to him.
    fn system_assigns_owner(&self, ticket: i32) {
        let mut conn = self.pool.get().expect("conn");
        let actor = ActorContext::system("rules:engine").with_workspace(self.ws.workspace_id);
        with_actor_context::<_, diesel::result::Error>(&mut conn, &actor, |c| {
            tickets::update_ticket_partial(
                c,
                ticket,
                TicketUpdate {
                    assignee_uuid: Some(Some(self.owner)),
                    ..Default::default()
                },
                None,
            )
            .map_err(Into::into)
        })
        .expect("assign the owner");
    }

    fn done_state(&self) -> i32 {
        self.run(|c| workflow_states::first_in_category(c, WorkflowStateCategory::Done))
            .id
    }

    /// Everything an inbound message could create, across the database.
    fn footprint(&self) -> Footprint {
        let mut c = self.db.conn();
        Footprint {
            tickets: common::count_table(&mut c, "tickets"),
            people: common::count_table(&mut c, "users"),
            comments: common::count_table(&mut c, "comments"),
        }
    }

    fn person_at(&self, email: &str) -> Option<Uuid> {
        let ws = self.ws.workspace_id;
        self.run(|c| {
            Ok(
                backend::repository::addresses::resolve(c, ws, email)?
                    .and_then(|p| p.into_person()),
            )
        })
        .map(|u| u.uuid)
    }

    /// The notifications `user` holds about `ticket`, each with the channels
    /// its delivery rows were written for, sorted.
    fn notifications(&self, ws: &WorkspaceSeed, user: Uuid, ticket: i32) -> Vec<Held> {
        use backend::schema::notifications as n;
        use backend::schema::{notification_deliveries as nd, notification_types as nt};
        run_in_workspace(&self.pool, REF, ws.workspace_id, |c| {
            let rows: Vec<(i32, String)> = n::table
                .inner_join(nt::table)
                .filter(n::user_uuid.eq(user))
                .filter(n::entity_type.eq("ticket"))
                .filter(n::entity_id.eq(ticket))
                .select((n::id, nt::code))
                .order(n::id)
                .load(c)?;
            rows.into_iter()
                .map(|(id, code)| {
                    let mut channels: Vec<String> = nd::table
                        .filter(nd::notification_id.eq(id))
                        .select(nd::channel)
                        .load(c)?;
                    channels.sort();
                    Ok(Held { code, channels })
                })
                .collect()
        })
        .expect("notifications")
    }

    /// The title and body of each notification `user` holds about `ticket`.
    fn notification_text(&self, user: Uuid, ticket: i32) -> Vec<(String, Option<String>)> {
        use backend::schema::notifications as n;
        run_in_workspace(&self.pool, REF, self.ws.workspace_id, |c| {
            n::table
                .filter(n::user_uuid.eq(user))
                .filter(n::entity_type.eq("ticket"))
                .filter(n::entity_id.eq(ticket))
                .select((n::title, n::body))
                .order(n::id)
                .load(c)
        })
        .expect("notification text")
    }

    /// Wait for a notification of `code` for `user` about `ticket`.
    async fn wait_for_notification(&self, user: Uuid, ticket: i32, code: &str) -> Held {
        for _ in 0..150 {
            if let Some(held) = self
                .notifications(&self.ws, user, ticket)
                .into_iter()
                .find(|h| h.code == code)
            {
                return held;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!(
            "no {code} notification about ticket {ticket}; held: {:?}",
            self.notifications(&self.ws, user, ticket)
        );
    }

    /// Wait for the owner to hold any notification about `ticket`.
    async fn wait_for_any_notification(&self, ticket: i32) -> Vec<Held> {
        for _ in 0..150 {
            let held = self.notifications(&self.ws, self.owner, ticket);
            if !held.is_empty() {
                return held;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("the owner was never told about ticket {ticket}");
    }

    /// Wait for a push about `ticket` to reach the phone; the tokens it was
    /// sent to.
    async fn wait_for_push(&self, ticket: i32) -> Vec<String> {
        self.wait_for_push_payload(ticket).await.0
    }

    /// Wait for a push about `ticket` to reach the phone; the tokens it was
    /// sent to and what it said.
    async fn wait_for_push_payload(&self, ticket: i32) -> (Vec<String>, PushPayload) {
        for _ in 0..150 {
            let pushed = self.phone.pushed.lock().expect("phone lock").clone();
            if let Some(found) = pushed.into_iter().find(|(_, p)| p.ticket_id == ticket) {
                return found;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("no push about ticket {ticket} reached the phone");
    }

    /// Run the outbound mail queue until notification mail to `to` beyond
    /// the `seen` already taken has been sent, and return the newest.
    async fn mail_to(&self, to: &str, seen: usize) -> Sent {
        let breakers = Arc::new(CircuitBreakerRegistry::new());
        for _ in 0..150 {
            backend::services::email_queue::run_one_drain(
                self.pool.clone(),
                self.resolver.clone(),
                breakers.clone(),
            )
            .await
            .expect("drain the mail queue");
            let sent = self.sink.notifications_to(to);
            if sent.len() > seen {
                return sent.last().cloned().expect("a message");
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("no notification mail reached {to}");
    }

    /// The sync delta from the start of the feed, pulled as the owner's app
    /// pulls it for his workspace group, once it covers the newest action.
    async fn owners_delta(&self) -> Vec<Value> {
        use backend::schema::sync_actions;
        let newest: i64 = self.run(|c| {
            sync_actions::table
                .select(diesel::dsl::max(sync_actions::sync_id))
                .first::<Option<i64>>(c)
                .map(|n| n.unwrap_or_default())
        });
        let uri = format!(
            "/api/sync/delta?from=0&limit=5000&groups=workspace:{},user:{}",
            self.ws.workspace_id, self.owner
        );
        let wait = common::FeedWait::new(newest);
        loop {
            let body: Value =
                serde_json::from_str(&self.get_as_owner(&uri).await).expect("delta json");
            if body["last_sync_id"].as_i64().is_some_and(|id| id >= newest) {
                return body["actions"].as_array().expect("actions").clone();
            }
            wait.pause().await;
        }
    }

    async fn get_as_owner(&self, uri: &str) -> String {
        let viewer = self.owner;
        let now = chrono::Utc::now().timestamp();
        let claims = Claims {
            sub: viewer.to_string(),
            name: "Dave Plumber".to_string(),
            email: OWNER.to_string(),
            platform_role: "user".to_string(),
            scope: "full".to_string(),
            sid: None,
            workspace_uuid: None,
            exp: (now + 3600) as usize,
            iat: now as usize,
            file_path: None,
        };
        let workspace = WorkspaceContext {
            workspace_id: self.ws.workspace_id,
            workspace_uuid: self.ws.workspace_uuid,
            slug: self.ws.slug.clone(),
            name: self.ws.slug.clone(),
            organisation_id: None,
            custom_domain: None,
        };
        let corr = Uuid::now_v7();
        let actor = ActorContext::user(viewer, Some(corr)).with_workspace(self.ws.workspace_id);
        let app = http_test::init_service(
            App::new()
                .app_data(web::Data::new(self.pool.clone()))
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
            http_test::call_service(&app, http_test::TestRequest::get().uri(uri).to_request())
                .await;
        let status = resp.status();
        let body = String::from_utf8(http_test::read_body(resp).await.to_vec()).expect("utf8");
        assert_eq!(status, StatusCode::OK, "GET {uri}: {body}");
        body
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Footprint {
    tickets: i64,
    people: i64,
    comments: i64,
}

/// A notification someone holds: its type and the channels it was written
/// for.
#[derive(Debug, Clone)]
struct Held {
    code: String,
    channels: Vec<String>,
}

fn as_owner<T>(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    owner: Uuid,
    f: impl FnOnce(&mut backend::db::DbConnection) -> QueryResult<T>,
) -> T {
    let mut conn = pool.get().expect("conn");
    let actor = ActorContext::user(owner, None).with_workspace(ws.workspace_id);
    with_actor_context(&mut conn, &actor, f).expect("as the owner")
}

/// Mrs Jones writes in about a leaking tap.
fn customer_mail(id: &str) -> String {
    format!(
        "From: Mrs Jones <{CUSTOMER}>\r\nTo: Dave <{OWNER}>\r\nSubject: Leaking tap\r\n\
         Message-ID: <{id}@customer.example>\r\nDate: Mon, 1 Jan 2024 09:00:00 +0000\r\n\r\n\
         The kitchen tap has been dripping all week. Can you come Thursday?\r\n"
    )
}

/// What a mailbox's forwarding rule delivers: the message unchanged, with the
/// forwarding server's trace header on top.
fn forwarded(raw: &str) -> String {
    format!(
        "Received: from mx.plumbing.example by inbound; Mon, 1 Jan 2024 09:05:00 +0000\r\n{raw}"
    )
}

fn opened(outcome: PipelineOutcome) -> i32 {
    match outcome {
        PipelineOutcome::TicketOpened { ticket_id, .. } => ticket_id,
        other => panic!("expected a new ticket, got {other:?}"),
    }
}

const ALL_CHANNELS: [&str; 3] = ["email", "in_app", "push"];

// ---------- 1. A customer's mail becomes a ticket he can find ----------

#[actix_web::test]
async fn a_customers_mail_opens_an_unassigned_untriaged_ticket_the_owners_feed_carries() {
    let shop = Shop::new();
    let ticket = opened(shop.arrives(&customer_mail("tap-1")).await);

    let t = shop.ticket(ticket);
    let customer = shop.person_at(CUSTOMER).expect("Mrs Jones is a person");
    assert_eq!(t.requester_uuid, Some(customer), "she is the requester");
    assert_eq!(t.assignee_uuid, None, "nobody is assigned yet");
    assert_eq!(t.triage_state.as_deref(), Some("untriaged"));
    assert_eq!(t.origin_channel_id, Some(shop.channel.id));
    let default_state = shop.run(workflow_states::default_state);
    assert_eq!(t.workflow_state_id, default_state.id, "the default state");
    assert_eq!(default_state.category, WorkflowStateCategory::Backlog);

    // His app pulls the feed for his workspace group, and the new ticket is
    // in it, with what the lists filter on.
    let actions = shop.owners_delta().await;
    let created = actions
        .iter()
        .find(|a| {
            a["event_type"] == json!("ticket.created")
                && a["aggregate_id"] == json!(ticket.to_string())
        })
        .unwrap_or_else(|| panic!("ticket.created for {ticket} is not in the owner's delta"));
    let groups = created["groups"].as_array().expect("groups");
    assert!(
        groups.contains(&json!(format!("workspace:{}", shop.ws.workspace_id))),
        "the ticket reaches the workspace group: {groups:?}"
    );
    assert_eq!(created["data"]["triage_state"], json!("untriaged"));
    assert_eq!(created["data"]["assignee_uuid"], Value::Null);
}

// ---------- 2. He is told a new ticket arrived ----------

/// The harness itself: a notification type that has long existed reaches
/// the owner on all three channels, so the test below fails only for want of
/// the staff new-request notification.
#[actix_web::test]
async fn an_automation_assigning_him_reaches_his_bell_his_phone_and_his_inbox() {
    let shop = Shop::new();
    let ticket = opened(shop.arrives(&customer_mail("tap-2")).await);
    shop.system_assigns_owner(ticket);

    let held = shop
        .wait_for_notification(shop.owner, ticket, "ticket_assigned")
        .await;
    assert_eq!(held.channels, ALL_CHANNELS, "{held:?}");
    let mail = shop.mail_to(OWNER, 0).await;
    assert!(mail.sender().contains(OURS), "From: {}", mail.sender());
    assert!(mail.subject().contains("Leaking tap"), "{}", mail.subject());
    assert_eq!(shop.wait_for_push(ticket).await, ["daves-iphone"]);
}

#[actix_web::test]
async fn a_new_mail_ticket_tells_the_owner_in_app_by_push_and_by_email() {
    let shop = Shop::new();
    let ticket = opened(shop.arrives(&customer_mail("tap-3")).await);

    // Nobody assigned it and nobody else works here, so it is his to pick
    // up: the staff new-request notification, and nothing else.
    let held = shop.wait_for_any_notification(ticket).await;
    assert_eq!(held.len(), 1, "one notification: {held:?}");
    assert_eq!(held[0].code, "ticket_awaiting_triage", "{held:?}");
    assert_eq!(held[0].channels, ALL_CHANNELS, "{held:?}");
    let mail = shop.mail_to(OWNER, 0).await;
    assert!(mail.sender().contains(OURS), "From: {}", mail.sender());
    let number = shop.ticket(ticket).number;
    let subject = mail.subject();
    assert!(
        subject.contains("Leaking tap") || subject.contains(&format!("#{number}")),
        "the subject names the request: {subject}"
    );
    let (to, pushed) = shop.wait_for_push_payload(ticket).await;
    assert_eq!(to, ["daves-iphone"]);

    // It says a new request came in. No shipped client shows these tickets
    // under Triage, so none of it speaks of triage.
    let text = shop.notification_text(shop.owner, ticket);
    assert_eq!(text.len(), 1, "{text:?}");
    let (title, body) = &text[0];
    let said = [
        subject.clone(),
        mail.text(),
        title.clone(),
        body.clone().unwrap_or_default(),
        pushed.title.clone(),
        pushed.body.clone().unwrap_or_default(),
    ];
    assert!(subject.contains("New request"), "{subject}");
    assert!(title.contains("New request"), "{title}");
    assert!(
        body.as_deref().is_some_and(|b| b.contains("came in")),
        "{body:?}"
    );
    assert!(
        mail.text().contains("came in"),
        "the mail says so too: {}",
        mail.text()
    );
    for line in &said {
        assert!(
            !line.to_lowercase().contains("triage"),
            "no mention of triage: {line}"
        );
    }
    // The other workspace's staff hear nothing.
    assert!(shop
        .notifications(&shop.other, shop.other.admin_uuid, ticket)
        .is_empty());
}

// ---------- 3. Our own mail, forwarded back, creates nothing ----------

#[actix_web::test]
async fn a_notification_forwarded_back_from_his_mailbox_creates_no_ticket_and_no_person() {
    let shop = Shop::new();
    let ticket = opened(shop.arrives(&customer_mail("tap-4")).await);
    shop.system_assigns_owner(ticket);
    shop.wait_for_notification(shop.owner, ticket, "ticket_assigned")
        .await;
    let sent = shop.mail_to(OWNER, 0).await;

    // His mailbox forwards it straight back into the channel.
    let before = shop.footprint();
    let outcome = shop.arrives(&forwarded(&sent.raw)).await;
    assert!(
        matches!(outcome, PipelineOutcome::HeldOwnMail { .. }),
        "{outcome:?}: {}",
        sent.raw
    );
    assert_eq!(shop.footprint(), before, "nothing was created");
    assert_eq!(shop.person_at(OURS), None, "no person for our own address");
}

// ---------- 4. A status change's mail, forwarded back, opens no ticket ----------

/// He closes the job. The status mail goes to Mrs Jones and comes back in
/// unchanged (a redirect, or a mailbox forwarding into the channel).
async fn status_mail_comes_back(shop: &Shop) -> (i32, Footprint, PipelineOutcome) {
    let ticket = opened(shop.arrives(&customer_mail("tap-5")).await);
    shop.owner_updates(
        ticket,
        TicketUpdate {
            assignee_uuid: Some(Some(shop.owner)),
            ..Default::default()
        },
    );
    shop.owner_updates(
        ticket,
        TicketUpdate {
            workflow_state_id: Some(shop.done_state()),
            ..Default::default()
        },
    );
    shop.wait_for_notification(
        shop.ticket(ticket).requester_uuid.expect("requester"),
        ticket,
        "ticket_status_changed",
    )
    .await;
    let sent = shop.mail_to(CUSTOMER, 0).await;

    let before = shop.footprint();
    let outcome = shop.arrives(&forwarded(&sent.raw)).await;
    (ticket, before, outcome)
}

#[actix_web::test]
async fn a_status_changes_mail_forwarded_back_opens_no_new_ticket_and_sends_nothing() {
    let shop = Shop::new();
    let (ticket, before, outcome) = status_mail_comes_back(&shop).await;
    assert!(
        !matches!(outcome, PipelineOutcome::TicketOpened { .. }),
        "the status mail opened a ticket: {outcome:?}"
    );
    assert_eq!(shop.footprint().tickets, before.tickets, "no new ticket");
    assert!(
        matches!(outcome, PipelineOutcome::HeldOwnMail { .. }),
        "{outcome:?}"
    );
    assert_eq!(shop.footprint(), before, "no reply and no person");
    assert_eq!(shop.person_at(OURS), None);
    let done = shop.done_state();
    assert_eq!(shop.ticket(ticket).workflow_state_id, done, "still done");

    // Nothing more goes out: the loop is closed.
    tokio::time::sleep(Duration::from_secs(3)).await;
    let breakers = Arc::new(CircuitBreakerRegistry::new());
    backend::services::email_queue::run_one_drain(
        shop.pool.clone(),
        shop.resolver.clone(),
        breakers,
    )
    .await
    .expect("drain");
    assert_eq!(shop.sink.notifications_to(CUSTOMER).len(), 1);
    assert!(shop.sink.notifications_to(OURS).is_empty());
}
