//! Domain Connect discovery: who hosts a domain's DNS, and whether they have
//! enabled our templates.
//!
//! 1. TXT `_domainconnect.<zone>` names the provider's endpoint (host plus an
//!    optional path; Cloudflare's is `api.cloudflare.com/client/v4/dns/domainconnect`).
//! 2. `GET https://<that>/v2/<zone>/settings` returns the provider's settings:
//!    its name, the sync UX URL the browser opens, and the API URL.
//! 3. `GET <urlAPI>/v2/domainTemplates/providers/nosdesk.com/services/<id>`
//!    answers 2xx when the provider supports the template, 404 when not (the
//!    normal state until a provider onboards us).
//!
//! Discovery works on the zone apex only, so a sending domain such as
//! `mail.acme.com` walks up the labels until a `_domainconnect` record turns
//! up, then applies with `domain=acme.com&host=mail`.
//!
//! Everything discovery returns comes from whoever controls the domain's DNS,
//! so it is treated as hostile: the HTTP calls go through the SSRF-safe
//! `safe_http` client, HTTPS only, with short timeouts and a capped body, and
//! every URL the browser will be sent to must be HTTPS. TXT lookups use the
//! same host resolver as the DKIM check.

use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use url::Url;

use super::{Service, PROVIDER_ID};
use crate::services::dkim_verification::txt_lookup;
use crate::utils::safe_http;

/// Per-request timeout for the provider's settings and template endpoints.
const HTTP_TIMEOUT: Duration = Duration::from_secs(4);
/// Largest settings body read. Real ones are a few hundred bytes.
const MAX_BODY_BYTES: usize = 64 * 1024;
/// Longest provider name shown on the button.
const MAX_DISPLAY_NAME: usize = 64;
/// Most zone candidates tried for one domain.
const MAX_ZONE_CANDIDATES: usize = 5;

/// A provider's settings, validated.
#[derive(Debug, Clone, Serialize)]
pub struct ProviderSettings {
    pub provider_id: String,
    /// The name to show, e.g. "Cloudflare".
    pub display_name: String,
    /// Where the browser goes for the synchronous flow. `None` when the
    /// provider only offers the asynchronous (OAuth) flow, which we don't use.
    pub url_sync_ux: Option<String>,
    pub url_api: String,
}

/// Where a domain's DNS lives.
#[derive(Debug, Clone)]
pub struct Discovery {
    /// The zone the provider hosts, sent as `domain`.
    pub zone: String,
    /// The sending domain relative to the zone, sent as `host`; empty at the
    /// apex.
    pub host: String,
    pub provider: ProviderSettings,
}

#[derive(Debug, thiserror::Error)]
pub enum DiscoveryError {
    #[error("DNS lookup failed: {0}")]
    Dns(String),
    #[error("provider endpoint failed: {0}")]
    Http(String),
    #[error("provider answered with something unusable: {0}")]
    Invalid(String),
}

/// The lookups discovery needs, behind a trait so handler tests can stand in
/// for DNS and the provider.
#[async_trait]
pub trait ProviderDirectory: Send + Sync {
    /// Find the provider hosting `domain`'s zone, or `None` when the zone has
    /// no Domain Connect record or the provider doesn't host it.
    async fn discover(&self, domain: &str) -> Result<Option<Discovery>, DiscoveryError>;

    /// Whether the provider has enabled our `service` template.
    async fn template_supported(
        &self,
        provider: &ProviderSettings,
        service: Service,
    ) -> Result<bool, DiscoveryError>;

    /// Whether `_dmarc.<domain>` publishes a DMARC record.
    async fn has_dmarc(&self, domain: &str) -> Result<bool, DiscoveryError>;
}

/// The real directory: public DNS plus the provider's HTTPS endpoints.
pub struct LiveDirectory;

#[async_trait]
impl ProviderDirectory for LiveDirectory {
    async fn discover(&self, domain: &str) -> Result<Option<Discovery>, DiscoveryError> {
        if !is_dns_name(domain) {
            return Ok(None);
        }
        for zone in zone_candidates(domain) {
            let records = txt_lookup(&format!("_domainconnect.{zone}"))
                .await
                .map_err(|e| DiscoveryError::Dns(e.to_string()))?;
            let Some(txt) = records.iter().map(|r| r.trim()).find(|r| !r.is_empty()) else {
                continue;
            };
            let url = settings_url(txt, &zone)?;
            let Some(body) = fetch(&url).await? else {
                // The provider answered but doesn't host this zone.
                return Ok(None);
            };
            let provider = parse_settings(&body)?;
            return Ok(Some(Discovery {
                host: relative_host(domain, &zone),
                zone,
                provider,
            }));
        }
        Ok(None)
    }

