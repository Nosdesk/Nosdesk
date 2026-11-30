//! Our own mail, sent back to us by a mailbox that forwards into a channel,
//! creates nothing. Every message here goes out through the real send path to
//! a local SMTP server that keeps its bytes, and those bytes are what comes
//! back in, so a producer that loses the origin marker fails here.
//!
//! The production loop this guards against: a workspace's channel received a
//! forwarded mailbox that our notifications were sent to. Each notification
//! came back as a new ticket for a "requester" at our own sending address, and
//! every update to that ticket mailed the address again.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::Utc;
use diesel::prelude::*;
use serde_json::json;

use backend::models::{Channel, NewChannel, NewUserEmail};
use backend::repository::{channels as channels_repo, outbound_emails, ticket_watchers, tickets};
use backend::services::channels::email_forward::EmailForwardAdapter;
use backend::services::channels::email_imap::{
    build_email_imap_adapter, parse_rfc822_into_inbound_message,
};
use backend::services::channels::own_mail::HoldReason;
use backend::services::channels::pipeline::{self, PipelineContext, PipelineOutcome};
use backend::services::channels::{
    ChannelAdapter, ExternalIdentity, InboundEvent, OutboundContent, ThreadContext,
};
use backend::services::email_queue::circuit::CircuitBreakerRegistry;
use backend::services::outbound_email::OutboundEmailResolver;
use backend::sync::session::run_in_workspace;
use backend::utils::email::{EmailBranding, EmailConfig, EmailService, SmtpSecurity};
use backend::utils::mail_origin;

use crate::common::{self, TestDb, TestPool, WorkspaceSeed};

/// The address the workspace sends from.
const OURS: &str = "support@acme.example";
/// The owner's own mailbox, which forwards everything into the channel.
const OWNER: &str = "connor@acme.example";
const CUSTOMER: &str = "ada@customer.example";

/// An SMTP server on a local port that accepts every message and keeps it.
struct Sink {
    port: u16,
    messages: Arc<Mutex<Vec<String>>>,
}

