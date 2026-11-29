//! DKIM domain verification.
//!
//! A workspace publishes our public key at `<selector>._domainkey.<domain>`.
//! This module resolves that TXT record and compares the published `p=` key to
//! ours, flipping `verification_status` between `pending` and `verified`.
//!
//! A DKIM TXT lookup queries public DNS for a record of an admin-supplied
//! domain; it is not an outbound connection to a tenant host, so it does not
//! go through the HTTP SSRF egress guard. We use hickory directly, mirroring
//! the guest MX pre-flight in `handlers::guest`.

use std::time::Duration;

use crate::db::Pool;
use crate::models::workspace_email_verification_status as status;
use crate::repository::workspace_email_settings as ws_settings;
use crate::sync::session::{run_in_workspace, BackgroundRunError};

#[derive(Debug)]
pub enum VerifyError {
    /// The workspace isn't in verified-domain mode / has no DKIM key.
    NotProvisioned,
    /// DNS lookup failed (resolver build or a transient error).
    Dns(String),
    /// Reading or writing the settings row failed.
    Background(BackgroundRunError),
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotProvisioned => write!(f, "workspace has no DKIM domain to verify"),
            Self::Dns(e) => write!(f, "DNS lookup: {e}"),
            Self::Background(e) => write!(f, "verification db: {e}"),
        }
    }
}
impl std::error::Error for VerifyError {}

/// Strip all whitespace. DNS UIs wrap long `p=` values and split TXT into
/// <=255-char segments, so the key is compared whitespace-insensitively.
fn strip_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Extract the `p=` (public key) value from a DKIM TXT record, whitespace
/// stripped, or `None` if absent. Tags are `;`-separated `name=value`; the
/// `p=` value's base64 padding (`=`) is preserved because we split on the
/// first `=` only.
fn extract_p_tag(txt: &str) -> Option<String> {
    txt.split(';')
        .filter_map(|part| part.split_once('='))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("p"))
        .map(|(_, v)| strip_ws(v))
}

/// What is published at the selector, against our key.
///
/// Receivers fetch every TXT record at `<selector>._domainkey.<domain>`, and a
/// second record there (an older key, or a DNS provider that adds beside an
/// existing record instead of replacing it) makes DKIM fail for them. So a
/// match needs exactly one record, carrying our key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DkimRecordState {
    /// Exactly one record, carrying our key.
    Match,
    /// Nothing published.
    Missing,
    /// One record, with another key or none.
    Mismatch,
    /// More than one record at the name.
    Conflict,
}

/// Classify the TXT records at the selector. Compares the key, not the
/// literal record, since providers reformat TXT (segment splits, added
/// whitespace, reordered tags).
pub fn record_state(published: &[String], expected_public_b64: &str) -> DkimRecordState {
    match published {
        [] => DkimRecordState::Missing,
        [one] if extract_p_tag(one) == Some(strip_ws(expected_public_b64)) => {
            DkimRecordState::Match
        }
        [_] => DkimRecordState::Mismatch,
        _ => DkimRecordState::Conflict,
    }
}

/// Single source of truth for the email-auth DNS resolver, shared by the DKIM
/// verifier (`txt_lookup`) and the diagnostics panel (`dns_diagnostics::mx_lookup`).
///
/// Builds from the host's system configuration (`/etc/resolv.conf`) rather than a
/// hardcoded public resolver. Hardcoding `8.8.8.8` was the anti-pattern: it
/// ignores the host's DNS config and assumes public UDP reachability, which the
/// hosted (Fly) environment doesn't provide (DNS is reachable only via the
/// internal resolver), so every lookup failed there with "no connections
/// available". The host resolver is correct in every environment, hosted recurses
/// public records via the internal resolver, self-host uses the operator's.
pub(crate) fn email_auth_resolver() -> Result<hickory_resolver::TokioResolver, String> {
    use hickory_resolver::config::ResolverOpts;
    use hickory_resolver::TokioResolver;

    let mut opts = ResolverOpts::default();
    opts.timeout = Duration::from_secs(5);
    opts.attempts = 2;
    TokioResolver::builder_tokio()
        .map_err(|e| format!("resolver build (system conf): {e}"))?
        .with_options(opts)
        .build()
        .map_err(|e| format!("resolver build: {e}"))
}

