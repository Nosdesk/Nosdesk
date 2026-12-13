//! Enqueue transactional emails (password reset, invitation,
//! notification) onto the outbound queue rather than firing them
//! synchronously.
//!
//! These three sends are user-blocking and must not be lost on
//! a transient SMTP failure or a process restart. The Pass-1
//! outbound queue gives us retry-with-backoff, circuit breaker,
//! suppression-list integration, and bounce reconciliation; this
//! module just builds the right `NewOutboundEmail` for each
//! template and hands it to the queue with an idempotency key
//! that collapses re-enqueues from the same logical request.
//!
//! Why a free-standing module rather than methods on
//! `EmailService`: the existing `send_*_email` methods predate
//! the queue and do the SMTP send themselves. Keeping the
//! enqueue path here makes the cutover obvious in handlers
//! (callers that want at-least-once delivery call `enqueue_*`;
//! callers that genuinely want fire-and-forget still have the
//! old methods). Once the migration settles, the old async-send
//! methods become deprecated.
//!
//! Mail about a ticket goes through
//! [`ticket_mail_redaction`](crate::services::ticket_mail_redaction) before it
//! is queued: [`enqueue_notification`] and [`enqueue_participant_added`] here,
//! and the other sites listed on `repository::outbound_emails`.

use diesel::result::Error as DieselError;
use ring::digest;

use crate::db::DbConnection;
use crate::models::{
    outbound_email_mail_class, outbound_email_sender_identity, BugReport, NewOutboundEmail,
    OutboundEmail,
};
use crate::repository::outbound_emails;
use crate::utils::email::{EmailBranding, EmailService};

/// Generate a globally-unique Message-ID for a transactional send.
/// Domain is derived from `SMTP_FROM_EMAIL` (the address the email
/// will be sent from) so inbound bounce DSNs can correlate via
/// the same domain. A random tail keeps the ID unique even
/// when the idempotency key collapses a retry — the queue row
/// stamps the Message-ID at enqueue and reuses it on every send
/// attempt, so the recipient's MUA dedupes correctly.
fn make_message_id(prefix: &str, domain: &str) -> String {
    // 128 random bits: a reply naming it shows its sender received our mail
    // (`services::ticket_mail_redaction`), so it mustn't be guessable.
    let random: u128 = rand::random();
    format!("{prefix}.{random:032x}@{domain}")
}

/// Extract the domain part of `from_email`. Falls back to
/// `nosdesk.local` so Message-IDs always parse, even on a
/// misconfigured dev instance.
fn from_email_domain(svc: &EmailService) -> String {
    svc.config()
        .from_email
        .rsplit_once('@')
        .map(|(_, d)| d.to_string())
        .unwrap_or_else(|| "nosdesk.local".to_string())
}