impl Sink {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the sink");
        let port = listener.local_addr().expect("sink address").port();
        let messages = Arc::new(Mutex::new(Vec::new()));
        let kept = messages.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { return };
                let kept = kept.clone();
                std::thread::spawn(move || {
                    let _ = serve(stream, &kept);
                });
            }
        });
        Self { port, messages }
    }

    fn messages(&self) -> Vec<String> {
        self.messages.lock().expect("sink lock").clone()
    }

    /// Wait for the sink to hold `n` messages and return the last one.
    async fn nth(&self, n: usize) -> String {
        for _ in 0..100 {
            let all = self.messages();
            if all.len() >= n {
                return all[n - 1].clone();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("the sink never received message {n}");
    }
}

fn serve(stream: std::net::TcpStream, kept: &Mutex<Vec<String>>) -> std::io::Result<()> {
    let mut out = stream.try_clone()?;
    let mut lines = BufReader::new(stream);
    out.write_all(b"220 sink ESMTP\r\n")?;
    let mut line = String::new();
    loop {
        line.clear();
        if lines.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let command = line.trim_end().to_ascii_uppercase();
        if command.starts_with("EHLO") || command.starts_with("HELO") {
            out.write_all(b"250 sink\r\n")?;
        } else if command == "DATA" {
            out.write_all(b"354 go ahead\r\n")?;
            let mut data = String::new();
            loop {
                line.clear();
                if lines.read_line(&mut line)? == 0 || line.trim_end() == "." {
                    break;
                }
                // Undo SMTP dot-stuffing.
                let l = line.strip_prefix('.').unwrap_or(&line);
                data.push_str(l.trim_end_matches(['\r', '\n']));
                data.push_str("\r\n");
            }
            kept.lock().expect("sink lock").push(data);
            out.write_all(b"250 queued\r\n")?;
        } else if command == "QUIT" {
            out.write_all(b"221 bye\r\n")?;
            return Ok(());
        } else {
            out.write_all(b"250 OK\r\n")?;
        }
    }
}

/// A workspace whose mail goes to the sink from [`OURS`], with an email
/// channel its owner's mailbox forwards into.
struct Desk {
    db: TestDb,
    pool: TestPool,
    ws: WorkspaceSeed,
    other: WorkspaceSeed,
    channel: Channel,
    sink: Sink,
    mail: Arc<EmailService>,
    resolver: Arc<OutboundEmailResolver>,
}

impl Desk {
    fn new() -> Self {
        common::ensure_test_keyring();
        let db = TestDb::new();
        let seeded = common::seed_two_workspaces(&mut db.pool_with_size(2).get().expect("conn"));
        let pool = db.runtime_pool(4);
        let sink = Sink::start();
        let mail = Arc::new(EmailService::new(EmailConfig {
            smtp_host: "127.0.0.1".into(),
            smtp_port: sink.port,
            smtp_username: String::new(),
            smtp_password: String::new(),
            from_name: "Acme Support".into(),
            from_email: OURS.into(),
            enabled: true,
            security: SmtpSecurity::Plaintext,
        }));
        let resolver = Arc::new(OutboundEmailResolver::new(pool.clone(), Some(mail.clone())));
        let ws = seeded.a;
        let channel = in_ws(&pool, &ws, |c| {
            channels_repo::create(
                c,
                NewChannel {
                    provider: "email_imap".into(),
                    name: "Support".into(),
                    enabled: true,
                    config: json!({
                        "host": "imap.example.com",
                        "username": OURS,
                        "reply_domain": "acme.example",
                    }),
                },
            )
        });
        Self {
            db,
            pool,
            ws,
            other: seeded.b,
            channel,
            sink,
            mail,
            resolver,
        }
    }

    /// The pipeline's context: the resolver, but no pool, so no
    /// acknowledgement goes out unless a test asks for one.
    fn context(&self) -> PipelineContext {
        PipelineContext {
            resolver: Some(self.resolver.clone()),
            storage: Some(common::test_storage()),
            ..PipelineContext::bare()
        }
    }

    fn adapter(&self) -> impl ChannelAdapter {
        build_email_imap_adapter(&self.channel, self.mail.clone(), self.pool.clone())
            .expect("adapter")
    }

    async fn receive(&self, raw: &str) -> PipelineOutcome {
        self.receive_with(raw, &self.context()).await
    }

    async fn receive_with(&self, raw: &str, ctx: &PipelineContext) -> PipelineOutcome {
        self.receive_on(&self.adapter(), &self.channel, raw, ctx)
            .await
    }

    /// Run `raw` through the pipeline on `channel`, as `adapter` would.
    async fn receive_on(
        &self,
        adapter: &dyn ChannelAdapter,
        channel: &Channel,
        raw: &str,
        ctx: &PipelineContext,
    ) -> PipelineOutcome {
        let msg =
            parse_rfc822_into_inbound_message(raw.as_bytes(), Some(Utc::now())).expect("parse");
        let mut conn = self.pool.get().expect("conn");
        let actor = backend::sync::actor::ActorContext::system("channels:inbound")
            .with_workspace(self.ws.workspace_id);
        backend::sync::session::elevate_session_role(&mut conn, &actor).expect("elevate");
        let outcome = pipeline::process_event(
            adapter,
            channel,
            InboundEvent::MessageReceived(msg),
            &mut conn,
            ctx,
        )
        .await
        .expect("ingest");
        backend::sync::session::reset_session_role(&mut conn);
        outcome
    }

    /// Process held message `id` anyway, as the workspace admin.
    async fn release(&self, id: i64) -> Result<PipelineOutcome, String> {
        let mut conn = self.pool.get().expect("conn");
        let actor = backend::sync::actor::ActorContext::user(self.ws.admin_uuid, None)
            .with_workspace(self.ws.workspace_id);
        backend::sync::session::elevate_session_role(&mut conn, &actor).expect("elevate");
        let outcome =
            pipeline::release_held(&self.channel, id, actor, &mut conn, &self.context()).await;
        backend::sync::session::reset_session_role(&mut conn);
        outcome.map_err(|e| e.to_string())
    }

    fn held_messages(&self) -> Vec<backend::services::channels::own_mail::HeldMessage> {
        let rows = in_ws(&self.pool, &self.ws, |c| {
            channels_repo::list_held(c, self.channel.id)
        });
        rows.iter()
            .filter_map(backend::services::channels::own_mail::HeldMessage::from_row)
            .collect()
    }

    /// Queue a notification as the notification fan-out does and run the
    /// queue worker once.
    async fn notify(&self, recipient: &str, subject: &str) -> String {
        let row = backend::services::transactional_email::prepare_notification(
            &self.mail,
            &branding(),
            recipient,
            subject,
            subject,
            "The status changed to Resolved.",
            "Bo Agent",
            "https://acme.example/tickets/1",
            None,
            None,
            &uuid::Uuid::new_v4().to_string(),
            &uuid::Uuid::new_v4().to_string(),
            &"en-US".parse().expect("locale"),
        );
        self.send_queued(row).await
    }

    /// Queue `row` in the workspace and run the queue worker once; the
    /// message as it reached the wire.
    async fn send_queued(&self, row: backend::models::NewOutboundEmail) -> String {
        let before = self.sink.messages().len();
        in_ws(&self.pool, &self.ws, |c| outbound_emails::enqueue(c, row));
        backend::services::email_queue::run_one_drain(
            self.pool.clone(),
            self.resolver.clone(),
            Arc::new(CircuitBreakerRegistry::new()),
        )
        .await
        .expect("drain");
        self.sink.nth(before + 1).await
    }

    /// Everything an inbound message could have created.
    fn footprint(&self) -> (i64, i64, i64, i64) {
        let mut conn = self.db.conn();
        (
            common::count_table(&mut conn, "tickets"),
            common::count_table(&mut conn, "users"),
            common::count_table(&mut conn, "comments"),
            common::count_table(&mut conn, "ticket_watchers"),
        )
    }

    fn user_by_email(&self, email: &str) -> Option<uuid::Uuid> {
        let ws = self.ws.workspace_id;
        in_ws(&self.pool, &self.ws, |c| {
            Ok(
                backend::repository::addresses::resolve(c, ws, email)?
                    .and_then(|p| p.into_person()),
            )
        })
        .map(|u| u.uuid)
    }

    /// The person's home workspace: `Some` for a contact (design §3.2).
    fn home_of(&self, user: uuid::Uuid) -> Option<i32> {
        backend::schema::users::table
            .find(user)
            .select(backend::schema::users::home_workspace_id)
            .first(&mut self.db.conn())
            .expect("person")
    }

    fn requester(&self, ticket: i32) -> Option<uuid::Uuid> {
        in_ws(&self.pool, &self.ws, |c| {
            tickets::get_ticket_by_id(c, ticket)
        })
        .requester_uuid
    }

    fn watchers(&self, ticket: i32) -> Vec<uuid::Uuid> {
        in_ws(&self.pool, &self.ws, |c| {
            ticket_watchers::watcher_uuids(c, ticket)
        })
    }

    /// A person with a verified address, seated in the workspace.
    fn person(&self, email: &str, role: &str) -> uuid::Uuid {
        let uuid = common::insert_plain_user(&mut self.db.conn(), email);
        verified_email(&self.db, uuid, email);
        common::seat(&mut self.db.conn(), self.ws.workspace_id, uuid, role);
        uuid
    }
}

fn branding() -> EmailBranding {
    EmailBranding::new("Acme".into(), None, "https://acme.example".into())
}

fn in_ws<T>(
    pool: &TestPool,
    ws: &WorkspaceSeed,
    f: impl FnOnce(&mut backend::db::DbConnection) -> QueryResult<T>,
) -> T {
    run_in_workspace(pool, "test:mail_loop", ws.workspace_id, f).expect("in the workspace")
}

fn verified_email(db: &TestDb, user: uuid::Uuid, email: &str) {
    address(db, user, email, true, true);
}

/// A row of `user`'s for `email`, primary and verified as given.
fn address(db: &TestDb, user: uuid::Uuid, email: &str, is_primary: bool, is_verified: bool) {
    diesel::insert_into(backend::schema::user_emails::table)
        .values(&NewUserEmail {
            user_uuid: user,
            email: email.into(),
            email_type: "personal".into(),
            is_primary,
            is_verified,
            source: None,
        })
        .execute(&mut db.conn())
        .expect("email");
}

// ---------- Raw message editing ----------

/// The header block as logical headers (folded lines joined back on), and the
/// body.
fn split(raw: &str) -> (Vec<String>, String) {
    let (head, body) = raw.split_once("\r\n\r\n").expect("header block");
    let mut headers: Vec<String> = Vec::new();
    for line in head.split("\r\n") {
        match headers.last_mut() {
            Some(last) if line.starts_with([' ', '\t']) => {
                last.push_str("\r\n");
                last.push_str(line);
            }
            _ => headers.push(line.to_string()),
        }
    }
    (headers, body.to_string())
}

fn join(headers: Vec<String>, body: String) -> String {
    format!("{}\r\n\r\n{body}", headers.join("\r\n"))
}

fn is_header(h: &str, name: &str) -> bool {
    h.split_once(':')
        .is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(name))
}

