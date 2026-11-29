//! Domain Connect one-click DNS setup for a workspace's sending domain.
//!
//! Hosted Nosdesk signs a workspace's mail with a per-workspace DKIM key the
//! customer publishes as one TXT record. When the domain's DNS provider
//! supports Domain Connect and has enabled our templates, the admin can add
//! that record with one click instead of copying it: we send the browser to
//! the provider's synchronous apply URL, signed with our key, and the provider
//! sends it back to the admin email page, where the existing verify runs.
//!
//! A URL signed by Nosdesk is a strong prompt at the provider, so one is minted
//! only for an admin who holds a verified address at the sending domain or its
//! organisational domain, at a limited rate, and only towards a provider we
//! have onboarded.
//!
//! Templates live in `deploy/domain-connect/templates/` (provider
//! `nosdesk.com`, services `email-dkim` and `email-dmarc`). The signing key is
//! hosted-only configuration ([`signing::SIGNING_KEY_ENV`],
//! [`signing::KEY_ID_ENV`]); without it the feature reports unavailable and
//! the admin sees only the manual record.

use std::sync::{Arc, OnceLock};

use async_trait::async_trait;
use serde::Serialize;

pub mod discovery;
pub mod signing;
pub mod state;

pub use discovery::{
    Discovery, DiscoveryError, LiveDirectory, ProviderDirectory, ProviderSettings,
};
pub use signing::{Signer, SignerError};
pub use state::StateContext;

use crate::services::dkim_verification::{record_state, DkimRecordState};
use crate::utils::email_domains::organisational_domain;

/// Our provider id in the Domain Connect templates repository.
pub const PROVIDER_ID: &str = "nosdesk.com";

/// Query parameter carrying the state token inside `redirect_uri`. Cloudflare
/// ignores the spec's `state` parameter, so the token also rides in the
/// redirect URI itself, which the signature covers.
pub const RETURN_STATE_PARAM: &str = "dc_state";

/// The admin page the provider sends the browser back to, under the agent
/// origin (and the workspace slug in path mode).
const RETURN_PATH: &str = "admin/email";

/// Apply URLs one admin may mint per window.
pub const MINTS_PER_ADMIN: u32 = 10;
/// Apply URLs one workspace may mint per window, across its admins.
pub const MINTS_PER_WORKSPACE: u32 = 30;
/// The minting window.
pub const MINT_WINDOW_SECS: u64 = 60 * 60;

/// A Nosdesk template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Service {
    /// `<selector>._domainkey` TXT carrying the workspace's DKIM public key.
    #[serde(rename = "email-dkim")]
    EmailDkim,
    /// `_dmarc` TXT with a monitoring-only policy, offered only when no DMARC
    /// record covers the domain (Cloudflare ignores conflict matching, so
    /// applying it over an existing record would leave two).
    #[serde(rename = "email-dmarc")]
    EmailDmarc,
}

impl Service {
    pub fn id(self) -> &'static str {
        match self {
            Self::EmailDkim => "email-dkim",
            Self::EmailDmarc => "email-dmarc",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "email-dkim" => Some(Self::EmailDkim),
            "email-dmarc" => Some(Self::EmailDmarc),
            _ => None,
        }
    }
}

/// Why one-click setup isn't offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unavailable {
    /// No signing key on this server (self-hosted, dev).
    Unconfigured,
    /// The workspace has no sending domain with a DKIM key yet.
    NoDomain,
    /// The admin holds no verified address at the domain or its
    /// organisational domain.
    DomainNotProven,
    /// The domain's DNS provider doesn't support Domain Connect, or isn't one
    /// we have onboarded.
    NoProvider,
    /// DNS or the provider's endpoint failed; try again later.
    LookupFailed,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderView {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DkimStatus {
    /// The provider has enabled this template and can apply it.
    pub supported: bool,
    /// Another record already sits at the selector name, so the admin must
    /// replace it by hand (applying would leave two).
    pub blocked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DmarcStatus {
    pub supported: bool,
    /// No DMARC record covers the sending domain, so adding one helps.
    pub needed: bool,
}

/// What the admin page shows.
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub available: bool,
    pub reason: Option<Unavailable>,
    pub provider: Option<ProviderView>,
    pub dkim: DkimStatus,
    pub dmarc: DmarcStatus,
}

impl Status {
    pub fn unavailable(reason: Unavailable) -> Self {
        Self {
            available: false,
            reason: Some(reason),
            provider: None,
            dkim: DkimStatus {
                supported: false,
                blocked: false,
            },
            dmarc: DmarcStatus {
                supported: false,
                needed: false,
            },
        }
    }
}

/// The sending domain's DKIM record, as stored.
pub struct DkimTarget<'a> {
    pub domain: &'a str,
    /// `<selector>._domainkey.<domain>`.
    pub record_name: &'a str,
    pub selector: &'a str,
    pub public_b64: &'a str,
}

