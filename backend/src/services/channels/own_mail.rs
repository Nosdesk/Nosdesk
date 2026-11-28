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
//!    workspace (the instance's own mail), is held. A marker naming another
//!    workspace is that workspace's mail reaching this one's customers, which
//!    is ordinary correspondence between two tenants, so it is processed. An
//!    invalid or foreign signature is ignored.
//! 2. **Our own sending address.** Mail whose `From` is one of the addresses
//!    the workspace sends from ([`sending_addresses`]) is held, unless a
//!    forwarder rewrote `From` to that address and names the original sender
//!    (`X-Original-From`, or a Google Groups style "X via Y" with a `Reply-To`
//!    elsewhere) and the message carries no valid marker. That mail is
//!    attributed to the original sender.
//!
//! The same address set keeps our own address out of the people an inbound
//! message can create or add: the tech-forward attribution and the copied
//! participants skip it.

use diesel::QueryResult;

use crate::db::DbConnection;
use crate::models::Channel;
use crate::services::channels::{ExternalIdentity, InboundMessage, SenderAuth};
use crate::services::outbound_email::OutboundEmailResolver;

/// What the pipeline does with an inbound message.
#[derive(Debug, Clone)]
pub enum Screen {
    /// Not ours: process it.
    Pass,
    /// Our own mail come back: create nothing. The reason is for the log.
    Hold(&'static str),
    /// A forwarder rewrote `From` to our address; this is who wrote it.
    Attribute(ExternalIdentity),
}

/// Every address `workspace_id`'s mail can leave from, lowercased: the one the
/// queue worker would send from now (the workspace's own identity when it can
/// send, else the managed or env one), its managed address on hosted, and the
/// instance identity (the From of platform mail about the workspace).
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
    let mut out: Vec<String> = out
        .into_iter()
        .map(|a| a.trim().to_ascii_lowercase())
        .filter(|a| a.contains('@'))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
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
            return Ok(Screen::Hold("carries this workspace's origin marker"));
        }
    }

    let Some(from) = msg.from.known_email.as_deref() else {
        return Ok(Screen::Pass);
    };
    if !is_own(own, from) {
        return Ok(Screen::Pass);
    }
    if !origins.is_empty() {
        return Ok(Screen::Hold(
            "from our sending address with an origin marker",
        ));
    }
    // A failed DMARC check on our own address is someone forging it; nothing
    // in the message can be trusted to name a sender.
    if msg.sender_auth == SenderAuth::Fail {
        return Ok(Screen::Hold("from our sending address, failing DMARC"));
    }
    let Some((name, email)) = msg
        .loop_markers
        .forwarded_for
        .as_ref()
        .filter(|(_, email)| !is_own(own, email))
    else {
        return Ok(Screen::Hold("from our sending address"));
    };
    // The forwarder's header is unauthenticated: it may name an account only
    // when the rewritten From itself passed DMARC, or anyone could write in as
    // a verified person through our own address.
    if msg.sender_auth != SenderAuth::Pass
        && crate::repository::user_helpers::find_verified_user_by_email(email, conn)?.is_some()
    {
        return Ok(Screen::Hold(
            "from our sending address, naming a verified account unauthenticated",
        ));
    }
    Ok(Screen::Attribute(ExternalIdentity {
        provider: msg.from.provider.clone(),
        external_id: email.clone(),
        display_name: name.clone(),
        known_email: Some(email.clone()),
    }))
}

/// Re-attribute `msg` to the sender a forwarder named. The DMARC verdict was
/// for the rewritten `From`, so it says nothing about this sender: the
/// message is left unauthenticated, so it vouches for nothing a pass would.
pub fn attribute(msg: &mut InboundMessage, original: ExternalIdentity) {
    msg.from = original;
    msg.sender_auth = SenderAuth::Unknown;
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
}