/// `raw` with every `name` header removed.
fn without(raw: &str, name: &str) -> String {
    let (headers, body) = split(raw);
    join(
        headers
            .into_iter()
            .filter(|h| !is_header(h, name))
            .collect(),
        body,
    )
}

/// `raw` with its `name` header replaced (or added).
fn with(raw: &str, name: &str, value: &str) -> String {
    let (headers, body) = split(without(raw, name).as_str());
    let mut headers = headers;
    headers.push(format!("{name}: {value}"));
    join(headers, body)
}

/// The origin marker's value in `raw`.
fn marker(raw: &str) -> Option<String> {
    let parsed = mailparse::parse_mail(raw.as_bytes()).expect("parse");
    parsed
        .headers
        .iter()
        .find(|h| h.get_key_ref().eq_ignore_ascii_case(mail_origin::HEADER))
        .map(|h| h.get_value())
}

/// What a mailbox's forwarding rule delivers: the message unchanged, with the
/// forwarding server's trace header on top.
fn forwarded(raw: &str) -> String {
    format!("Received: from mx.acme.example by inbound; Mon, 1 Jan 2024 09:00:00 +0000\r\n{raw}")
}

/// Assert `raw` carries a marker that verifies and names `workspace`.
fn assert_marked(raw: &str, workspace: Option<uuid::Uuid>) {
    let value = marker(raw).unwrap_or_else(|| panic!("no origin marker on:\n{raw}"));
    let origin = mail_origin::verify(&value).expect("the marker verifies");
    assert_eq!(origin.workspace, workspace);
}

fn customer_message(from: &str, id: &str, extra: &str) -> String {
    format!(
        "From: {from}\r\nTo: {OURS}\r\n{extra}Subject: Printer\r\n\
         Message-ID: <{id}@customer.example>\r\nDate: Mon, 1 Jan 2024 09:00:00 +0000\r\n\r\n\
         Hello, can you help?\r\n"
    )
}

/// `raw` without the RFC 3834 and Exchange loop headers, so only the origin
/// marker can hold it.
fn without_auto_headers(raw: &str) -> String {
    without(&without(raw, "Auto-Submitted"), "X-Auto-Response-Suppress")
}

/// The reason `outcome` held the message.
fn held(outcome: PipelineOutcome) -> HoldReason {
    match outcome {
        PipelineOutcome::HeldOwnMail { reason } => reason,
        other => panic!("expected the message to be held, got {other:?}"),
    }
}

/// A DMARC verdict for `From`, as the receiving server stamps it.
fn dmarc(result: &str) -> String {
    format!("Authentication-Results: mx.acme.example; dmarc={result} header.from=acme.example\r\n")
}

fn opened(outcome: PipelineOutcome) -> i32 {
    match outcome {
        PipelineOutcome::TicketOpened { ticket_id, .. } => ticket_id,
        other => panic!("expected a new ticket, got {other:?}"),
    }
}

// ---------- The loop ----------

#[actix_web::test]
async fn a_notification_forwarded_back_from_the_owners_mailbox_creates_nothing() {
    let desk = Desk::new();
    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    assert_marked(&sent, Some(desk.ws.workspace_uuid));

    let before = desk.footprint();
    held(desk.receive(&forwarded(&sent)).await);
    assert_eq!(desk.footprint(), before, "nothing was created");
    assert_eq!(desk.user_by_email(OURS), None, "no person for our address");
}

#[actix_web::test]
async fn the_marker_alone_holds_our_mail_whatever_its_from_says() {
    // A forwarder that rewrites From still passes the marker through: the
    // origin check holds it without the sending-address check's help.
    let desk = Desk::new();
    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    let rewritten = with(
        &forwarded(&sent),
        "From",
        "Someone <someone@elsewhere.example>",
    );

    let before = desk.footprint();
    held(desk.receive(&rewritten).await);
    assert_eq!(desk.footprint(), before);
}

