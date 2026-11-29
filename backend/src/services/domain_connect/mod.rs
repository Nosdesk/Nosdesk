//! Domain Connect one-click DNS setup for a workspace's sending domain.
//!
//! Hosted Nosdesk signs a workspace's mail with a per-workspace DKIM key the
//! customer publishes as one TXT record. When the domain's DNS provider
//! supports Domain Connect and has enabled our templates, the admin can add
//! that record with one click instead of copying it: we send the browser to
//! the provider's synchronous apply URL, signed with our key, and the provider
//! sends it back to the admin email page, where the existing verify runs.
//!
//! Templates live in `deploy/domain-connect/templates/` (provider
//! `nosdesk.com`, services `email-dkim` and `email-dmarc`). The signing key is
//! hosted-only configuration ([`signing::SIGNING_KEY_ENV`],
//! [`signing::KEY_ID_ENV`]); without it the feature reports unavailable and
//! the admin sees only the manual record.

use std::sync::{Arc, OnceLock};

use serde::Serialize;

pub mod discovery;
pub mod signing;
pub mod state;

pub use discovery::{
    Discovery, DiscoveryError, LiveDirectory, ProviderDirectory, ProviderSettings,
};
pub use signing::{Signer, SignerError};
pub use state::StateContext;

/// Our provider id in the Domain Connect templates repository.
pub const PROVIDER_ID: &str = "nosdesk.com";

/// Query parameter carrying the state token inside `redirect_uri`. Cloudflare
/// ignores the spec's `state` parameter, so the token also rides in the
/// redirect URI itself, which the signature covers.
pub const RETURN_STATE_PARAM: &str = "dc_state";

/// The admin page the provider sends the browser back to, under the agent
/// origin (and the workspace slug in path mode).
const RETURN_PATH: &str = "admin/email";

/// A Nosdesk template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Service {
    /// `nosdesk._domainkey` TXT carrying the workspace's DKIM public key.
    #[serde(rename = "email-dkim")]
    EmailDkim,
    /// `_dmarc` TXT with a monitoring-only policy, offered only when the
    /// domain has none (Cloudflare ignores conflict matching, so applying it
    /// over an existing record would leave two).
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
    /// The domain's DNS provider doesn't support Domain Connect.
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
pub struct TemplateStatus {
    /// The provider has enabled this template and can apply it.
    pub supported: bool,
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
    pub dkim: TemplateStatus,
    pub dmarc: DmarcStatus,
}

impl Status {
    pub fn unavailable(reason: Unavailable) -> Self {
        Self {
            available: false,
            reason: Some(reason),
            provider: None,
            dkim: TemplateStatus { supported: false },
            dmarc: DmarcStatus {
                supported: false,
                needed: false,
            },
        }
    }
}

/// The configured Domain Connect service.
pub struct DomainConnect {
    signer: Option<Signer>,
    state_key: Option<Vec<u8>>,
    /// The agent app origin (`FRONTEND_URL`), where the provider returns.
    app_origin: Option<String>,
    directory: Arc<dyn ProviderDirectory>,
}

impl DomainConnect {
    pub fn new(
        signer: Option<Signer>,
        state_key: Option<Vec<u8>>,
        app_origin: Option<String>,
        directory: Arc<dyn ProviderDirectory>,
    ) -> Self {
        let app_origin = app_origin
            .map(|o| o.trim().trim_end_matches('/').to_string())
            .filter(|o| o.starts_with("https://") || o.starts_with("http://"));
        Self {
            signer,
            state_key,
            app_origin,
            directory,
        }
    }

