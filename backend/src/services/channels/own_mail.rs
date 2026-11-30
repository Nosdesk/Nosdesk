//! Holding our own mail when a mailbox sends it back.
//!
//! A customer's mail server that forwards a mailbox we email (an owner's own
//! inbox, or our sending address itself) into one of our channels hands us our
//! notifications as if someone had written in. Each would open a ticket for a
//! "requester" at our own address, and every update to that ticket would mail
//! the address again. Notification mail carries no `Auto-Submitted` (see
//! `transactional_email::prepare_notification`), so the RFC 3834 loop filter
//! never sees it. Two checks here close the loop instead:
//!
//! 1. **The origin marker.** Every message we send carries a signed
//!    `X-Nosdesk-Origin` (`utils::mail_origin`). One that verifies under this
//!    deployment's key and names the receiving workspace, or names no
//!    workspace (the instance's own mail), is held. A valid marker naming
//!    another workspace only says the mail isn't this workspace's loop: the
//!    message goes on to the checks below as if it carried no marker, the
//!    own-address and DMARC holds included. An invalid or foreign signature
//!    is ignored.
//! 2. **Our own sending address.** Mail whose `From` is one of the addresses
//!    the workspace sends from ([`sending_addresses`]) is held, unless a
//!    forwarder rewrote `From` to that address and names the original sender
//!    (`X-Original-From`, or a Google Groups style "X via Y" with a `Reply-To`
//!    elsewhere). That mail is attributed to the original sender as an
//!    [`AttributedSender`]: unauthenticated and requester only. A channel's
//!    mailbox is ours even when a staff member signs in with it (design
//!    3.10). A sending address a staff member holds as their own mailbox is
//!    theirs, not ours (3.10, decided 2026-11-30): their mail From it opens a
//!    ticket, and only the marker holds our notifications come back.
//!
//! A held message is recorded on the channel (see [`record_hold`]) with its
//! raw message, so an admin can see it and process it anyway. Processing it
//! anyway skips the marker hold and nothing else ([`screen_release`]): a
//! forwarder's rewrite is still attributed to the original sender, and a
//! message the `From` checks would hold is refused, so our own address never
//! becomes a requester.
//!
//! The same address set keeps our own address out of the people an inbound
//! message can create or add: the tech-forward attribution and the copied
//! participants skip it.

use diesel::QueryResult;
use serde_json::json;

use crate::db::DbConnection;
use crate::models::{Channel, ChannelMessage, User};
use crate::services::channels::{ExternalIdentity, InboundMessage, SenderAuth};
use crate::services::outbound_email::OutboundEmailResolver;

/// Why a message was held. The code is stored on the held record and keyed in
/// the admin view's copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoldReason {
    /// Carries this workspace's (or the instance's) origin marker.
    OriginMarker,
    /// `From` is one of the workspace's sending addresses.
    OwnAddress,
    /// `From` is one of our addresses and failed DMARC: someone forging it.
    OwnAddressDmarcFail,
    /// A forwarder's header names a staff member or a verified account.
    ClaimsAccount,
}

impl HoldReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::OriginMarker => "origin_marker",
            Self::OwnAddress => "own_address",
            Self::OwnAddressDmarcFail => "own_address_dmarc_fail",
            Self::ClaimsAccount => "claims_account",
        }
    }
}

/// A sender named only by a forwarder's header (`X-Original-From`, or the
/// `Reply-To` of an "X via Y" rewrite). Nothing authenticates that header, so
/// this sender is a requester and nothing more: identity resolution takes it
/// through [`resolve_attributed`], which never yields a staff or verified
/// account, and never treats the mail as a tech forward. Only this module can
/// make one.
#[derive(Debug, Clone)]
pub struct AttributedSender {
    identity: ExternalIdentity,
}

impl AttributedSender {
    pub fn identity(&self) -> &ExternalIdentity {
        &self.identity
    }
}