/// Resolve the TXT records at `name`. NXDOMAIN / no-records yields an empty
/// list (the record isn't published yet), not an error. Shared with the
/// DNS-diagnostics panel ([`crate::services::dns_diagnostics`]).
pub(crate) async fn txt_lookup(name: &str) -> Result<Vec<String>, VerifyError> {
    use hickory_resolver::net::{DnsError, NetError};
    use hickory_resolver::proto::rr::RData;

    let resolver = email_auth_resolver().map_err(VerifyError::Dns)?;

    match resolver.txt_lookup(name).await {
        // `TXT`'s Display concatenates its <=255-char segments into the full
        // record value.
        Ok(lookup) => Ok(lookup
            .answers()
            .iter()
            .filter_map(|rec| match &rec.data {
                RData::TXT(txt) => Some(txt.to_string()),
                _ => None,
            })
            .collect()),
        Err(NetError::Dns(DnsError::NoRecordsFound(_))) => Ok(Vec::new()),
        Err(e) => Err(VerifyError::Dns(e.to_string())),
    }
}

/// Verify the workspace's DKIM domain: resolve the published record, compare
/// it to our key, and persist `verified` or `pending`. Returns the new status.
/// Reads the expected record on a pinned connection and releases it before the
/// (slow) DNS lookup, then writes the result on a fresh one.
/// The outcome of one verify: the stored status and what DNS showed.
#[derive(Debug, Clone, Copy)]
pub struct DkimCheck {
    pub status: &'static str,
    pub record: DkimRecordState,
}

pub async fn verify_dkim_domain(pool: &Pool, workspace_id: i32) -> Result<DkimCheck, VerifyError> {
    let record = run_in_workspace(pool, "dkim-verify-read", workspace_id, |conn| {
        let row = ws_settings::get_for_workspace(conn, workspace_id)?
            .ok_or(diesel::result::Error::NotFound)?;
        ws_settings::dns_record_for(&row)
            .map_err(|e| diesel::result::Error::QueryBuilderError(e.to_string().into()))
    })
    .map_err(VerifyError::Background)?
    .ok_or(VerifyError::NotProvisioned)?;

    let published = txt_lookup(&record.name).await?;
    let record_state = record_state(&published, &record.public_b64);
    let verified = record_state == DkimRecordState::Match;
    let new_status = if verified {
        status::VERIFIED
    } else {
        status::PENDING
    };
    let verified_at = verified.then(|| chrono::Utc::now().naive_utc());

    run_in_workspace(pool, "dkim-verify-write", workspace_id, |conn| {
        ws_settings::set_verification_status(conn, workspace_id, new_status, verified_at)
    })
    .map_err(VerifyError::Background)?;

    Ok(DkimCheck {
        status: new_status,
        record: record_state,
    })
}

/// Outcome of one [`reverify_all`] sweep.
#[derive(Debug, Default, Clone, Copy)]
pub struct ReverifyStats {
    /// Verified domains re-checked this run.
    pub checked: usize,
    /// Still resolving to our key.
    pub still_verified: usize,
    /// Record gone: reverted to `pending` (sends fall back to platform).
    pub reverted: usize,
    /// Transient lookup error: status left unchanged.
    pub errored: usize,
}