    async fn template_supported(
        &self,
        provider: &ProviderSettings,
        service: Service,
    ) -> Result<bool, DiscoveryError> {
        let url = template_url(&provider.url_api, service)?;
        let resp = send(&url).await?;
        match resp.status() {
            s if s.is_success() => Ok(true),
            reqwest::StatusCode::NOT_FOUND => Ok(false),
            s => Err(DiscoveryError::Http(format!("template check answered {s}"))),
        }
    }

    async fn has_dmarc(&self, domain: &str) -> Result<bool, DiscoveryError> {
        let records = txt_lookup(&format!("_dmarc.{domain}"))
            .await
            .map_err(|e| DiscoveryError::Dns(e.to_string()))?;
        Ok(records
            .iter()
            .any(|r| r.trim_start().to_ascii_lowercase().starts_with("v=dmarc1")))
    }
}

/// A lowercase hostname of letters, digits, hyphens and dots with at least two
/// labels. Sending domains are stored lowercase; IDNs are punycode.
pub fn is_dns_name(domain: &str) -> bool {
    domain.len() <= 253
        && domain.contains('.')
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

/// The zones `domain` could belong to, longest first, stopping at two labels:
/// `a.b.example.com` gives `a.b.example.com`, `b.example.com`, `example.com`.
pub fn zone_candidates(domain: &str) -> Vec<String> {
    let labels: Vec<&str> = domain.split('.').collect();
    if labels.len() < 2 {
        return Vec::new();
    }
    (0..=labels.len() - 2)
        .map(|i| labels[i..].join("."))
        .take(MAX_ZONE_CANDIDATES)
        .collect()
}

/// `domain` relative to `zone`: `mail` for `mail.acme.com` in `acme.com`,
/// empty at the apex.
pub fn relative_host(domain: &str, zone: &str) -> String {
    domain
        .strip_suffix(zone)
        .and_then(|rest| rest.strip_suffix('.'))
        .unwrap_or("")
        .to_string()
}

/// The settings URL for a `_domainconnect` TXT value. The value is a host with
/// an optional path and no scheme; a leading `https://` is tolerated. Anything
/// that could change where the request lands (userinfo, a port, a query, a
/// fragment, whitespace) is refused.
pub fn settings_url(txt: &str, zone: &str) -> Result<Url, DiscoveryError> {
    let invalid = || DiscoveryError::Invalid(format!("_domainconnect record {txt:?}"));
    let t = txt.trim().trim_matches('"').trim();
    let t = t
        .strip_prefix("https://")
        .unwrap_or(t)
        .trim_end_matches('/');
    if t.is_empty()
        || t.len() > 255
        || t.contains("://")
        || t.chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '?' | '#' | '@' | '\\'))
    {
        return Err(invalid());
    }
    let url = Url::parse(&format!("https://{t}/v2/{zone}/settings")).map_err(|_| invalid())?;
    check_https(&url).map_err(|_| invalid())?;
    Ok(url)
}

/// The template support URL under a provider's `urlAPI`.
pub fn template_url(url_api: &str, service: Service) -> Result<Url, DiscoveryError> {
    let url = format!(
        "{}/v2/domainTemplates/providers/{PROVIDER_ID}/services/{}",
        url_api.trim_end_matches('/'),
        service.id()
    );
    Url::parse(&url).map_err(|e| DiscoveryError::Invalid(format!("urlAPI: {e}")))
}

/// HTTPS, a host, no userinfo, no explicit port, no query or fragment.
fn check_https(url: &Url) -> Result<(), ()> {
    let ok = url.scheme() == "https"
        && url.host_str().is_some_and(|h| !h.is_empty())
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.query().is_none()
        && url.fragment().is_none();
    ok.then_some(()).ok_or(())
}

/// A provider URL we will call or send the browser to, normalised without a
/// trailing slash, or `None` when it isn't a plain HTTPS URL.
fn https_url(raw: &str) -> Option<String> {
    let url = Url::parse(raw.trim()).ok()?;
    check_https(&url).ok()?;
    Some(url.as_str().trim_end_matches('/').to_string())
}