/// What the pipeline does with an inbound message.
#[derive(Debug, Clone)]
pub enum Screen {
    /// Not ours: process it.
    Pass,
    /// Our own mail come back: record it, create nothing.
    Hold(HoldReason),
    /// A forwarder rewrote `From` to our address; this is who wrote it.
    Attribute(AttributedSender),
}

/// Every address that is `workspace_id`'s own, lowercased: its `ours` rows
/// (`repository::addresses`: a channel's mailbox, its sending identity) and
/// the addresses its mail can leave from now, which come from configuration:
/// the one the queue worker would send from (the workspace's own identity
/// when it can send, else the managed or env one), its managed address on
/// hosted, and the instance identity (the From of platform mail about the
/// workspace). A channel's mailbox is ours even when a person holds it as
/// their own sign-in, and mail From it is held as a loop; a sending address a
/// staff member holds as their own mailbox is theirs (design 3.10, decided
/// 2026-11-30), and only the origin marker holds a loop on it.
///
/// `resolver` is the pipeline's; without one the process-wide resolver is used,
/// so a missing handle never turns the check off in a running server.
pub fn sending_addresses(
    conn: &mut DbConnection,
    workspace_id: i32,
    resolver: Option<&OutboundEmailResolver>,
) -> QueryResult<Vec<String>> {
    let process = match resolver {
        Some(_) => None,
        None => crate::services::outbound_email::process_resolver(),
    };
    let resolver = resolver.or(process.as_deref());

    // The addresses the workspace sends from: its sending identity's row and
    // the configured ones. One a staff member holds as their own mailbox is
    // theirs, not ours (design 3.10, decided 2026-11-30, keeping the 1.1.12
    // rule): their mail From it opens tickets, and the origin marker alone
    // holds our notifications come back.
    let mut sending: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for o in crate::repository::addresses::ours(conn, workspace_id)? {
        if o.source == "sending_identity" {
            sending.push(o.email);
        } else {
            out.push(o.email);
        }
    }
    sending.extend(configured_addresses(conn, workspace_id, resolver)?);
    for address in sending {
        if !crate::repository::addresses::is_staff_own_address(conn, workspace_id, &address)? {
            out.push(address);
        }
    }
    let mut out: Vec<String> = out
        .into_iter()
        .map(|a| a.trim().to_ascii_lowercase())
        .filter(|a| a.contains('@'))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/// The addresses `workspace_id`'s mail leaves from by configuration (see
/// [`sending_addresses`]).
fn configured_addresses(
    conn: &mut DbConnection,
    workspace_id: i32,
    resolver: Option<&OutboundEmailResolver>,
) -> QueryResult<Vec<String>> {
    let mut out = Vec::new();
    if let Some(resolver) = resolver {
        out.extend(resolver.workspace_from_address(conn, workspace_id)?);
        out.extend(
            resolver
                .platform()
                .map(|svc| svc.config().from_email.clone()),
        );
    }
    if let Some(domain) = crate::utils::tenant_origin::tenant_domain() {
        if let Some(ws) = crate::repository::workspaces::find_by_id(conn, workspace_id)? {
            out.push(crate::utils::tenant_origin::managed_email_address(
                &ws.slug, &domain,
            ));
        }
    }
    Ok(out)
}

/// Record the addresses `workspace_id`'s mail leaves from by configuration
/// as its own (`ours` rows), so the workspace's records say so too: a person
/// holding one keeps it until an admin decides, which is logged. At startup
/// and when the sending identity changes. Never fails on a collision.
pub fn record_configured_addresses(
    conn: &mut DbConnection,
    workspace_id: i32,
    resolver: Option<&OutboundEmailResolver>,
) -> QueryResult<()> {
    let process = match resolver {
        Some(_) => None,
        None => crate::services::outbound_email::process_resolver(),
    };
    let resolver = resolver.or(process.as_deref());
    let addresses = configured_addresses(conn, workspace_id, resolver)?;
    crate::repository::addresses::sync_ours(conn, workspace_id, "sending", &addresses)
}

/// Whether `email` names an identity worth claiming in `workspace_id`: one
/// the workspace maps to an account or to a contact it proved or vouched for
/// (`addresses::Party::is_trusted`), or an account of the workspace that
/// proved it as its own (D8).
fn names_an_account(conn: &mut DbConnection, workspace_id: i32, email: &str) -> QueryResult<bool> {
    Ok(
        crate::repository::addresses::resolve_inbound(conn, workspace_id, email)?
            .is_some_and(|p| p.is_trusted()),
    )
}

/// Whether `address` is one of `own` (from [`sending_addresses`]).
pub fn is_own(own: &[String], address: &str) -> bool {
    let address = address.trim();
    own.iter().any(|a| a.eq_ignore_ascii_case(address))
}

/// `recipients` without the workspace's own addresses, for the copied
/// participants.
pub fn without_own(recipients: &[String], own: &[String]) -> Vec<String> {
    recipients
        .iter()
        .filter(|r| !is_own(own, r))
        .cloned()
        .collect()
}

/// Decide whether `msg`, arriving on `channel`, is our own mail come back.
pub fn screen(
    conn: &mut DbConnection,
    channel: &Channel,
    msg: &InboundMessage,
    own: &[String],
) -> QueryResult<Screen> {
    let key = crate::utils::mail_origin::key();
    let origins: Vec<_> = key
        .iter()
        .flat_map(|key| {
            msg.loop_markers
                .origin_markers
                .iter()
                .filter_map(|v| crate::utils::mail_origin::verify_with(key, v))
        })
        .collect();
    if !origins.is_empty() {
        let workspace = crate::repository::workspaces::uuid_for_id(conn, channel.workspace_id)?;
        if origins
            .iter()
            .any(|o| o.workspace.is_none() || o.workspace == workspace)
        {
            return Ok(Screen::Hold(HoldReason::OriginMarker));
        }
        // Only other workspaces' markers: not our loop, and nothing more. The
        // `From` checks run as if the message carried no marker.
    }
    screen_from(conn, channel, msg, own)
}

/// [`screen`] for a held message an admin processes anyway: the origin marker
/// hold is skipped, and only it. A rewrite is still attributed; a [`Screen::Hold`]
/// here is a message the pipeline must refuse to process, since its `From` is
/// one of ours and names nobody else who could be its requester.
pub fn screen_release(
    conn: &mut DbConnection,
    channel: &Channel,
    msg: &InboundMessage,
    own: &[String],
) -> QueryResult<Screen> {
    screen_from(conn, channel, msg, own)
}

/// The `From` checks of [`screen`]: our own sending address, a forged one, and
/// a forwarder's rewrite of it.
fn screen_from(
    conn: &mut DbConnection,
    channel: &Channel,
    msg: &InboundMessage,
    own: &[String],
) -> QueryResult<Screen> {
    let Some(from) = msg.from.known_email.as_deref() else {
        return Ok(Screen::Pass);
    };
    if !is_own(own, from) {
        return Ok(Screen::Pass);
    }
    // A failed DMARC check on our own address is someone forging it; nothing
    // in the message can be trusted to name a sender.
    if msg.sender_auth == SenderAuth::Fail {
        return Ok(Screen::Hold(HoldReason::OwnAddressDmarcFail));
    }
    let Some((name, email)) = msg
        .loop_markers
        .forwarded_for
        .as_ref()
        .filter(|(_, email)| !is_own(own, email))
    else {
        return Ok(Screen::Hold(HoldReason::OwnAddress));
    };
    // The forwarder's header is unauthenticated whatever the rewritten From's
    // DMARC says, so it may not name anyone whose identity is worth claiming.
    if names_an_account(conn, channel.workspace_id, email)? {
        return Ok(Screen::Hold(HoldReason::ClaimsAccount));
    }
    Ok(Screen::Attribute(AttributedSender {
        identity: ExternalIdentity {
            provider: msg.from.provider.clone(),
            external_id: email.clone(),
            display_name: name.clone(),
            known_email: Some(email.clone()),
        },
    }))
}

/// Re-attribute `msg` to the sender a forwarder named. The DMARC verdict was
/// for the rewritten `From`, so it says nothing about this sender: the
/// message is left unauthenticated, so it vouches for nothing a pass would.
pub fn attribute(msg: &mut InboundMessage, sender: &AttributedSender) {
    msg.from = sender.identity.clone();
    msg.sender_auth = SenderAuth::Unknown;
}

/// The requester for an attributed sender: an existing unverified holder or
/// a new guest, never a staff member or a verified account. `None` when the
/// address has come to name one since [`screen`] looked.
pub fn resolve_attributed(
    conn: &mut DbConnection,
    workspace_id: i32,
    sender: &AttributedSender,
    observer: Option<&dyn crate::repository::user_helpers::UserCreatedObserver>,
) -> QueryResult<Option<User>> {
    let email = sender
        .identity
        .known_email
        .as_deref()
        .unwrap_or(&sender.identity.external_id);
    if names_an_account(conn, workspace_id, email)? {
        return Ok(None);
    }
    crate::repository::user_helpers::find_or_provision_requester(
        conn,
        workspace_id,
        email,
        &sender.identity.display_name,
        observer,
    )
    .map(Some)
}

// ---------- The held record ----------

// INTERIM(inbound message disposition): the held record is a state kept in
// untyped JSON under these keys, with no column, constraint or index. The keys
// are private to this module and `channels::list_held` is the one query over
// them, so a typed disposition on `channel_messages` can replace them cleanly.
// Nothing else should build on them.

/// The key the held record lives under in `channel_messages.raw_metadata`.
const HELD: &str = "held";
const RELEASED: &str = "released";

fn verdict_code(v: SenderAuth) -> &'static str {
    match v {
        SenderAuth::Pass => "pass",
        SenderAuth::Fail => "fail",
        SenderAuth::Unknown => "unknown",
    }
}

