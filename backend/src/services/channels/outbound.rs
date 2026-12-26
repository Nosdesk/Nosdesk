//! Outbound dispatcher.
//!
//! Counterpart to [`super::pipeline`]: given a
//! [`super::relay::RelayDecision::Relay`] and the comment content,
//! pick the right adapter, call `send_reply`, and persist the
//! outbound `channel_messages` row so the next inbound reply can
//! thread back.
//!
//! The dispatcher is intentionally a plain function rather than a
//! method on a struct — callers (comment-creation handler today,
//! admin test-connection tomorrow) pass the handles they already
//! have on their stack.
//!
//! Provider dispatch is hardcoded here for phase 1. When the registry
//! (task #16) lands this module switches to looking the adapter up
//! by `channel.id` instead of rebuilding it per call.

use std::sync::Arc;

use tracing::{info, warn};

use crate::db::DbConnection;
use crate::models::{
    Channel, NewChannelMessage, CHANNEL_DIRECTION_OUTBOUND, CHANNEL_PROVIDER_EMAIL_FORWARD,
    CHANNEL_PROVIDER_EMAIL_IMAP, INBOUND_ADDRESS_STATUS_ACTIVE,
};
use crate::repository::channels as channels_repo;
use crate::repository::inbound_addresses;
use crate::services::channels::email_imap::{build_email_imap_adapter, ImapChannelConfig};
use crate::services::channels::threading::format_outbound_message_id;
use crate::services::channels::{
    ChannelAdapter, ChannelError, OutboundContent, OutboundMessage, ThreadContext,
};
use crate::utils::email::EmailService;

#[derive(Debug)]
pub enum DispatchError {
    UnsupportedProvider(String),
    BadChannelConfig(String),
    Send(ChannelError),
    Db(diesel::result::Error),
}

impl std::fmt::Display for DispatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedProvider(p) => write!(f, "unsupported provider: {p}"),
            Self::BadChannelConfig(m) => write!(f, "bad channel config: {m}"),
            Self::Send(e) => write!(f, "send failed: {e}"),
            Self::Db(e) => write!(f, "db error: {e}"),
        }
    }
}
impl std::error::Error for DispatchError {}
impl From<diesel::result::Error> for DispatchError {
    fn from(e: diesel::result::Error) -> Self {
        Self::Db(e)
    }
}
impl From<ChannelError> for DispatchError {
    fn from(e: ChannelError) -> Self {
        Self::Send(e)
    }
}

/// Send an outbound message and record it. Returns the
/// [`OutboundMessage`] as emitted by the adapter (contains the
/// external-id our future inbound reply will thread on).
///
/// `comment_id` threads the Nosdesk comment row through into the
/// `Message-ID` format so inbound replies routed via our own id
/// shape (the third step of the threading cascade) can match back.
pub async fn send_and_record(
    channel: &Channel,
    thread: ThreadContext,
    mut content: OutboundContent,
    comment_id: i32,
    email: Arc<EmailService>,
    pool: crate::db::Pool,
    conn: &mut DbConnection,
) -> Result<OutboundMessage, DispatchError> {
    // Build the provider-specific external-id hint *before* calling the
    // adapter, so the adapter doesn't invent a different one and we
    // record the same id we sent on the wire.
    let adapter: Box<dyn ChannelAdapter> = match channel.provider.as_str() {
        "email_imap" => {
            // Stamp the Message-ID *before* constructing the adapter so
            // the send path doesn't have to reach back into config for
            // the reply domain.
            let config: ImapChannelConfig = serde_json::from_value(channel.config.clone())
                .map_err(|e| DispatchError::BadChannelConfig(e.to_string()))?;
            content.external_id_hint = Some(format_outbound_message_id(
                thread.ticket_id,
                comment_id,
                &config.reply_domain,
            ));
            Box::new(
                build_email_imap_adapter(channel, email, pool)
                    .map_err(DispatchError::BadChannelConfig)?,
            )
        }
        other => return Err(DispatchError::UnsupportedProvider(other.to_string())),
    };

    let sent = adapter.send_reply(&thread, &content).await?;

    channels_repo::record_message(
        conn,
        NewChannelMessage {
            channel_id: channel.id,
            external_id: sent.external_id.clone(),
            direction: CHANNEL_DIRECTION_OUTBOUND.into(),
            ticket_id: Some(thread.ticket_id),
            comment_id: Some(comment_id),
            in_reply_to: thread.external_thread_id.clone(),
            from_address: None,
            author_user_uuid: None,
            raw_metadata: sent.raw_metadata.clone(),
        },
    )?;

    info!(
        channel_id = channel.id,
        provider = %channel.provider,
        ticket_id = thread.ticket_id,
        comment_id,
        external_id = %sent.external_id,
        "dispatched outbound channel message"
    );

    Ok(sent)
}

