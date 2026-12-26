//! Outbound relay gate.
//!
//! Given a newly-created comment, decide whether — and where — to relay
//! it back through the originating channel. The actual send is wired in
//! task #20 (comment-creation handler); this module only computes the
//! decision so it can be unit-tested in isolation.
//!
//! A ticket that arrived through a channel replies through it. One that
//! didn't (web form, guest portal, API) replies through the workspace's email
//! channel so the requester's answer threads back, or, with no email channel,
//! as plain mail from the default sender.
//!
//! We skip when:
//!
//! - The comment is flagged internal (`is_internal`) — tech-to-tech
//!   notes must never leak back to the requester.
//! - The comment is soft-deleted (`deleted_at`) — nothing to send.
//! - The originating channel has been disabled since the ticket was
//!   opened. Admins disable for a reason; respect it.
//! - We can't build a recipient — the requester has no primary email,
//!   or the ticket has no requester at all. We refuse to guess.
//! - The requester wrote the comment (their own reply from the portal).
//! - A ticket with no origin channel is requested by staff, who follow it
//!   in the app.

use crate::db::DbConnection;
use crate::models::{
    Channel, Comment, Ticket, CHANNEL_PROVIDER_EMAIL_FORWARD, CHANNEL_PROVIDER_EMAIL_IMAP,
    CHANNEL_PROVIDER_EMAIL_MANAGED,
};
use crate::repository::{channels as channels_repo, user_helpers};
use crate::services::channels::threading::format_outbound_subject;
use crate::services::channels::{ExternalIdentity, ThreadContext};

/// Decision returned by [`decide_relay`]. The caller either performs a
/// send for [`Self::Relay`] or logs the skip reason for metrics.
#[derive(Debug)]
pub enum RelayDecision {
    /// Send the comment out via this channel with this thread context.
    Relay {
        channel: Channel,
        thread: ThreadContext,
        /// False when only the other participants get it (the requester is
        /// staff and sees the reply in the app).
        requester_copy: bool,
    },
    /// Internal note — never leaked to the requester.
    SkipInternal,
    /// Comment has been soft-deleted; don't resurrect it on the wire.
    SkipDeleted,
    /// Ticket wasn't opened through a channel and the workspace has no email
    /// channel to reply through: send as plain mail from the default sender.
    Direct {
        recipient: String,
        subject: String,
        /// As on [`Self::Relay`].
        requester_copy: bool,
    },
    /// The requester wrote this comment; don't mail them their own words.
    SkipAuthorIsRecipient,
    /// A ticket with no origin channel whose requester is staff, and nobody
    /// else on it to email.
    SkipStaffRequester,
    /// Channel is disabled (e.g. admin turned off the mailbox after
    /// the ticket was opened). Queueing for a disabled channel would
    /// silently pile up, so we drop.
    SkipChannelDisabled,
    /// Can't determine a recipient for the reply.
    SkipNoRecipient,
}

