//! Request signing for the Domain Connect synchronous flow.
//!
//! The spec signs "the full query string only, excluding the sig and key
//! parameters", with RS256 (RSASSA-PKCS1-v1_5 over SHA-256). The signature is
//! standard base64, URL encoded into the `sig` parameter; `key` names the TXT
//! host under the template's `syncPubKeyDomain` that holds the public key.
//! Cloudflare additionally requires `sig` to be the last parameter, so the URL
//! ends `...&key=<id>&sig=<signature>`.
//!
//! The query string is encoded once and those exact bytes are both signed and
//! sent: a verifier strips `key` and `sig` from the string it received and
//! checks the rest, so re-encoding after signing would break verification.

use base64::Engine;
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::DecodePrivateKey;
use rsa::signature::{SignatureEncoding, Signer as _};
use rsa::traits::PublicKeyParts;
use rsa::RsaPrivateKey;
use sha2::Sha256;

/// Private key PEM (PKCS#8 or PKCS#1). Hosted only; unset means the feature is
/// unavailable and the UI offers the manual record alone.
pub const SIGNING_KEY_ENV: &str = "DOMAIN_CONNECT_SIGNING_KEY";
/// The TXT host under `syncPubKeyDomain` holding the matching public key,
/// e.g. `_dcpubkeyv1`. Sent as the `key` parameter.
pub const KEY_ID_ENV: &str = "DOMAIN_CONNECT_KEY_ID";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SignerError {
    #[error("signing key is not an RSA private key in PEM form (PKCS#8 or PKCS#1)")]
    BadKey,
    #[error("signing key must be at least 2048 bits")]
    WeakKey,
    #[error("key id must be a DNS label of letters, digits, '_' or '-'")]
    BadKeyId,
}

/// The RS256 signer and the key id it signs under.
pub struct Signer {
    key: SigningKey<Sha256>,
    key_id: String,
}

// Never print the key.
impl std::fmt::Debug for Signer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Signer")
            .field("key_id", &self.key_id)
            .finish_non_exhaustive()
    }
}

fn valid_key_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 63
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

impl Signer {
    /// Parse a PEM private key. Env files often carry the PEM on one line with
    /// literal `\n` escapes, so those are turned back into newlines first.
    pub fn from_pem(pem: &str, key_id: &str) -> Result<Self, SignerError> {
        let key_id = key_id.trim();
        if !valid_key_id(key_id) {
            return Err(SignerError::BadKeyId);
        }
        let pem = pem.trim().replace("\\n", "\n");
        let key = RsaPrivateKey::from_pkcs8_pem(&pem)
            .or_else(|_| RsaPrivateKey::from_pkcs1_pem(&pem))
            .map_err(|_| SignerError::BadKey)?;
        if key.size() * 8 < 2048 {
            return Err(SignerError::WeakKey);
        }
        Ok(Self {
            key: SigningKey::<Sha256>::new(key),
            key_id: key_id.to_string(),
        })
    }

    /// The signer configured in the environment, or `None` when either
    /// variable is unset or blank (self-hosted, dev). Only one of the two set,
    /// or a set but unusable value, is logged and also yields `None`, so a bad
    /// key disables the feature instead of failing boot.
    pub fn from_env() -> Option<Self> {
        let read = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
        Self::from_parts(read(SIGNING_KEY_ENV), read(KEY_ID_ENV))
    }

    /// [`from_env`](Self::from_env) over already-read values.
    fn from_parts(pem: Option<String>, key_id: Option<String>) -> Option<Self> {
        let (pem, key_id) = match (pem, key_id) {
            (Some(pem), Some(key_id)) => (pem, key_id),
            (None, None) => return None,
            (Some(_), None) => {
                tracing::warn!(
                    "Domain Connect signing disabled: {SIGNING_KEY_ENV} is set but {KEY_ID_ENV} is not"
                );
                return None;
            }
            (None, Some(_)) => {
                tracing::warn!(
                    "Domain Connect signing disabled: {KEY_ID_ENV} is set but {SIGNING_KEY_ENV} is not"
                );
                return None;
            }
        };
        match Self::from_pem(&pem, &key_id) {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Domain Connect signing disabled");
                None
            }
        }
    }

    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// Standard base64 of the RS256 signature over `message`.
    pub fn sign_b64(&self, message: &[u8]) -> String {
        let sig = self.key.sign(message);
        base64::engine::general_purpose::STANDARD.encode(sig.to_bytes())
    }
}

