//! Auto-acknowledgement on channel-opened tickets.
//!
//! When a new ticket opens via an inbound channel message, send a
//! single system-authored reply back to the customer:
//!
//! ```text
//! Thanks, we got your message. Reference: #123. Reply to this
//! email if you have more to add; we'll get back to you soon.
//! ```
//!
//! Standard helpdesk behaviour (Zendesk, Freshdesk, Help Scout all
//! ship it on by default). It sets the customer's expectation that
//! the request was received without waiting for a human response.
//!
//! # Design
//!
//! - Enabled / template stored on `site_settings` so an admin can
//!   customise wording without a redeploy. `None` template → the
//!   built-in [`DEFAULT_TEMPLATE`] is used.
//! - No ack goes to a ticket flagged as likely spam, or answers mail the
//!   mailbox held before its channel connected.
//! - Fire-and-forget from the pipeline: a failure to send never
//!   blocks ticket creation.
//! - The auto-ack is NOT a ticket comment — it's a system-authored
//!   outbound that gets recorded in `channel_messages` with
//!   `comment_id = NULL`. This means:
//!     * it doesn't clutter the tech-facing comment timeline,
//!     * the customer's reply still threads back correctly via
//!       References → our auto-ack Message-ID → the ticket.
//! - Template substitution is plain string replacement of
//!   `{{variable}}` tokens — no Handlebars, no HTML injection risk
//!   because we render as plain text.

use std::sync::Arc;

use chrono::{DateTime, Utc};
use tracing::{debug, info, warn};

use crate::db::Pool;
use crate::models::{Channel, NewChannelMessage, SiteSettings, Ticket, CHANNEL_DIRECTION_OUTBOUND};
use crate::repository::{channels as channels_repo, site_settings as site_settings_repo};
use crate::services::channels::threading::{format_outbound_message_id, format_outbound_subject};
use crate::services::outbound_email::OutboundEmailResolver;
use crate::utils::email::OutboundEmailMessage;

/// Built-in fallback template, retained as a compile-time
/// constant for tests that snapshot the wording. At runtime the
/// `auto-ack-default-template` FTL key is used so the message
/// arrives in the customer's language (driven by their inbound
/// Content-Language header). When an admin sets
/// `channel_auto_ack_template` on site_settings, their wording
/// wins outright; localisation is bypassed in that case because
/// the admin's custom copy is the source of truth.
pub const DEFAULT_TEMPLATE: &str = "Your request (#{{ticket_id}}) has been received and is being reviewed by our support team. To add additional comments, reply to this email.";

/// Fire-and-forget entry point used by the pipeline. Detached so a
/// slow SMTP round-trip never blocks the inbound ingestion.
///
/// `in_reply_to` must be the customer's original Message-ID (with
/// angle brackets). It goes into the auto-ack's `In-Reply-To` +
/// `References` headers so the recipient's mail client threads the
/// conversation correctly.
pub fn spawn_auto_ack(
    pool: Pool,
    resolver: Arc<OutboundEmailResolver>,
    channel: Channel,
    ticket: Ticket,
    in_reply_to: String,
    inbound_locale: Option<String>,
    received_at: DateTime<Utc>,
) {
    tokio::spawn(async move {
        if let Err(e) = send_auto_ack(
            &pool,
            &resolver,
            &channel,
            &ticket,
            &in_reply_to,
            inbound_locale.as_deref(),
            received_at,
        )
        .await
        {
            warn!(
                channel_id = channel.id,
                ticket_id = ticket.id,
                error = %e,
                "auto-ack send failed; ticket is unaffected"
            );
        }
    });
}