/// Printable, trimmed, length-capped provider name.
fn clean_name(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(MAX_DISPLAY_NAME)
        .collect::<String>()
        .trim()
        .to_string()
}

#[derive(Deserialize)]
struct RawSettings {
    #[serde(rename = "providerId")]
    provider_id: Option<String>,
    #[serde(rename = "providerName")]
    provider_name: Option<String>,
    #[serde(rename = "providerDisplayName")]
    provider_display_name: Option<String>,
    #[serde(rename = "urlSyncUX")]
    url_sync_ux: Option<String>,
    #[serde(rename = "urlAPI")]
    url_api: Option<String>,
}

/// Parse and validate a settings body. `providerName` and `urlAPI` are
/// required by the spec; `urlSyncUX` is optional but, when present, must be
/// HTTPS since the admin's browser is sent there.
pub fn parse_settings(body: &[u8]) -> Result<ProviderSettings, DiscoveryError> {
    let raw: RawSettings = serde_json::from_slice(body)
        .map_err(|e| DiscoveryError::Invalid(format!("settings JSON: {e}")))?;
    let provider_name = raw
        .provider_name
        .as_deref()
        .map(clean_name)
        .unwrap_or_default();
    let display_name = raw
        .provider_display_name
        .as_deref()
        .map(clean_name)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| provider_name.clone());
    if display_name.is_empty() {
        return Err(DiscoveryError::Invalid(
            "settings carry no provider name".into(),
        ));
    }
    let url_api = raw
        .url_api
        .as_deref()
        .and_then(https_url)
        .ok_or_else(|| DiscoveryError::Invalid("settings urlAPI is not an HTTPS URL".into()))?;
    let url_sync_ux = match raw.url_sync_ux.as_deref() {
        None => None,
        Some(u) => Some(https_url(u).ok_or_else(|| {
            DiscoveryError::Invalid("settings urlSyncUX is not an HTTPS URL".into())
        })?),
    };
    Ok(ProviderSettings {
        provider_id: raw
            .provider_id
            .as_deref()
            .map(clean_name)
            .unwrap_or_default(),
        display_name,
        url_sync_ux,
        url_api,
    })
}

async fn send(url: &Url) -> Result<reqwest::Response, DiscoveryError> {
    safe_http::reject_unsafe_ip_literal(url.as_str())
        .map_err(|e| DiscoveryError::Http(e.to_string()))?;
    let client = safe_http::https_only_client(HTTP_TIMEOUT)
        .map_err(|e| DiscoveryError::Http(e.to_string()))?;
    client
        .get(url.clone())
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|e| DiscoveryError::Http(e.without_url().to_string()))
}