/// Reply routing for a channel: the Message-ID domain plus the optional
/// `Reply-To` the customer's reply should target so it threads back onto the
/// ticket. `None` means we can't route a reply (bad config / no forwarding
/// address), so the caller skips the enqueue.
///
/// - `email_imap`: thread back via the polled mailbox (`Reply-To` = the IMAP
///   username when it's an address).
/// - `email_forward`: thread back via the generated forwarding address, so the
///   customer's reply re-enters through SES inbound and threads.
/// - `email_managed`: no `Reply-To` — the resolved From
///   (`support@<slug>.<tenant_domain>`) IS the receivable address, and a
///   Reply-To duplicating From is noise some filters penalise. The Message-ID
///   domain is the workspace's mail host so the threading cascade matches.
///
/// Shared with [`super::auto_ack`] so the acknowledgement threads back the same
/// way an agent's reply does.
pub(crate) fn reply_routing(
    conn: &mut DbConnection,
    channel: &Channel,
) -> Option<(String, Option<String>)> {
    if channel.provider == CHANNEL_PROVIDER_EMAIL_IMAP {
        let config: ImapChannelConfig = serde_json::from_value(channel.config.clone()).ok()?;
        let reply_to = config
            .username
            .contains('@')
            .then(|| config.username.clone());
        Some((config.reply_domain, reply_to))
    } else if channel.provider == CHANNEL_PROVIDER_EMAIL_FORWARD {
        let domain = std::env::var("NOSDESK_INBOUND_DOMAIN")
            .ok()
            .filter(|d| !d.is_empty())?;
        let address = inbound_addresses::list_for_channel(conn, channel.id)
            .ok()?
            .into_iter()
            .find(|a| a.status == INBOUND_ADDRESS_STATUS_ACTIVE)?;
        let forwarding_address = format!("{}@{}", address.token, domain);
        Some((domain, Some(forwarding_address)))
    } else if channel.provider == crate::models::CHANNEL_PROVIDER_EMAIL_MANAGED {
        let tenant_domain = crate::utils::tenant_origin::tenant_domain()?;
        let workspace =
            crate::repository::workspaces::find_by_id(conn, channel.workspace_id).ok()??;
        Some((format!("{}.{}", workspace.slug, tenant_domain), None))
    } else {
        None
    }
}

/// Someone watching the portal live sees the reply there; hold their copy a
/// few minutes and drop it if they view the ticket (see
/// `outbound_emails::hold_for_live_viewer`). Best effort.
fn hold_if_watching(
    conn: &mut DbConnection,
    row_id: i64,
    recipient: Option<uuid::Uuid>,
    ticket: &crate::models::Ticket,
) {
    let Some(user) = recipient else { return };
    if crate::services::connection_registry::global().is_connected((user, ticket.workspace_id)) {
        if let Err(e) =
            crate::repository::outbound_emails::hold_for_live_viewer(conn, row_id, user, ticket.id)
        {
            warn!(error = %e, queue_id = row_id, "channel relay: could not hold the email for a live viewer");
        }
    }
}

/// What `to`'s copy of a reply may say (`services::ticket_mail_redaction`):
/// its subject, the thread's or "Re: [#N]", and whether it is redacted. The
/// body is the team's own words, so it goes as it is, except a reply an API
/// token wrote (see [`token_reply_notice`]).
fn reply_copy(
    conn: &mut crate::db::DbConnection,
    ticket: &crate::models::Ticket,
    to: &str,
    subject: &str,
) -> (String, bool) {
    use crate::services::ticket_mail_redaction::{ticket_mail_redaction, Recipient};
    if ticket_mail_redaction(conn, ticket, Recipient::Address(to)).is_redacted() {
        (format!("Re: [#{}]", ticket.number), true)
    } else {
        (subject.to_string(), false)
    }
}