/// Send the acknowledgement for `ticket`, opened by the message
/// `in_reply_to` that the channel received at `received_at`. `Ok` when it
/// was sent or deliberately not sent; `Err` when sending failed.
pub async fn send_auto_ack(
    pool: &Pool,
    resolver: &OutboundEmailResolver,
    channel: &Channel,
    ticket: &Ticket,
    in_reply_to: &str,
    inbound_locale: Option<&str>,
    received_at: DateTime<Utc>,
) -> Result<(), String> {
    // A message flagged as likely spam gets no reply: answering would confirm
    // the address to whoever sent it, and a forged sender would get mail they
    // never asked for. The ticket still opens for the team to review.
    if ticket.spam_suspected {
        debug!(
            ticket_id = ticket.id,
            "auto-ack: ticket flagged as spam; skipping"
        );
        return Ok(());
    }
    // Mail from before the channel connected is the mailbox's history, and
    // its sender is not waiting on an answer. The pipeline doesn't ask for an
    // ack for it; this holds even for a path that forgets to check. The
    // channel is read again for the connection time its first poll recorded.
    let stored = crate::sync::session::run_in_workspace(
        pool,
        "background:auto_ack_channel",
        ticket.workspace_id,
        |conn| channels_repo::find(conn, channel.id),
    )
    .unwrap_or_else(|_| channel.clone());
    if super::connected_at(&stored).is_some_and(|at| super::predates_connection(at, received_at)) {
        debug!(
            ticket_id = ticket.id,
            "auto-ack: message predates the channel's connection; skipping"
        );
        return Ok(());
    }
    // Load site_settings (RLS) + recipient lookup, pinned to the ticket's
    // workspace. The auto-ack runs from a detached spawn with no request
    // context, so it must establish the workspace itself; run_in_workspace
    // (non-bypass) both scopes the RLS-isolated site_settings read to THIS
    // workspace and sets the GUC the later record write needs.
    let (settings, recipient_email, customer_name, routing) = {
        let requester_uuid = ticket
            .requester_uuid
            .ok_or_else(|| "ticket has no requester".to_string())?;
        crate::sync::session::run_in_workspace(
            pool,
            "background:auto_ack_prep",
            ticket.workspace_id,
            |conn| {
                let settings = site_settings_repo::get_site_settings(conn)
                    .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))?;
                let email = crate::repository::addresses::mail_address(
                    conn,
                    ticket.workspace_id,
                    requester_uuid,
                )
                .ok()
                .flatten()
                .ok_or_else(|| {
                    diesel::result::Error::QueryBuilderError(
                        "requester has no primary email".into(),
                    )
                })?;
                let name = crate::repository::users::get_user_by_uuid(&requester_uuid, conn)
                    .map(|u| u.name)
                    .unwrap_or_else(|_| email.clone());
                // Where the customer's reply to this ack should thread back —
                // the same provider-aware routing an agent reply uses.
                let routing = super::outbound::reply_routing(conn, channel);
                Ok::<_, diesel::result::Error>((settings, email, name, routing))
            },
        )
        .map_err(|e| format!("auto-ack prep: {e}"))?
    };

    if !settings.channel_auto_ack_enabled {
        debug!(
            ticket_id = ticket.id,
            "auto-ack disabled in site_settings; skipping"
        );
        return Ok(());
    }
    // No reply route means no email channel to deliver an ack through (chat
    // adapters get their own "we got it" UX). `reply_domain` stamps the
    // Message-ID; `reply_to` threads the customer's reply back.
    let Some((reply_domain, reply_to)) = routing else {
        debug!(provider = %channel.provider, "auto-ack: channel has no reply route; skipping");
        return Ok(());
    };

    // Render template. Admin-customised wording wins outright;
    // the inbound's Content-Language only drives the *default*
    // template's localisation (we have one canonical FTL key per
    // locale for the built-in copy, but no machine translation of
    // arbitrary admin text). When no admin override is set,
    // resolve the locale via inbound -> site default -> en-US.
    let body = match settings.channel_auto_ack_template.as_deref() {
        Some(custom) => render_template(custom, &settings, ticket, &customer_name),
        None => {
            let locale =
                crate::utils::locale::effective_locale(inbound_locale, &settings.default_locale);
            let default_localised = crate::utils::i18n::tr_with(
                &locale,
                "auto-ack-default-template",
                &[
                    // `ticket_id` is the number people know the ticket by.
                    ("ticket_id", ticket.number.to_string().into()),
                    ("ticket_title", ticket.title.clone().into()),
                    ("customer_name", customer_name.clone().into()),
                    ("app_name", settings.app_name.clone().into()),
                ],
            );
            // The FTL value carries its own placeholders pre-
            // substituted, but admins may have copy/pasted the
            // legacy `{{var}}` syntax into a custom template that
            // later got cleared — running render_template here as
            // a no-op keeps both shapes safe.
            render_template(&default_localised, &settings, ticket, &customer_name)
        }
    };

    // Close with a way back to the request (signed in on hosted), then the
    // workspace's security note. Pinned to the ticket's workspace: the link,
    // the requester's locale and the sending address are tenant reads.
    // The same pinned read gives the workspace uuid the origin marker names.
    let (body, origin_workspace) = crate::sync::session::run_in_workspace(
        pool,
        "background:auto_ack_link",
        ticket.workspace_id,
        |conn| {
            let mut body = body.clone();
            if let Some(requester) = ticket.requester_uuid {
                let url = crate::utils::portal_ticket_link::view_request_url(
                    conn,
                    ticket.workspace_id,
                    requester,
                    ticket.id,
                );
                let locale =
                    crate::repository::user_locale::resolve_effective_locale(conn, requester);
                // A live known-issue notice goes before the link.
                if let Some(notice) = crate::handlers::notices::ack_notice_paragraph(conn, &locale)
                {
                    body = format!("{body}\n\n{notice}");
                }
                if let Some(url) = url {
                    let label = crate::utils::i18n::tr(&locale, "reply-email-view-request");
                    body = format!("{body}\n\n{label}: {url}");
                }
            }
            // It leaves under the workspace's own identity, like a reply.
            if let Some(note) = crate::utils::email_branding::security_note(
                conn,
                &settings,
                "",
                crate::utils::email_branding::SentFrom::Workspace,
            ) {
                body = format!("{body}\n\n{note}");
            }
            let origin = crate::repository::workspaces::uuid_for_id(conn, ticket.workspace_id)?;
            Ok::<_, diesel::result::Error>((body, origin))
        },
    )
    .unwrap_or((body, None));

    // Build outbound email. The Message-ID is stamped by the threading
    // helper so the recipient's reply matches back to this ticket via
    // the References cascade (step 1 — References chain).
    let message_id = format_outbound_message_id(ticket.id, 0, &reply_domain);
    let subject = format_outbound_subject(ticket.number, &ticket.title);
    let references = vec![in_reply_to.to_string()];

    let outbound = OutboundEmailMessage {
        to: &recipient_email,
        subject: &subject,
        body_text: &body,
        body_html: None,
        message_id: &message_id,
        in_reply_to: Some(in_reply_to),
        references: &references,
        // This IS the auto-acknowledgement: a direct reply, so RFC 3834
        // marks it auto-replied and a customer OOO won't ping-pong with us.
        auto_submitted: Some("auto-replied"),
        // Conversation mail to the customer about their own ticket: transactional.
        mail_class: crate::models::outbound_email_mail_class::TRANSACTIONAL,
        // Thread the reply back: the IMAP polled mailbox or the forwarding
        // address, depending on the channel.
        reply_to: reply_to.as_deref(),
        // Direct send (not queued), so there's no outbound row to encode a
        // VERP token against; bounces fall back to Message-ID correlation.
        envelope_from: None,
        list_unsubscribe: None,
        origin_workspace,
    };

    // Don't auto-reply to an address that previously hard-bounced or complained:
    // it would re-bounce and erode the shared relay's reputation. The queued
    // paths check this in the worker; this direct send must too. Silent skip is
    // correct here, auto-ack is best-effort system mail, not a human's reply.
    if crate::services::outbound_email::recipient_is_suppressed(
        pool,
        ticket.workspace_id,
        &recipient_email,
    ) {
        tracing::info!(
            recipient = %recipient_email,
            ticket = ticket.id,
            "skipping auto-ack: recipient is on the suppression list"
        );
        return Ok(());
    }

    // Resolve the sending identity for this workspace (its own SMTP, or the
    // env fallback). Done here, after the enabled / provider guards, so a
    // disabled auto-ack never resolves and an unconfigured identity surfaces
    // as a logged send failure rather than silently using the wrong From.
    let service = resolver
        .resolve_owned(ticket.workspace_id)
        .map_err(|e| format!("resolve sender identity: {e}"))?;
    let delivered = service
        .send_ticket_reply(outbound)
        .await
        .map_err(|e| format!("smtp: {e}"))?;
    let message_id = delivered.unwrap_or(message_id);

    // Record the outbound so a customer reply threads back. Comment_id
    // is NULL by design: auto-ack is system-authored, not a ticket comment.
    // channel_messages is workspace-isolated and its workspace_id column
    // defaults from app.workspace_id, so this runs pinned to the ticket's
    // workspace (run_in_workspace) or the insert writes a NULL workspace_id.
    crate::sync::session::run_in_workspace(
        pool,
        "background:auto_ack_record",
        ticket.workspace_id,
        |conn| {
            channels_repo::record_message(
                conn,
                NewChannelMessage {
                    channel_id: channel.id,
                    external_id: format!("<{message_id}>"),
                    direction: CHANNEL_DIRECTION_OUTBOUND.to_string(),
                    ticket_id: Some(ticket.id),
                    comment_id: None,
                    in_reply_to: Some(in_reply_to.to_string()),
                    from_address: None,
                    author_user_uuid: None,
                    raw_metadata: Some(serde_json::json!({ "auto_ack": true })),
                },
            )
        },
    )
    .map_err(|e| format!("record channel_messages: {e}"))?;

    info!(
        channel_id = channel.id,
        ticket_id = ticket.id,
        recipient = %recipient_email,
        "auto-ack sent"
    );
    Ok(())
}