/// True when one of `verified_addresses` is at `domain` or at its
/// organisational domain. A free-mail domain is never proven this way, since an
/// address there stands for anyone with a personal account.
pub fn domain_proven(domain: &str, verified_addresses: &[String]) -> bool {
    let domain = domain.trim().to_ascii_lowercase();
    if crate::utils::free_mail::is_free_mail(&domain) {
        return false;
    }
    let org = organisational_domain(&domain);
    verified_addresses.iter().any(|addr| {
        let Some((_, at)) = addr.trim().rsplit_once('@') else {
            return false;
        };
        let at = at.to_ascii_lowercase();
        at == domain || org.as_deref() == Some(at.as_str())
    })
}

/// The names DMARC could come from for `domain`: the domain itself, each label
/// between it and the organisational domain, and the organisational domain.
pub fn dmarc_policy_names(domain: &str) -> Vec<String> {
    let domain = domain.to_ascii_lowercase();
    let Some(org) = organisational_domain(&domain) else {
        return vec![domain];
    };
    let mut names = Vec::new();
    let mut current = domain.as_str();
    loop {
        names.push(current.to_string());
        if current == org {
            break;
        }
        match current.split_once('.') {
            Some((_, parent)) if parent.len() >= org.len() => current = parent,
            _ => break,
        }
    }
    names
}

/// How many of `records` are DMARC policies.
fn dmarc_count(records: &[String]) -> usize {
    records
        .iter()
        .filter(|r| r.trim_start().to_ascii_lowercase().starts_with("v=dmarc1"))
        .count()
}

/// The rate limiter's store could not be reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimiterUnavailable;

/// Counts for the mint rate limit, per key, over a window.
#[async_trait]
pub trait MintLimiter: Send + Sync {
    /// Attempts counted under `key` in the current window.
    async fn count(&self, key: &str) -> Result<u32, LimiterUnavailable>;
    /// Count one attempt under `key`, starting the window on the first.
    async fn record(&self, key: &str, window_secs: u64) -> Result<(), LimiterUnavailable>;
}

/// Whether a mint may go ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MintVerdict {
    Allowed,
    /// The admin or the workspace is over its limit.
    Limited,
    /// The count can't be kept, so minting is refused (the manual record still
    /// works).
    Unavailable,
}

/// The shared Redis limiter.
pub struct RedisMintLimiter;

#[async_trait]
impl MintLimiter for RedisMintLimiter {
    async fn count(&self, key: &str) -> Result<u32, LimiterUnavailable> {
        use crate::utils::rate_limit::{get_redis_url, RateLimiter};
        RateLimiter::get_attempt_count(&get_redis_url(), key)
            .await
            .map_err(|e| {
                tracing::warn!(error = %e, "Domain Connect mint limit unavailable");
                LimiterUnavailable
            })
    }

    async fn record(&self, key: &str, window_secs: u64) -> Result<(), LimiterUnavailable> {
        use crate::utils::rate_limit::{get_redis_url, RateLimiter};
        RateLimiter::increment_attempt(&get_redis_url(), key, window_secs)
            .await
            .map_err(|e| {
                tracing::warn!(error = %e, "Domain Connect mint limit unavailable");
                LimiterUnavailable
            })
    }
}

/// The configured Domain Connect service.
pub struct DomainConnect {
    signer: Option<Signer>,
    state_key: Option<Vec<u8>>,
    /// The agent app origin (`FRONTEND_URL`), where the provider returns.
    app_origin: Option<String>,
    directory: Arc<dyn ProviderDirectory>,
    limiter: Arc<dyn MintLimiter>,
}

impl DomainConnect {
    pub fn new(
        signer: Option<Signer>,
        state_key: Option<Vec<u8>>,
        app_origin: Option<String>,
        directory: Arc<dyn ProviderDirectory>,
        limiter: Arc<dyn MintLimiter>,
    ) -> Self {
        let app_origin = app_origin
            .map(|o| o.trim().trim_end_matches('/').to_string())
            .filter(|o| o.starts_with("https://") || o.starts_with("http://"));
        Self {
            signer,
            state_key,
            app_origin,
            directory,
            limiter,
        }
    }

    /// From `DOMAIN_CONNECT_SIGNING_KEY`, `DOMAIN_CONNECT_KEY_ID`,
    /// `JWT_SECRET` and `FRONTEND_URL`, with live DNS, HTTP and Redis.
    pub fn from_env() -> Self {
        Self::new(
            Signer::from_env(),
            state::key_from_env(),
            std::env::var("FRONTEND_URL").ok(),
            Arc::new(LiveDirectory),
            Arc::new(RedisMintLimiter),
        )
    }

