//! A mention keeps the person's key; every path that carries it out of the
//! app names the person as they are now, and someone erased or purged, or
//! who isn't one of the workspace's people, as "Erased person". No customer
//! reads a bare "@" or a "?" chip.
//!
//! Each mention below was written with a name that has since changed
//! ("Stale Name"), and one names a person with no row left. The paths:
//! rule mail (a notify step, an automated reply and its redacted copy), the
//! relay's reply mail, the quoted previous message, and the portal thread.
#![allow(clippy::expect_used)]

use std::time::Duration;

use actix_web::dev::Service;
use actix_web::test as http_test;
use actix_web::{web, App, HttpMessage};
use diesel::prelude::*;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use uuid::Uuid;

use backend::extractors::WorkspaceContext;
use backend::handlers::portal::PortalContext;
use backend::middleware::RequestContext;
use backend::models::{NewComment, OutboundEmail, RuleTriggerKind as Trigger};
use backend::repository::comments::{create_comment_with_annotation, CommentCreationAnnotation};
use backend::schema::{outbound_emails, user_emails, users};
use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

use crate::common::{self, WorkspaceSeed};
use crate::rules_event_triggers::{Harness, Spec};

const ERASED: &str = "Erased person";

static SPAN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r#"(?s)<span\b[^>]*\bdata-mention="true"[^>]*>(.*?)</span>"#).expect("regex")
});
static TAG: Lazy<Regex> = Lazy::new(|| Regex::new(r"<[^>]+>").expect("regex"));
/// An `@` with no name after it.
static BARE_AT: Lazy<Regex> = Lazy::new(|| Regex::new(r"@(\s|$|[^\p{L}\p{N}])").expect("regex"));