/// Compute the relay decision for a comment. `ticket` and `comment` are
/// already-loaded models so the caller can pass freshly-inserted rows
/// without re-querying.
pub fn decide_relay(
    conn: &mut DbConnection,
    ticket: &Ticket,
    comment: &Comment,
) -> Result<RelayDecision, diesel::result::Error> {
    if comment.is_internal {
        return Ok(RelayDecision::SkipInternal);
    }
    if comment.deleted_at.is_some() {
        return Ok(RelayDecision::SkipDeleted);
    }
    let channel = match ticket.origin_channel_id {
        Some(channel_id) => {
            let channel = channels_repo::find(conn, channel_id)?;
            if !channel.enabled {
                return Ok(RelayDecision::SkipChannelDisabled);
            }
            Some(channel)
        }
        None => None,
    };

    // Recipient lookup: the requester's primary email. Phase-1 email is
    // the only concrete channel, so email-only is fine here. When chat
    // adapters land they'll pre-populate the recipient via a
    // channel-specific column (e.g. slack_user_id) and this step
    // branches on `channel.provider`.
    let Some(requester_uuid) = ticket.requester_uuid else {
        return Ok(RelayDecision::SkipNoRecipient);
    };
    let Some(recipient_email) =
        crate::repository::addresses::mail_address(conn, ticket.workspace_id, requester_uuid)
            .ok()
            .flatten()
    else {
        return Ok(RelayDecision::SkipNoRecipient);
    };
    if comment.user_uuid == requester_uuid {
        return Ok(RelayDecision::SkipAuthorIsRecipient);
    }

    let subject = format_outbound_subject(ticket.number, &ticket.title);
    let mut requester_copy = true;
    let channel = match channel {
        Some(channel) => channel,
        None => {
            // A staff requester reads the reply in the app; the people they
            // added still get it by email.
            if user_helpers::workspace_role_in(conn, ticket.workspace_id, requester_uuid)
                .is_some_and(|r| r.is_staff())
            {
                if relay_participants(conn, ticket, comment)?.is_empty() {
                    return Ok(RelayDecision::SkipStaffRequester);
                }
                requester_copy = false;
            }
            match workspace_reply_channel(conn)? {
                Some(channel) => channel,
                None => {
                    return Ok(RelayDecision::Direct {
                        recipient: recipient_email,
                        subject,
                        requester_copy,
                    })
                }
            }
        }
    };

    // Thread context: the latest inbound message (if any) gives us the
    // parent Message-ID to put in In-Reply-To + References. When a tech
    // is the first to speak (no prior inbound), the references chain is
    // empty and the recipient's client will thread on our Subject +
    // Message-ID alone.
    let latest_inbound = channels_repo::latest_inbound_for_ticket(conn, channel.id, ticket.id)?;
    let external_thread_id = latest_inbound.as_ref().map(|m| m.external_id.clone());
    let references = latest_inbound
        .as_ref()
        .map(|m| vec![m.external_id.clone()])
        .unwrap_or_default();

    let thread = ThreadContext {
        ticket_id: ticket.id,
        ticket_number: ticket.number,
        channel_id: channel.id,
        external_thread_id,
        recipient: ExternalIdentity {
            provider: channel.provider.clone(),
            external_id: recipient_email.clone(),
            display_name: recipient_email.clone(),
            known_email: Some(recipient_email),
        },
        subject: Some(subject),
        references,
    };

    Ok(RelayDecision::Relay {
        channel,
        thread,
        requester_copy,
    })
}

/// The other people on a request who get its public replies by email: its
/// watchers who are still members here and aren't staff (the requester's
/// colleagues), minus the requester (who gets the main copy) and the reply's
/// author. Each with their primary address; anyone without one is skipped. A
/// watcher who left the workspace (staff included) gets nothing.
pub fn relay_participants(
    conn: &mut DbConnection,
    ticket: &Ticket,
    comment: &Comment,
) -> Result<Vec<(uuid::Uuid, String)>, diesel::result::Error> {
    if comment.is_internal || comment.deleted_at.is_some() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for watcher in crate::repository::ticket_watchers::watcher_uuids(conn, ticket.id)? {
        if Some(watcher) == ticket.requester_uuid || watcher == comment.user_uuid {
            continue;
        }
        match user_helpers::workspace_role_in(conn, ticket.workspace_id, watcher) {
            Some(role) if !role.is_staff() => {}
            _ => continue,
        }
        if crate::repository::users::find_active_by_uuid(&watcher, conn).is_err() {
            continue;
        }
        if let Some(email) =
            crate::repository::addresses::mail_address(conn, ticket.workspace_id, watcher)
                .ok()
                .flatten()
        {
            out.push((watcher, email));
        }
    }
    Ok(out)
}