/// GET `url`, returning the body, or `None` on 404. Bodies over
/// [`MAX_BODY_BYTES`] are refused.
async fn fetch(url: &Url) -> Result<Option<Vec<u8>>, DiscoveryError> {
    let mut resp = send(url).await?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !resp.status().is_success() {
        return Err(DiscoveryError::Http(format!(
            "settings answered {}",
            resp.status()
        )));
    }
    let mut body = Vec::new();
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| DiscoveryError::Http(e.without_url().to_string()))?
    {
        if body.len() + chunk.len() > MAX_BODY_BYTES {
            return Err(DiscoveryError::Invalid("settings body too large".into()));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(Some(body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zone_candidates_walk_up_to_two_labels() {
        assert_eq!(
            zone_candidates("mail.acme.example.com"),
            vec!["mail.acme.example.com", "acme.example.com", "example.com"]
        );
        assert_eq!(zone_candidates("acme.com"), vec!["acme.com"]);
        assert!(zone_candidates("localhost").is_empty());
        assert_eq!(
            zone_candidates("a.b.c.d.e.f.g.h").len(),
            MAX_ZONE_CANDIDATES
        );
    }

    #[test]
    fn relative_host_is_empty_at_the_apex() {
        assert_eq!(relative_host("acme.com", "acme.com"), "");
        assert_eq!(relative_host("mail.acme.com", "acme.com"), "mail");
        assert_eq!(relative_host("a.b.acme.com", "acme.com"), "a.b");
        // A suffix that isn't a label boundary is not a parent zone.
        assert_eq!(relative_host("xacme.com", "acme.com"), "");
    }

    #[test]
    fn dns_name_check() {
        assert!(is_dns_name("acme.example"));
        assert!(is_dns_name("xn--bcher-kva.example"));
        assert!(!is_dns_name("acme"));
        assert!(!is_dns_name("Acme.example"));
        assert!(!is_dns_name("acme..example"));
        assert!(!is_dns_name("-acme.example"));
        assert!(!is_dns_name("acme.example/x"));
    }

    #[test]
    fn settings_url_keeps_a_path_and_refuses_redirection_tricks() {
        let u = settings_url("api.cloudflare.com/client/v4/dns/domainconnect", "acme.com")
            .expect("cloudflare form");
        assert_eq!(
            u.as_str(),
            "https://api.cloudflare.com/client/v4/dns/domainconnect/v2/acme.com/settings"
        );
        let u = settings_url("\"domainconnect.example.net\"", "acme.com").expect("quoted");
        assert_eq!(
            u.as_str(),
            "https://domainconnect.example.net/v2/acme.com/settings"
        );
        let u = settings_url("https://dc.example.net/", "acme.com").expect("scheme tolerated");
        assert_eq!(u.as_str(), "https://dc.example.net/v2/acme.com/settings");

        for bad in [
            "",
            "http://dc.example.net",
            "user@dc.example.net",
            "dc.example.net:8443",
            "dc.example.net?x=1",
            "dc.example.net#x",
            "dc example.net",
            "ftp://dc.example.net",
        ] {
            assert!(settings_url(bad, "acme.com").is_err(), "{bad}");
        }
    }

    #[test]
    fn parses_cloudflare_settings() {
        let body = br#"{
            "providerId": "cloudflare.com",
            "providerName": "cloudflare",
            "providerDisplayName": "Cloudflare",
            "urlSyncUX": "https://dash.cloudflare.com/domainconnect",
            "urlAPI": "https://api.cloudflare.com/client/v4/dns/domainconnect"
        }"#;
        let s = parse_settings(body).expect("settings");
        assert_eq!(s.provider_id, "cloudflare.com");
        assert_eq!(s.display_name, "Cloudflare");
        assert_eq!(
            s.url_sync_ux.as_deref(),
            Some("https://dash.cloudflare.com/domainconnect")
        );
        assert_eq!(
            s.url_api,
            "https://api.cloudflare.com/client/v4/dns/domainconnect"
        );
    }

    #[test]
    fn settings_fall_back_to_provider_name_and_allow_no_sync_ux() {
        let s = parse_settings(
            br#"{"providerName":"Virtucon","urlAPI":"https://api.virtucon.example/"}"#,
        )
        .expect("settings");
        assert_eq!(s.display_name, "Virtucon");
        assert_eq!(s.url_sync_ux, None);
        assert_eq!(s.url_api, "https://api.virtucon.example");
    }

    #[test]
    fn settings_refuse_unsafe_urls_and_missing_fields() {
        for body in [
            r#"{"providerName":"X","urlAPI":"http://api.x.example"}"#,
            r#"{"providerName":"X","urlAPI":"https://api.x.example","urlSyncUX":"javascript:alert(1)"}"#,
            r#"{"providerName":"X","urlAPI":"https://api.x.example","urlSyncUX":"https://u:p@x.example"}"#,
            r#"{"providerName":"X"}"#,
            r#"{"urlAPI":"https://api.x.example"}"#,
            r#"not json"#,
        ] {
            assert!(parse_settings(body.as_bytes()).is_err(), "{body}");
        }
    }

    #[test]
    fn display_name_is_cleaned_and_capped() {
        let long = "A".repeat(200);
        let body = format!(
            r#"{{"providerName":"x","providerDisplayName":"  {long}\u0007 ","urlAPI":"https://a.example"}}"#
        );
        let s = parse_settings(body.as_bytes()).expect("settings");
        assert_eq!(s.display_name.len(), MAX_DISPLAY_NAME);
        assert!(!s.display_name.chars().any(char::is_control));
    }

    #[test]
    fn template_url_names_our_provider_and_service() {
        let u = template_url(
            "https://api.cloudflare.com/client/v4/dns/domainconnect/",
            Service::EmailDkim,
        )
        .expect("url");
        assert_eq!(
            u.as_str(),
            "https://api.cloudflare.com/client/v4/dns/domainconnect/v2/domainTemplates/providers/nosdesk.com/services/email-dkim"
        );
    }
}