/// `{{variable}}` substitution backed by the shared renderer in
/// `utils::template_variables`. Whitespace inside braces is
/// tolerated (`{{ ticket_id }}` works the same as `{{ticket_id}}`),
/// matching canned-response + signature behaviour. Unknown tokens
/// are left intact rather than erroring; admin-saved templates are
/// validated up-front at the handler boundary so the only way an
/// unknown token reaches this renderer is the built-in FTL default,
/// which is curated.
fn render_template(
    template: &str,
    settings: &SiteSettings,
    ticket: &Ticket,
    customer_name: &str,
) -> String {
    // `{{ticket_id}}` is the number people know the ticket by.
    let ticket_id = ticket.number.to_string();
    let customer_first_name = crate::utils::template_variables::first_name(customer_name);
    crate::utils::template_variables::substitute(
        template,
        &[
            ("ticket_id", &ticket_id),
            ("ticket_title", &ticket.title),
            ("customer_name", customer_name),
            ("customer_first_name", &customer_first_name),
            ("app_name", &settings.app_name),
        ],
    )
}

#[cfg(test)]
pub(crate) mod tests {
    //! Template render coverage; the SMTP + DB integration path is
    //! exercised in the Greenmail E2E tests via the outbound relay.
    //! Here we just verify the substitution is correct.
    use super::*;
    use chrono::Utc;