    /// The process-wide instance, read from the environment once. Handlers use
    /// an injected `web::Data<Arc<DomainConnect>>` instead when one is present.
    pub fn global() -> &'static Arc<DomainConnect> {
        static INSTANCE: OnceLock<Arc<DomainConnect>> = OnceLock::new();
        INSTANCE.get_or_init(|| Arc::new(Self::from_env()))
    }

    /// Whether one-click setup can run on this server at all.
    pub fn available(&self) -> bool {
        self.signer.is_some() && self.state_key.is_some() && self.app_origin.is_some()
    }

    pub fn directory(&self) -> &dyn ProviderDirectory {
        self.directory.as_ref()
    }

    /// Find the onboarded provider hosting `domain`'s zone (its organisational
    /// domain), or `None`.
    pub async fn discover(&self, domain: &str) -> Result<Option<Discovery>, DiscoveryError> {
        let Some(zone) = organisational_domain(domain) else {
            return Ok(None);
        };
        let Some(provider) = self.directory.settings(&zone).await? else {
            return Ok(None);
        };
        if !discovery::is_onboarded(&provider) {
            tracing::info!(
                provider_id = %provider.provider_id,
                "Domain Connect provider is not onboarded"
            );
            return Ok(None);
        }
        Ok(Some(Discovery {
            host: discovery::relative_host(domain, &zone),
            zone,
            provider,
        }))
    }

    /// Check the admin's and the workspace's limits, and count the mint
    /// against both only when neither refuses, so a refusal spends nothing.
    pub async fn mint_verdict(&self, workspace_id: i32, admin: uuid::Uuid) -> MintVerdict {
        let admin_key = format!("domain_connect_mint_admin:{admin}");
        let ws_key = format!("domain_connect_mint_ws:{workspace_id}");
        let (admin_count, ws_count) =
            tokio::join!(self.limiter.count(&admin_key), self.limiter.count(&ws_key));
        let (Ok(admin_count), Ok(ws_count)) = (admin_count, ws_count) else {
            return MintVerdict::Unavailable;
        };
        if admin_count >= MINTS_PER_ADMIN || ws_count >= MINTS_PER_WORKSPACE {
            return MintVerdict::Limited;
        }
        let (a, w) = tokio::join!(
            self.limiter.record(&admin_key, MINT_WINDOW_SECS),
            self.limiter.record(&ws_key, MINT_WINDOW_SECS),
        );
        if a.is_err() || w.is_err() {
            return MintVerdict::Unavailable;
        }
        MintVerdict::Allowed
    }

    /// True when a record other than ours sits at the selector name, so
    /// applying would leave two. A failed lookup is an error, not a finding.
    pub async fn dkim_blocked(&self, target: &DkimTarget<'_>) -> Result<bool, DiscoveryError> {
        let records = self.directory.txt(target.record_name).await?;
        Ok(matches!(
            record_state(&records, target.public_b64),
            DkimRecordState::Mismatch | DkimRecordState::Conflict
        ))
    }

    /// True when no DMARC record exists at the domain, any label between it and
    /// the organisational domain, or the organisational domain. A policy there
    /// already covers the domain, and a `p=none` record beside or below it
    /// would weaken or duplicate it. A failed lookup is an error, not a finding.
    pub async fn dmarc_needed(&self, domain: &str) -> Result<bool, DiscoveryError> {
        for name in dmarc_policy_names(domain) {
            let records = self.directory.txt(&format!("_dmarc.{name}")).await?;
            if dmarc_count(&records) > 0 {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The DMARC records now at `_dmarc.<domain>`, after an apply: one is
    /// right, none means DNS hasn't caught up, more is a conflict.
    pub async fn dmarc_state(&self, domain: &str) -> Option<DkimRecordState> {
        let records = self.directory.txt(&format!("_dmarc.{domain}")).await.ok()?;
        Some(match dmarc_count(&records) {
            0 => DkimRecordState::Missing,
            1 => DkimRecordState::Match,
            _ => DkimRecordState::Conflict,
        })
    }

    /// What one-click setup can do for the sending domain. Lookup failures
    /// degrade to "not offered" rather than an error, since the manual path
    /// still works. `proven`: the admin holds a verified address at the domain.
    pub async fn status(&self, target: &DkimTarget<'_>, proven: bool) -> Status {
        if !self.available() {
            return Status::unavailable(Unavailable::Unconfigured);
        }
        if !proven {
            return Status::unavailable(Unavailable::DomainNotProven);
        }
        let found = match self.discover(target.domain).await {
            Ok(Some(d)) => d,
            Ok(None) => return Status::unavailable(Unavailable::NoProvider),
            Err(e) => {
                tracing::info!(error = %e, "Domain Connect discovery failed");
                return Status::unavailable(Unavailable::LookupFailed);
            }
        };
        let provider = ProviderView {
            id: found.provider.provider_id.clone(),
            name: found.provider.display_name.clone(),
        };
        if found.provider.url_sync_ux.is_none() {
            return Status {
                provider: Some(provider),
                ..Status::unavailable(Unavailable::NoProvider)
            };
        }
        let (dkim, dmarc, needed, blocked) = tokio::join!(
            self.directory
                .template_supported(&found.provider, Service::EmailDkim),
            self.directory
                .template_supported(&found.provider, Service::EmailDmarc),
            self.dmarc_needed(target.domain),
            self.dkim_blocked(target),
        );
        // A failed lookup offers nothing rather than claim a record is there.
        let lookup_failed = blocked.is_err() || needed.is_err();
        let (blocked, needed) = (blocked.unwrap_or(false), needed.unwrap_or(false));
        let dkim = dkim.unwrap_or(false) && !lookup_failed;
        let dmarc = dmarc.unwrap_or(false) && !lookup_failed;
        let available = (dkim && !blocked) || (dmarc && needed);
        Status {
            available,
            reason: (lookup_failed && !available).then_some(Unavailable::LookupFailed),
            provider: Some(provider),
            dkim: DkimStatus {
                supported: dkim,
                blocked,
            },
            dmarc: DmarcStatus {
                supported: dmarc,
                needed,
            },
        }
    }

    /// Mint the return state for `service`. `None` when unconfigured.
    pub fn mint_state(&self, ctx: &StateContext<'_>, service: Service, now: i64) -> Option<String> {
        Some(state::mint(self.state_key.as_deref()?, ctx, service, now))
    }

    /// The service a returned state was minted for, if it checks out.
    pub fn check_state(&self, ctx: &StateContext<'_>, token: &str, now: i64) -> Option<Service> {
        state::verify(self.state_key.as_deref()?, ctx, token, now)
    }

    /// Where the provider sends the browser back: the admin email page on the
    /// agent origin, with the state token in the query. `slug` is the
    /// workspace slug when the agent app selects workspaces by path.
    pub fn return_uri(&self, slug: Option<&str>, state: &str) -> Option<String> {
        let origin = self.app_origin.as_deref()?;
        let prefix = slug.map(|s| format!("/{s}")).unwrap_or_default();
        Some(format!(
            "{origin}{prefix}/{RETURN_PATH}?{RETURN_STATE_PARAM}={}",
            signing::encode_component(state)
        ))
    }

    /// The signed synchronous apply URL. For DKIM, `dkim` carries the selector
    /// (`%selector%`) and the `p=` value alone (`%dkim%`; the template supplies
    /// `v=DKIM1; k=rsa;`). Parameters are sorted by name before signing, then
    /// `key` and `sig` follow, `sig` last.
    pub fn apply_url(
        &self,
        found: &Discovery,
        service: Service,
        dkim: Option<&DkimTarget<'_>>,
        redirect_uri: &str,
        state: &str,
    ) -> Option<String> {
        let signer = self.signer.as_ref()?;
        let sync_ux = found.provider.url_sync_ux.as_deref()?;
        let mut params: Vec<(&str, &str)> = vec![
            ("domain", found.zone.as_str()),
            ("redirect_uri", redirect_uri),
            ("state", state),
        ];
        if !found.host.is_empty() {
            params.push(("host", found.host.as_str()));
        }
        if service == Service::EmailDkim {
            let target = dkim?;
            params.push(("dkim", target.public_b64));
            params.push(("selector", target.selector));
        }
        params.sort_by(|a, b| a.0.cmp(b.0));
        let query = signing::signed_query(&signing::encode_query(&params), signer);
        Some(format!(
            "{}/v2/domainTemplates/providers/{PROVIDER_ID}/services/{}/apply?{query}",
            sync_ux.trim_end_matches('/'),
            service.id()
        ))
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use rsa::RsaPrivateKey;

    use super::*;

    /// A throwaway 2048-bit key, made once per test binary.
    pub fn test_key() -> &'static RsaPrivateKey {
        static KEY: OnceLock<RsaPrivateKey> = OnceLock::new();
        KEY.get_or_init(|| {
            RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 2048).expect("generate test key")
        })
    }

    pub fn test_pem() -> String {
        use rsa::pkcs8::{EncodePrivateKey, LineEnding};
        test_key()
            .to_pkcs8_pem(LineEnding::LF)
            .expect("encode test key")
            .to_string()
    }

    pub fn cloudflare() -> ProviderSettings {
        ProviderSettings {
            provider_id: "cloudflare.com".into(),
            display_name: "Cloudflare".into(),
            url_sync_ux: Some("https://dash.cloudflare.com/domainconnect".into()),
            url_api: "https://api.cloudflare.com/client/v4/dns/domainconnect".into(),
        }
    }

    /// A directory with fixed answers.
    pub struct FixedDirectory {
        /// The zone it hosts and the settings it answers with.
        pub zone: Option<(&'static str, ProviderSettings)>,
        pub dkim: bool,
        pub dmarc: bool,
        /// TXT records by name.
        pub txt: HashMap<String, Vec<String>>,
    }

    impl FixedDirectory {
        pub fn cloudflare_zone(zone: &'static str) -> Self {
            Self {
                zone: Some((zone, cloudflare())),
                dkim: true,
                dmarc: true,
                txt: HashMap::new(),
            }
        }

        pub fn with_txt(mut self, name: &str, value: &str) -> Self {
            self.txt
                .entry(name.to_string())
                .or_default()
                .push(value.to_string());
            self
        }
    }

    #[async_trait]
    impl ProviderDirectory for FixedDirectory {
        async fn settings(&self, zone: &str) -> Result<Option<ProviderSettings>, DiscoveryError> {
            Ok(self
                .zone
                .as_ref()
                .filter(|(z, _)| *z == zone)
                .map(|(_, p)| p.clone()))
        }

        async fn template_supported(
            &self,
            _provider: &ProviderSettings,
            service: Service,
        ) -> Result<bool, DiscoveryError> {
            Ok(match service {
                Service::EmailDkim => self.dkim,
                Service::EmailDmarc => self.dmarc,
            })
        }

        async fn txt(&self, name: &str) -> Result<Vec<String>, DiscoveryError> {
            Ok(self.txt.get(name).cloned().unwrap_or_default())
        }
    }

    /// Answers settings and templates like Cloudflare, but every TXT lookup
    /// fails.
    pub struct FailingTxt(pub FixedDirectory);

    #[async_trait]
    impl ProviderDirectory for FailingTxt {
        async fn settings(&self, zone: &str) -> Result<Option<ProviderSettings>, DiscoveryError> {
            self.0.settings(zone).await
        }

        async fn template_supported(
            &self,
            provider: &ProviderSettings,
            service: Service,
        ) -> Result<bool, DiscoveryError> {
            self.0.template_supported(provider, service).await
        }

        async fn txt(&self, _name: &str) -> Result<Vec<String>, DiscoveryError> {
            Err(DiscoveryError::Dns("SERVFAIL".into()))
        }
    }

    /// Counts in memory, per key. `down` stands in for an unreachable store.
    #[derive(Default)]
    pub struct MemoryLimiter {
        pub counts: Mutex<HashMap<String, u32>>,
        pub down: bool,
    }

    impl MemoryLimiter {
        pub fn down() -> Self {
            Self {
                down: true,
                ..Self::default()
            }
        }

        pub fn get(&self, key: &str) -> u32 {
            self.counts
                .lock()
                .expect("lock")
                .get(key)
                .copied()
                .unwrap_or(0)
        }
    }

    #[async_trait]
    impl MintLimiter for MemoryLimiter {
        async fn count(&self, key: &str) -> Result<u32, LimiterUnavailable> {
            if self.down {
                return Err(LimiterUnavailable);
            }
            Ok(self.get(key))
        }

        async fn record(&self, key: &str, _window_secs: u64) -> Result<(), LimiterUnavailable> {
            if self.down {
                return Err(LimiterUnavailable);
            }
            *self
                .counts
                .lock()
                .expect("lock")
                .entry(key.to_string())
                .or_insert(0) += 1;
            Ok(())
        }
    }

    pub fn configured_with(
        directory: FixedDirectory,
        limiter: Arc<MemoryLimiter>,
    ) -> DomainConnect {
        DomainConnect::new(
            Some(Signer::from_pem(&test_pem(), "_dcpubkeyv1").expect("signer")),
            Some(state::derive_key(b"test-secret")),
            Some("https://app.nosdesk.example/".into()),
            Arc::new(directory),
            limiter,
        )
    }

    pub fn configured(directory: FixedDirectory) -> DomainConnect {
        configured_with(directory, Arc::new(MemoryLimiter::default()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rsa::pkcs1v15::{Signature, VerifyingKey};
    use rsa::signature::Verifier;
    use rsa::RsaPublicKey;
    use sha2::Sha256;
    use uuid::Uuid;

    use super::test_support::*;
    use super::*;

    /// A 2048-bit SPKI key in base64 is 392 characters; the DKIM TXT value is
    /// about 410 with its tags.
    fn long_dkim_b64() -> String {
        use base64::Engine;
        use rsa::pkcs8::EncodePublicKey;
        let der = RsaPublicKey::from(test_key())
            .to_public_key_der()
            .expect("spki");
        base64::engine::general_purpose::STANDARD.encode(der.as_bytes())
    }

    fn query_pairs(url: &str) -> Vec<(String, String)> {
        let q = url.split_once('?').expect("query").1;
        url::form_urlencoded::parse(q.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    }

    fn target<'a>(domain: &'a str, name: &'a str, key: &'a str) -> DkimTarget<'a> {
        DkimTarget {
            domain,
            record_name: name,
            selector: "nd-0123abcd",
            public_b64: key,
        }
    }

    #[tokio::test]
    async fn unconfigured_reports_unavailable_without_lookups() {
        let dc = DomainConnect::new(
            None,
            Some(state::derive_key(b"s")),
            Some("https://app.example".into()),
            Arc::new(FixedDirectory::cloudflare_zone("acme.example")),
            Arc::new(MemoryLimiter::default()),
        );
        assert!(!dc.available());
        let t = target("acme.example", "nd-0123abcd._domainkey.acme.example", "K");
        let s = dc.status(&t, true).await;
        assert!(!s.available);
        assert_eq!(s.reason, Some(Unavailable::Unconfigured));
        assert!(s.provider.is_none());

        // No origin to return to is unconfigured too.
        let no_origin = DomainConnect::new(
            Signer::from_pem(&test_pem(), "_dcpubkeyv1").ok(),
            Some(state::derive_key(b"s")),
            Some("not a url".into()),
            Arc::new(FixedDirectory::cloudflare_zone("acme.example")),
            Arc::new(MemoryLimiter::default()),
        );
        assert!(!no_origin.available());
    }

    #[tokio::test]
    async fn status_needs_a_proven_domain() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        let t = target("acme.example", "nd-0123abcd._domainkey.acme.example", "K");
        let s = dc.status(&t, false).await;
        assert_eq!(s.reason, Some(Unavailable::DomainNotProven));
        assert!(s.provider.is_none());
    }

    #[tokio::test]
    async fn status_reports_provider_and_templates() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        let t = target("acme.example", "nd-0123abcd._domainkey.acme.example", "K");
        let s = dc.status(&t, true).await;
        assert!(s.available);
        assert_eq!(
            s.provider.as_ref().map(|p| p.name.as_str()),
            Some("Cloudflare")
        );
        assert!(s.dkim.supported && !s.dkim.blocked);
        assert!(s.dmarc.supported && s.dmarc.needed);
    }

    #[tokio::test]
    async fn status_without_provider_or_with_one_not_onboarded() {
        let dc = configured(FixedDirectory {
            zone: None,
            ..FixedDirectory::cloudflare_zone("x")
        });
        let t = target("acme.example", "nd-0123abcd._domainkey.acme.example", "K");
        assert_eq!(
            dc.status(&t, true).await.reason,
            Some(Unavailable::NoProvider)
        );

        let rogue = ProviderSettings {
            url_sync_ux: Some("https://phish.example/apply".into()),
            ..cloudflare()
        };
        let dc = configured(FixedDirectory {
            zone: Some(("acme.example", rogue)),
            ..FixedDirectory::cloudflare_zone("x")
        });
        assert_eq!(
            dc.status(&t, true).await.reason,
            Some(Unavailable::NoProvider)
        );
    }

    #[tokio::test]
    async fn a_subdomain_discovers_its_organisational_zone() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.co.uk"));
        let found = dc
            .discover("mail.eu.acme.co.uk")
            .await
            .expect("discover")
            .expect("found");
        assert_eq!(found.zone, "acme.co.uk");
        assert_eq!(found.host, "mail.eu");
    }

    #[tokio::test]
    async fn a_foreign_record_at_the_selector_blocks_dkim() {
        let name = "nd-0123abcd._domainkey.acme.example";
        let dc = configured(
            FixedDirectory::cloudflare_zone("acme.example")
                .with_txt(name, "v=DKIM1; k=rsa; p=SOMEONEELSE"),
        );
        let s = dc
            .status(&target("acme.example", name, "OURKEY"), true)
            .await;
        assert!(s.dkim.supported && s.dkim.blocked);

        // Our own record alone isn't a block.
        let dc = configured(
            FixedDirectory::cloudflare_zone("acme.example")
                .with_txt(name, "v=DKIM1; k=rsa; p=OURKEY"),
        );
        assert!(!dc
            .dkim_blocked(&target("acme.example", name, "OURKEY"))
            .await
            .expect("lookup"));
    }

    #[tokio::test]
    async fn a_failed_record_lookup_offers_nothing_and_claims_nothing() {
        let dc = DomainConnect::new(
            Signer::from_pem(&test_pem(), "_dcpubkeyv1").ok(),
            Some(state::derive_key(b"s")),
            Some("https://app.example".into()),
            Arc::new(FailingTxt(FixedDirectory::cloudflare_zone("acme.example"))),
            Arc::new(MemoryLimiter::default()),
        );
        let t = target("acme.example", "nd-0123abcd._domainkey.acme.example", "K");
        let s = dc.status(&t, true).await;
        assert!(!s.available);
        assert_eq!(s.reason, Some(Unavailable::LookupFailed));
        assert!(!s.dkim.blocked && !s.dmarc.needed);
        assert!(dc.dkim_blocked(&t).await.is_err());
        assert!(dc.dmarc_needed("acme.example").await.is_err());
    }

    #[test]
    fn dmarc_names_run_from_the_domain_to_its_organisational_domain() {
        assert_eq!(dmarc_policy_names("acme.com"), ["acme.com"]);
        assert_eq!(
            dmarc_policy_names("a.b.acme.co.uk"),
            ["a.b.acme.co.uk", "b.acme.co.uk", "acme.co.uk"]
        );
    }

    #[tokio::test]
    async fn dmarc_not_needed_when_any_covering_name_publishes_one() {
        for at in [
            "_dmarc.mail.eu.acme.example",
            "_dmarc.eu.acme.example",
            "_dmarc.acme.example",
        ] {
            let dc = configured(
                FixedDirectory::cloudflare_zone("acme.example").with_txt(at, "v=DMARC1; p=reject"),
            );
            assert!(
                !dc.dmarc_needed("mail.eu.acme.example")
                    .await
                    .expect("lookup"),
                "{at}"
            );
        }
        let dc = configured(
            FixedDirectory::cloudflare_zone("acme.example")
                .with_txt("_dmarc.acme.example", "some other txt"),
        );
        assert!(dc
            .dmarc_needed("mail.eu.acme.example")
            .await
            .expect("lookup"));
    }

    #[tokio::test]
    async fn dmarc_state_after_apply() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        assert_eq!(
            dc.dmarc_state("acme.example").await,
            Some(DkimRecordState::Missing)
        );
        let dc = configured(
            FixedDirectory::cloudflare_zone("acme.example")
                .with_txt("_dmarc.acme.example", "v=DMARC1; p=none;")
                .with_txt("_dmarc.acme.example", "v=DMARC1; p=reject;"),
        );
        assert_eq!(
            dc.dmarc_state("acme.example").await,
            Some(DkimRecordState::Conflict)
        );
    }

    #[test]
    fn domain_proof_takes_the_domain_or_its_organisational_domain() {
        let addrs = vec!["kim@acme.co.uk".to_string()];
        assert!(domain_proven("acme.co.uk", &addrs));
        assert!(domain_proven("mail.acme.co.uk", &addrs));
        assert!(!domain_proven("other.co.uk", &addrs));
        // An address at a sibling subdomain doesn't prove the parent.
        assert!(!domain_proven(
            "acme.co.uk",
            &["kim@eu.acme.co.uk".to_string()]
        ));
        assert!(domain_proven(
            "eu.acme.co.uk",
            &["kim@EU.Acme.co.uk".to_string()]
        ));
        assert!(!domain_proven("acme.co.uk", &[]));
        // Free mail proves nothing.
        assert!(!domain_proven("gmail.com", &["kim@gmail.com".to_string()]));
    }

    #[tokio::test]
    async fn minting_is_limited_per_admin_and_per_workspace() {
        let limiter = Arc::new(MemoryLimiter::default());
        let dc = configured_with(
            FixedDirectory::cloudflare_zone("acme.example"),
            limiter.clone(),
        );
        let admin = Uuid::new_v4();
        for _ in 0..MINTS_PER_ADMIN {
            assert_eq!(dc.mint_verdict(1, admin).await, MintVerdict::Allowed);
        }
        assert_eq!(dc.mint_verdict(1, admin).await, MintVerdict::Limited);
        // A refusal spends nothing.
        let ws_key = "domain_connect_mint_ws:1";
        assert_eq!(limiter.get(ws_key), MINTS_PER_ADMIN);

        // Other admins share the workspace's budget.
        let mut allowed = MINTS_PER_ADMIN;
        for _ in 0..(MINTS_PER_WORKSPACE * 2) {
            if dc.mint_verdict(1, Uuid::new_v4()).await == MintVerdict::Allowed {
                allowed += 1;
            }
        }
        assert_eq!(allowed, MINTS_PER_WORKSPACE);
        assert_eq!(limiter.get(ws_key), MINTS_PER_WORKSPACE);

        // An admin refused by the workspace limit keeps their own count.
        let fresh = Uuid::new_v4();
        assert_eq!(dc.mint_verdict(1, fresh).await, MintVerdict::Limited);
        assert_eq!(
            limiter.get(&format!("domain_connect_mint_admin:{fresh}")),
            0
        );
        assert_eq!(dc.mint_verdict(2, fresh).await, MintVerdict::Allowed);
    }

    #[tokio::test]
    async fn an_unreachable_limiter_refuses_as_unavailable() {
        let dc = configured_with(
            FixedDirectory::cloudflare_zone("acme.example"),
            Arc::new(MemoryLimiter::down()),
        );
        assert_eq!(
            dc.mint_verdict(1, Uuid::new_v4()).await,
            MintVerdict::Unavailable
        );
    }

    #[tokio::test]
    async fn apply_url_is_signed_sorted_and_carries_the_long_dkim_value() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        let found = dc
            .discover("mail.acme.example")
            .await
            .expect("discover")
            .expect("found");
        let admin = Uuid::new_v4();
        let ctx = StateContext {
            workspace_id: 3,
            admin,
            domain: "mail.acme.example",
        };
        let state = dc
            .mint_state(&ctx, Service::EmailDkim, 1_800_000_000)
            .expect("state");
        let redirect = dc.return_uri(Some("acme"), &state).expect("redirect");
        assert_eq!(
            redirect,
            format!("https://app.nosdesk.example/acme/admin/email?dc_state={state}")
        );

        let dkim = long_dkim_b64();
        assert_eq!(dkim.len(), 392);
        let t = DkimTarget {
            domain: "mail.acme.example",
            record_name: "nd-0123abcd._domainkey.mail.acme.example",
            selector: "nd-0123abcd",
            public_b64: &dkim,
        };
        let url = dc
            .apply_url(&found, Service::EmailDkim, Some(&t), &redirect, &state)
            .expect("url");
        assert!(url.starts_with(
            "https://dash.cloudflare.com/domainconnect/v2/domainTemplates/providers/nosdesk.com/services/email-dkim/apply?dkim="
        ), "{url}");

        // Sorted by name, then key and sig.
        let pairs = query_pairs(&url);
        let keys: Vec<&str> = pairs.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            keys,
            [
                "dkim",
                "domain",
                "host",
                "redirect_uri",
                "selector",
                "state",
                "key",
                "sig"
            ]
        );
        // Every value decodes back exactly, including the base64 `+`, `/` and
        // `=` and the redirect URI's own query.
        let get = |k: &str| {
            pairs
                .iter()
                .find(|(pk, _)| pk == k)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        assert_eq!(get("domain"), "acme.example");
        assert_eq!(get("host"), "mail");
        assert_eq!(get("dkim"), dkim);
        assert_eq!(get("selector"), "nd-0123abcd");
        assert_eq!(get("redirect_uri"), redirect);
        assert_eq!(get("state"), state);
        assert_eq!(get("key"), "_dcpubkeyv1");

        // The provider's check: strip key and sig, verify the rest.
        let query = url.split_once('?').expect("query").1;
        let signed = query.split_once("&key=").expect("key").0;
        use base64::Engine;
        let sig = base64::engine::general_purpose::STANDARD
            .decode(get("sig"))
            .expect("base64");
        let sig = Signature::try_from(sig.as_slice()).expect("signature");
        VerifyingKey::<Sha256>::new(RsaPublicKey::from(test_key()))
            .verify(signed.as_bytes(), &sig)
            .expect("signature verifies");

        // The state in the redirect checks out for the same admin.
        assert_eq!(
            dc.check_state(&ctx, &state, 1_800_000_100),
            Some(Service::EmailDkim)
        );
    }

    #[tokio::test]
    async fn dmarc_apply_url_has_no_dkim_and_no_host_at_the_apex() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        let found = dc
            .discover("acme.example")
            .await
            .expect("discover")
            .expect("found");
        let url = dc
            .apply_url(
                &found,
                Service::EmailDmarc,
                None,
                "https://r.example/x",
                "s",
            )
            .expect("url");
        let keys: Vec<String> = query_pairs(&url).into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["domain", "redirect_uri", "state", "key", "sig"]);
        assert!(url.contains("/services/email-dmarc/apply?"));
    }

    #[test]
    fn return_uri_without_slug_in_host_mode() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        assert_eq!(
            dc.return_uri(None, "t").as_deref(),
            Some("https://app.nosdesk.example/admin/email?dc_state=t")
        );
    }

    #[test]
    fn service_ids_round_trip() {
        for s in [Service::EmailDkim, Service::EmailDmarc] {
            assert_eq!(Service::parse(s.id()), Some(s));
        }
        assert_eq!(Service::parse("email"), None);
    }
}