/// Everyone who gets this comment by email as the reply itself: the requester
/// when they get a copy, then the other participants. A "new comment"
/// notification email to any of them would repeat it.
pub fn reply_email_recipients(
    conn: &mut DbConnection,
    ticket: &Ticket,
    comment: &Comment,
) -> Result<Vec<uuid::Uuid>, diesel::result::Error> {
    let requester_copy = match decide_relay(conn, ticket, comment)? {
        RelayDecision::Relay {
            channel,
            requester_copy,
            ..
        } => {
            // Without a route back the reply isn't sent (see `outbound`).
            if super::outbound::reply_routing(conn, &channel).is_none() {
                return Ok(Vec::new());
            }
            requester_copy
        }
        RelayDecision::Direct { requester_copy, .. } => requester_copy,
        _ => return Ok(Vec::new()),
    };
    let mut out: Vec<uuid::Uuid> = requester_copy
        .then_some(ticket.requester_uuid)
        .flatten()
        .into_iter()
        .collect();
    out.extend(
        relay_participants(conn, ticket, comment)?
            .into_iter()
            .map(|(uuid, _)| uuid),
    );
    Ok(out)
}

/// How mail to a ticket's requester that isn't a comment goes out
/// ([`requester_mail_route`]).
#[derive(Debug)]
pub enum RequesterMailRoute {
    /// Through this channel, which routes their answer back onto the ticket:
    /// its Message-ID domain and Reply-To ([`super::outbound::reply_routing`]).
    Channel {
        channel: Channel,
        domain: String,
        reply_to: Option<String>,
    },
    /// As plain mail from the default sender: the ticket didn't come in
    /// through a mailbox and the workspace has none to reply through.
    Direct,
    /// Not at all: the mailbox the ticket came in through is turned off or
    /// can't route an answer back, and the workspace has no other that can.
    NoChannel,
}

/// How mail to `ticket`'s requester goes out, for mail that isn't a
/// comment, such as a rule's notify step, so their answer threads back onto
/// the ticket: through its origin channel while that is on and routes an
/// answer back, else through the workspace's email channel, as an agent's
/// public reply on a ticket with no origin channel does. A ticket that came
/// in through a mailbox that can no longer take the answer, in a workspace
/// with no other, gets nothing: plain mail would bring the answer nowhere.
pub fn requester_mail_route(
    conn: &mut DbConnection,
    ticket: &Ticket,
) -> Result<RequesterMailRoute, diesel::result::Error> {
    let origin = match ticket.origin_channel_id {
        Some(channel_id) => Some(channels_repo::find(conn, channel_id)?),
        None => None,
    };
    let through = |conn: &mut DbConnection, channel: Channel| {
        super::outbound::reply_routing(conn, &channel).map(|(domain, reply_to)| {
            RequesterMailRoute::Channel {
                channel,
                domain,
                reply_to,
            }
        })
    };
    if let Some(channel) = origin.clone().filter(|c| c.enabled) {
        if let Some(route) = through(conn, channel) {
            return Ok(route);
        }
    }
    let fallback = match workspace_reply_channel(conn)? {
        Some(channel) => through(conn, channel),
        None => None,
    };
    Ok(match (fallback, origin) {
        (Some(route), _) => route,
        (None, Some(_)) => RequesterMailRoute::NoChannel,
        (None, None) => RequesterMailRoute::Direct,
    })
}