/// What one copy of a reply may carry: whether it is redacted for its
/// recipient, and whether an API token wrote the reply.
#[derive(Clone, Copy)]
struct CopyText {
    redacted: bool,
    by_token: bool,
}

/// `to`'s copy of `comment` relayed through `channel`: [`copy_body`], the
/// request link and the security note, then the quoted history, which a
/// redacted copy leaves out (it carries the ticket's earlier words).
#[allow(clippy::too_many_arguments)]
fn channel_copy_body(
    conn: &mut crate::db::DbConnection,
    channel: &crate::models::Channel,
    ticket: &crate::models::Ticket,
    comment: &crate::models::Comment,
    to: Option<uuid::Uuid>,
    text: CopyText,
    base: &super::reply_body::ReplyBody,
    note: Option<&str>,
) -> super::reply_body::ReplyBody {
    let body = copy_body(
        conn,
        ticket,
        comment,
        to,
        text.redacted,
        text.by_token,
        base,
    );
    let body = with_request_link(conn, ticket, to, body, false);
    let body = with_security_note(body, note);
    if text.redacted {
        body
    } else {
        super::quote_previous::maybe_prepend_quote(conn, channel, ticket, body)
    }
}

/// The body of `to`'s copy of `comment`: the reply as composed (`base`), or for
/// a copy that may not carry the ticket's text, a notice when an API token
/// wrote it, or the redacted render a rule's reply carries
/// (`channel_metadata.redacted_html`, see `repository::rules`).
fn copy_body(
    conn: &mut crate::db::DbConnection,
    ticket: &crate::models::Ticket,
    comment: &crate::models::Comment,
    to: Option<uuid::Uuid>,
    redacted: bool,
    by_token: bool,
    base: &super::reply_body::ReplyBody,
) -> super::reply_body::ReplyBody {
    if !redacted {
        return base.clone();
    }
    if by_token {
        return token_reply_notice(conn, ticket, to);
    }
    let rule_render = comment
        .channel_metadata
        .as_ref()
        .and_then(|m| m.get("redacted_html"))
        .and_then(serde_json::Value::as_str);
    match rule_render {
        Some(html) => {
            // Its mentions name the person as they are now.
            let html = crate::services::notifications::mentions::named(conn, html);
            super::signature::append_signature_for_user(
                conn,
                comment.user_uuid,
                super::reply_body::ReplyBody {
                    text: crate::utils::content::html_to_plaintext(&html),
                    html,
                },
            )
        }
        None => base.clone(),
    }
}

/// The body of a reply an API token wrote, for someone who may not see the
/// ticket's own text: a token may be a website relaying a stranger's words,
/// so it says only that there is a new reply on #N. The request link follows.
fn token_reply_notice(
    conn: &mut crate::db::DbConnection,
    ticket: &crate::models::Ticket,
    to: Option<uuid::Uuid>,
) -> super::reply_body::ReplyBody {
    let locale = match to {
        Some(person) => crate::repository::user_locale::resolve_effective_locale(conn, person),
        None => crate::utils::locale::effective_locale(None, ""),
    };
    let text = crate::utils::i18n::tr_with(
        &locale,
        "reply-email-redacted-body",
        &[("number", i64::from(ticket.number).into())],
    );
    super::reply_body::ReplyBody {
        html: format!("<p>{}</p>", crate::utils::email::escape_html(&text)),
        text,
    }
}