/// Every mention in `html` reads `@Name`, none `@` alone or `?`, and the
/// stale name is nowhere. Mail to someone outside the team keeps no data
/// attributes, so its text is read as well.
fn assert_named_html(html: &str, expect: &[&str]) {
    let text = TAG
        .replace_all(html, " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">");
    assert_named_text(&text, expect);
    let spans: Vec<String> = SPAN
        .captures_iter(html)
        .map(|c| TAG.replace_all(&c[1], "").trim().to_string())
        .collect();
    for shown in &spans {
        assert!(
            shown.len() > 1 && shown.starts_with('@') && !shown.contains('?'),
            "a mention reads {shown:?} in: {html}"
        );
    }
    for name in expect {
        assert!(html.contains(&format!("@{name}")), "@{name} in: {html}");
    }
    assert!(!html.contains("Stale Name"), "the stale name in: {html}");
}

fn assert_named_text(text: &str, expect: &[&str]) {
    assert!(!BARE_AT.is_match(text), "a bare @ in: {text}");
    for name in expect {
        assert!(text.contains(&format!("@{name}")), "@{name} in: {text}");
    }
    assert!(!text.contains("Stale Name"), "the stale name in: {text}");
}

fn span(person: Uuid, stored: &str) -> String {
    format!(
        r#"<span data-mention="true" data-uuid="{person}" data-name="{stored}" class="mention-chip">@{stored}</span>"#
    )
}

fn email(h: &Harness, user: Uuid, address: &str) {
    diesel::insert_into(user_emails::table)
        .values((
            user_emails::user_uuid.eq(user),
            user_emails::email.eq(address),
            user_emails::email_type.eq("personal"),
            user_emails::is_primary.eq(true),
            user_emails::is_verified.eq(true),
        ))
        .execute(&mut h.db.conn())
        .expect("insert email");
}

fn member(h: &Harness, ws: &WorkspaceSeed, name: &str, role: &str) -> Uuid {
    use backend::repository::workspaces::{add_membership, SeatWriteAuthority};
    let user = common::insert_plain_user(&mut h.db.conn(), name);
    h.as_admin(ws, |c| {
        add_membership(
            c,
            ws.workspace_id,
            user,
            role,
            SeatWriteAuthority::ControlPlane,
        )
    });
    user
}

async fn mail_settled(
    h: &Harness,
    ws: &WorkspaceSeed,
    ticket: i32,
    count: usize,
) -> Vec<OutboundEmail> {
    let mut sent = Vec::new();
    for _ in 0..50 {
        sent = h.as_admin(ws, |c| {
            outbound_emails::table
                .filter(outbound_emails::ticket_id.eq(ticket))
                .order(outbound_emails::id)
                .load(c)
        });
        if sent.len() >= count {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    sent
}

/// Rule mail: a notify step and an automated reply whose templates mention
/// an agent by a name they no longer have and someone purged. On an
/// ordinary ticket the reply goes out as composed; on one a stranger may
/// have filed, its redacted copy. Every copy names both as they are now.
#[actix_rt::test]
async fn rule_mail_and_its_redacted_copy_name_mentions_as_they_are_now() {
    let h = Harness::new();
    let a = &h.seeded.a;
    email(&h, a.member_uuid, "requester@example.com");
    let agent = member(&h, a, "Sam Agent", "agent");
    let gone = Uuid::new_v4();
    let mentions = format!("@[Stale Name]({agent}) and @[Stale Name]({gone})");
    let steps = json!([
        { "kind": "notify", "config": {
            "recipient": "requester",
            "subject": "About {{ticket_title}}",
            "body": format!("Ask {mentions} about it."),
        } },
        { "kind": "reply", "config": {
            "visibility": "public",
            "body": format!("Ask {mentions} about it."),
            "send_as_uuid": agent,
        } },
    ]);
    h.rule(a, Spec::live(Trigger::TicketCreated, steps));

    let ordinary = h.ticket(a, "Printer offline");
    let stranger = h
        .as_admin(a, |c| {
            let open = backend::repository::workflow_states::default_state(c)?;
            backend::repository::tickets::create_ticket(
                c,
                backend::models::NewTicket {
                    title: "Refund".to_string(),
                    workflow_state_id: open.id,
                    requester_uuid: Some(a.member_uuid),
                    submitted_via: Some(backend::models::SUBMITTED_VIA_API.to_string()),
                    ..Default::default()
                },
            )
        })
        .id;
    h.drain_through_every_retry().await;

    for ticket in [ordinary, stranger] {
        let sent = mail_settled(&h, a, ticket, 2).await;
        assert_eq!(sent.len(), 2, "the notify and the reply: {sent:?}");
        for m in &sent {
            assert_named_html(
                m.body_html.as_deref().expect("html"),
                &["Sam Agent", ERASED],
            );
            assert_named_text(&m.body_text, &["Sam Agent", ERASED]);
        }
    }

    // The comment and its redacted render keep the keys alone.
    let metadata: Vec<(String, Option<Value>)> = h.as_admin(a, |c| {
        backend::schema::comments::table
            .filter(backend::schema::comments::ticket_id.eq_any([ordinary, stranger]))
            .select((
                backend::schema::comments::content,
                backend::schema::comments::channel_metadata,
            ))
            .load(c)
    });
    for (content, meta) in metadata {
        assert!(!content.contains("Stale Name"), "{content}");
        let redacted = meta
            .as_ref()
            .and_then(|m| m["redacted_html"].as_str())
            .unwrap_or_default();
        assert!(!redacted.contains("Stale Name"), "{redacted}");
    }
}

/// The relay's mail of a reply an agent wrote, and the next reply's quote of
/// the customer's message, name the people they mention as they are now.
#[actix_rt::test]
async fn reply_mail_and_the_quoted_message_name_mentions_as_they_are_now() {
    let h = Harness::new();
    let a = &h.seeded.a;
    email(&h, a.member_uuid, "requester@example.com");
    let agent = member(&h, a, "Sam Agent", "agent");
    let gone = Uuid::new_v4();
    // Someone only in B: a key to them in A's mail names no one.
    let elsewhere = h.seeded.b.member_uuid;
    diesel::update(users::table.find(elsewhere))
        .set(users::name.eq("Bea Elsewhere"))
        .execute(&mut h.db.conn())
        .expect("name B's member");
    let ticket = h.ticket(a, "Printer offline");

    // The customer's message, by mail, mentioning both (as a reply quoting
    // an agent's message would).
    let body = format!(
        "<p>{} {} help</p>",
        span(agent, "Stale Name"),
        span(gone, "Stale Name")
    );
    let channel = h.as_admin(a, |c| {
        let channel = backend::repository::channels::ensure_managed_channel(c, a.workspace_id)?;
        let comment = create_comment_with_annotation(
            c,
            NewComment {
                content: body.clone(),
                ticket_id: ticket,
                user_uuid: a.member_uuid,
                ..Default::default()
            },
            CommentCreationAnnotation {
                source: Some("channel:email_imap".to_string()),
                imported: false,
            },
            None,
        )?;
        backend::repository::channels::record_message(
            c,
            backend::models::NewChannelMessage {
                channel_id: channel.id,
                external_id: "<quoted-1@example.com>".to_string(),
                direction: backend::models::CHANNEL_DIRECTION_INBOUND.to_string(),
                ticket_id: Some(ticket),
                comment_id: Some(comment.id),
                in_reply_to: None,
                from_address: Some("requester@example.com".to_string()),
                author_user_uuid: Some(a.member_uuid),
                raw_metadata: None,
            },
        )?;
        Ok(channel)
    });
    let quoted = h
        .as_admin(a, |c| {
            let ticket = backend::repository::tickets::get_ticket_by_id(c, ticket)?;
            Ok(
                backend::services::channels::quote_previous::build_for_outbound(
                    c, &channel, &ticket,
                ),
            )
        })
        .expect("a message to quote");
    assert_named_html(&quoted.html, &["Sam Agent", ERASED]);
    assert_named_text(&quoted.text, &["Sam Agent", ERASED]);

    // The agent's reply goes out by mail.
    let reply = h.as_admin(a, |c| {
        let comment = backend::repository::comments::create_comment(
            c,
            NewComment {
                content: format!(
                    "<p>Ask {} or {}, not {}.</p>",
                    span(agent, "Stale Name"),
                    span(gone, "Stale Name"),
                    span(elsewhere, "Stale Name")
                ),
                ticket_id: ticket,
                user_uuid: agent,
                ..Default::default()
            },
            None,
        )?;
        Ok(backend::services::channels::reply_body::ReplyBody::for_email(c, &comment))
    });
    assert_named_html(&reply.html, &["Sam Agent", ERASED]);
    assert_named_text(&reply.text, &["Sam Agent", ERASED]);
    assert!(!reply.html.contains("Bea Elsewhere"), "{}", reply.html);
}

/// The portal thread names staff a requester's app can't load: each
/// mention reads `@Name` in the comment sent, an erased person "Erased
/// person".
#[actix_web::test]
async fn the_portal_thread_names_the_people_a_reply_mentions() {
    common::ensure_test_keyring();
    let db = common::TestDb::new();
    let pool = db.pool_with_size(4);
    let ws = common::seed_two_workspaces(&mut pool.get().expect("conn"));
    let a = ws.a.clone();
    let requester = a.member_uuid;
    let staff = a.admin_uuid;
    diesel::update(users::table.find(staff))
        .set(users::name.eq("Ada Current"))
        .execute(&mut pool.get().expect("conn"))
        .expect("name the agent");
    // Someone only in B: a key to them in A's thread names no one.
    let elsewhere = ws.b.member_uuid;
    diesel::update(users::table.find(elsewhere))
        .set(users::name.eq("Bea Elsewhere"))
        .execute(&mut pool.get().expect("conn"))
        .expect("name B's member");
    // Another of A's requesters, on none of this requester's tickets: the
    // requester may not know of them (`directory::roster`).
    let hidden = common::insert_plain_user(&mut pool.get().expect("conn"), "Cara Hidden");
    common::seat(
        &mut pool.get().expect("conn"),
        a.workspace_id,
        hidden,
        "member",
    );
    let erased = common::insert_contact(
        &mut pool.get().expect("conn"),
        a.workspace_id,
        "Eve Gone",
        None,
    );
    with_actor_context(
        &mut pool.get().expect("conn"),
        &ActorContext::user_at_workspace(staff, a.workspace_id),
        |conn| {
            backend::repository::person_erasure::erase_in_place(
                conn,
                a.workspace_id,
                erased,
                Some(staff),
                backend::repository::person_erasure::Basis::WorkspaceAction,
            )
        },
    )
    .expect("erase")
    .expect("the contact can be erased");

    let ticket = with_actor_context(
        &mut pool.get().expect("conn"),
        &ActorContext::user_at_workspace(staff, a.workspace_id),
        |c| {
            let state = backend::repository::workflow_states::default_state(c)?;
            let ticket = backend::repository::tickets::create_ticket(
                c,
                backend::models::NewTicket {
                    title: "Printer".to_string(),
                    workflow_state_id: state.id,
                    requester_uuid: Some(requester),
                    ..Default::default()
                },
            )?;
            backend::repository::comments::create_comment(
                c,
                NewComment {
                    content: format!(
                        "<p>{} will call; {} left; {} too; ask {}.</p>",
                        span(staff, "Stale Name"),
                        span(erased, "Stale Name"),
                        span(elsewhere, "Stale Name"),
                        span(hidden, "Stale Name")
                    ),
                    ticket_id: ticket.id,
                    user_uuid: staff,
                    ..Default::default()
                },
                None,
            )?;
            Ok::<_, diesel::result::Error>(ticket)
        },
    )
    .expect("ticket and reply");

    let workspace = WorkspaceContext {
        workspace_id: a.workspace_id,
        workspace_uuid: a.workspace_uuid,
        slug: a.slug.clone(),
        name: "A".to_string(),
        organisation_id: None,
        custom_domain: None,
    };
    let portal = PortalContext {
        user_uuid: requester,
        workspace_id: a.workspace_id,
        workspace_uuid: a.workspace_uuid,
        scope: backend::handlers::portal::PortalScope::Full,
    };
    let corr = Uuid::now_v7();
    let actor = ActorContext::user(requester, Some(corr)).with_workspace(a.workspace_id);
    let app = http_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap_fn(move |req, srv| {
                req.extensions_mut().insert(workspace.clone());
                req.extensions_mut().insert(portal.clone());
                req.extensions_mut()
                    .insert(RequestContext::new(corr, actor.clone()));
                srv.call(req)
            })
            .route(
                "/api/portal/tickets/{id}",
                web::get().to(backend::handlers::portal::get_my_ticket),
            ),
    )
    .await;
    let resp = http_test::call_service(
        &app,
        http_test::TestRequest::get()
            .uri(&format!("/api/portal/tickets/{}", ticket.id))
            .to_request(),
    )
    .await;
    assert!(resp.status().is_success(), "detail: {}", resp.status());
    let detail: Value = http_test::read_body_json(resp).await;
    let content = detail["comments"]
        .as_array()
        .expect("comments")
        .iter()
        .filter_map(|c| c["content"].as_str())
        .find(|c| c.contains("data-mention"))
        .expect("the reply");
    assert_named_html(content, &["Ada Current", ERASED, "Someone"]);
    assert!(!content.contains("Eve Gone"), "{content}");
    assert!(!content.contains("Cara Hidden"), "{content}");
    assert!(!content.contains("Bea Elsewhere"), "{content}");
}