fn verdict_from_code(code: Option<&str>) -> SenderAuth {
    match code {
        Some("pass") => SenderAuth::Pass,
        Some("fail") => SenderAuth::Fail,
        _ => SenderAuth::Unknown,
    }
}

/// Record a held message on its channel: a `channel_messages` row with no
/// ticket, whose metadata carries the reason, From, Subject, the archived raw
/// message and the transport's verdicts, so it can be listed and processed
/// anyway. The row is also the dedup marker for a redelivery.
///
/// An operator finds it without the admin view by the row's own columns
/// (`workspace_id`, `channel_id`, `received_at`, `from_address`, with
/// `ticket_id IS NULL` and `raw_metadata ? 'held'`), and by the pipeline's
/// "held: our own mail came back" log line, which names the workspace, the
/// channel, the row id and the reason. `raw_metadata.held.raw_source_uri` is
/// the archived .eml, in the workspace's storage scope.
pub fn record_hold(
    conn: &mut DbConnection,
    channel: &Channel,
    msg: &InboundMessage,
    reason: HoldReason,
    raw_source_uri: Option<String>,
) -> QueryResult<ChannelMessage> {
    let mut metadata = msg.raw_metadata.clone();
    let held = json!({
        "reason": reason.code(),
        "from": msg.from.known_email,
        "subject": msg.subject,
        "raw_source_uri": raw_source_uri,
        "sender_auth": verdict_code(msg.sender_auth),
        "spam_suspected": msg.spam_suspected,
        "received_at": msg.received_at,
    });
    match metadata.as_object_mut() {
        Some(map) => {
            map.insert(HELD.into(), held);
        }
        None => metadata = json!({ HELD: held }),
    }
    crate::repository::channels::record_message(
        conn,
        crate::models::NewChannelMessage {
            channel_id: channel.id,
            external_id: msg.external_id.clone(),
            direction: crate::models::CHANNEL_DIRECTION_INBOUND.to_string(),
            ticket_id: None,
            comment_id: None,
            in_reply_to: msg.references.first().cloned(),
            from_address: msg.from.known_email.clone(),
            author_user_uuid: None,
            raw_metadata: Some(metadata),
        },
    )
}