/// Spawn a detached task that composes the outbound reply for a
/// freshly-created comment and enqueues it on the durable
/// `outbound_emails` queue (Item J Pass 1). The actual SMTP send
/// happens later in `services::email_queue::worker`, with retry,
/// idempotency, and crash recovery.
///
/// What changed vs. the old `spawn_relay_for_comment`:
///   - This task no longer talks to SMTP. It composes the body, builds
///     the queue row (including the deterministic Message-ID stamped
///     once and reused on retry), and inserts it. The worker drains
///     the queue and dispatches.
///   - Failures during composition still hit the log only — the
///     comment is already persisted; we don't roll back on a relay
///     hiccup.
///
/// Why still `tokio::spawn`: composition involves DB reads (signature
/// lookup, quote-previous, channel config). Doing it synchronously in
/// the HTTP handler would slow down comment posting. The spawn body is
/// now milliseconds (no SMTP roundtrip), but it's still off the
/// critical path.
///
/// `by_token` is a comment an API token wrote: someone who may not see the
/// ticket's own text gets a notice of the reply instead of its words.
pub fn enqueue_for_comment(
    ticket: crate::models::Ticket,
    comment: crate::models::Comment,
    pool: crate::db::Pool,
    by_token: bool,
) {
    let workspace_id = ticket.workspace_id;
    tokio::spawn(async move {
        // Everything inside this spawn is sync DB work — no awaits
        // between pool.get and the enqueue write — so the whole
        // channels, tickets, signatures (user prefs), outbound_emails are all
        // RLS-enabled. Run pinned as the RLS-enforced runtime role: the relay
        // runs from the comment-handler spawn with no request-bound pin, and
        // decide_relay reads those tenant tables — scoping them to the ticket's
        // workspace keeps the channel/thread resolution from seeing another
        // tenant's row, and the pin also supplies outbound_emails.workspace_id's
        // app.workspace_id default (else the insert writes NULL and fails NOT NULL).
        let result = crate::sync::session::run_in_workspace(
            &pool,
            "background:channel_relay_enqueue",
            workspace_id,
            |conn| {
                let decision = super::relay::decide_relay(conn, &ticket, &comment)
                    .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))?;
                let (channel, thread, requester_copy) = match decision {
                    super::relay::RelayDecision::Relay {
                        channel,
                        thread,
                        requester_copy,
                    } => (channel, thread, requester_copy),
                    super::relay::RelayDecision::Direct {
                        recipient,
                        subject,
                        requester_copy,
                    } => {
                        // No mailbox to thread back through: plain mail from
                        // the default sender, no Reply-To, no quoted history.
                        // Each copy continues the thread its recipient already
                        // has for this ticket, so replies group in their inbox.
                        let base = super::reply_body::ReplyBody::for_email(conn, &comment);
                        let base = super::signature::append_signature_for_user(
                            conn,
                            comment.user_uuid,
                            base,
                        );
                        let domain = crate::utils::email_branding::outbound_email_domain()
                            .unwrap_or_else(|| "nosdesk.local".to_string());
                        let participants =
                            super::relay::relay_participants(conn, &ticket, &comment)?;
                        let note = reply_security_note(conn);
                        let copies = requester_copy
                            .then_some((ticket.requester_uuid, recipient))
                            .into_iter()
                            .chain(participants.into_iter().map(|(u, e)| (Some(u), e)));
                        let mut first = None;
                        for (to_uuid, to_email) in copies {
                            let (in_reply_to, references) =
                                thread_headers_for(conn, ticket.id, &to_email)?;
                            let (copy_subject, redacted) =
                                reply_copy(conn, &ticket, &to_email, &subject);
                            let copy_base = copy_body(
                                conn, &ticket, &comment, to_uuid, redacted, by_token, &base,
                            );
                            let body = with_request_link(conn, &ticket, to_uuid, copy_base, true);
                            let body = with_security_note(body, note.as_deref());
                            let mut new_row = reply_row(
                                None,
                                ticket.id,
                                &comment,
                                to_email,
                                copy_subject,
                                body,
                                format_outbound_message_id(ticket.id, comment.id, &domain),
                                in_reply_to,
                                references,
                                serde_json::json!({}),
                            );
                            // One queue row per comment carries its id (a unique
                            // key); the other participants' copies don't.
                            if first.is_some() {
                                new_row.comment_id = None;
                            }
                            let row = crate::repository::outbound_emails::enqueue_or_suppress(
                                conn, new_row,
                            )
                            .map_err(|e| {
                                diesel::result::Error::QueryBuilderError(e.to_string().into())
                            })?;
                            hold_if_watching(conn, row.id, to_uuid, &ticket);
                            first.get_or_insert(row.id);
                        }
                        return Ok(first.map(|id| (id, ticket.id)));
                    }
                    other => {
                        tracing::debug!(decision = ?other, "channel relay: skipped");
                        return Ok(None);
                    }
                };

                // Compose the reply in both HTML and plaintext form
                // so the email worker can ship a real
                // multipart/alternative message. Final wire order
                // in either form:
                //   <tech's new reply>
                //   <signature>
                //   <quoted prior message>
                let base = super::reply_body::ReplyBody::for_email(conn, &comment);
                let base =
                    super::signature::append_signature_for_user(conn, comment.user_uuid, base);

                let Some((reply_domain, reply_to)) = reply_routing(conn, &channel) else {
                    warn!(
                        channel_id = channel.id,
                        provider = %channel.provider,
                        "channel relay: no reply routing for channel; skipping enqueue"
                    );
                    return Ok(None);
                };
                let subject = super::threading::format_outbound_subject(
                    thread.ticket_number,
                    thread.subject.as_deref().unwrap_or(""),
                );
                let recipient = thread
                    .recipient
                    .known_email
                    .clone()
                    .unwrap_or_else(|| thread.recipient.external_id.clone());

                // Point the customer's reply where it threads back: the IMAP
                // polled mailbox, or the forwarding address (re-ingested via
                // SES). Set even when the workspace sends From a different
                // (verified-domain) identity. Absent when there's no route.
                let headers_json = match &reply_to {
                    Some(addr) => serde_json::json!({ "Reply-To": addr }),
                    None => serde_json::json!({}),
                };

                // The requester's copy, then one per other participant: same
                // thread and Reply-To, each with its own Message-ID (which
                // still threads a reply back) and its own View request link.
                let participants = super::relay::relay_participants(conn, &ticket, &comment)?;
                let note = reply_security_note(conn);
                let copies = requester_copy
                    .then_some((ticket.requester_uuid, recipient))
                    .into_iter()
                    .chain(participants.into_iter().map(|(u, e)| (Some(u), e)));
                let mut first = None;
                for (to_uuid, to_email) in copies {
                    let (in_reply_to, references) =
                        thread_headers_for(conn, thread.ticket_id, &to_email)?;
                    let (copy_subject, redacted) = reply_copy(conn, &ticket, &to_email, &subject);
                    let body = channel_copy_body(
                        conn,
                        &channel,
                        &ticket,
                        &comment,
                        to_uuid,
                        CopyText { redacted, by_token },
                        &base,
                        note.as_deref(),
                    );
                    let mut new_row = reply_row(
                        Some(channel.id),
                        thread.ticket_id,
                        &comment,
                        to_email,
                        copy_subject,
                        body,
                        format_outbound_message_id(thread.ticket_id, comment.id, &reply_domain),
                        in_reply_to,
                        references,
                        headers_json.clone(),
                    );
                    // One queue row per comment carries its id (a unique key);
                    // the other participants' copies don't.
                    if first.is_some() {
                        new_row.comment_id = None;
                    }
                    let row =
                        crate::repository::outbound_emails::enqueue_or_suppress(conn, new_row)
                            .map_err(|e| {
                                diesel::result::Error::QueryBuilderError(e.to_string().into())
                            })?;
                    hold_if_watching(conn, row.id, to_uuid, &ticket);
                    first.get_or_insert(row.id);
                }
                Ok::<_, diesel::result::Error>(first.map(|id| (id, thread.ticket_id)))
            },
        );

        match result {
            Ok(Some((queue_id, ticket_id))) => {
                tracing::debug!(
                    queue_id,
                    ticket_id,
                    comment_id = comment.id,
                    "channel relay: enqueued for outbound dispatch"
                );
            }
            Ok(None) => {
                // skipped or bad-config — already logged inside the closure
            }
            Err(e) => {
                warn!(
                    error = %e,
                    comment_id = comment.id,
                    "channel relay: enqueue failed; comment saved but no reply sent"
                );
            }
        }
    });
}