    /// A workspace's settings as a fresh row holds them.
    pub(crate) fn sample_settings() -> SiteSettings {
        SiteSettings {
            id: 1,
            app_name: "Nosdesk".into(),
            logo_url: None,
            logo_light_url: None,
            favicon_url: None,
            primary_color: None,
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
            updated_by: None,
            guest_tickets_enabled: false,
            guest_public_docs_enabled: false,
            guest_kb_search_enabled: false,
            guest_help_page_enabled: false,
            guest_ticket_default_priority: None,
            guest_ticket_rate_limit_per_hour: 20,
            guest_ticket_email_verification: false,
            guest_ticket_attachments_enabled: false,
            guest_ticket_intro_message: None,
            channel_auto_ack_enabled: true,
            channel_auto_ack_template: None,
            feature_flags: serde_json::json!({}),
            default_locale: "en-US".into(),
            default_timezone: "UTC".into(),
            workspace_id: 1,
            signature_default: None,
            email_security_note_enabled: false,
            email_security_note_template: None,
            portal_share_by_domain: false,
            approval_waiting_display: "badge".into(),
            approval_skip_by: "admins".into(),
            approval_auto_approve_days: None,
            email_logo: None,
            email_logo_light: None,
            portal_share_staff_requests: false,
            requester_asset_visibility: "all".into(),
            currency_code: None,
            requester_ack_enabled: true,
            requester_ack_template: None,
            organisation_domains: vec![],
            erasure_requested_tickets: "keep".into(),
            country_code: None,
            regional_confirmed_at: None,
            regional_confirmed_by: None,
            exchange_rates: None,
            workspace_setup_at: None,
        }
    }