    /// From `DOMAIN_CONNECT_SIGNING_KEY`, `DOMAIN_CONNECT_KEY_ID`,
    /// `JWT_SECRET` and `FRONTEND_URL`, with live DNS and HTTP.
    pub fn from_env() -> Self {
        Self::new(
            Signer::from_env(),
            state::key_from_env(),
            std::env::var("FRONTEND_URL").ok(),
            Arc::new(LiveDirectory),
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

    /// What one-click setup can do for `domain`. Lookup failures degrade to
    /// "not offered" rather than an error, since the manual path still works.
    pub async fn status(&self, domain: &str) -> Status {
        if !self.available() {
            return Status::unavailable(Unavailable::Unconfigured);
        }
        let found = match self.directory.discover(domain).await {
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
        let (dkim, dmarc, needed) = tokio::join!(
            self.directory
                .template_supported(&found.provider, Service::EmailDkim),
            self.directory
                .template_supported(&found.provider, Service::EmailDmarc),
            self.dmarc_needed(domain, &found),
        );
        let dkim = dkim.unwrap_or(false);
        let dmarc = dmarc.unwrap_or(false);
        Status {
            available: dkim || (dmarc && needed),
            reason: None,
            provider: Some(provider),
            dkim: TemplateStatus { supported: dkim },
            dmarc: DmarcStatus {
                supported: dmarc,
                needed,
            },
        }
    }

    /// True when neither the sending domain nor, for a subdomain, its zone
    /// publishes DMARC. A zone policy already covers its subdomains, and a
    /// `p=none` record on the subdomain would weaken a stricter one. Unsure
    /// (a lookup failed) counts as not needed, so nothing is offered blind.
    pub async fn dmarc_needed(&self, domain: &str, found: &Discovery) -> bool {
        match self.directory.has_dmarc(domain).await {
            Ok(false) => {}
            _ => return false,
        }
        if found.host.is_empty() {
            return true;
        }
        matches!(self.directory.has_dmarc(&found.zone).await, Ok(false))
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

    /// The signed synchronous apply URL. `dkim_public_b64` is the `%dkim%`
    /// variable (the `p=` value alone; the template supplies `v=DKIM1; k=rsa;`).
    pub fn apply_url(
        &self,
        found: &Discovery,
        service: Service,
        dkim_public_b64: &str,
        redirect_uri: &str,
        state: &str,
    ) -> Option<String> {
        let signer = self.signer.as_ref()?;
        let sync_ux = found.provider.url_sync_ux.as_deref()?;
        let mut params: Vec<(&str, &str)> = vec![("domain", found.zone.as_str())];
        if !found.host.is_empty() {
            params.push(("host", found.host.as_str()));
        }
        if service == Service::EmailDkim {
            params.push(("dkim", dkim_public_b64));
        }
        params.push(("redirect_uri", redirect_uri));
        params.push(("state", state));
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

    /// A directory with fixed answers that records which domains it was asked
    /// about.
    pub struct FixedDirectory {
        pub zone: Option<(&'static str, ProviderSettings)>,
        pub dkim: bool,
        pub dmarc: bool,
        pub dmarc_published: Vec<&'static str>,
        pub asked_dmarc: Mutex<Vec<String>>,
    }

    impl FixedDirectory {
        pub fn cloudflare_zone(zone: &'static str) -> Self {
            Self {
                zone: Some((zone, cloudflare())),
                dkim: true,
                dmarc: true,
                dmarc_published: Vec::new(),
                asked_dmarc: Mutex::new(Vec::new()),
            }
        }
    }

    #[async_trait]
    impl ProviderDirectory for FixedDirectory {
        async fn discover(&self, domain: &str) -> Result<Option<Discovery>, DiscoveryError> {
            Ok(self.zone.as_ref().and_then(|(zone, p)| {
                let host = discovery::relative_host(domain, zone);
                (domain == *zone || !host.is_empty()).then(|| Discovery {
                    zone: zone.to_string(),
                    host,
                    provider: p.clone(),
                })
            }))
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

        async fn has_dmarc(&self, domain: &str) -> Result<bool, DiscoveryError> {
            self.asked_dmarc
                .lock()
                .expect("lock")
                .push(domain.to_string());
            Ok(self.dmarc_published.contains(&domain))
        }
    }

    pub fn configured(directory: FixedDirectory) -> DomainConnect {
        DomainConnect::new(
            Some(Signer::from_pem(&test_pem(), "_dcpubkeyv1").expect("signer")),
            Some(state::derive_key(b"test-secret")),
            Some("https://app.nosdesk.example/".into()),
            Arc::new(directory),
        )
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

    #[tokio::test]
    async fn unconfigured_reports_unavailable_without_lookups() {
        let dc = DomainConnect::new(
            None,
            Some(state::derive_key(b"s")),
            Some("https://app.example".into()),
            Arc::new(FixedDirectory::cloudflare_zone("acme.example")),
        );
        assert!(!dc.available());
        let s = dc.status("acme.example").await;
        assert!(!s.available);
        assert_eq!(s.reason, Some(Unavailable::Unconfigured));
        assert!(s.provider.is_none());

        // No origin to return to is unconfigured too.
        let no_origin = DomainConnect::new(
            Signer::from_pem(&test_pem(), "_dcpubkeyv1").ok(),
            Some(state::derive_key(b"s")),
            Some("not a url".into()),
            Arc::new(FixedDirectory::cloudflare_zone("acme.example")),
        );
        assert!(!no_origin.available());
    }

    #[tokio::test]
    async fn status_reports_provider_and_templates() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        let s = dc.status("acme.example").await;
        assert!(s.available);
        assert_eq!(
            s.provider.as_ref().map(|p| p.name.as_str()),
            Some("Cloudflare")
        );
        assert!(s.dkim.supported);
        assert!(s.dmarc.supported && s.dmarc.needed);
    }

    #[tokio::test]
    async fn status_without_provider() {
        let dc = configured(FixedDirectory {
            zone: None,
            ..FixedDirectory::cloudflare_zone("x")
        });
        let s = dc.status("acme.example").await;
        assert_eq!(s.reason, Some(Unavailable::NoProvider));
    }

    #[tokio::test]
    async fn dmarc_not_needed_when_the_zone_publishes_one() {
        let dir = FixedDirectory {
            dmarc_published: vec!["acme.example"],
            ..FixedDirectory::cloudflare_zone("acme.example")
        };
        let dc = configured(dir);
        let s = dc.status("mail.acme.example").await;
        assert!(s.dkim.supported);
        assert!(!s.dmarc.needed, "the zone's DMARC covers the subdomain");
    }

    #[tokio::test]
    async fn apply_url_is_signed_and_carries_the_long_dkim_value() {
        let dc = configured(FixedDirectory::cloudflare_zone("acme.example"));
        let found = dc
            .directory()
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
        let url = dc
            .apply_url(&found, Service::EmailDkim, &dkim, &redirect, &state)
            .expect("url");
        assert!(url.starts_with(
            "https://dash.cloudflare.com/domainconnect/v2/domainTemplates/providers/nosdesk.com/services/email-dkim/apply?domain=acme.example&host=mail&dkim="
        ), "{url}");

        // Every value decodes back exactly, including the base64 `+`, `/` and
        // `=` and the redirect URI's own query.
        let pairs = query_pairs(&url);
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
        assert_eq!(get("redirect_uri"), redirect);
        assert_eq!(get("state"), state);
        assert_eq!(get("key"), "_dcpubkeyv1");
        assert_eq!(pairs.last().map(|(k, _)| k.as_str()), Some("sig"));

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
            .directory()
            .discover("acme.example")
            .await
            .expect("discover")
            .expect("found");
        let url = dc
            .apply_url(
                &found,
                Service::EmailDmarc,
                "ignored",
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