/// The email channel a ticket with no origin channel replies through: the
/// first enabled one that can route a reply back, preferring the managed
/// address, then a forwarding address, then a polled mailbox.
fn workspace_reply_channel(
    conn: &mut DbConnection,
) -> Result<Option<Channel>, diesel::result::Error> {
    const PREFERENCE: [&str; 3] = [
        CHANNEL_PROVIDER_EMAIL_MANAGED,
        CHANNEL_PROVIDER_EMAIL_FORWARD,
        CHANNEL_PROVIDER_EMAIL_IMAP,
    ];
    let mut channels = channels_repo::list_enabled(conn)?;
    channels.retain(|c| PREFERENCE.contains(&c.provider.as_str()));
    channels.sort_by_key(|c| PREFERENCE.iter().position(|p| *p == c.provider));
    Ok(channels
        .into_iter()
        .find(|c| super::outbound::reply_routing(conn, c).is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{NewChannelMessage, TicketUpdate, CHANNEL_DIRECTION_INBOUND};
    use crate::repository::{tickets as tickets_repo, user_helpers::create_user_with_email};
    use crate::test_helpers::{setup_test_connection, TestFixtures};

    /// Seed helper: user w/ primary email, channel, ticket opened against
    /// that channel. Returns (channel_id, ticket) so tests can mutate.
    fn requester(conn: &mut DbConnection) -> crate::models::User {
        let user = crate::models::NewUser {
            uuid: uuid::Uuid::now_v7(),
            name: "Requester".into(),
            pronouns: None,
            avatar_url: None,
            banner_url: None,
            avatar_thumb: None,
            microsoft_uuid: None,
            mfa_secret: None,
            mfa_secret_kek_id: None,
            mfa_enabled: false,
            platform_role: None,
            claim_reason: None,
        };
        let (user, _) = create_user_with_email(
            user,
            crate::models::WorkspaceRole::Member,
            "alice@example.com".into(),
            false,
            Some("guest_submission".into()),
            conn,
            None,
            crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
        .and_then(|o| o.into_created())
        .unwrap();
        user
    }

    fn seed(conn: &mut DbConnection) -> (Channel, Ticket) {
        let user = requester(conn);
        let channel = TestFixtures::create_channel(conn, "email_imap");
        let ticket = TestFixtures::create_ticket(conn, "Printer fire", Some(user.uuid), None);
        // Point the ticket at the channel — mimics what the pipeline does.
        let ticket = tickets_repo::update_ticket_partial(
            conn,
            ticket.id,
            TicketUpdate {
                origin_channel_id: Some(Some(channel.id)),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        (channel, TestFixtures::renumber_ticket(conn, ticket))
    }

    fn make_comment(ticket_id: i32, is_internal: bool) -> Comment {
        use chrono::Utc;
        Comment {
            id: 999, // unused in relay logic
            content: "body".into(),
            ticket_id,
            user_uuid: uuid::Uuid::nil(),
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
            is_edited: false,
            edit_count: 0,
            channel_metadata: None,
            is_internal,
            deleted_at: None,
            content_format: Default::default(),
            body_text: None,
            body_html: None,
            new_content: None,
            quoted_content: None,
            raw_source_uri: None,
            workspace_id: 1,
            render_kind: None,
            client_id: None,
            via: None,
        }
    }

    #[test]
    fn internal_comment_is_not_relayed() {
        let mut conn = setup_test_connection();
        let (_channel, ticket) = seed(&mut conn);
        let comment = make_comment(ticket.id, true);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        assert!(matches!(decision, RelayDecision::SkipInternal));
    }

    #[test]
    fn deleted_comment_is_not_relayed() {
        let mut conn = setup_test_connection();
        let (_channel, ticket) = seed(&mut conn);
        let mut comment = make_comment(ticket.id, false);
        comment.deleted_at = Some(chrono::Utc::now().naive_utc());
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        assert!(matches!(decision, RelayDecision::SkipDeleted));
    }

    #[test]
    fn ticket_without_channel_replies_directly() {
        let mut conn = setup_test_connection();
        let user = requester(&mut conn);
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(user.uuid), None);
        let comment = make_comment(ticket.id, false);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        match decision {
            RelayDecision::Direct {
                recipient, subject, ..
            } => {
                assert_eq!(recipient, "alice@example.com");
                assert_eq!(subject, format!("[#{}] Printer", ticket.number));
            }
            other => panic!("expected Direct, got {other:?}"),
        }
    }

    #[test]
    fn ticket_without_channel_replies_through_the_workspace_mailbox() {
        let mut conn = setup_test_connection();
        let user = requester(&mut conn);
        // Unroutable (no config) channels are passed over.
        TestFixtures::create_channel(&mut conn, "email_imap");
        let mailbox = channels_repo::create(
            &mut conn,
            crate::models::NewChannel {
                provider: CHANNEL_PROVIDER_EMAIL_IMAP.into(),
                name: "Support".into(),
                enabled: true,
                config: serde_json::json!({
                    "host": "imap.example.com",
                    "username": "support@example.com",
                    "reply_domain": "example.com",
                }),
            },
        )
        .unwrap();
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(user.uuid), None);
        let comment = make_comment(ticket.id, false);
        match decide_relay(&mut conn, &ticket, &comment).unwrap() {
            RelayDecision::Relay {
                channel, thread, ..
            } => {
                assert_eq!(channel.id, mailbox.id);
                assert_eq!(
                    thread.recipient.known_email.as_deref(),
                    Some("alice@example.com")
                );
            }
            other => panic!("expected Relay, got {other:?}"),
        }
    }

    #[test]
    fn staff_requester_without_channel_is_not_mailed() {
        let mut conn = setup_test_connection();
        let agent = TestFixtures::create_user(&mut conn, "A", "technician");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(agent.uuid), None);
        let comment = make_comment(ticket.id, false);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        assert!(
            matches!(
                decision,
                RelayDecision::SkipStaffRequester | RelayDecision::SkipNoRecipient
            ),
            "{decision:?}"
        );
    }

    #[test]
    fn the_requesters_own_comment_is_not_mailed_back() {
        let mut conn = setup_test_connection();
        let (_channel, ticket) = seed(&mut conn);
        let mut comment = make_comment(ticket.id, false);
        comment.user_uuid = ticket.requester_uuid.unwrap();
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        assert!(matches!(decision, RelayDecision::SkipAuthorIsRecipient));
    }

    #[test]
    fn disabled_channel_short_circuits() {
        let mut conn = setup_test_connection();
        let (channel, ticket) = seed(&mut conn);
        channels_repo::update(
            &mut conn,
            channel.id,
            crate::models::ChannelUpdate {
                enabled: Some(false),
                ..Default::default()
            },
        )
        .unwrap();
        let comment = make_comment(ticket.id, false);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        assert!(matches!(decision, RelayDecision::SkipChannelDisabled));
    }

    #[test]
    fn relay_builds_thread_context_with_subject_and_references() {
        let mut conn = setup_test_connection();
        let (channel, ticket) = seed(&mut conn);

        // Prior inbound from the customer gives us a parent Message-ID.
        channels_repo::record_message(
            &mut conn,
            NewChannelMessage {
                channel_id: channel.id,
                external_id: "<customer-msg@ex>".into(),
                direction: CHANNEL_DIRECTION_INBOUND.into(),
                ticket_id: Some(ticket.id),
                comment_id: None,
                in_reply_to: None,
                from_address: Some("alice@example.com".into()),
                author_user_uuid: None,
                raw_metadata: None,
            },
        )
        .unwrap();

        let comment = make_comment(ticket.id, false);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();

        let (got_channel, thread) = match decision {
            RelayDecision::Relay {
                channel, thread, ..
            } => (channel, thread),
            other => panic!("expected Relay, got {other:?}"),
        };
        assert_eq!(got_channel.id, channel.id);
        assert_eq!(thread.ticket_id, ticket.id);
        assert_eq!(
            thread.subject.as_deref(),
            Some(format!("[#{}] Printer fire", ticket.number).as_str())
        );
        assert_eq!(thread.references, vec!["<customer-msg@ex>".to_string()]);
        assert_eq!(
            thread.external_thread_id.as_deref(),
            Some("<customer-msg@ex>")
        );
        assert_eq!(
            thread.recipient.known_email.as_deref(),
            Some("alice@example.com")
        );
    }

    #[test]
    fn relay_without_prior_inbound_has_empty_references() {
        let mut conn = setup_test_connection();
        let (_channel, ticket) = seed(&mut conn);
        let comment = make_comment(ticket.id, false);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        let thread = match decision {
            RelayDecision::Relay { thread, .. } => thread,
            other => panic!("expected Relay, got {other:?}"),
        };
        assert!(thread.references.is_empty());
        assert!(thread.external_thread_id.is_none());
    }

    #[test]
    fn requester_without_email_is_skipped() {
        let mut conn = setup_test_connection();
        // User created without email.
        let user = TestFixtures::create_user(&mut conn, "NoEmail", "user");
        let channel = TestFixtures::create_channel(&mut conn, "email_imap");
        let ticket = TestFixtures::create_ticket(&mut conn, "T", Some(user.uuid), None);
        let ticket = tickets_repo::update_ticket_partial(
            &mut conn,
            ticket.id,
            TicketUpdate {
                origin_channel_id: Some(Some(channel.id)),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let comment = make_comment(ticket.id, false);
        let decision = decide_relay(&mut conn, &ticket, &comment).unwrap();
        assert!(matches!(decision, RelayDecision::SkipNoRecipient));
    }

    #[test]
    fn replies_reach_the_requesters_colleagues_but_not_staff_or_the_author() {
        let mut conn = setup_test_connection();
        let alice = requester(&mut conn);
        let colleague = TestFixtures::create_user(&mut conn, "Colleague", "user");
        TestFixtures::create_user_email(&mut conn, colleague.uuid, "bob@example.com", true);
        let quiet = TestFixtures::create_user(&mut conn, "No email", "user");
        let agent = TestFixtures::create_user(&mut conn, "Agent", "technician");
        TestFixtures::create_user_email(&mut conn, agent.uuid, "agent@example.com", true);
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(alice.uuid), None);
        for u in [alice.uuid, colleague.uuid, quiet.uuid, agent.uuid] {
            crate::repository::ticket_watchers::add_watcher(&mut conn, ticket.id, u, false)
                .unwrap();
        }

        let mut reply = make_comment(ticket.id, false);
        reply.user_uuid = agent.uuid;
        assert_eq!(
            relay_participants(&mut conn, &ticket, &reply).unwrap(),
            vec![(colleague.uuid, "bob@example.com".to_string())]
        );

        let mut from_colleague = make_comment(ticket.id, false);
        from_colleague.user_uuid = colleague.uuid;
        assert!(relay_participants(&mut conn, &ticket, &from_colleague)
            .unwrap()
            .is_empty());

        let mut note = make_comment(ticket.id, true);
        note.user_uuid = agent.uuid;
        assert!(relay_participants(&mut conn, &ticket, &note)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn someone_removed_from_the_workspace_gets_no_more_replies() {
        let mut conn = setup_test_connection();
        let alice = requester(&mut conn);
        let colleague = TestFixtures::create_user(&mut conn, "Colleague", "user");
        TestFixtures::create_user_email(&mut conn, colleague.uuid, "bob@example.com", true);
        let former = TestFixtures::create_user(&mut conn, "Former agent", "technician");
        TestFixtures::create_user_email(&mut conn, former.uuid, "former@example.com", true);
        let agent = TestFixtures::create_user(&mut conn, "Agent", "technician");
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(alice.uuid), None);
        for u in [colleague.uuid, former.uuid] {
            crate::repository::ticket_watchers::add_watcher(&mut conn, ticket.id, u, true).unwrap();
        }
        let mut reply = make_comment(ticket.id, false);
        reply.user_uuid = agent.uuid;

        // An agent who left reads as no longer staff here; they still get nothing.
        crate::repository::workspaces::remove_membership(
            &mut conn,
            ticket.workspace_id,
            former.uuid,
            crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
        .unwrap();
        assert_eq!(
            relay_participants(&mut conn, &ticket, &reply).unwrap(),
            vec![(colleague.uuid, "bob@example.com".to_string())]
        );

        crate::repository::workspaces::remove_membership(
            &mut conn,
            ticket.workspace_id,
            colleague.uuid,
            crate::repository::workspaces::SeatWriteAuthority::ControlPlane,
        )
        .unwrap();
        assert!(relay_participants(&mut conn, &ticket, &reply)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn staff_requested_ticket_still_reaches_the_people_on_it() {
        let mut conn = setup_test_connection();
        let staff = TestFixtures::create_user(&mut conn, "Staff requester", "technician");
        TestFixtures::create_user_email(&mut conn, staff.uuid, "staff@example.com", true);
        let colleague = TestFixtures::create_user(&mut conn, "Colleague", "user");
        TestFixtures::create_user_email(&mut conn, colleague.uuid, "bob@example.com", true);
        let agent = TestFixtures::create_user(&mut conn, "Agent", "technician");
        let ticket = TestFixtures::create_ticket(&mut conn, "Printer", Some(staff.uuid), None);
        crate::repository::ticket_watchers::add_watcher(
            &mut conn,
            ticket.id,
            colleague.uuid,
            false,
        )
        .unwrap();
        let mut reply = make_comment(ticket.id, false);
        reply.user_uuid = agent.uuid;
        match decide_relay(&mut conn, &ticket, &reply).unwrap() {
            RelayDecision::Direct { requester_copy, .. }
            | RelayDecision::Relay { requester_copy, .. } => {
                assert!(!requester_copy, "the staff requester reads it in the app");
            }
            other => panic!("expected a relay to the participant, got {other:?}"),
        }
    }

    #[test]
    fn the_reply_email_goes_to_whoever_would_otherwise_get_a_new_comment_email() {
        let mut conn = setup_test_connection();
        let staff = TestFixtures::create_user(&mut conn, "Staff requester", "technician");
        TestFixtures::create_user_email(&mut conn, staff.uuid, "staff@example.com", true);
        let colleague = TestFixtures::create_user(&mut conn, "Colleague", "user");
        TestFixtures::create_user_email(&mut conn, colleague.uuid, "bob@example.com", true);
        let agent = TestFixtures::create_user(&mut conn, "Agent", "technician");
        let mailbox = channels_repo::create(
            &mut conn,
            crate::models::NewChannel {
                provider: CHANNEL_PROVIDER_EMAIL_IMAP.into(),
                name: "Support".into(),
                enabled: true,
                config: serde_json::json!({
                    "host": "imap.example.com",
                    "username": "support@example.com",
                    "reply_domain": "example.com",
                }),
            },
        )
        .unwrap();
        let reply = |ticket: &Ticket, is_internal: bool| {
            let mut comment = make_comment(ticket.id, is_internal);
            comment.user_uuid = agent.uuid;
            comment
        };

        // Opened by email by a member of staff: the reply goes to them by email.
        let by_email = TestFixtures::create_ticket(&mut conn, "Printer", Some(staff.uuid), None);
        let by_email = tickets_repo::update_ticket_partial(
            &mut conn,
            by_email.id,
            TicketUpdate {
                origin_channel_id: Some(Some(mailbox.id)),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        crate::repository::ticket_watchers::add_watcher(
            &mut conn,
            by_email.id,
            colleague.uuid,
            false,
        )
        .unwrap();
        let public = reply(&by_email, false);
        assert_eq!(
            reply_email_recipients(&mut conn, &by_email, &public).unwrap(),
            vec![staff.uuid, colleague.uuid]
        );
        let note = reply(&by_email, true);
        assert!(reply_email_recipients(&mut conn, &by_email, &note)
            .unwrap()
            .is_empty());

        // Opened in the app by staff: they read it there; the colleague gets
        // it by email.
        let in_app = TestFixtures::create_ticket(&mut conn, "Monitor", Some(staff.uuid), None);
        crate::repository::ticket_watchers::add_watcher(
            &mut conn,
            in_app.id,
            colleague.uuid,
            false,
        )
        .unwrap();
        let public = reply(&in_app, false);
        assert_eq!(
            reply_email_recipients(&mut conn, &in_app, &public).unwrap(),
            vec![colleague.uuid]
        );

        // A channel with no route back sends nothing.
        let unroutable = TestFixtures::create_channel(&mut conn, "email_imap");
        let stuck = TestFixtures::create_ticket(&mut conn, "Phone", Some(colleague.uuid), None);
        let stuck = tickets_repo::update_ticket_partial(
            &mut conn,
            stuck.id,
            TicketUpdate {
                origin_channel_id: Some(Some(unroutable.id)),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        let public = reply(&stuck, false);
        assert!(reply_email_recipients(&mut conn, &stuck, &public)
            .unwrap()
            .is_empty());
    }
}