#[actix_web::test]
async fn a_status_notification_to_a_requester_at_our_own_address_creates_nothing() {
    // The production state: a person at our sending address is already the
    // requester of a ticket, so its status changes mail that address, which
    // forwards back into the channel.
    let desk = Desk::new();
    desk.person(OURS, "member");
    let sent = desk.notify(OURS, "Ticket #2 was resolved").await;
    assert_marked(&sent, Some(desk.ws.workspace_uuid));

    let before = desk.footprint();
    held(desk.receive(&forwarded(&sent)).await);
    assert_eq!(desk.footprint(), before);
}

#[actix_web::test]
async fn a_reply_the_customers_server_redirects_back_unchanged_creates_nothing() {
    let desk = Desk::new();
    let ticket = opened(
        desk.receive(&customer_message(&format!("Ada <{CUSTOMER}>"), "first", ""))
            .await,
    );

    // An agent's reply through the channel, sent directly by the adapter.
    desk.adapter()
        .send_reply(
            &ThreadContext {
                ticket_id: ticket,
                ticket_number: 1,
                channel_id: desk.channel.id,
                external_thread_id: Some("<first@customer.example>".into()),
                recipient: ExternalIdentity {
                    provider: "email_imap".into(),
                    external_id: CUSTOMER.into(),
                    display_name: "Ada".into(),
                    known_email: Some(CUSTOMER.into()),
                },
                subject: Some("Re: Printer".into()),
                references: vec!["<first@customer.example>".into()],
            },
            &OutboundContent {
                body_markdown: "Try turning it off and on.".into(),
                body_html: None,
                attachments: vec![],
                external_id_hint: None,
            },
        )
        .await
        .expect("reply sent");
    let sent = desk.sink.nth(1).await;
    assert_marked(&sent, Some(desk.ws.workspace_uuid));

    let before = desk.footprint();
    held(desk.receive(&forwarded(&sent)).await);
    assert_eq!(desk.footprint(), before, "no comment on the ticket either");
}

// ---------- Markers that are not ours ----------

#[actix_web::test]
async fn a_tampered_or_foreign_marker_is_processed_normally() {
    let desk = Desk::new();
    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    let value = marker(&sent).expect("marker");

    // The signature altered in transit: its first character changed.
    let at = value.find("sig=").expect("signed") + 4;
    let first = &value[at..at + 1];
    let tampered = format!(
        "{}{}{}",
        &value[..at],
        if first == "A" { "B" } else { "A" },
        &value[at + 1..]
    );
    assert!(mail_origin::verify(&tampered).is_none());
    // Another deployment's key.
    let other_key = mail_origin::key_from_secret(b"another deployment");
    let foreign = mail_origin::stamp_with(&other_key, Some(desk.ws.workspace_uuid), 1);

    for (i, value) in [tampered, foreign].into_iter().enumerate() {
        let raw = with(
            &customer_message(&format!("Ada <{CUSTOMER}>"), &format!("t{i}"), ""),
            mail_origin::HEADER,
            &value,
        );
        opened(desk.receive(&raw).await);
    }
}

#[actix_web::test]
async fn another_workspaces_marker_is_its_mail_to_our_customer_and_is_processed() {
    // Two workspaces on one deployment writing to each other is ordinary
    // correspondence: only a marker naming this workspace (or none) holds.
    let desk = Desk::new();
    let key = mail_origin::key().expect("JWT_SECRET is set for tests");
    let theirs = mail_origin::stamp_with(&key, Some(desk.other.workspace_uuid), 1);
    let raw = with(
        &customer_message("Them <help@other.example>", "tenant", ""),
        mail_origin::HEADER,
        &theirs,
    );
    opened(desk.receive(&raw).await);

    // The instance's own mail names no workspace, and every workspace holds it.
    let instance = mail_origin::stamp_with(&key, None, 1);
    let raw = with(
        &customer_message("Them <help@other.example>", "instance", ""),
        mail_origin::HEADER,
        &instance,
    );
    held(desk.receive(&raw).await);
}

#[actix_web::test]
async fn another_workspaces_marker_on_mail_from_our_address_is_held_by_its_from() {
    // Another workspace's marker says only that this isn't our loop. Mail
    // From our own address that carries one is checked as if it had none.
    let desk = Desk::new();
    let key = mail_origin::key().expect("JWT_SECRET is set for tests");
    let theirs = mail_origin::stamp_with(&key, Some(desk.other.workspace_uuid), 1);
    let before = desk.footprint();

    let forged = with(
        &customer_message(
            &format!("Support <{OURS}>"),
            "theirs-forged",
            &format!("{}X-Original-From: Ada <{CUSTOMER}>\r\n", dmarc("fail")),
        ),
        mail_origin::HEADER,
        &theirs,
    );
    assert_eq!(
        held(desk.receive(&forged).await),
        HoldReason::OwnAddressDmarcFail
    );

    let plain = with(
        &customer_message(&format!("Support <{OURS}>"), "theirs-plain", ""),
        mail_origin::HEADER,
        &theirs,
    );
    assert_eq!(held(desk.receive(&plain).await), HoldReason::OwnAddress);

    assert_eq!(desk.footprint(), before, "nothing was created");
    assert_eq!(desk.user_by_email(OURS), None);
}

// ---------- Our sending address ----------

#[actix_web::test]
async fn mail_from_our_sending_address_without_a_marker_is_held() {
    let desk = Desk::new();
    // Our own notification with the marker stripped by some relay.
    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    let stripped = without(&forwarded(&sent), mail_origin::HEADER);
    assert_eq!(marker(&stripped), None);

    let before = desk.footprint();
    held(desk.receive(&stripped).await);
    // In any case, as the address is written.
    let shouted = customer_message("Acme <SUPPORT@Acme.Example>", "shout", "");
    held(desk.receive(&shouted).await);
    assert_eq!(desk.footprint(), before);
}