/// SHA-256 of `input`, truncated to the first 16 hex chars (64
/// bits — plenty of entropy to avoid collisions across the
/// lifetime of any one transactional flow). Used to derive
/// idempotency keys from sensitive material (reset tokens,
/// invitation tokens) without persisting the raw value as the
/// key.
fn hash16(input: &str) -> String {
    let digest = digest::digest(&digest::SHA256, input.as_bytes());
    let bytes = digest.as_ref();
    let mut out = String::with_capacity(16);
    for &b in &bytes[..8] {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

/// Build the `NewOutboundEmail` row for a password-reset send
/// without touching the database. Split out from
/// `enqueue_password_reset` so the snapshot tests below can lock
/// the headers + idempotency-key + body shape in place without
/// needing a live connection.
pub fn prepare_password_reset(
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    reset_token: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> NewOutboundEmail {
    let (subject, body_html, body_text) =
        svc.compose_password_reset(user_name, reset_token, branding, locale);
    let message_id = make_message_id("password-reset", &from_email_domain(svc));

    // Auto-Submitted signals well-behaved auto-responders (out-of-
    // office, vacation mail) to ignore us, breaking mail loops
    // without affecting spam scoring (RFC 3834).
    let headers_json = serde_json::json!({
        "Auto-Submitted": "auto-generated",
    });

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: Some(body_html),
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json,
        correlation_id: None,
        idempotency_key: Some(format!("password_reset:{}", hash16(reset_token))),
        // Auth mail: pin the instance identity, never a tenant relay.
        sender_identity: outbound_email_sender_identity::PLATFORM.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Enqueue a password-reset email. Caller passes the raw reset
/// token; we derive an idempotency key from its hash so a network
/// blip between the handler and the DB doesn't deliver two
/// emails carrying the same link.
pub fn enqueue_password_reset(
    conn: &mut DbConnection,
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    reset_token: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> Result<OutboundEmail, DieselError> {
    let row = prepare_password_reset(svc, branding, recipient, user_name, reset_token, locale);
    outbound_emails::enqueue_idempotent(conn, row)
}

/// Build the `NewOutboundEmail` row for an invitation send.
/// See `prepare_password_reset` for the rationale.
pub fn prepare_invitation(
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    invitation_token: &str,
    invited_by: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> NewOutboundEmail {
    let (subject, body_html, body_text) =
        svc.compose_invitation(user_name, invitation_token, branding, invited_by, locale);
    let message_id = make_message_id("invitation", &from_email_domain(svc));
    let headers_json = serde_json::json!({
        "Auto-Submitted": "auto-generated",
    });

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: Some(body_html),
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json,
        correlation_id: None,
        idempotency_key: Some(format!("invitation:{}", hash16(invitation_token))),
        // Auth mail: pin the instance identity, never a tenant relay.
        sender_identity: outbound_email_sender_identity::PLATFORM.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Enqueue a user-invitation email. The key derives from the
/// invitation token, so admin "resend invitation" actions
/// (which mint a new token) produce a new send; idempotency only
/// catches enqueue retries inside one request.
pub fn enqueue_invitation(
    conn: &mut DbConnection,
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    invitation_token: &str,
    invited_by: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> Result<OutboundEmail, DieselError> {
    let row = prepare_invitation(
        svc,
        branding,
        recipient,
        user_name,
        invitation_token,
        invited_by,
        locale,
    );
    outbound_emails::enqueue_idempotent(conn, row)
}

/// The anonymous request form's confirmation email. Fixed text (nothing the
/// submitter typed), a "stop these emails" link that is also the
/// `List-Unsubscribe` one-click target, and a key prefix the per-recipient cap
/// counts (see [`GUEST_CONFIRMATION_KEY_PREFIX`]).
pub fn prepare_guest_confirmation(
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    invitation_token: &str,
    stop_url: Option<&str>,
) -> NewOutboundEmail {
    let (subject, body_html, body_text) =
        svc.compose_guest_ticket_confirmation(invitation_token, branding, stop_url);
    let message_id = make_message_id("guest-confirmation", &from_email_domain(svc));
    let mut headers = serde_json::json!({ "Auto-Submitted": "auto-generated" });
    // The worker turns this into `List-Unsubscribe` + one-click POST.
    if let Some(url) = stop_url {
        headers["List-Unsubscribe"] = serde_json::json!(url);
    }
    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: Some(body_html),
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json: headers,
        correlation_id: None,
        idempotency_key: Some(format!(
            "{GUEST_CONFIRMATION_KEY_PREFIX}{}",
            hash16(invitation_token)
        )),
        sender_identity: outbound_email_sender_identity::PLATFORM.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Idempotency-key prefix of guest confirmation emails, which the
/// per-recipient cap counts. Also written into
/// `outbound_emails::count_first_contact_confirmations_since` and its partial
/// index; change all three together.
pub const GUEST_CONFIRMATION_KEY_PREFIX: &str = "guest-confirmation:";

/// Condense a bug report's client breadcrumb trail (JSONB array of
/// `{category, ts, summary}`) into a readable plain-text block for the
/// ops alert. Anything malformed is skipped rather than dumped raw.
fn summarise_breadcrumbs(value: &serde_json::Value) -> String {
    let lines: Vec<String> = value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| {
            let cat = b.get("category")?.as_str()?;
            let summary = b.get("summary")?.as_str()?;
            Some(format!("  [{cat}] {summary}"))
        })
        .collect();
    if lines.is_empty() {
        "  (none)".to_string()
    } else {
        lines.join("\n")
    }
}

/// Build the ops-alert email for a submitted bug report. Internal
/// operational mail — it goes to the operator (`NOSDESK_OPS_EMAIL`), not a
/// user — so it skips branding/i18n and just formats the report plus a
/// log-query pointer (`correlation_id` + `session_id`) so the operator can
/// jump straight to the request's wide-event log line. Sent from the PLATFORM
/// identity, TRANSACTIONAL class (operational, never opt-out-able). Idempotency
/// keyed on the report id so a re-enqueue can't double-send.
pub fn prepare_bug_report_alert(
    ops_recipient: &str,
    report: &BugReport,
    correlation_id: Option<uuid::Uuid>,
) -> NewOutboundEmail {
    let from_domain = std::env::var("SMTP_FROM_EMAIL")
        .ok()
        .and_then(|e| e.rsplit_once('@').map(|(_, d)| d.to_string()))
        .unwrap_or_else(|| "nosdesk.local".to_string());
    let message_id = make_message_id("bug-report", &from_domain);

    let what = match report.kind.as_str() {
        crate::models::feedback_kind::FEATURE => "Feature request",
        crate::models::feedback_kind::HELP => "Help request",
        _ => "Bug report",
    };
    let subject = format!(
        "[Nosdesk] {what} #{} (workspace {})",
        report.id, report.workspace_id
    );

    let reporter = report
        .user_uuid
        .map(|u| u.to_string())
        .unwrap_or_else(|| "anonymous".to_string());
    let correlation = correlation_id
        .map(|c| c.to_string())
        .unwrap_or_else(|| "-".to_string());
    let viewport = report
        .viewport
        .as_ref()
        .map(|v| v.to_string())
        .unwrap_or_else(|| "-".to_string());

    let body_text = format!(
        "{lead}\n\n\
         Report:      #{id}\n\
         Workspace:   {ws}\n\
         Reporter:    {reporter}\n\
         Build:       {build}\n\
         URL:         {url}\n\
         Occurred:    {occurred}\n\
         Received:    {received}\n\
         User-Agent:  {ua}\n\
         Viewport:    {viewport}\n\n\
         Searched:    {query}\n\n\
         Description:\n{desc}\n\n\
         Breadcrumbs:\n{breadcrumbs}\n\n\
         --- log pointer ---\n\
         correlation_id={correlation}  session_id={session}  workspace_id={ws}\n",
        id = report.id,
        ws = report.workspace_id,
        build = report.build_sha,
        lead = match report.kind.as_str() {
            crate::models::feedback_kind::FEATURE => "Someone requested a feature.",
            crate::models::feedback_kind::HELP => "Someone asked for help.",
            _ => "Someone reported a problem.",
        },
        url = report.url.as_deref().unwrap_or("-"),
        query = report.query.as_deref().unwrap_or("-"),
        occurred = report.occurred_at.to_rfc3339(),
        received = report.received_at.to_rfc3339(),
        ua = report.user_agent.as_deref().unwrap_or("-"),
        desc = report.description,
        breadcrumbs = summarise_breadcrumbs(&report.breadcrumbs),
        session = report.session_id,
    );

    let headers_json = serde_json::json!({ "Auto-Submitted": "auto-generated" });

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: ops_recipient.to_string(),
        subject,
        body_text,
        body_html: None,
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json,
        correlation_id,
        idempotency_key: Some(format!("bug_report_alert:{}", report.id)),
        sender_identity: outbound_email_sender_identity::PLATFORM.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Enqueue the ops alert for a persisted bug report. Best-effort at the call
/// site: the report is already durable, so a failed enqueue must not fail the
/// user's request.
pub fn enqueue_bug_report_alert(
    conn: &mut DbConnection,
    ops_recipient: &str,
    report: &BugReport,
    correlation_id: Option<uuid::Uuid>,
) -> Result<OutboundEmail, DieselError> {
    let row = prepare_bug_report_alert(ops_recipient, report, correlation_id);
    outbound_emails::enqueue_idempotent(conn, row)
}

/// Build the email that tells a person their request was answered: the
/// answer, the release it shipped in when it did, what they asked, and a link
/// to Your requests. From the PLATFORM identity (Nosdesk on Cloud, the
/// server's own identity self-hosted), TRANSACTIONAL: it answers something the
/// person sent, so notification preferences don't withhold it. The key
/// collapses a retried write; a new answer or state is a new key.
pub fn prepare_feedback_answer(
    recipient: &str,
    report: &BugReport,
    locale: &unic_langid::LanguageIdentifier,
    requests_url: &str,
    hosted: bool,
    security_note: Option<&str>,
) -> NewOutboundEmail {
    use crate::utils::i18n::tr_with;

    let from_domain = std::env::var("SMTP_FROM_EMAIL")
        .ok()
        .and_then(|e| e.rsplit_once('@').map(|(_, d)| d.to_string()))
        .unwrap_or_else(|| "nosdesk.local".to_string());
    let message_id = make_message_id("feedback-answer", &from_domain);

    let who = if hosted { "hosted" } else { "self-hosted" };
    let kind_args = [("kind", report.kind.clone().into()), ("from", who.into())];
    let subject = tr_with(locale, "feedback-answer-subject", &kind_args);
    let mut parts: Vec<String> = Vec::new();
    if let (crate::models::feedback_state::SHIPPED, Some(release)) =
        (report.state.as_str(), report.release_version.as_deref())
    {
        parts.push(tr_with(
            locale,
            "feedback-answer-shipped-in",
            &[("release", release.to_string().into())],
        ));
    } else if report.state == crate::models::feedback_state::SHIPPED {
        parts.push(tr_with(locale, "feedback-answer-shipped", &[]));
    }
    if let Some(answer) = report.answer.as_deref() {
        parts.push(answer.to_string());
    }
    if let Some(link) = report.link.as_deref() {
        parts.push(link.to_string());
    }
    let quoted = report
        .description
        .lines()
        .map(|l| format!("> {l}"))
        .collect::<Vec<_>>()
        .join("\n");
    parts.push(format!(
        "{}\n{quoted}",
        tr_with(locale, "feedback-answer-you-asked", &kind_args)
    ));
    parts.push(tr_with(
        locale,
        "feedback-answer-view",
        &[("url", requests_url.to_string().into())],
    ));
    if let Some(note) = security_note {
        parts.push(note.to_string());
    }
    let body_text = parts.join("\n\n");

    // The change's own times are in it, so going back to an earlier state
    // and answer is a new change that mails again.
    let fingerprint = hash16(&format!(
        "{}|{}|{}|{}|{}",
        report.state,
        report.answer.as_deref().unwrap_or_default(),
        report.release_version.as_deref().unwrap_or_default(),
        report
            .state_changed_at
            .map(|t| t.to_rfc3339())
            .unwrap_or_default(),
        report
            .answered_at
            .map(|t| t.to_rfc3339())
            .unwrap_or_default()
    ));

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: None,
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json: serde_json::json!({ "Auto-Submitted": "auto-generated" }),
        correlation_id: None,
        idempotency_key: Some(format!("feedback_answer:{}:{fingerprint}", report.id)),
        sender_identity: outbound_email_sender_identity::PLATFORM.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Build the notification-DIGEST email: a plain summary of one workspace's
/// notifications that a user set to `email` = `digest`, sent once per digest
/// run. WORKSPACE sender identity, NOTIFICATION mail class (opt-out-able,
/// unlike transactional mail). `titles` is one line per batched notification;
/// `app_name` and `security_note` are the workspace's own. No idempotency key:
/// the digest is time-windowed and de-duplicated by marking the source rows
/// email-delivered, so it's enqueued via `enqueue_or_suppress`.
pub fn prepare_notification_digest(
    recipient: &str,
    app_name: &str,
    locale: &unic_langid::LanguageIdentifier,
    base_url: &str,
    titles: &[String],
    security_note: Option<&str>,
) -> NewOutboundEmail {
    use crate::utils::i18n::tr_with;

    let from_domain = std::env::var("SMTP_FROM_EMAIL")
        .ok()
        .and_then(|e| e.rsplit_once('@').map(|(_, d)| d.to_string()))
        .unwrap_or_else(|| "nosdesk.local".to_string());
    let message_id = make_message_id("digest", &from_domain);

    let args = [
        ("app", app_name.to_string().into()),
        ("count", (titles.len() as i64).into()),
    ];
    let subject = tr_with(locale, "notif-digest-subject", &args);
    let intro = tr_with(locale, "notif-digest-intro", &args);
    let view = tr_with(
        locale,
        "notif-digest-view",
        &[("url", base_url.to_string().into())],
    );
    let list = titles
        .iter()
        .map(|t| format!("  • {t}"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut body_text = format!("{intro}\n\n{list}\n\n{view}");
    if let Some(note) = security_note {
        body_text = format!("{body_text}\n\n{note}");
    }

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: None,
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json: serde_json::json!({}),
        correlation_id: None,
        idempotency_key: None,
        sender_identity: outbound_email_sender_identity::WORKSPACE.to_string(),
        mail_class: outbound_email_mail_class::NOTIFICATION.to_string(),
    }
}

/// Build the `NewOutboundEmail` row for a customer-portal sign-in link.
/// Transactional auth mail (no unsubscribe), sent from the WORKSPACE identity
/// (the tenant's branded portal, falling back to the instance identity when the
/// workspace has no verified sending domain).
pub fn prepare_portal_magic_link(
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    magic_token: &str,
    code: Option<&str>,
    locale: &unic_langid::LanguageIdentifier,
) -> NewOutboundEmail {
    let (subject, body_html, body_text) =
        svc.compose_portal_magic_link(user_name, magic_token, code, branding, locale);
    let message_id = make_message_id("portal-signin", &from_email_domain(svc));
    let headers_json = serde_json::json!({
        "Auto-Submitted": "auto-generated",
    });

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: Some(body_html),
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json,
        correlation_id: None,
        idempotency_key: Some(format!("portal_magic_link:{}", hash16(magic_token))),
        sender_identity: outbound_email_sender_identity::WORKSPACE.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Enqueue a customer-portal sign-in email. The key derives from the token, so
/// a fresh sign-in request (new token) is a new send; idempotency only catches
/// enqueue retries inside one request.
pub fn enqueue_portal_magic_link(
    conn: &mut DbConnection,
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    magic_token: &str,
    code: Option<&str>,
    locale: &unic_langid::LanguageIdentifier,
) -> Result<OutboundEmail, DieselError> {
    let row = prepare_portal_magic_link(
        svc,
        branding,
        recipient,
        user_name,
        magic_token,
        code,
        locale,
    );
    outbound_emails::enqueue_idempotent(conn, row)
}

/// Tell someone a requester added them to a request. Transactional (they
/// didn't opt in to anything; it explains why replies will start arriving),
/// from the workspace identity. One per (ticket, person).
#[allow(clippy::too_many_arguments)]
pub fn enqueue_participant_added(
    conn: &mut DbConnection,
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    recipient_uuid: uuid::Uuid,
    adder_name: &str,
    ticket: &crate::models::Ticket,
    view_url: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> Result<OutboundEmail, DieselError> {
    let ticket_id = ticket.id;
    // The adder may be the requester: unless the recipient may see the
    // ticket's text, both their name and the title stay out.
    let redacted = crate::services::ticket_mail_redaction::ticket_mail_redaction(
        conn,
        ticket,
        crate::services::ticket_mail_redaction::Recipient::User(recipient_uuid),
    )
    .is_redacted();
    let (subject, body_html, body_text) = if redacted {
        svc.compose_participant_added_redacted(ticket.number, view_url, branding, locale)
    } else {
        svc.compose_participant_added(
            adder_name,
            ticket.number,
            &ticket.title,
            view_url,
            branding,
            locale,
        )
    };
    let row = NewOutboundEmail {
        channel_id: None,
        ticket_id: Some(ticket_id),
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: Some(body_html),
        message_id: make_message_id("participant", &from_email_domain(svc)),
        in_reply_to: None,
        references_list: vec![],
        headers_json: serde_json::json!({ "Auto-Submitted": "auto-generated" }),
        correlation_id: None,
        idempotency_key: Some(format!("participant_added:{ticket_id}:{recipient_uuid}")),
        sender_identity: outbound_email_sender_identity::WORKSPACE.to_string(),
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    };
    outbound_emails::enqueue_idempotent(conn, row)
}

/// Build the `NewOutboundEmail` row for an address-confirmation send.
/// See `prepare_password_reset` for the rationale.
pub fn prepare_email_verification(
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    verification_token: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> NewOutboundEmail {
    let (subject, body_html, body_text) =
        svc.compose_email_verification(user_name, recipient, verification_token, branding, locale);
    let message_id = make_message_id("email-verify", &from_email_domain(svc));
    let headers_json = serde_json::json!({
        "Auto-Submitted": "auto-generated",
    });

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject,
        body_text,
        body_html: Some(body_html),
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json,
        correlation_id: None,
        idempotency_key: Some(format!("email_verification:{}", hash16(verification_token))),
        sender_identity: outbound_email_sender_identity::WORKSPACE.to_string(),
        // TRANSACTIONAL, not a notification: this is the address proving
        // itself, so suppression preferences must not withhold it. A user who
        // muted notification mail still has to be able to confirm an address.
        mail_class: outbound_email_mail_class::TRANSACTIONAL.to_string(),
    }
}

/// Enqueue an address-confirmation email. The key derives from the token, so
/// a resend (new token) is a new send; idempotency only catches enqueue
/// retries inside one request.
pub fn enqueue_email_verification(
    conn: &mut DbConnection,
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    user_name: &str,
    verification_token: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> Result<OutboundEmail, DieselError> {
    let row = prepare_email_verification(
        svc,
        branding,
        recipient,
        user_name,
        verification_token,
        locale,
    );
    outbound_emails::enqueue_idempotent(conn, row)
}

/// Build the signed one-click unsubscribe URL for a notification email, on the
/// same origin as `cta_url` (the product app that serves the endpoint). `None`
/// when the recipient uuid or the CTA origin can't be parsed, or `JWT_SECRET`
/// is unset — the `List-Unsubscribe` header is then simply omitted.
fn unsubscribe_url(cta_url: &str, recipient_uuid: &str) -> Option<String> {
    let user = uuid::Uuid::parse_str(recipient_uuid).ok()?;
    let token = crate::utils::unsubscribe_token::sign(&user)?;
    let origin = url::Url::parse(cta_url)
        .ok()?
        .origin()
        .ascii_serialization();
    // `origin()` yields "null" for opaque / relative URLs; don't build a bad link.
    if origin == "null" {
        return None;
    }
    Some(format!("{origin}/api/public/unsubscribe?token={token}"))
}

/// Build the `NewOutboundEmail` row for a notification send.
/// See `prepare_password_reset` for the rationale.
#[allow(clippy::too_many_arguments)]
pub fn prepare_notification(
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    subject: &str,
    title: &str,
    body: &str,
    actor_name: &str,
    cta_url: &str,
    cta_label: Option<&str>,
    feedback: Option<&crate::utils::email::FeedbackLinks>,
    event_id: &str,
    recipient_uuid: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> NewOutboundEmail {
    let (body_html, body_text) = svc.compose_notification(
        title, body, actor_name, cta_url, cta_label, feedback, branding, locale,
    );
    let message_id = make_message_id("notify", &from_email_domain(svc));
    // Notification emails are system-generated but represent a
    // human-authored underlying event (a comment a person wrote).
    // The research recommendation is NOT to mark these
    // Auto-Submitted: doing so makes Gmail treat them as bot
    // traffic and reduces engagement scoring. Keep them
    // person-to-person-shaped.
    //
    // B2: notification mail is opt-out-able, so carry a one-click unsubscribe
    // URL. The endpoint lives on the same origin the CTA links to (the product
    // app), and the token is signed so the no-auth endpoint can trust it.
    let headers_json = match unsubscribe_url(cta_url, recipient_uuid) {
        Some(url) => serde_json::json!({ "List-Unsubscribe": url }),
        None => serde_json::json!({}),
    };

    NewOutboundEmail {
        channel_id: None,
        ticket_id: None,
        comment_id: None,
        recipient: recipient.to_string(),
        subject: subject.to_string(),
        body_text,
        body_html: Some(body_html),
        message_id,
        in_reply_to: None,
        references_list: vec![],
        headers_json,
        correlation_id: None,
        idempotency_key: Some(format!("notify:{event_id}:{recipient_uuid}")),
        // Notifications send from the workspace identity (fall back to the
        // instance identity when the workspace hasn't configured one).
        sender_identity: outbound_email_sender_identity::WORKSPACE.to_string(),
        mail_class: outbound_email_mail_class::NOTIFICATION.to_string(),
    }
}

/// The words of a notification email: its subject, heading, body and the
/// person it's from (empty for none).
#[derive(Debug, Clone)]
pub struct NotificationText {
    pub subject: String,
    pub title: String,
    pub body: String,
    pub actor_name: String,
}

/// Enqueue a ticket-activity notification email. The key includes
/// the recipient so multi-recipient fanout (a comment with N
/// watchers) produces N rows rather than collapsing; it also
/// includes the source event id so the same (event, recipient)
/// pair is exactly-once even across retries.
///
/// `redacted` is the same email naming its ticket by number alone, with the
/// ticket's id. It goes instead of `text` when
/// [`ticket_mail_redaction`](crate::services::ticket_mail_redaction) says the
/// recipient may not see the ticket's own text.
#[allow(clippy::too_many_arguments)]
pub fn enqueue_notification(
    conn: &mut DbConnection,
    svc: &EmailService,
    branding: &EmailBranding,
    recipient: &str,
    text: NotificationText,
    redacted: Option<(i32, NotificationText)>,
    cta_url: &str,
    cta_label: Option<&str>,
    feedback: Option<&crate::utils::email::FeedbackLinks>,
    event_id: &str,
    recipient_uuid: &str,
    locale: &unic_langid::LanguageIdentifier,
) -> Result<OutboundEmail, DieselError> {
    use crate::services::ticket_mail_redaction::{ticket_mail_redaction_by_id, Recipient};
    let text = match redacted {
        Some((ticket_id, redacted)) => {
            let to = match uuid::Uuid::parse_str(recipient_uuid) {
                Ok(uuid) => Recipient::User(uuid),
                Err(_) => Recipient::Address(recipient),
            };
            if ticket_mail_redaction_by_id(conn, ticket_id, to).is_redacted() {
                redacted
            } else {
                text
            }
        }
        None => text,
    };
    let row = prepare_notification(
        svc,
        branding,
        recipient,
        &text.subject,
        &text.title,
        &text.body,
        &text.actor_name,
        cta_url,
        cta_label,
        feedback,
        event_id,
        recipient_uuid,
        locale,
    );
    outbound_emails::enqueue_idempotent(conn, row)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::email::{EmailBranding, EmailConfig, EmailService, SmtpSecurity};
    use std::str::FromStr;
    use unic_langid::LanguageIdentifier;

    fn en_us() -> LanguageIdentifier {
        LanguageIdentifier::from_str("en-US").unwrap()
    }

    fn test_svc() -> EmailService {
        EmailService::new(EmailConfig {
            smtp_host: "smtp.example.com".into(),
            smtp_port: 587,
            smtp_username: "u".into(),
            smtp_password: "p".into(),
            from_name: "Nosdesk".into(),
            from_email: "noreply@nosdesk.test".into(),
            enabled: true,
            security: SmtpSecurity::StartTls,
        })
    }

    fn test_branding() -> EmailBranding {
        EmailBranding::new(
            "Nosdesk".to_string(),
            Some("#2563eb".to_string()),
            "https://desk.example.com".to_string(),
        )
    }

    #[test]
    fn digest_counts_its_notifications_and_ends_with_the_note() {
        let one = prepare_notification_digest(
            "a@example.com",
            "Acme IT",
            &en_us(),
            "https://desk.example.com",
            &["Printer on fire".to_string()],
            None,
        );
        assert_eq!(one.subject, "[Acme IT] 1 new notification");
        assert_eq!(
            one.body_text,
            "You have 1 new notification in Acme IT:\n\n  • Printer on fire\n\n\
             View them: https://desk.example.com"
        );

        let two = prepare_notification_digest(
            "a@example.com",
            "Acme IT",
            &LanguageIdentifier::from_str("fr-FR").unwrap(),
            "https://desk.example.com",
            &["Printer on fire".to_string(), "VPN down".to_string()],
            Some("Acme IT only emails you from desk.example.com."),
        );
        assert_eq!(two.subject, "[Acme IT] 2 nouvelles notifications");
        assert!(
            two.body_text
                .ends_with("\n\nAcme IT only emails you from desk.example.com."),
            "{}",
            two.body_text
        );
    }

    #[test]
    fn hash16_is_stable_and_short() {
        let h = hash16("hello");
        assert_eq!(h.len(), 16);
        assert_eq!(h, hash16("hello"));
        assert_ne!(h, hash16("world"));
    }

    #[test]
    fn hash16_only_returns_hex() {
        let h = hash16("any input string here");
        assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn message_id_is_unique_per_call() {
        let a = make_message_id("password-reset", "example.com");
        let b = make_message_id("password-reset", "example.com");
        assert_ne!(a, b, "random tail must keep IDs unique per call");
        assert!(a.starts_with("password-reset."));
        assert!(a.ends_with("@example.com"));
    }

    // ---------- snapshot assertions on transactional row shape ----------
    //
    // These tests lock the externally-visible properties of each
    // transactional email so the producer side of the queue can't
    // silently regress on deliverability fundamentals. Specifically:
    //   - hand-authored plain-text body present (so the SMTP send
    //     path can emit multipart/alternative; an empty text part
    //     scores as spam at Gmail/Yahoo)
    //   - branded HTML body with a preview-text (preheader) div so
    //     the inbox snippet isn't the raw "<!DOCTYPE html>..."
    //   - Auto-Submitted: auto-generated on system-shaped mail
    //     (password reset, invitation) per RFC 3834, but absent on
    //     notification mail (which represents a human event)
    //   - idempotency key namespaced and derived from a non-leaky
    //     token hash where a token is the source
    //   - channel_id is None (these aren't channel replies)
    //
    // List-Unsubscribe and dark-mode color-scheme meta land in
    // Phase 2 / 3 of the polish plan; assertions for those will
    // be added alongside their implementation.

    #[test]
    fn password_reset_row_has_loop_break_header_and_idempotency() {
        let row = prepare_password_reset(
            &test_svc(),
            &test_branding(),
            "alice@example.com",
            "Alice",
            "raw-token-abc123",
            &en_us(),
        );

        assert_eq!(row.recipient, "alice@example.com");
        assert!(
            row.channel_id.is_none(),
            "transactional rows have no channel"
        );
        assert!(row.subject.contains("Reset"));
        assert!(
            row.subject.contains("Nosdesk"),
            "subject should carry workspace name: {}",
            row.subject
        );

        assert_eq!(
            row.headers_json
                .get("Auto-Submitted")
                .and_then(|v| v.as_str()),
            Some("auto-generated"),
            "password reset must carry RFC 3834 loop-break header"
        );

        let key = row.idempotency_key.as_ref().expect("idempotency key set");
        assert!(key.starts_with("password_reset:"), "namespaced: {key}");
        assert!(
            !key.contains("raw-token-abc123"),
            "raw token must not appear in the key (privacy)"
        );

        assert!(row.message_id.starts_with("password-reset."));
        assert!(row.message_id.ends_with("@nosdesk.test"));

        let html = row.body_html.as_ref().expect("html body set");
        assert!(
            html.contains("display: none"),
            "preheader (hidden preview text) must be present"
        );
        assert!(html.contains("reset-password?token=raw-token-abc123"));
        assert!(html.contains("Alice"), "user name appears in greeting");

        assert!(!row.body_text.trim().is_empty(), "plain-text alt non-empty");
        assert!(
            row.body_text
                .contains("reset-password?token=raw-token-abc123"),
            "plain-text alt carries the link as a bare URL: {}",
            row.body_text
        );
        assert!(row.body_text.contains("Alice"));
    }

    #[test]
    fn mail_class_distinguishes_notification_from_transactional() {
        use crate::models::outbound_email_mail_class as mc;

        let reset = prepare_password_reset(
            &test_svc(),
            &test_branding(),
            "alice@example.com",
            "Alice",
            "tok",
            &en_us(),
        );
        let invite = prepare_invitation(
            &test_svc(),
            &test_branding(),
            "bob@example.com",
            "Bob",
            "tok",
            "Kyle",
            &en_us(),
        );
        let notify = prepare_notification(
            &test_svc(),
            &test_branding(),
            "carol@example.com",
            "subj",
            "title",
            "body",
            "Dave",
            "https://desk.example.com/tickets/1",
            None,
            None,
            "evt-1",
            "11111111-1111-1111-1111-111111111111",
            &en_us(),
        );

        // Auth mail is must-deliver; only the ticket-activity notification is the
        // opt-out-able class that will carry List-Unsubscribe (B2).
        assert_eq!(reset.mail_class, mc::TRANSACTIONAL);
        assert_eq!(invite.mail_class, mc::TRANSACTIONAL);
        assert_eq!(notify.mail_class, mc::NOTIFICATION);
    }

    #[test]
    fn invitation_row_has_loop_break_header_and_idempotency() {
        let row = prepare_invitation(
            &test_svc(),
            &test_branding(),
            "bob@example.com",
            "Bob",
            "invite-token-xyz",
            "Kyle",
            &en_us(),
        );

        assert!(row.channel_id.is_none());
        assert!(row.subject.contains("Invited"));

        assert_eq!(
            row.headers_json
                .get("Auto-Submitted")
                .and_then(|v| v.as_str()),
            Some("auto-generated"),
            "invitations must carry RFC 3834 loop-break header"
        );

        let key = row.idempotency_key.as_ref().expect("idempotency key set");
        assert!(key.starts_with("invitation:"));
        assert!(!key.contains("invite-token-xyz"));

        assert!(row.message_id.starts_with("invitation."));

        let html = row.body_html.as_ref().expect("html body set");
        assert!(html.contains("display: none"), "preheader present");
        assert!(html.contains("accept-invitation?token=invite-token-xyz"));
        assert!(html.contains("Bob"));
        assert!(html.contains("Kyle"), "inviter name appears");

        assert!(!row.body_text.trim().is_empty());
        assert!(row
            .body_text
            .contains("accept-invitation?token=invite-token-xyz"));
    }

    #[test]
    fn notification_row_omits_loop_break_header() {
        let row = prepare_notification(
            &test_svc(),
            &test_branding(),
            "carol@example.com",
            "[Nosdesk] New comment on: Printer fire",
            "New comment on: Printer fire",
            "It's still burning.",
            "Kyle",
            "https://desk.example.com/tickets/42",
            None,
            None,
            "notif-uuid-1",
            "user-uuid-9",
            &en_us(),
        );

        assert!(row.channel_id.is_none());
        assert_eq!(row.subject, "[Nosdesk] New comment on: Printer fire");

        // Notifications carry a real human event — sending Auto-
        // Submitted makes Gmail rank them as bot traffic.
        assert!(
            row.headers_json.get("Auto-Submitted").is_none(),
            "notification mail must NOT carry Auto-Submitted: {:?}",
            row.headers_json
        );

        let key = row.idempotency_key.as_ref().expect("idempotency key set");
        assert_eq!(key, "notify:notif-uuid-1:user-uuid-9");

        assert!(row.message_id.starts_with("notify."));

        let html = row.body_html.as_ref().expect("html body set");
        assert!(html.contains("display: none"), "preheader present");
        assert!(html.contains("https://desk.example.com/tickets/42"));
        assert!(html.contains("Kyle"), "actor name appears");
        assert!(
            html.contains("It&#x27;s still burning.") || html.contains("It's still burning."),
            "body content rendered (possibly HTML-escaped)"
        );

        assert!(!row.body_text.trim().is_empty());
        assert!(row.body_text.contains("It's still burning."));
        assert!(row
            .body_text
            .contains("https://desk.example.com/tickets/42"));
    }

    #[test]
    fn password_reset_idempotency_collapses_repeat_enqueues() {
        // Same token → same key. The DB unique index catches the
        // dupe; this just confirms the producer side hands the
        // queue identical keys for identical tokens.
        let r1 = prepare_password_reset(
            &test_svc(),
            &test_branding(),
            "alice@example.com",
            "Alice",
            "same-token",
            &en_us(),
        );
        let r2 = prepare_password_reset(
            &test_svc(),
            &test_branding(),
            "alice@example.com",
            "Alice",
            "same-token",
            &en_us(),
        );
        assert_eq!(r1.idempotency_key, r2.idempotency_key);
        // ...but message_id rotates so a retried send doesn't
        // confuse the recipient's MUA dedupe.
        assert_ne!(r1.message_id, r2.message_id);
    }

    #[test]
    fn bug_report_alert_row_shape() {
        let report = BugReport {
            id: 42,
            workspace_id: 7,
            user_uuid: Some(uuid::Uuid::from_u128(0x1234)),
            session_id: uuid::Uuid::from_u128(0x9999),
            description: "Save button does nothing on the ticket page".to_string(),
            url: Some("/tickets/100".to_string()),
            breadcrumbs: serde_json::json!([
                {"category": "route", "ts": 1, "summary": "/tickets"},
                {"category": "api", "ts": 2, "summary": "GET /api/tickets/100"}
            ]),
            build_sha: "abc123def456".to_string(),
            user_agent: Some("Mozilla/5.0".to_string()),
            viewport: Some(serde_json::json!({ "w": 1440, "h": 900 })),
            occurred_at: chrono::DateTime::parse_from_rfc3339("2026-07-04T00:00:00Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
            received_at: chrono::DateTime::parse_from_rfc3339("2026-07-04T00:00:05Z")
                .unwrap()
                .with_timezone(&chrono::Utc),
            kind: "problem".to_string(),
            query: None,
            state: "received".to_string(),
            state_changed_at: None,
            answer: None,
            answered_at: None,
            link: None,
            release_version: None,
        };
        let correlation = uuid::Uuid::from_u128(0xABCD);
        let row = prepare_bug_report_alert("ops@nosdesk.com", &report, Some(correlation));

        // Operational mail: platform identity, transactional class, one send
        // per report (idempotency keyed on the id), correlation preserved.
        assert_eq!(row.recipient, "ops@nosdesk.com");
        assert_eq!(
            row.sender_identity,
            outbound_email_sender_identity::PLATFORM
        );
        assert_eq!(row.mail_class, outbound_email_mail_class::TRANSACTIONAL);
        assert_eq!(row.idempotency_key.as_deref(), Some("bug_report_alert:42"));
        assert_eq!(row.correlation_id, Some(correlation));
        assert!(row.body_html.is_none(), "ops mail is plain text");

        // Subject is triage-at-a-glance.
        assert!(row.subject.contains("#42"), "subject: {}", row.subject);
        assert!(
            row.subject.contains("workspace 7"),
            "subject: {}",
            row.subject
        );

        // Body carries the operator-actionable content + a log pointer, with the
        // breadcrumb trail summarised rather than dumped as raw JSON.
        assert!(row.body_text.contains("Save button does nothing"));
        assert!(row.body_text.contains("abc123def456"));
        assert!(row.body_text.contains(&correlation.to_string()));
        assert!(row.body_text.contains(&report.session_id.to_string()));
        assert!(row.body_text.contains("[api] GET /api/tickets/100"));
    }

    fn answered_feature() -> BugReport {
        BugReport {
            id: 9,
            workspace_id: 3,
            user_uuid: Some(uuid::Uuid::from_u128(0x77)),
            session_id: uuid::Uuid::from_u128(0x88),
            description: "A customer satisfaction survey\nafter each ticket".to_string(),
            url: None,
            breadcrumbs: serde_json::json!([]),
            build_sha: "1.2.0".to_string(),
            user_agent: None,
            viewport: None,
            occurred_at: chrono::Utc::now(),
            received_at: chrono::Utc::now(),
            kind: "feature".to_string(),
            query: Some("csat".to_string()),
            state: "shipped".to_string(),
            state_changed_at: Some(chrono::Utc::now()),
            answer: Some("It is in Settings, Surveys.".to_string()),
            answered_at: Some(chrono::Utc::now()),
            link: None,
            release_version: Some("1.2.1".to_string()),
        }
    }

    #[test]
    fn feedback_answer_row_shape() {
        let report = answered_feature();
        let row = prepare_feedback_answer(
            "dana@example.com",
            &report,
            &en_us(),
            "https://desk.example.com/help",
            true,
            Some("Note"),
        );
        assert_eq!(row.recipient, "dana@example.com");
        assert_eq!(
            row.sender_identity,
            outbound_email_sender_identity::PLATFORM
        );
        assert_eq!(row.mail_class, outbound_email_mail_class::TRANSACTIONAL);
        assert!(row.body_text.contains("It is in Settings, Surveys."));
        assert!(row.body_text.contains("1.2.1"), "{}", row.body_text);
        assert!(row.body_text.contains("> A customer satisfaction survey"));
        assert!(row.body_text.contains("https://desk.example.com/help"));
        assert!(row.body_text.contains("Note"));
        assert!(!row.subject.contains('{'), "subject: {}", row.subject);

        // A retry of the same answer is the same key; a new answer is not.
        let again = prepare_feedback_answer(
            "dana@example.com",
            &report,
            &en_us(),
            "https://desk.example.com/help",
            true,
            None,
        );
        assert_eq!(row.idempotency_key, again.idempotency_key);
        let mut edited = report.clone();
        edited.answer = Some("It is in Settings, Surveys, on the Pro plan.".to_string());
        let changed = prepare_feedback_answer(
            "dana@example.com",
            &edited,
            &en_us(),
            "https://desk.example.com/help",
            true,
            None,
        );
        assert_ne!(row.idempotency_key, changed.idempotency_key);
    }

    #[test]
    fn feedback_answer_mail_renders_in_every_shipped_locale() {
        for tag in ["en-US", "fr-FR", "nl-NL"] {
            let locale = LanguageIdentifier::from_str(tag).unwrap();
            for kind in ["problem", "feature", "help"] {
                for hosted in [true, false] {
                    let mut report = answered_feature();
                    report.kind = kind.to_string();
                    let row = prepare_feedback_answer(
                        "dana@example.com",
                        &report,
                        &locale,
                        "https://desk.example.com/help",
                        hosted,
                        None,
                    );
                    let at = format!("{tag} {kind} hosted={hosted}");
                    if tag != "en-US" {
                        let english = prepare_feedback_answer(
                            "dana@example.com",
                            &report,
                            &en_us(),
                            "https://desk.example.com/help",
                            hosted,
                            None,
                        );
                        assert_ne!(row.subject, english.subject, "{at} is translated");
                    }
                    assert!(
                        !row.subject.is_empty()
                            && !row.subject.contains('{')
                            && !row.subject.starts_with("feedback-answer"),
                        "{at} subject: {}",
                        row.subject
                    );
                    assert!(
                        !row.body_text.contains("feedback-answer-"),
                        "{at} body: {}",
                        row.body_text
                    );
                }
            }
        }
    }
}