/// Close a reply to the requester with a way back to the request: a "View
/// your request" link (signed in on hosted). A reply sent with no email channel
/// also says that email replies don't reach the team, since there is nowhere
/// for them to land. Unchanged when there's no requester or link base.
pub(crate) fn with_request_link(
    conn: &mut DbConnection,
    ticket: &crate::models::Ticket,
    recipient: Option<uuid::Uuid>,
    mut body: super::reply_body::ReplyBody,
    replies_are_lost: bool,
) -> super::reply_body::ReplyBody {
    let Some(requester) = recipient else {
        return body;
    };
    let Some(url) = crate::utils::portal_ticket_link::view_request_url(
        conn,
        ticket.workspace_id,
        requester,
        ticket.id,
    ) else {
        return body;
    };
    let locale = crate::repository::user_locale::resolve_effective_locale(conn, requester);
    let label = crate::utils::i18n::tr(&locale, "reply-email-view-request");
    let url_attr = crate::utils::email::escape_html(&url);
    if replies_are_lost {
        let note = crate::utils::i18n::tr(&locale, "reply-email-reply-elsewhere");
        body.text = format!("{}\n\n{note}\n{url}", body.text);
        body.html = format!(
            "{}<p>{} <a href=\"{url_attr}\">{}</a></p>",
            body.html,
            crate::utils::email::escape_html(&note),
            crate::utils::email::escape_html(&label),
        );
    } else {
        body.text = format!("{}\n\n{label}: {url}", body.text);
        body.html = format!(
            "{}<p><a href=\"{url_attr}\">{}</a></p>",
            body.html,
            crate::utils::email::escape_html(&label),
        );
    }
    body
}

