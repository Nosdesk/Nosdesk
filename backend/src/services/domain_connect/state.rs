//! The `state` token that carries a Domain Connect round trip.
//!
//! Minted when an admin asks for an apply URL and checked when the DNS
//! provider sends the browser back. It binds the return to the workspace, the
//! admin who started it, the sending domain and the template, and expires, so a
//! return link can't be replayed by another admin, in another workspace, after
//! the domain changed, or days later. Stateless like `guest_attachment_token`:
//! the workspace, admin and domain are signed over but not carried, since the
//! verifier already knows them from the request.
//!
//! Format: `<service>.<expiry-unix>.<nonce>.<hmac-hex>`, URL-safe as is.

use ring::hmac;
use uuid::Uuid;

use super::Service;

/// Domain-separation label for the key derived from `JWT_SECRET`. Bumping the
/// suffix invalidates every outstanding token.
const STATE_KEY_LABEL: &[u8] = b"nosdesk-domain-connect-state-v1";

/// How long a return stays valid. The admin may have to sign in at the DNS
/// provider first, so this is generous; the token only ever re-runs a check.
pub const STATE_TTL_SECS: i64 = 60 * 60;

/// Who and what a token is bound to.
pub struct StateContext<'a> {
    pub workspace_id: i32,
    pub admin: Uuid,
    pub domain: &'a str,
}

/// The state key, derived from `JWT_SECRET` (`HMAC-SHA256(secret, label)`), or
/// `None` when that is unset.
pub fn key_from_env() -> Option<Vec<u8>> {
    let secret = std::env::var("JWT_SECRET").ok().filter(|s| !s.is_empty())?;
    Some(derive_key(secret.as_bytes()))
}

pub fn derive_key(secret: &[u8]) -> Vec<u8> {
    let k = hmac::Key::new(hmac::HMAC_SHA256, secret);
    hmac::sign(&k, STATE_KEY_LABEL).as_ref().to_vec()
}

fn hmac_hex(key: &[u8], body: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hex::encode(hmac::sign(&key, body.as_bytes()).as_ref())
}

fn body_of(ctx: &StateContext<'_>, service: Service, expires: i64, nonce: &str) -> String {
    format!(
        "{}.{}.{}.{}.{}.{}",
        ctx.workspace_id,
        ctx.admin.simple(),
        ctx.domain.to_ascii_lowercase(),
        service.id(),
        expires,
        nonce
    )
}

/// Mint a token for `service`, valid until `now + STATE_TTL_SECS`.
pub fn mint(key: &[u8], ctx: &StateContext<'_>, service: Service, now: i64) -> String {
    let expires = now + STATE_TTL_SECS;
    let nonce = Uuid::new_v4().simple().to_string();
    let sig = hmac_hex(key, &body_of(ctx, service, expires, &nonce));
    format!("{}.{expires}.{nonce}.{sig}", service.id())
}

/// The service `token` was minted for, or `None` when it is malformed,
/// forged, expired, or bound to another workspace, admin or domain.
pub fn verify(key: &[u8], ctx: &StateContext<'_>, token: &str, now: i64) -> Option<Service> {
    let mut parts = token.split('.');
    let (service, expires, nonce, sig) =
        (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let service = Service::parse(service)?;
    let expires: i64 = expires.parse().ok()?;
    if nonce.is_empty() || !nonce.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let expected = hmac_hex(key, &body_of(ctx, service, expires, nonce));
    if !constant_time_eq::constant_time_eq(expected.as_bytes(), sig.as_bytes()) {
        return None;
    }
    (now <= expires).then_some(service)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn ctx(admin: Uuid) -> StateContext<'static> {
        StateContext {
            workspace_id: 7,
            admin,
            domain: "acme.example",
        }
    }

    #[test]
    fn round_trips_for_the_same_admin_workspace_and_domain() {
        let key = derive_key(b"test-secret");
        let admin = Uuid::new_v4();
        let token = mint(&key, &ctx(admin), Service::EmailDkim, NOW);
        assert_eq!(
            verify(&key, &ctx(admin), &token, NOW + 60),
            Some(Service::EmailDkim)
        );
        // Domain compare is case-insensitive, like DNS.
        let upper = StateContext {
            domain: "ACME.example",
            ..ctx(admin)
        };
        assert_eq!(verify(&key, &upper, &token, NOW), Some(Service::EmailDkim));
    }

    #[test]
    fn refuses_another_admin_workspace_domain_or_key() {
        let key = derive_key(b"test-secret");
        let admin = Uuid::new_v4();
        let token = mint(&key, &ctx(admin), Service::EmailDmarc, NOW);

        assert_eq!(verify(&key, &ctx(Uuid::new_v4()), &token, NOW), None);
        let other_ws = StateContext {
            workspace_id: 8,
            ..ctx(admin)
        };
        assert_eq!(verify(&key, &other_ws, &token, NOW), None);
        let other_domain = StateContext {
            domain: "other.example",
            ..ctx(admin)
        };
        assert_eq!(verify(&key, &other_domain, &token, NOW), None);
        assert_eq!(
            verify(&derive_key(b"other-secret"), &ctx(admin), &token, NOW),
            None
        );
    }

    #[test]
    fn refuses_expired_tampered_and_malformed_tokens() {
        let key = derive_key(b"test-secret");
        let admin = Uuid::new_v4();
        let token = mint(&key, &ctx(admin), Service::EmailDkim, NOW);
        assert_eq!(
            verify(&key, &ctx(admin), &token, NOW + STATE_TTL_SECS + 1),
            None
        );

        // Swapping the service name breaks the signature.
        let swapped = token.replacen("email-dkim", "email-dmarc", 1);
        assert_eq!(verify(&key, &ctx(admin), &swapped, NOW), None);

        // Pushing the expiry out breaks it too.
        let (svc, rest) = token.split_once('.').expect("service");
        let (_, rest) = rest.split_once('.').expect("expiry");
        let extended = format!("{svc}.{}.{rest}", NOW + 10 * STATE_TTL_SECS);
        assert_eq!(verify(&key, &ctx(admin), &extended, NOW), None);

        for bad in [
            "",
            "email-dkim",
            "a.b.c.d",
            "email-dkim.1.zz.00",
            &format!("{token}.x"),
        ] {
            assert_eq!(verify(&key, &ctx(admin), bad, NOW), None, "{bad}");
        }
    }

    #[test]
    fn token_is_url_safe() {
        let key = derive_key(b"test-secret");
        let token = mint(&key, &ctx(Uuid::new_v4()), Service::EmailDkim, NOW);
        assert!(token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'));
    }
}