    fn sample_ticket() -> Ticket {
        Ticket {
            id: 42,
            uuid: uuid::Uuid::nil(),
            title: "Printer on fire".into(),
            workflow_state_id: 2, // seeded Backlog row
            priority: crate::models::TicketPriority::Medium,
            requester_uuid: None,
            assignee_uuid: None,
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
            created_by: None,
            closed_at: None,
            closed_by: None,
            category_id: None,
            submitted_via: Some("email_imap".into()),
            verification_state: None,
            origin_channel_id: None,
            triage_state: None,
            due_date: None,
            start_date: None,
            recurrence_rule: None,
            recurrence_template_id: None,
            resolution_notes: None,
            workspace_id: 1,
            first_response_at: None,
            sla_response_target_at: None,
            sla_response_breached_at: None,
            sla_resolution_target_at: None,
            sla_resolution_breached_at: None,
            spam_suspected: false,
            sla_clock_started_at: None,
            sla_paused_at: None,
            sla_timed_from: None,
            client_id: None,
            sla_override: "auto".to_string(),
            approval_state: None,
            number: 7,
            raised_by_staff: false,
            blank_at: None,
            rules_held_at: None,
            rules_released_at: None,
            due_time: None,
            start_time: None,
            rank: None,
            estimate_minutes: None,
        }
    }

    #[test]
    fn default_template_renders_all_tokens() {
        let settings = sample_settings();
        let ticket = sample_ticket();
        let out = render_template(DEFAULT_TEMPLATE, &settings, &ticket, "Alice");
        // Default is Zendesk-style terse: single sentence, ticket
        // reference up front, reply-by-email hint.
        assert!(out.contains("#7"));
        assert!(out.to_lowercase().contains("reply to this email"));
        // No unsubstituted tokens left.
        assert!(!out.contains("{{"));
    }

    #[test]
    fn custom_template_honoured() {
        let settings = sample_settings();
        let ticket = sample_ticket();
        let out = render_template(
            "#{{ticket_id}} — {{ticket_title}} from {{customer_name}}",
            &settings,
            &ticket,
            "Bob",
        );
        assert_eq!(out, "#7 — Printer on fire from Bob");
    }

    #[test]
    fn unknown_tokens_left_intact() {
        // Admin typos shouldn't explode the send — we render whatever
        // they wrote so they notice it in their inbox test.
        let settings = sample_settings();
        let ticket = sample_ticket();
        let out = render_template(
            "ref={{ticket_id}} unknown={{does_not_exist}}",
            &settings,
            &ticket,
            "Alice",
        );
        assert_eq!(out, "ref=7 unknown={{does_not_exist}}");
    }

    #[tokio::test]
    async fn a_spam_flagged_ticket_gets_no_auto_ack() {
        let pool = crate::test_helpers::setup_test_pool();
        let channel = {
            let mut conn = pool.get().expect("test connection");
            crate::test_helpers::TestFixtures::create_channel(&mut conn, "email_imap")
        };
        let resolver = OutboundEmailResolver::new(pool.clone(), None);
        // The requester has no email on file, so an ack that gets past the
        // spam check fails while it prepares. Ok means nothing was attempted.
        let mut ticket = sample_ticket();
        ticket.workspace_id = channel.workspace_id;
        ticket.requester_uuid = Some(uuid::Uuid::new_v4());

        ticket.spam_suspected = false;
        let plain = send_auto_ack(
            &pool,
            &resolver,
            &channel,
            &ticket,
            "<m@x>",
            None,
            Utc::now(),
        )
        .await;
        assert!(
            plain.is_err(),
            "an unflagged ticket goes on to prepare the ack"
        );

        ticket.spam_suspected = true;
        let flagged = send_auto_ack(
            &pool,
            &resolver,
            &channel,
            &ticket,
            "<m@x>",
            None,
            Utc::now(),
        )
        .await;
        assert_eq!(flagged, Ok(()), "a spam-flagged ticket gets no auto-ack");
    }
}