#[actix_web::test]
async fn a_forwarder_that_rewrote_from_to_our_address_is_attributed_to_the_original_sender() {
    let desk = Desk::new();
    let raw = customer_message(
        &format!("'Ada Lovelace' via Support <{OURS}>"),
        "group",
        &format!("X-Original-From: Ada Lovelace <{CUSTOMER}>\r\nReply-To: {CUSTOMER}\r\n"),
    );
    let ticket = opened(desk.receive(&raw).await);
    let ada = desk.user_by_email(CUSTOMER).expect("Ada is the requester");
    assert_eq!(desk.requester(ticket), Some(ada));
    assert_eq!(desk.user_by_email(OURS), None);

    // The same rewrite naming our own address is still our mail.
    let ours = customer_message(
        &format!("Support <{OURS}>"),
        "group-ours",
        &format!("X-Original-From: {OURS}\r\n"),
    );
    held(desk.receive(&ours).await);
}

#[actix_web::test]
async fn a_rewritten_from_never_claims_a_staff_identity_even_with_a_dmarc_pass() {
    // The pass is for our own rewritten From; the forwarder's headers are
    // anyone's word, so they may not make the mail a staff member's.
    let desk = Desk::new();
    verified_email(&desk.db, desk.ws.admin_uuid, "admin@acme.example");
    let vera = common::insert_plain_user(&mut desk.db.conn(), "Vera");
    verified_email(&desk.db, vera, "vera@customer.example");
    let before = desk.footprint();

    // A Google Groups style rewrite whose Reply-To names the admin.
    let via = customer_message(
        &format!("'Admin' via Support <{OURS}>"),
        "via-admin",
        &format!("{}Reply-To: admin@acme.example\r\n", dmarc("pass")),
    );
    assert_eq!(held(desk.receive(&via).await), HoldReason::ClaimsAccount);

    // A forged X-Original-From naming the admin.
    let forged = customer_message(
        &format!("Support <{OURS}>"),
        "forged-admin",
        &format!(
            "{}X-Original-From: Admin <admin@acme.example>\r\n",
            dmarc("pass")
        ),
    );
    assert_eq!(held(desk.receive(&forged).await), HoldReason::ClaimsAccount);

    assert_eq!(desk.footprint(), before);

    // A verified account that is nobody in this workspace claims nothing
    // here: the workspace resolves the sender from its own records alone
    // (design P2, §4 flow 6; the guard reads the workspace's people, §3.9,
    // D8), so the rewrite is attributed to its own new contact for the
    // address, never to the account.
    let named = customer_message(
        &format!("Support <{OURS}>"),
        "forged-vera",
        &format!(
            "{}X-Original-From: vera@customer.example\r\n",
            dmarc("pass")
        ),
    );
    let ticket = opened(desk.receive(&named).await);
    let requester = desk.requester(ticket).expect("requester");
    assert_ne!(requester, vera);
    assert_eq!(desk.home_of(requester), Some(desk.ws.workspace_id));
}

#[actix_web::test]
async fn a_rewrite_naming_a_privileged_accounts_unverified_primary_is_held_as_the_resolver_would_match_it(
) {
    // An agent of the other workspace, whose primary address isn't verified.
    // This workspace resolves the address from its own records alone (design
    // P2, §4 flow 6; the guard reads this workspace's people, §3.9, D8): the
    // agent is nobody here, so the rewrite is this workspace's own new
    // contact's and claims no account.
    let desk = Desk::new();
    let agent = common::insert_plain_user(&mut desk.db.conn(), "Elsewhere Agent");
    address(&desk.db, agent, "agent@elsewhere.example", true, false);
    common::seat(&mut desk.db.conn(), desk.other.workspace_id, agent, "agent");
    let raw = customer_message(
        &format!("Support <{OURS}>"),
        "forged-elsewhere-agent",
        &format!(
            "{}X-Original-From: agent@elsewhere.example\r\n",
            dmarc("pass")
        ),
    );
    let ticket = opened(desk.receive(&raw).await);
    let requester = desk.requester(ticket).expect("requester");
    assert_ne!(requester, agent);
    assert_eq!(desk.home_of(requester), Some(desk.ws.workspace_id));
}

#[actix_web::test]
async fn a_staff_members_unverified_secondary_speaks_for_nobody() {
    // Anyone can add an unverified secondary to their own account: on a
    // staff member it neither shields a rewritten sender as staff nor makes
    // our sending address their mailbox.
    let desk = Desk::new();
    address(
        &desk.db,
        desk.ws.admin_uuid,
        "alias@customer.example",
        false,
        false,
    );
    address(&desk.db, desk.ws.admin_uuid, OURS, false, false);

    // The exact text of the admin's row: the workspace resolves the sender
    // from its own records, so another account's unverified row for the same
    // text neither stands for the sender nor blocks a contact for them.
    let rewrite = customer_message(
        &format!("'Alias' via Support <{OURS}>"),
        "alias-rewrite",
        "X-Original-From: alias@customer.example\r\n",
    );
    let ticket = opened(desk.receive(&rewrite).await);
    assert_ne!(
        desk.requester(ticket),
        Some(desk.ws.admin_uuid),
        "the admin isn't the requester by an address they never proved"
    );

    // Mail From our address, unmarked, is ours: the admin's unverified row
    // for it doesn't make it a person's mailbox.
    let unmarked = customer_message(&format!("Support <{OURS}>"), "ours-unmarked", "");
    assert_eq!(held(desk.receive(&unmarked).await), HoldReason::OwnAddress);
}