/// A held message as the admin view lists it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct HeldMessage {
    pub id: i64,
    pub received_at: chrono::DateTime<chrono::Utc>,
    pub from: Option<String>,
    pub subject: Option<String>,
    pub reason: String,
}

impl HeldMessage {
    pub fn from_row(row: &ChannelMessage) -> Option<Self> {
        let held = row.raw_metadata.as_ref()?.get(HELD)?;
        Some(Self {
            id: row.id,
            received_at: row.received_at.and_utc(),
            from: row.from_address.clone(),
            subject: held
                .get("subject")
                .and_then(|s| s.as_str())
                .map(str::to_string),
            reason: held
                .get("reason")
                .and_then(|s| s.as_str())
                .unwrap_or_default()
                .to_string(),
        })
    }
}

/// What processing a held message anyway needs from its record.
#[derive(Debug, Clone)]
pub struct HeldSource {
    pub raw_source_uri: Option<String>,
    pub sender_auth: SenderAuth,
    pub spam_suspected: bool,
    pub received_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl HeldSource {
    pub fn from_row(row: &ChannelMessage) -> Option<Self> {
        let meta = row.raw_metadata.as_ref()?;
        if meta.get(RELEASED).is_some() {
            return None;
        }
        let held = meta.get(HELD)?;
        Some(Self {
            raw_source_uri: held
                .get("raw_source_uri")
                .and_then(|s| s.as_str())
                .map(str::to_string),
            sender_auth: verdict_from_code(held.get("sender_auth").and_then(|s| s.as_str())),
            spam_suspected: held
                .get("spam_suspected")
                .and_then(|s| s.as_bool())
                .unwrap_or(false),
            received_at: held
                .get("received_at")
                .and_then(|s| serde_json::from_value(s.clone()).ok()),
        })
    }
}

/// `row`'s metadata with the release stamped on: who released it, when, and
/// what came of it.
pub fn released_metadata(
    row: &ChannelMessage,
    by: Option<uuid::Uuid>,
    ticket_id: i32,
    comment_id: i32,
) -> serde_json::Value {
    let mut metadata = row.raw_metadata.clone().unwrap_or_else(|| json!({}));
    if let Some(map) = metadata.as_object_mut() {
        map.insert(
            RELEASED.into(),
            json!({
                "by": by,
                "at": chrono::Utc::now(),
                "ticket_id": ticket_id,
                "comment_id": comment_id,
            }),
        );
    }
    metadata
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_addresses_match_without_regard_to_case() {
        let own = vec!["support@acme.example".to_string()];
        assert!(is_own(&own, " Support@ACME.example "));
        assert!(!is_own(&own, "connor@acme.example"));
        assert_eq!(
            without_own(
                &[
                    "SUPPORT@acme.example".to_string(),
                    "ada@customer.example".to_string()
                ],
                &own
            ),
            vec!["ada@customer.example".to_string()]
        );
    }

    #[test]
    fn on_hosted_the_managed_and_platform_addresses_are_ours() {
        use crate::utils::email::{EmailConfig, EmailService, SmtpSecurity};
        let mut conn = crate::test_helpers::setup_test_connection();
        let platform = std::sync::Arc::new(EmailService::new(EmailConfig {
            smtp_host: "smtp.platform.test".into(),
            smtp_port: 587,
            smtp_username: String::new(),
            smtp_password: String::new(),
            from_name: "Platform".into(),
            from_email: "Platform@Fallback.test".into(),
            enabled: true,
            security: SmtpSecurity::StartTls,
        }));
        let hosted = OutboundEmailResolver::with_policy(
            crate::test_helpers::setup_test_pool(),
            Some(platform),
            false,
            Some("nosdesk.test".into()),
        );
        let own = sending_addresses(&mut conn, 1, Some(&hosted)).unwrap();
        assert!(is_own(&own, "support@default.nosdesk.test"), "{own:?}");
        assert!(is_own(&own, "platform@fallback.test"), "{own:?}");
    }

    #[test]
    fn verdicts_survive_the_held_record() {
        for v in [SenderAuth::Pass, SenderAuth::Fail, SenderAuth::Unknown] {
            assert_eq!(verdict_from_code(Some(verdict_code(v))), v);
        }
    }
}