/// The workspace's anti-phishing note, when it has one on. A reply leaves
/// under the workspace's own identity, so the note names that domain.
pub(crate) fn reply_security_note(conn: &mut DbConnection) -> Option<String> {
    let settings = crate::repository::site_settings::get_site_settings(conn).ok()?;
    crate::utils::email_branding::security_note(
        conn,
        &settings,
        "",
        crate::utils::email_branding::SentFrom::Workspace,
    )
}

/// Close a reply with the security note: one small line after the signature
/// and the request link. It sets no colour, so it follows the mail app's
/// theme, dark mode included.
pub(crate) fn with_security_note(
    body: super::reply_body::ReplyBody,
    note: Option<&str>,
) -> super::reply_body::ReplyBody {
    match note {
        Some(note) => body.append(
            &format!(
                r#"<p style="font-size:12px;line-height:1.5;">{}</p>"#,
                crate::utils::email::escape_html(note)
            ),
            &format!("\n\n{note}"),
        ),
        None => body,
    }
}

/// How many earlier emails a reply lists in `References`.
const THREAD_DEPTH: i64 = 20;

/// `In-Reply-To` and `References` for a reply to `recipient` about the ticket:
/// the latest email in their thread, and up to [`THREAD_DEPTH`] of them. The
/// thread is the mail they were sent about it and the mail it received.
pub(crate) fn thread_headers_for(
    conn: &mut DbConnection,
    ticket_id: i32,
    recipient: &str,
) -> diesel::QueryResult<(Option<String>, Vec<String>)> {
    let earlier = crate::repository::outbound_emails::thread_message_ids(
        conn,
        ticket_id,
        recipient,
        THREAD_DEPTH,
    )?;
    Ok(thread_headers(&earlier))
}

/// `In-Reply-To` and `References` for an email following `earlier` (stored
/// Message-IDs, oldest first): the latest one, and all of them, each in
/// angle brackets as the headers carry them.
fn thread_headers(earlier: &[String]) -> (Option<String>, Vec<String>) {
    let bracketed: Vec<String> = earlier
        .iter()
        .map(|id| id.trim().trim_start_matches('<').trim_end_matches('>'))
        .filter(|id| !id.is_empty())
        .map(|id| format!("<{id}>"))
        .collect();
    (bracketed.last().cloned(), bracketed)
}