/// Re-check every workspace currently in verified-domain mode with status
/// `verified`, confirming the published DKIM record still resolves to our key.
///
/// A domain whose record has disappeared flips back to `pending`, so the
/// resolver reverts it to the platform fallback identity rather than keep
/// DKIM-signing with a key receivers can no longer fetch (which would fail
/// DKIM/DMARC and silently tank the tenant's deliverability). A transient DNS
/// error leaves the status untouched: `verify_dkim_domain` only writes after a
/// successful lookup, and an empty result (NXDOMAIN / no records) is the
/// "record gone" signal, so a resolver blip never causes a false revert.
///
/// Runs as a scheduled job. Lists verified workspaces under a bypass connection
/// (cross-workspace scan), then re-verifies each one workspace-pinned.
pub async fn reverify_all(pool: &Pool) -> Result<ReverifyStats, VerifyError> {
    // cross-tenant: cross-workspace scan of verified domains; each is then verified via run_in_workspace.
    let ids = crate::sync::session::background_run(pool, "dkim-reverify-list", |conn| {
        ws_settings::verified_domain_workspace_ids(conn)
    })
    .map_err(VerifyError::Background)?;

    let mut stats = ReverifyStats::default();
    for workspace_id in ids {
        stats.checked += 1;
        match verify_dkim_domain(pool, workspace_id).await {
            Ok(c) if c.status == status::VERIFIED => stats.still_verified += 1,
            Ok(c) => {
                stats.reverted += 1;
                tracing::warn!(
                    workspace_id,
                    outcome = ?c.record,
                    "DKIM domain re-verification failed: the selector no longer holds exactly \
                     our record; reverted to pending, sends now use the platform fallback identity"
                );
            }
            Err(e) => {
                stats.errored += 1;
                tracing::warn!(
                    workspace_id,
                    error = %e,
                    "DKIM domain re-verification errored (transient); status left unchanged"
                );
            }
        }
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEF";

    fn state(published: &[&str], expected: &str) -> DkimRecordState {
        let published: Vec<String> = published.iter().map(|s| s.to_string()).collect();
        record_state(&published, expected)
    }

    #[test]
    fn matches_exact_record() {
        assert_eq!(
            state(&[&format!("v=DKIM1; k=rsa; p={KEY}")], KEY),
            DkimRecordState::Match
        );
    }

    #[test]
    fn matches_with_wrapped_whitespace_in_key() {
        // Some DNS UIs insert spaces / tabs into a long p= value.
        assert_eq!(
            state(&["v=DKIM1; k=rsa; p=MIIBIjAN Bgkqhki\tG9w0BAQEF"], KEY),
            DkimRecordState::Match
        );
    }

    #[test]
    fn matches_with_reordered_and_extra_tags() {
        assert_eq!(
            state(&[&format!("k=rsa; t=s; p={KEY}; s=email")], KEY),
            DkimRecordState::Match
        );
    }

    #[test]
    fn matches_when_expected_has_whitespace() {
        assert_eq!(
            state(
                &[&format!("v=DKIM1; k=rsa; p={KEY}")],
                "MIIBIjAN Bgkqhki G9w0BAQEF"
            ),
            DkimRecordState::Match
        );
    }

    #[test]
    fn mismatch_for_different_key_or_no_p_tag() {
        assert_eq!(
            state(&["v=DKIM1; k=rsa; p=DIFFERENTKEY"], KEY),
            DkimRecordState::Mismatch
        );
        assert_eq!(state(&["v=DKIM1; k=rsa"], KEY), DkimRecordState::Mismatch);
    }

    #[test]
    fn missing_when_unpublished() {
        assert_eq!(state(&[], KEY), DkimRecordState::Missing);
    }

    #[test]
    fn two_records_are_a_conflict_even_when_one_matches() {
        assert_eq!(
            state(
                &[
                    "v=DKIM1; k=rsa; p=OLDKEY",
                    &format!("v=DKIM1; k=rsa; p={KEY}")
                ],
                KEY
            ),
            DkimRecordState::Conflict
        );
        assert_eq!(
            state(
                &[
                    &format!("v=DKIM1; k=rsa; p={KEY}"),
                    &format!("v=DKIM1; k=rsa; p={KEY}")
                ],
                KEY
            ),
            DkimRecordState::Conflict
        );
    }

    #[test]
    fn preserves_base64_padding() {
        let key = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQE=";
        assert_eq!(
            state(&[&format!("v=DKIM1; k=rsa; p={key}")], key),
            DkimRecordState::Match
        );
    }
}