#[actix_web::test]
async fn a_sender_whose_exact_address_is_another_accounts_unverified_row_opens_a_request() {
    // Before contacts, the requester resolver passed over an account's
    // unverified secondary and then failed to store a guest for the same
    // exact text (the exact UNIQUE(email)), losing the message. Inbound mail
    // now resolves in the workspace alone: the stranger's row elsewhere is
    // nobody here, and the sender becomes a contact.
    let desk = Desk::new();
    let stranger = common::insert_plain_user(&mut desk.db.conn(), "Stranger");
    address(&desk.db, stranger, "own@stranger.example", true, false);
    address(&desk.db, stranger, "dup@customer.example", false, false);
    let raw = customer_message("Dee <dup@customer.example>", "exact-dup", "");
    let ticket = opened(desk.receive(&raw).await);
    let requester = desk.requester(ticket).expect("a requester");
    assert_ne!(
        requester, stranger,
        "the other account's unverified row speaks for nobody"
    );
}

#[actix_web::test]
async fn mail_from_our_address_failing_dmarc_is_held_whatever_it_names() {
    let desk = Desk::new();
    let raw = customer_message(
        &format!("Support <{OURS}>"),
        "dmarc-fail",
        &format!("{}X-Original-From: Ada <{CUSTOMER}>\r\n", dmarc("fail")),
    );
    let before = desk.footprint();
    assert_eq!(
        held(desk.receive(&raw).await),
        HoldReason::OwnAddressDmarcFail
    );
    assert_eq!(desk.footprint(), before);
}

#[actix_web::test]
async fn an_attributed_sender_is_a_plain_requester_even_with_forward_markers() {
    // The attributed sender is unauthenticated: a body that looks like a
    // forward never redirects attribution through it.
    let desk = Desk::new();
    let raw = format!(
        "From: 'Ada' via Support <{OURS}>\r\nReply-To: {CUSTOMER}\r\n{}To: {OURS}\r\n\
         Subject: Fwd: help\r\nMessage-ID: <attr-fwd@customer.example>\r\n\
         Date: Mon, 1 Jan 2024 09:00:00 +0000\r\n\r\n\
         ---------- Forwarded message ---------\r\nFrom: Bo <bo@elsewhere.example>\r\n\r\nhi\r\n",
        dmarc("pass")
    );
    let ticket = opened(desk.receive(&raw).await);
    let ada = desk.user_by_email(CUSTOMER).expect("Ada is a guest");
    assert_eq!(desk.requester(ticket), Some(ada));
    assert_eq!(desk.user_by_email("bo@elsewhere.example"), None);
}

#[actix_web::test]
async fn a_staff_members_own_mailbox_as_the_sending_address_is_held_only_by_the_marker() {
    // Self-hosted with the SMTP From set to the admin's own mailbox: the
    // admin's own mail is theirs, but our notifications still come back held.
    let desk = Desk::new();
    verified_email(&desk.db, desk.ws.admin_uuid, OURS);
    let raw = customer_message(&format!("Admin <{OURS}>"), "admin-own", "");
    let ticket = opened(desk.receive(&raw).await);
    assert_eq!(desk.requester(ticket), Some(desk.ws.admin_uuid));

    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    assert_eq!(
        held(desk.receive(&forwarded(&sent)).await),
        HoldReason::OriginMarker
    );
}

#[actix_web::test]
async fn the_forwarding_and_managed_channels_hold_our_mail_too() {
    let desk = Desk::new();
    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    let forward = in_ws(&desk.pool, &desk.ws, |c| {
        channels_repo::create(
            c,
            NewChannel {
                provider: "email_forward".into(),
                name: "Forwarding".into(),
                enabled: true,
                config: json!({}),
            },
        )
    });
    let managed = {
        let mut conn = desk.pool.get().expect("conn");
        let actor = backend::sync::actor::ActorContext::system("inbound:ingest")
            .with_workspace(desk.ws.workspace_id);
        backend::sync::session::elevate_session_role(&mut conn, &actor).expect("elevate");
        let ch = channels_repo::ensure_managed_channel(&mut conn, desk.ws.workspace_id)
            .expect("managed channel");
        backend::sync::session::reset_session_role(&mut conn);
        ch
    };
    let before = desk.footprint();
    for (adapter, channel) in [
        (EmailForwardAdapter::new(forward.id), &forward),
        (EmailForwardAdapter::managed(managed.id), &managed),
    ] {
        let ctx = desk.context();
        assert_eq!(
            held(
                desk.receive_on(&adapter, channel, &forwarded(&sent), &ctx)
                    .await
            ),
            HoldReason::OriginMarker
        );
        let ours = customer_message(
            &format!("Support <{OURS}>"),
            &format!("ours-{}", channel.id),
            "",
        );
        assert_eq!(
            held(desk.receive_on(&adapter, channel, &ours, &ctx).await),
            HoldReason::OwnAddress
        );
    }
    assert_eq!(desk.footprint(), before);
}

#[actix_web::test]
async fn platform_mail_in_the_queue_names_its_workspace() {
    let desk = Desk::new();
    let row = backend::services::transactional_email::prepare_password_reset(
        &desk.mail,
        &branding(),
        OWNER,
        "Connor",
        "reset-token",
        &"en-US".parse().expect("locale"),
    );
    assert_eq!(
        row.sender_identity,
        backend::models::outbound_email_sender_identity::PLATFORM
    );
    let sent = desk.send_queued(row).await;
    assert_marked(&sent, Some(desk.ws.workspace_uuid));
    // It says Auto-Submitted, which holds it already; without that header
    // the marker alone does.
    let rewritten = with(
        &without_auto_headers(&forwarded(&sent)),
        "From",
        "Someone <someone@elsewhere.example>",
    );
    assert_eq!(
        held(desk.receive(&rewritten).await),
        HoldReason::OriginMarker
    );
}

