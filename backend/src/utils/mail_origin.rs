//! Signed origin marker on every email this deployment sends.
//!
//! Notification mail deliberately carries no `Auto-Submitted` header (it reads
//! as bot traffic and hurts deliverability), so a mailbox that forwards it back
//! into one of our channels looks like a person writing in. The marker is how
//! the inbound pipeline recognises its own mail regardless: the send path
//! stamps `X-Nosdesk-Origin` on every message (see
//! `utils::email::build_outbound_message`, the one place a message is built),
//! and the pipeline holds inbound mail whose marker verifies (see
//! `services::channels::own_mail`).
//!
//! Form: `v1; ws=<workspace uuid>; ts=<unix seconds>; sig=<base64url hmac>`.
//! `ws` is absent on mail that belongs to no workspace (the instance identity's
//! direct sends). The HMAC covers the version, the workspace and the timestamp.
//! The Message-ID is left out because the relay may replace it (SES does).
//!
//! The key is derived from `JWT_SECRET` under its own label, as the stop-link
//! and claim-token keys are, so it needs no new setting and another
//! deployment's marker never verifies here. The timestamp is signed for
//! diagnosis only and does not expire a marker: our own mail is ours however
//! late it comes back.

use base64::Engine as _;
use ring::hmac;
use uuid::Uuid;

/// The header name, on the wire and when reading it back.
pub const HEADER: &str = "X-Nosdesk-Origin";

/// Domain separation for the derived key. Bumping it invalidates every marker
/// already sent, so mail sent before the change is no longer recognised.
const KEY_LABEL: &[u8] = b"nosdesk-mail-origin-v1";

const VERSION: &str = "v1";

/// The marker key derived from `JWT_SECRET`, or `None` when it is unset (then
/// nothing is stamped and nothing verifies).
pub fn key() -> Option<hmac::Key> {
    let secret = std::env::var("JWT_SECRET").ok().filter(|s| !s.is_empty())?;
    Some(key_from_secret(secret.as_bytes()))
}

/// [`key`] for an explicit secret.
pub fn key_from_secret(secret: &[u8]) -> hmac::Key {
    let k = hmac::Key::new(hmac::HMAC_SHA256, secret);
    hmac::Key::new(hmac::HMAC_SHA256, hmac::sign(&k, KEY_LABEL).as_ref())
}

fn signed_body(workspace: Option<Uuid>, ts: i64) -> String {
    let ws = workspace.map(|w| w.to_string()).unwrap_or_default();
    format!("{VERSION}\n{ws}\n{ts}")
}

/// The header value for mail sent on behalf of `workspace` at `ts`.
pub fn stamp_with(key: &hmac::Key, workspace: Option<Uuid>, ts: i64) -> String {
    let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD;
    let sig = b64.encode(hmac::sign(key, signed_body(workspace, ts).as_bytes()).as_ref());
    match workspace {
        Some(ws) => format!("{VERSION}; ws={ws}; ts={ts}; sig={sig}"),
        None => format!("{VERSION}; ts={ts}; sig={sig}"),
    }
}

/// A marker that verified under this deployment's key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Origin {
    /// The workspace the mail was sent for; `None` for the instance identity.
    pub workspace: Option<Uuid>,
    pub ts: i64,
}

/// Parse and verify a header value. `None` for anything malformed, from
/// another deployment, or altered in transit. Folding whitespace is tolerated.
pub fn verify_with(key: &hmac::Key, value: &str) -> Option<Origin> {
    let mut parts = value.split(';').map(str::trim);
    if parts.next()? != VERSION {
        return None;
    }
    let (mut ws, mut ts, mut sig) = (None, None, None);
    for part in parts {
        let (name, val) = part.split_once('=')?;
        let slot = match name.trim() {
            "ws" => &mut ws,
            "ts" => &mut ts,
            "sig" => &mut sig,
            _ => continue,
        };
        if slot.replace(val.trim()).is_some() {
            return None;
        }
    }
    let workspace = match ws {
        Some(w) => Some(Uuid::parse_str(w).ok()?),
        None => None,
    };
    let ts: i64 = ts?.parse().ok()?;
    let sig = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(sig?)
        .ok()?;
    hmac::verify(key, signed_body(workspace, ts).as_bytes(), &sig).ok()?;
    Some(Origin { workspace, ts })
}

/// [`verify_with`] under the deployment key.
pub fn verify(value: &str) -> Option<Origin> {
    verify_with(&key()?, value)
}

/// The workspace uuid a send stamps, read on its own pinned connection, for
/// the direct (non-queued) send paths. `None` when the read fails; the mail is
/// then stamped as the instance's, which the pipeline still holds.
pub fn workspace_uuid(pool: &crate::db::Pool, workspace_id: i32) -> Option<Uuid> {
    crate::sync::session::run_in_workspace(pool, "mail_origin_workspace", workspace_id, |conn| {
        crate::repository::workspaces::uuid_for_id(conn, workspace_id)
    })
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> hmac::Key {
        key_from_secret(b"mail-origin-test-secret")
    }

    #[test]
    fn a_stamped_marker_verifies_with_its_workspace() {
        let ws = Uuid::new_v4();
        let value = stamp_with(&key(), Some(ws), 1_700_000_000);
        assert_eq!(
            verify_with(&key(), &value),
            Some(Origin {
                workspace: Some(ws),
                ts: 1_700_000_000
            })
        );
    }

    #[test]
    fn an_instance_marker_names_no_workspace() {
        let value = stamp_with(&key(), None, 42);
        assert!(!value.contains("ws="));
        assert_eq!(
            verify_with(&key(), &value),
            Some(Origin {
                workspace: None,
                ts: 42
            })
        );
    }

    #[test]
    fn folding_whitespace_is_tolerated() {
        let value = stamp_with(&key(), Some(Uuid::new_v4()), 7).replace("; ", ";\r\n ");
        assert!(verify_with(&key(), &value).is_some());
    }

    #[test]
    fn another_deployments_marker_does_not_verify() {
        let value = stamp_with(&key_from_secret(b"someone else"), Some(Uuid::new_v4()), 7);
        assert_eq!(verify_with(&key(), &value), None);
    }

    #[test]
    fn a_changed_field_does_not_verify() {
        let ws = Uuid::new_v4();
        let value = stamp_with(&key(), Some(ws), 7);
        let moved = value.replace(&ws.to_string(), &Uuid::new_v4().to_string());
        assert_eq!(verify_with(&key(), &moved), None);
        assert_eq!(verify_with(&key(), &value.replace("ts=7", "ts=8")), None);
        // Dropping the workspace does not turn it into an instance marker.
        let without = value.replace(&format!("ws={ws}; "), "");
        assert_eq!(verify_with(&key(), &without), None);
    }

    #[test]
    fn malformed_values_do_not_verify() {
        for value in [
            "",
            "v1",
            "v2; ts=1; sig=abc",
            "v1; ts=1",
            "v1; ts=x; sig=abc",
            "v1; ws=not-a-uuid; ts=1; sig=abc",
            "v1; ts=1; ts=1; sig=abc",
            "v1; garbage",
        ] {
            assert_eq!(verify_with(&key(), value), None, "{value:?}");
        }
    }
}