/// The queue row for a reply to the requester. Agent replies are conversation
/// mail: workspace identity, but transactional (no List-Unsubscribe on a human
/// reply).
#[allow(clippy::too_many_arguments)]
fn reply_row(
    channel_id: Option<i32>,
    ticket_id: i32,
    comment: &crate::models::Comment,
    recipient: String,
    subject: String,
    body: super::reply_body::ReplyBody,
    message_id: String,
    in_reply_to: Option<String>,
    references: Vec<String>,
    headers_json: serde_json::Value,
) -> crate::models::NewOutboundEmail {
    crate::models::NewOutboundEmail {
        channel_id,
        ticket_id: Some(ticket_id),
        comment_id: Some(comment.id),
        recipient,
        subject,
        body_text: body.text,
        body_html: Some(body.html),
        message_id,
        in_reply_to,
        references_list: references.into_iter().map(Some).collect(),
        headers_json,
        correlation_id: None,
        idempotency_key: None,
        sender_identity: crate::models::outbound_email_sender_identity::WORKSPACE.to_string(),
        mail_class: crate::models::outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

#[cfg(test)]
mod tests {
    //! The dispatcher is exercised via the end-to-end relay tests
    //! (task #23). Pure unit coverage here would require stubbing the
    //! SMTP send path, which the existing `email::tests` already do at
    //! the message-build level — duplicating that without real SMTP
    //! wouldn't add signal.
    //!
    //! What we *can* cover cheaply is the error branch: rejecting an
    //! unknown provider before any network work. This catches config
    //! typos in channel rows and keeps the dispatch function honest.

    use super::*;
    use crate::services::channels::{ExternalIdentity, OutboundContent};
    use crate::test_helpers::setup_test_connection;

    fn email_service_stub() -> Arc<EmailService> {
        Arc::new(EmailService::new(crate::utils::email::EmailConfig {
            smtp_host: String::new(),
            smtp_port: 587,
            smtp_username: String::new(),
            smtp_password: String::new(),
            from_name: String::new(),
            from_email: String::new(),
            enabled: false,
            security: crate::utils::email::SmtpSecurity::StartTls,
        }))
    }

    #[test]
    fn a_reply_closes_with_the_security_note_after_its_link() {
        let body = super::super::reply_body::ReplyBody {
            html: r#"<p>Fixed it.</p><p><a href="https://desk.test/r">View your request</a></p>"#
                .into(),
            text: "Fixed it.\n\nView your request: https://desk.test/r".into(),
        };
        let noted = with_security_note(
            body.clone(),
            Some("Acme <IT> only emails you from acme.test."),
        );
        assert_eq!(
            noted.html,
            format!(
                r#"{}<p style="font-size:12px;line-height:1.5;">Acme &lt;IT&gt; only emails you from acme.test.</p>"#,
                body.html
            )
        );
        assert_eq!(
            noted.text,
            format!("{}\n\nAcme <IT> only emails you from acme.test.", body.text)
        );

        let unchanged = with_security_note(body.clone(), None);
        assert_eq!((unchanged.html, unchanged.text), (body.html, body.text));
    }

    #[test]
    fn a_reply_follows_the_recipients_earlier_mail() {
        assert_eq!(thread_headers(&[]), (None, vec![]));
        assert_eq!(
            thread_headers(&["a@desk.test".into(), "<b@desk.test>".into()]),
            (
                Some("<b@desk.test>".to_string()),
                vec!["<a@desk.test>".to_string(), "<b@desk.test>".to_string()]
            )
        );
    }

    /// A reply through the workspace's email channel on a ticket no email
    /// opened: it follows the earlier reply, then the customer's email once
    /// one arrives. QA batch O: these went out with neither header.
    /// A copy that may not carry the ticket's text leaves the quoted history
    /// out (the customer's earlier words); a full copy quotes it.
    #[test]
    fn a_redacted_channel_copy_quotes_no_history() {
        use crate::test_helpers::TestFixtures;
        let mut conn = setup_test_connection();
        let channel = TestFixtures::create_channel(&mut conn, "email_managed");
        let customer = TestFixtures::create_user(&mut conn, "Customer", "user");
        let ticket = TestFixtures::create_ticket(&mut conn, "Refund", Some(customer.uuid), None);
        let earlier =
            TestFixtures::create_comment(&mut conn, ticket.id, customer.uuid, "quote-marker words");
        crate::repository::channels::record_message(
            &mut conn,
            crate::models::NewChannelMessage {
                channel_id: channel.id,
                external_id: "<earlier@customer.example>".into(),
                direction: crate::models::CHANNEL_DIRECTION_INBOUND.to_string(),
                ticket_id: Some(ticket.id),
                comment_id: Some(earlier.id),
                in_reply_to: None,
                from_address: Some("customer@example.com".into()),
                author_user_uuid: Some(customer.uuid),
                raw_metadata: None,
            },
        )
        .expect("inbound");
        let reply = TestFixtures::create_comment(&mut conn, ticket.id, customer.uuid, "On it");
        let base = super::super::reply_body::ReplyBody {
            html: "<p>On it</p>".into(),
            text: "On it".into(),
        };
        let copy = |conn: &mut crate::db::DbConnection, redacted: bool| {
            channel_copy_body(
                conn,
                &channel,
                &ticket,
                &reply,
                None,
                CopyText {
                    redacted,
                    by_token: false,
                },
                &base,
                None,
            )
        };
        let full = copy(&mut conn, false);
        assert!(full.text.contains("quote-marker words"), "{}", full.text);
        let redacted = copy(&mut conn, true);
        assert!(
            !redacted.text.contains("quote-marker words"),
            "{}",
            redacted.text
        );
        assert!(
            !redacted.html.contains("quote-marker words"),
            "{}",
            redacted.html
        );
    }

    #[test]
    fn a_reply_through_a_channel_follows_the_thread_so_far() {
        use crate::test_helpers::TestFixtures;
        use diesel::RunQueryDsl;
        let mut conn = setup_test_connection();
        let channel = TestFixtures::create_channel(&mut conn, "email_managed").id;
        let ticket = TestFixtures::create_ticket(&mut conn, "From the portal", None, None);

        assert_eq!(
            thread_headers_for(&mut conn, ticket.id, "req@example.com").unwrap(),
            (None, vec![]),
            "the first reply starts the thread"
        );

        let first = crate::repository::outbound_emails::enqueue(
            &mut conn,
            crate::models::NewOutboundEmail {
                channel_id: Some(channel),
                ticket_id: Some(ticket.id),
                comment_id: None,
                recipient: "Req@Example.com".into(),
                subject: "[#1] From the portal".into(),
                body_text: "First reply".into(),
                body_html: None,
                message_id: "reply-1@desk.test".into(),
                in_reply_to: None,
                references_list: vec![],
                headers_json: serde_json::json!({}),
                correlation_id: None,
                idempotency_key: None,
                sender_identity: crate::models::outbound_email_sender_identity::WORKSPACE
                    .to_string(),
                mail_class: crate::models::outbound_email_mail_class::TRANSACTIONAL.to_string(),
            },
        )
        .unwrap();
        diesel::sql_query(
            "UPDATE outbound_emails SET created_at = now() - interval '10 minutes' WHERE id = $1",
        )
        .bind::<diesel::sql_types::BigInt, _>(first.id)
        .execute(&mut conn)
        .unwrap();
        assert_eq!(
            thread_headers_for(&mut conn, ticket.id, "req@example.com").unwrap(),
            (
                Some("<reply-1@desk.test>".to_string()),
                vec!["<reply-1@desk.test>".to_string()]
            ),
        );

        channels_repo::record_message(
            &mut conn,
            crate::models::NewChannelMessage {
                channel_id: channel,
                external_id: "<answer@customer.test>".into(),
                direction: crate::models::CHANNEL_DIRECTION_INBOUND.into(),
                ticket_id: Some(ticket.id),
                comment_id: None,
                in_reply_to: Some("<reply-1@desk.test>".into()),
                from_address: Some("req@example.com".into()),
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();
        assert_eq!(
            thread_headers_for(&mut conn, ticket.id, "req@example.com").unwrap(),
            (
                Some("<answer@customer.test>".to_string()),
                vec![
                    "<reply-1@desk.test>".to_string(),
                    "<answer@customer.test>".to_string()
                ]
            ),
        );
    }

    #[tokio::test]
    async fn rejects_unknown_provider() {
        let mut conn = setup_test_connection();
        let channel = channels_repo::create(
            &mut conn,
            crate::models::NewChannel {
                provider: "slack".into(),
                name: "fake-slack".into(),
                enabled: true,
                config: serde_json::json!({}),
            },
        )
        .unwrap();

        let thread = ThreadContext {
            ticket_id: 1,
            ticket_number: 1,
            channel_id: channel.id,
            external_thread_id: None,
            recipient: ExternalIdentity {
                provider: "slack".into(),
                external_id: "U123".into(),
                display_name: "u".into(),
                known_email: None,
            },
            subject: None,
            references: vec![],
        };
        let content = OutboundContent {
            body_markdown: "hi".into(),
            body_html: None,
            attachments: vec![],
            external_id_hint: None,
        };

        // Pool is passed but unused — the unsupported-provider branch
        // short-circuits before any pool access. A separate pool keeps
        // the shared test-transaction from being exhausted.
        let pool = crate::test_helpers::setup_test_pool();
        let result = send_and_record(
            &channel,
            thread,
            content,
            1,
            email_service_stub(),
            pool,
            &mut conn,
        )
        .await;
        match result {
            Err(DispatchError::UnsupportedProvider(p)) => assert_eq!(p, "slack"),
            other => panic!("expected UnsupportedProvider, got {other:?}"),
        }
    }
}