#[actix_web::test]
async fn a_customer_reply_that_quotes_or_attaches_our_mail_is_processed() {
    let desk = Desk::new();
    let sent = desk.notify(OWNER, "Ticket #1 was resolved").await;
    let quoted: String = sent.lines().map(|l| format!("> {l}\r\n")).collect();
    let raw = format!(
        "From: Ada <{CUSTOMER}>\r\nTo: {OURS}\r\nSubject: Re: Ticket #1 was resolved\r\n\
         Message-ID: <quote@customer.example>\r\nDate: Mon, 1 Jan 2024 09:00:00 +0000\r\n\
         MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n\
         --b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nIt is not fixed.\r\n\r\n{quoted}\r\n\
         --b\r\nContent-Type: message/rfc822\r\nContent-Disposition: attachment; filename=\"ours.eml\"\r\n\r\n\
         {sent}\r\n--b--\r\n"
    );
    opened(desk.receive(&raw).await);
}

#[actix_web::test]
async fn several_markers_hold_if_any_is_ours() {
    let desk = Desk::new();
    let key = mail_origin::key().expect("JWT_SECRET is set for tests");
    let ours = mail_origin::stamp_with(&key, Some(desk.ws.workspace_uuid), 1);
    let theirs = mail_origin::stamp_with(&key, Some(desk.other.workspace_uuid), 1);
    let forged = mail_origin::stamp_with(
        &mail_origin::key_from_secret(b"another deployment"),
        Some(desk.ws.workspace_uuid),
        1,
    );
    let header = |v: &str| format!("{}: {v}\r\n", mail_origin::HEADER);
    let from = "Them <help@other.example>";
    for (i, headers) in [
        format!("{}{}", header(&forged), header(&ours)),
        format!("{}{}", header(&ours), header(&ours)),
        format!("{}{}", header(&theirs), header(&ours)),
    ]
    .iter()
    .enumerate()
    {
        let raw = customer_message(from, &format!("many-{i}"), headers);
        assert_eq!(held(desk.receive(&raw).await), HoldReason::OriginMarker);
    }
    // Another workspace's marker and a forged one: theirs, and processed.
    let raw = customer_message(
        from,
        "many-theirs",
        &format!("{}{}", header(&theirs), header(&forged)),
    );
    opened(desk.receive(&raw).await);
}

#[actix_web::test]
async fn the_admin_test_letter_names_its_workspace_and_comes_back_held() {
    let desk = Desk::new();
    desk.mail
        .send_test(
            OWNER,
            &branding(),
            &"en-US".parse().expect("locale"),
            Some(desk.ws.workspace_uuid),
        )
        .await
        .expect("test letter sent");
    let sent = desk.sink.nth(1).await;
    assert_marked(&sent, Some(desk.ws.workspace_uuid));
    let rewritten = with(
        &forwarded(&sent),
        "From",
        "Someone <someone@elsewhere.example>",
    );
    assert_eq!(
        held(desk.receive(&rewritten).await),
        HoldReason::OriginMarker
    );
}

#[actix_web::test]
async fn a_held_message_is_listed_and_can_be_processed_anyway() {
    let desk = Desk::new();
    // A customer's mail a group rewrote to our address, carrying our marker
    // (it quoted one of our notifications, headers and all).
    let key = mail_origin::key().expect("JWT_SECRET is set for tests");
    let ours = mail_origin::stamp_with(&key, Some(desk.ws.workspace_uuid), 1);
    let raw = with(
        &customer_message(
            &format!("'Ada Lovelace' via Support <{OURS}>"),
            "real-mail",
            &format!("X-Original-From: Ada Lovelace <{CUSTOMER}>\r\nReply-To: {CUSTOMER}\r\n"),
        ),
        mail_origin::HEADER,
        &ours,
    );
    assert_eq!(held(desk.receive(&raw).await), HoldReason::OriginMarker);

    let listed = desk.held_messages();
    assert_eq!(listed.len(), 1);
    let message = &listed[0];
    assert_eq!(message.reason, "origin_marker");
    assert_eq!(message.from.as_deref(), Some(OURS));
    assert_eq!(message.subject.as_deref(), Some("Printer"));

    // Its redelivery is a duplicate of the held record.
    assert_eq!(desk.receive(&raw).await, PipelineOutcome::SkippedDuplicate);

    // Processing it anyway opens the ticket, as the admin. Only the marker
    // hold is skipped: the rewrite is still attributed to Ada.
    let ticket = opened(desk.release(message.id).await.expect("processed"));
    let ada = desk.user_by_email(CUSTOMER).expect("Ada is the requester");
    assert_eq!(desk.requester(ticket), Some(ada));
    assert_eq!(desk.user_by_email(OURS), None, "never our own address");
    assert!(desk.held_messages().is_empty(), "no longer held");
    let row = in_ws(&desk.pool, &desk.ws, |c| {
        channels_repo::find_message(c, desk.channel.id, message.id)
    })
    .expect("the record stays");
    assert_eq!(row.ticket_id, Some(ticket));
    let released = &row.raw_metadata.as_ref().expect("metadata")["released"];
    assert_eq!(
        released["by"].as_str(),
        Some(desk.ws.admin_uuid.to_string().as_str())
    );
    // The audit trail names the admin as the ticket's creator.
    {
        use backend::schema::sync_actions as s;
        let by_admin: i64 = s::table
            .filter(s::actor_uuid.eq(desk.ws.admin_uuid))
            .filter(s::event_type.like("ticket%"))
            .count()
            .get_result(&mut desk.db.conn())
            .expect("sync actions");
        assert!(by_admin > 0, "the ticket is written as the admin");
    }

    // Twice is refused.
    assert!(desk.release(message.id).await.is_err());
}