/// `application/x-www-form-urlencoded` encoding of one key or value, the
/// encoding the Domain Connect reference library signs (space becomes `+`).
pub fn encode_component(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

/// Join `params` into an encoded query string, in the order given.
pub fn encode_query(params: &[(&str, &str)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", encode_component(k), encode_component(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Sign `query` and append `key` then `sig`, so the signature is last.
pub fn signed_query(query: &str, signer: &Signer) -> String {
    let sig = signer.sign_b64(query.as_bytes());
    format!(
        "{query}&key={}&sig={}",
        encode_component(signer.key_id()),
        encode_component(&sig)
    )
}

#[cfg(test)]
mod tests {
    use super::super::test_support::{test_key, test_pem};
    use super::*;
    use rsa::pkcs1v15::{Signature, VerifyingKey};
    use rsa::pkcs8::LineEnding;
    use rsa::signature::Verifier;
    use rsa::RsaPublicKey;

    /// What a DNS provider does: split `key` and `sig` off the received query,
    /// verify the rest against the published public key.
    fn provider_verifies(query: &str, public: &RsaPublicKey) -> bool {
        let Some((signed, tail)) = query.split_once("&key=") else {
            return false;
        };
        let Some((_, sig)) = tail.split_once("&sig=") else {
            return false;
        };
        let sig: String = url::form_urlencoded::parse(format!("s={sig}").as_bytes())
            .next()
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(sig) else {
            return false;
        };
        let Ok(sig) = Signature::try_from(bytes.as_slice()) else {
            return false;
        };
        VerifyingKey::<Sha256>::new(public.clone())
            .verify(signed.as_bytes(), &sig)
            .is_ok()
    }

    #[test]
    fn signature_round_trips_against_the_public_key() {
        let signer = Signer::from_pem(&test_pem(), "_dcpubkeyv1").expect("signer");
        let query = encode_query(&[("domain", "example.com"), ("dkim", "ABC+/=")]);
        let full = signed_query(&query, &signer);
        let public = RsaPublicKey::from(test_key());
        assert!(provider_verifies(&full, &public));
        assert!(full.contains("&key=_dcpubkeyv1&sig="), "{full}");

        // A changed byte in the signed part fails.
        let tampered = full.replacen("example.com", "example.org", 1);
        assert!(!provider_verifies(&tampered, &public));
    }

    #[test]
    fn sig_is_the_last_parameter() {
        let signer = Signer::from_pem(&test_pem(), "_dcpubkeyv1").expect("signer");
        let full = signed_query("domain=example.com", &signer);
        let last = full.rsplit('&').next().unwrap_or_default();
        assert!(last.starts_with("sig="), "{full}");
    }

    #[test]
    fn accepts_pkcs1_and_escaped_newlines() {
        use rsa::pkcs1::EncodeRsaPrivateKey;
        let pkcs1 = test_key()
            .to_pkcs1_pem(LineEnding::LF)
            .expect("pkcs1")
            .to_string();
        assert!(Signer::from_pem(&pkcs1, "_dcpubkeyv1").is_ok());
        let one_line = test_pem().replace('\n', "\\n");
        assert!(Signer::from_pem(&one_line, "_dcpubkeyv1").is_ok());
    }

    #[test]
    fn rejects_bad_keys_and_key_ids() {
        assert_eq!(
            Signer::from_pem("not a key", "_dcpubkeyv1").unwrap_err(),
            SignerError::BadKey
        );
        assert_eq!(
            Signer::from_pem(&test_pem(), "bad.key").unwrap_err(),
            SignerError::BadKeyId
        );
        assert_eq!(
            Signer::from_pem(&test_pem(), "").unwrap_err(),
            SignerError::BadKeyId
        );
    }

    #[test]
    fn half_configured_env_is_unavailable() {
        assert!(Signer::from_parts(None, None).is_none());
        assert!(Signer::from_parts(Some(test_pem()), None).is_none());
        assert!(Signer::from_parts(None, Some("_dcpubkeyv1".into())).is_none());
        assert!(Signer::from_parts(Some(test_pem()), Some("_dcpubkeyv1".into())).is_some());
    }

    #[test]
    fn debug_never_prints_the_key() {
        let signer = Signer::from_pem(&test_pem(), "_dcpubkeyv1").expect("signer");
        let shown = format!("{signer:?}");
        assert!(shown.contains("_dcpubkeyv1"));
        assert!(!shown.contains("PRIVATE"));
    }

    #[test]
    fn query_encoding_is_form_style() {
        assert_eq!(
            encode_query(&[("a", "v=DKIM1; k=rsa; p=AB+/="), ("b", "x&y")]),
            "a=v%3DDKIM1%3B+k%3Drsa%3B+p%3DAB%2B%2F%3D&b=x%26y"
        );
    }
}