#[actix_web::test]
async fn processing_anyway_never_makes_our_own_address_a_requester() {
    // Each of these is held by its From, and nothing in it names a sender who
    // can be the requester: processing it anyway is refused, creates nothing
    // and leaves it held.
    let desk = Desk::new();
    verified_email(&desk.db, desk.ws.admin_uuid, "admin@acme.example");
    let cases = [
        (
            customer_message(&format!("Acme Support <{OURS}>"), "own-plain", ""),
            HoldReason::OwnAddress,
            "names no other sender",
        ),
        (
            customer_message(
                &format!("Support <{OURS}>"),
                "own-forged",
                &format!("{}X-Original-From: Ada <{CUSTOMER}>\r\n", dmarc("fail")),
            ),
            HoldReason::OwnAddressDmarcFail,
            "failed DMARC",
        ),
        (
            customer_message(
                &format!("Support <{OURS}>"),
                "own-claims",
                &format!(
                    "{}X-Original-From: Admin <admin@acme.example>\r\n",
                    dmarc("pass")
                ),
            ),
            HoldReason::ClaimsAccount,
            "staff member or a verified account",
        ),
    ];
    let before = desk.footprint();
    for (raw, reason, _) in &cases {
        assert_eq!(held(desk.receive(raw).await), *reason);
    }
    let listed = desk.held_messages();
    assert_eq!(listed.len(), cases.len());
    for (_, reason, says) in &cases {
        let message = listed
            .iter()
            .find(|m| m.reason == reason.code())
            .expect("listed");
        let refused = desk
            .release(message.id)
            .await
            .expect_err("processing it anyway is refused");
        assert!(refused.contains(says), "{reason:?}: {refused}");
    }
    assert_eq!(desk.footprint(), before, "nothing was created");
    assert_eq!(desk.user_by_email(OURS), None);
    assert_eq!(desk.user_by_email(CUSTOMER), None);
    assert_eq!(desk.held_messages().len(), cases.len(), "all still held");
}

#[actix_web::test]
async fn our_sending_address_in_cc_never_becomes_a_participant() {
    let desk = Desk::new();
    // The person production created for our address, and a real colleague.
    let ours = desk.person(OURS, "member");
    let colleague = desk.person("bo@customer.example", "member");
    let raw = customer_message(
        &format!("Ada <{CUSTOMER}>"),
        "cc",
        &format!("Cc: Support <{OURS}>, Bo <bo@customer.example>\r\n"),
    );
    let ticket = opened(desk.receive(&raw).await);
    let watchers = desk.watchers(ticket);
    assert!(watchers.contains(&colleague), "the colleague joins");
    assert!(!watchers.contains(&ours), "our own address never does");
}

#[actix_web::test]
async fn a_staff_forward_of_our_own_notification_never_makes_our_address_a_requester() {
    let desk = Desk::new();
    verified_email(&desk.db, desk.ws.admin_uuid, "admin@acme.example");
    let raw = format!(
        "From: Admin <admin@acme.example>\r\nTo: {OURS}\r\nSubject: Fwd: Ticket #1 was resolved\r\n\
         Message-ID: <fwd@acme.example>\r\nDate: Mon, 1 Jan 2024 09:00:00 +0000\r\n\r\n\
         Can someone look at this?\r\n\r\n\
         ---------- Forwarded message ---------\r\n\
         From: Acme Support <{OURS}>\r\n\
         Subject: Ticket #1 was resolved\r\n\r\n\
         The status changed.\r\n"
    );
    let ticket = opened(desk.receive(&raw).await);
    assert_eq!(desk.requester(ticket), Some(desk.ws.admin_uuid));
    assert_eq!(desk.user_by_email(OURS), None);
}

// ---------- Every producer ----------

#[actix_web::test]
async fn every_kind_of_mail_we_send_carries_the_marker_and_comes_back_as_nothing() {
    let desk = Desk::new();

    // A ticket opened with the pool in context, so its acknowledgement (a
    // direct send) goes out.
    let ctx = PipelineContext {
        pool: Some(desk.pool.clone()),
        ..desk.context()
    };
    opened(
        desk.receive_with(
            &customer_message(&format!("Ada <{CUSTOMER}>"), "ack", ""),
            &ctx,
        )
        .await,
    );
    let ack = desk.sink.nth(1).await;
    assert!(
        ack.contains("Auto-Submitted"),
        "this is the acknowledgement"
    );
    assert_marked(&ack, Some(desk.ws.workspace_uuid));

    // Queued notification mail.
    let notification = desk.notify(OWNER, "Ticket #1 was resolved").await;
    assert_marked(&notification, Some(desk.ws.workspace_uuid));

    // A direct send from the instance identity names no workspace.
    desk.mail
        .send_text_email(OWNER, "Your sign-in link", "Here it is.")
        .await
        .expect("sent");
    let instance = desk.sink.nth(3).await;
    assert_marked(&instance, None);

    // Stripped of every other loop signal, each still comes back as nothing.
    let before = desk.footprint();
    for raw in [&ack, &notification, &instance] {
        let raw = with(
            &without_auto_headers(&forwarded(raw)),
            "From",
            "Someone <someone@elsewhere.example>",
        );
        match desk.receive(&raw).await {
            PipelineOutcome::HeldOwnMail { reason } => {
                assert_eq!(reason, HoldReason::OriginMarker)
            }
            // The acknowledgement's Message-ID is on record as one this
            // channel sent, once its send is recorded: a duplicate.
            PipelineOutcome::SkippedDuplicate => {}
            other => panic!("expected our own mail to create nothing, got {other:?}"),
        }
    }
    assert_eq!(desk.footprint(), before);
}
