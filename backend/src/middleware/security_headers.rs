//! Security response headers middleware.
//!
//! Sets a comprehensive set of security-relevant response headers
//! on every HTTP response: Content-Security-Policy (CSP),
//! X-Content-Type-Options, X-Frame-Options, Referrer-Policy,
//! Permissions-Policy, Strict-Transport-Security (production),
//! Cross-Origin-Opener-Policy, Cross-Origin-Resource-Policy,
//! environment-aware Cache-Control for static assets, and a UTF-8
//! charset on script and stylesheet responses.
//!
//! ## Why a typed CSP builder
//!
//! The previous implementation built the CSP header as a single
//! `format!` string. That works but is error-prone — directives
//! and source tokens are stringly-typed, you can typo a directive
//! name or a source keyword and the browser silently drops it.
//! Worse, adding a new directive is a copy-paste of the string,
//! which is how policies grow inconsistencies between dev and
//! production over time.
//!
//! The typed builder below makes invalid policies harder to write:
//! directives are an enum, source tokens are an enum (or explicit
//! Host strings), and the builder enforces the canonical
//! `directive token1 token2 ; ...` shape on render.
//!
//! ## Rollout
//!
//! `CSP_REPORT_ONLY=true` switches enforcement to the
//! `Content-Security-Policy-Report-Only` header so policy changes
//! can be observed without breaking users immediately. Combined
//! with a `report-uri` (not yet wired) this is the safe rollout
//! path for tightening directives.
//!
//! ## What this NOT yet handles
//!
//! - `report-uri` / `report-to`: violation reports aren't yet
//!   collected. Adding a `/api/csp-report` collector is a
//!   follow-up.
//! - Trusted Types: requires Vue-side TT policy registration
//!   first (every `v-html` path needs to declare TT compatibility).
//!   Phase 4 frontend work per the existing plan.
//! - Per-response nonces: would let us drop `'unsafe-inline'` from
//!   style-src. Requires plumbing a request-scoped nonce into the
//!   SPA bootstrap, which is non-trivial in Vite-built SPAs.

use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    http::header,
    Error,
};
use futures::future::LocalBoxFuture;
use std::future::{ready, Ready};

// ---------------------------------------------------------------
// Typed CSP builder
// ---------------------------------------------------------------

/// CSP directive name. Spec reference:
/// https://www.w3.org/TR/CSP3/#csp-directives
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Directive {
    DefaultSrc,
    ScriptSrc,
    StyleSrc,
    ImgSrc,
    FontSrc,
    ConnectSrc,
    MediaSrc,
    WorkerSrc,
    FrameSrc,
    FrameAncestors,
    BaseUri,
    FormAction,
    ObjectSrc,
    ManifestSrc,
}

impl Directive {
    fn name(self) -> &'static str {
        match self {
            Directive::DefaultSrc => "default-src",
            Directive::ScriptSrc => "script-src",
            Directive::StyleSrc => "style-src",
            Directive::ImgSrc => "img-src",
            Directive::FontSrc => "font-src",
            Directive::ConnectSrc => "connect-src",
            Directive::MediaSrc => "media-src",
            Directive::WorkerSrc => "worker-src",
            Directive::FrameSrc => "frame-src",
            Directive::FrameAncestors => "frame-ancestors",
            Directive::BaseUri => "base-uri",
            Directive::FormAction => "form-action",
            Directive::ObjectSrc => "object-src",
            Directive::ManifestSrc => "manifest-src",
        }
    }
}

/// CSP source token. Most directives accept a list of these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// `'self'` — same-origin.
    SelfOrigin,
    /// `'none'` — explicit empty list.
    None_,
    /// `'unsafe-inline'`. Avoid in script-src; required in
    /// style-src for any inline-style-using framework.
    UnsafeInline,
    /// `'unsafe-eval'`. Vite dev needs this for HMR; production
    /// builds should never include it.
    UnsafeEval,
    /// `'wasm-unsafe-eval'`. Lets WebAssembly compile without
    /// allowing `eval()` or `new Function()`. pdf.js decodes scanned
    /// (JBIG2, CCITT) and JPEG 2000 images with wasm in its worker.
    WasmUnsafeEval,
    /// `data:` URI scheme.
    Data,
    /// `blob:` URI scheme. Needed for File API + Worker URLs.
    Blob,
    /// `ws:` WebSocket (insecure). Dev-only.
    Ws,
    /// `wss:` WebSocket over TLS. Production for SSE / Yjs collab.
    Wss,
    /// Explicit host or scheme-host pattern.
    Host(String),
}

impl Source {
    fn token(&self) -> std::borrow::Cow<'_, str> {
        match self {
            Source::SelfOrigin => "'self'".into(),
            Source::None_ => "'none'".into(),
            Source::UnsafeInline => "'unsafe-inline'".into(),
            Source::UnsafeEval => "'unsafe-eval'".into(),
            Source::WasmUnsafeEval => "'wasm-unsafe-eval'".into(),
            Source::Data => "data:".into(),
            Source::Blob => "blob:".into(),
            Source::Ws => "ws:".into(),
            Source::Wss => "wss:".into(),
            Source::Host(h) => h.as_str().into(),
        }
    }
}

/// Builder for a Content-Security-Policy header value. Renders
/// to the canonical `directive tok tok; directive tok; flag`
/// format. Insertion order is preserved for stable diffs.
#[derive(Debug, Default, Clone)]
pub struct Csp {
    directives: Vec<(Directive, Vec<Source>)>,
    /// Flag-style entries (eg. `upgrade-insecure-requests`) that
    /// have no source list.
    flags: Vec<&'static str>,
    /// `report-uri` target. Browsers POST violation reports here.
    /// Spec-deprecated in favour of `report-to` + the Reporting
    /// API, but `report-uri` is still honoured by every browser
    /// in production while `report-to` adoption is uneven, so
    /// we emit `report-uri` for now.
    report_uri: Option<String>,
}

impl Csp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(mut self, d: Directive, sources: Vec<Source>) -> Self {
        self.directives.push((d, sources));
        self
    }

    /// Replace a directive's sources (or add it).
    pub fn set(mut self, d: Directive, sources: Vec<Source>) -> Self {
        match self
            .directives
            .iter_mut()
            .find(|(existing, _)| *existing == d)
        {
            Some(slot) => slot.1 = sources,
            None => self.directives.push((d, sources)),
        }
        self
    }

    /// Add sources to a directive's list (or add the directive).
    pub fn extend(mut self, d: Directive, sources: Vec<Source>) -> Self {
        match self
            .directives
            .iter_mut()
            .find(|(existing, _)| *existing == d)
        {
            Some(slot) => slot.1.extend(sources),
            None => self.directives.push((d, sources)),
        }
        self
    }

    /// Add a flag-style directive that takes no sources. Used for
    /// `upgrade-insecure-requests` and `block-all-mixed-content`.
    pub fn flag(mut self, name: &'static str) -> Self {
        self.flags.push(name);
        self
    }

    /// Configure the `report-uri` directive. Same-origin path is
    /// the recommended target; reports are delivered via POST
    /// without credentials by default.
    pub fn report_uri(mut self, uri: impl Into<String>) -> Self {
        self.report_uri = Some(uri.into());
        self
    }

    pub fn render(&self) -> String {
        let extras = self.flags.len() + self.report_uri.is_some() as usize;
        let mut parts: Vec<String> = Vec::with_capacity(self.directives.len() + extras);
        for (dir, sources) in &self.directives {
            let toks: Vec<String> = sources.iter().map(|s| s.token().into_owned()).collect();
            if toks.is_empty() {
                // CSP requires at least one source token per directive.
                // An empty list defaults to 'none' which is the safest
                // option; explicit sentinel avoids an invalid header.
                parts.push(format!("{} 'none'", dir.name()));
            } else {
                parts.push(format!("{} {}", dir.name(), toks.join(" ")));
            }
        }
        for f in &self.flags {
            parts.push((*f).to_string());
        }
        if let Some(uri) = &self.report_uri {
            parts.push(format!("report-uri {uri}"));
        }
        parts.join("; ")
    }
}

// ---------------------------------------------------------------
// Environment-specific policies
// ---------------------------------------------------------------

/// Production CSP. Strict by default; the only `unsafe-*` token
/// is `'unsafe-inline'` on style-src, which is structurally
/// required while the SPA emits inline `:style` bindings. Adding
/// a per-response nonce on style-src is the path to dropping
/// even that — tracked in the security audit plan.
fn production_policy(plugin_sandbox_origin: Option<&str>) -> Csp {
    let mut csp = Csp::new()
        .add(Directive::DefaultSrc, vec![Source::SelfOrigin])
        .add(
            Directive::ScriptSrc,
            vec![Source::SelfOrigin, Source::WasmUnsafeEval],
        )
        .add(Directive::WorkerSrc, vec![Source::SelfOrigin, Source::Blob])
        .add(
            Directive::StyleSrc,
            vec![Source::SelfOrigin, Source::UnsafeInline],
        )
        // img-src restricted to same-origin + data URIs (favicons,
        // small SVGs) + blob URIs (drag-drop, paste). Was `https:`
        // in the prior policy, which permitted any HTTPS image —
        // a useful hardening because user-supplied markdown
        // shouldn't be able to embed tracking pixels from
        // arbitrary external hosts.
        .add(
            Directive::ImgSrc,
            vec![Source::SelfOrigin, Source::Data, Source::Blob],
        )
        .add(Directive::FontSrc, vec![Source::SelfOrigin, Source::Data])
        // SSE + y-websocket collab connect over wss in production.
        // Must include wss: explicitly — some browsers don't fold
        // wss into self when the origin is https.
        .add(
            Directive::ConnectSrc,
            vec![Source::SelfOrigin, Source::Wss, Source::Blob],
        )
        .add(Directive::MediaSrc, vec![Source::SelfOrigin, Source::Blob])
        .add(Directive::ManifestSrc, vec![Source::SelfOrigin])
        .add(Directive::FrameAncestors, vec![Source::None_])
        .add(Directive::ObjectSrc, vec![Source::None_])
        .add(Directive::BaseUri, vec![Source::SelfOrigin])
        .add(Directive::FormAction, vec![Source::SelfOrigin])
        // Force any http:// subresource fetch to upgrade to https://
        // before sending. Defence-in-depth against mixed content
        // and old hardcoded http URLs in seeded data.
        .flag("upgrade-insecure-requests")
        // Browser-submitted violation reports land at the public
        // /api/csp-report endpoint. Same-origin path means no
        // CORS dance and reports go through the same TLS as the
        // page that triggered them.
        .report_uri("/api/csp-report");

    // frame-src defaults to 'self' for first-party iframes
    // (DocumentView email rendering, etc) plus an optional
    // sandbox origin for community-tier plugin iframes when
    // configured.
    let mut frame_sources = vec![Source::SelfOrigin];
    if let Some(origin) = plugin_sandbox_origin {
        if !origin.is_empty() {
            frame_sources.push(Source::Host(origin.to_string()));
        }
    }
    csp = csp.add(Directive::FrameSrc, frame_sources);

    csp
}

/// Development CSP. Same shape as production but with HMR
/// concessions: `'unsafe-eval'` for Vite dev's transform pipeline
/// and `ws:` for the HMR socket. Without these, `npm run dev`
/// breaks. Both are scoped to development by construction; a
/// production build going through this branch is a deployment
/// misconfiguration the env check catches.
fn development_policy(plugin_sandbox_origin: Option<&str>) -> Csp {
    let mut csp = Csp::new()
        .add(Directive::DefaultSrc, vec![Source::SelfOrigin])
        .add(
            Directive::ScriptSrc,
            vec![
                Source::SelfOrigin,
                Source::UnsafeEval,
                Source::WasmUnsafeEval,
            ],
        )
        .add(Directive::WorkerSrc, vec![Source::SelfOrigin, Source::Blob])
        .add(
            Directive::StyleSrc,
            vec![Source::SelfOrigin, Source::UnsafeInline],
        )
        .add(
            Directive::ImgSrc,
            vec![Source::SelfOrigin, Source::Data, Source::Blob],
        )
        .add(Directive::FontSrc, vec![Source::SelfOrigin, Source::Data])
        .add(
            Directive::ConnectSrc,
            vec![Source::SelfOrigin, Source::Ws, Source::Wss, Source::Blob],
        )
        .add(Directive::MediaSrc, vec![Source::SelfOrigin, Source::Blob])
        .add(Directive::ManifestSrc, vec![Source::SelfOrigin])
        .add(Directive::FrameAncestors, vec![Source::None_])
        .add(Directive::ObjectSrc, vec![Source::None_])
        .add(Directive::BaseUri, vec![Source::SelfOrigin])
        .add(Directive::FormAction, vec![Source::SelfOrigin])
        // Reports go to the same endpoint in dev — useful when
        // testing policy changes locally.
        .report_uri("/api/csp-report");

    let mut frame_sources = vec![Source::SelfOrigin];
    if let Some(origin) = plugin_sandbox_origin {
        if !origin.is_empty() {
            frame_sources.push(Source::Host(origin.to_string()));
        }
    }
    csp = csp.add(Directive::FrameSrc, frame_sources);

    csp
}

/// `policy` with `origin` added to img-src: profile pictures a hosted
/// workspace shows from the control plane's avatar bucket.
fn with_avatar_origin(policy: Csp, origin: Option<&str>) -> Csp {
    match origin {
        Some(origin) => policy.extend(Directive::ImgSrc, vec![Source::Host(origin.to_string())]),
        None => policy,
    }
}

/// `policy` with the map tile host added to img-src. `origin` is a parsed
/// `TileBase` origin (scheme, host, port), never raw configuration.
fn with_tile_origin(policy: Csp, origin: Option<&str>) -> Csp {
    match origin {
        Some(origin) => policy.extend(Directive::ImgSrc, vec![Source::Host(origin.to_string())]),
        None => policy,
    }
}

// ---------------------------------------------------------------
// actix-web middleware
// ---------------------------------------------------------------

/// Security headers middleware. Constructed once at server start,
/// applied to every response. Reads environment variables once at
/// transform-creation time so the per-request hot path is just a
/// header insert.
///
/// With [`MapTiles`](crate::utils::map_tiles::MapTiles) for a server that has
/// location on (`LOCATION_ENABLED`), img-src also names the map tile host.
/// The choice is the server's, not a workspace's: the page's policy is fixed
/// when the app's document loads, before a workspace is chosen, and switching
/// workspace doesn't reload it. Location off, the header is exactly the one
/// sent without it.
#[derive(Clone, Default)]
pub struct SecurityHeaders {
    map_tiles: Option<crate::utils::map_tiles::MapTiles>,
}

/// The app-wide policy with only `frame-ancestors` replaced by `origins`: an
/// embedded portal page (the help widget, the Teams tab), which only those
/// hosts may frame. Everything else (script, connect, style sources) stays
/// exactly the app's.
pub fn embed_csp(origins: &[String]) -> String {
    let base = SecurityHeaders::app_policy();
    let sources = if origins.is_empty() {
        vec![Source::None_]
    } else {
        origins.iter().cloned().map(Source::Host).collect()
    };
    base.set(Directive::FrameAncestors, sources).render()
}

/// Where Microsoft 365 shows a Teams personal tab: Teams (web, desktop,
/// mobile), Outlook and the Microsoft 365 app.
pub const TEAMS_FRAME_ANCESTORS: &[&str] = &[
    "https://teams.microsoft.com",
    "https://*.teams.microsoft.com",
    "https://*.cloud.microsoft",
    "https://*.microsoft365.com",
    "https://*.office.com",
    "https://outlook.office.com",
    "https://outlook.office365.com",
];

/// Paths that serve an embedded portal page (see `handlers::widget` and
/// `handlers::teams`).
pub fn is_embed_path(path: &str) -> bool {
    matches!(
        path,
        "/widget" | "/portal/widget" | "/teams" | "/portal/teams"
    )
}

impl SecurityHeaders {
    /// The headers with `tiles`' host in img-src, when location is on and
    /// tiles aren't off.
    pub fn with_map_tiles(tiles: crate::utils::map_tiles::MapTiles) -> Self {
        Self {
            map_tiles: Some(tiles),
        }
    }

    fn sandbox_origin() -> Option<String> {
        std::env::var("NOSDESK_SANDBOX_ORIGIN")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// Where Nosdesk Cloud serves profile pictures from (the control plane's
    /// public avatar bucket). Unset on self-hosted, where pictures are
    /// same-origin uploads.
    fn avatar_origin() -> Option<String> {
        std::env::var("NOSDESK_AVATAR_ORIGIN")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty())
    }

    /// The app-wide policy for this environment.
    fn app_policy() -> Csp {
        // Same var the sandbox handler (handlers/plugin_sandbox.rs) and config.rs
        // read. The CSP's frame-src has to allow exactly the origin the runtime is
        // served from, so the name must match across all three sites.
        let plugin_sandbox_origin = Self::sandbox_origin();

        // Fail-closed: an unset/unknown ENVIRONMENT gets the strict production
        // CSP, so a prod deploy that forgets the var is not left on the
        // permissive dev policy.
        let csp = if crate::config_utils::assume_production() {
            production_policy(plugin_sandbox_origin.as_deref())
        } else {
            development_policy(plugin_sandbox_origin.as_deref())
        };
        with_avatar_origin(csp, Self::avatar_origin().as_deref())
    }

    fn build_csp_value() -> (String, bool) {
        let csp = Self::app_policy();

        let report_only = std::env::var("CSP_REPORT_ONLY")
            .map(|v| matches!(v.trim().to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        (csp.render(), report_only)
    }

    /// The app policy, with the map tile host in img-src while location is
    /// on. Embedded pages (`embed_csp`) never get the tile host.
    fn build_app_csp_value(&self) -> (String, bool) {
        let (plain, report_only) = Self::build_csp_value();
        match self.map_tiles.as_ref().and_then(|t| t.img_origin()) {
            Some(origin) => (
                with_tile_origin(Self::app_policy(), Some(origin)).render(),
                report_only,
            ),
            None => (plain, report_only),
        }
    }

    /// The Permissions-Policy for this server. The device's position is the
    /// app's own to ask for only while the server draws maps (location on,
    /// with a tile source): "Use where I am" centres a map once when
    /// someone drops or moves a pin, and the position is never stored or
    /// sent except as the pin they confirm. With no map there is nothing to
    /// centre, so the feature stays closed to every document.
    fn permissions_policy(&self) -> String {
        let maps = self
            .map_tiles
            .as_ref()
            .and_then(|t| t.img_origin())
            .is_some();
        Self::permissions_policy_value(maps)
    }

    fn permissions_policy_value(geolocation: bool) -> String {
        format!(
            "geolocation=({}), microphone=(self), camera=(), \
             payment=(), usb=(), serial=(), hid=(), bluetooth=(), \
             midi=(), magnetometer=(), gyroscope=(), accelerometer=(), \
             interest-cohort=()",
            if geolocation { "self" } else { "" }
        )
    }

    fn should_enable_hsts() -> bool {
        // Fail-closed: enable HSTS unless ENVIRONMENT is an explicit dev label,
        // so a prod deploy that forgets the var still sends HSTS.
        crate::config_utils::assume_production()
    }
}

/// A script or stylesheet Content-Type with `charset=utf-8` added, or None when
/// it already names a charset or isn't one of those. Everything we serve is
/// UTF-8; without the parameter a browser decodes a classic script in the
/// encoding of the page that loads it.
fn with_utf8_charset(content_type: &str) -> Option<header::HeaderValue> {
    let mut parts = content_type.split(';');
    let essence = parts.next()?.trim().to_ascii_lowercase();
    if !matches!(
        essence.as_str(),
        "text/javascript" | "application/javascript" | "text/css"
    ) {
        return None;
    }
    if parts.any(|p| p.trim().to_ascii_lowercase().starts_with("charset=")) {
        return None;
    }
    header::HeaderValue::from_str(&format!("{content_type}; charset=utf-8")).ok()
}

/// Whether the request reached us on the resolved workspace's custom domain
/// (as opposed to the platform's own hosts, where the tenant subdomain is
/// ours to cover). Compares the `Host` header against the context the
/// workspace middleware attached; false whenever either is missing.
fn served_on_custom_domain<B>(res: &ServiceResponse<B>) -> bool {
    use actix_web::HttpMessage;
    let req = res.request();
    let Some(host) = req
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.split(':').next())
    else {
        return false;
    };
    req.extensions()
        .get::<crate::extractors::WorkspaceContext>()
        .and_then(|ctx| ctx.custom_domain.as_deref())
        .is_some_and(|d| d.eq_ignore_ascii_case(host))
}

impl<S, B> Transform<S, ServiceRequest> for SecurityHeaders
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = SecurityHeadersMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        let (csp_value, report_only) = self.build_app_csp_value();
        ready(Ok(SecurityHeadersMiddleware {
            service,
            csp_value,
            permissions_policy: self.permissions_policy(),
            report_only,
            enable_hsts: Self::should_enable_hsts(),
        }))
    }
}

pub struct SecurityHeadersMiddleware<S> {
    service: S,
    csp_value: String,
    permissions_policy: String,
    report_only: bool,
    enable_hsts: bool,
}

impl<S, B> Service<ServiceRequest> for SecurityHeadersMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let csp_value = self.csp_value.clone();
        let permissions_policy = self.permissions_policy.clone();
        let report_only = self.report_only;
        let enable_hsts = self.enable_hsts;
        let path = req.path().to_string();

        let fut = self.service.call(req);

        Box::pin(async move {
            let mut res = fut.await?;

            // The plugin sandbox routes serve their own precise headers (a
            // runtime-specific CSP, CORS, CORP). The app-wide policy must NOT
            // apply, in particular `X-Frame-Options: DENY` below would block the
            // sandbox iframe, which is embedded (cross-origin framing that only
            // CSP `frame-ancestors` can express). Leave them untouched.
            if path.starts_with("/__plugin-sandbox") {
                return Ok(res);
            }

            let custom_domain_host = served_on_custom_domain(&res);
            let status = res.status();
            let headers = res.headers_mut();

            // Cache-Control: only set defaults when the handler
            // didn't. Hashed assets (Vite content hashes) are
            // immutable; everything else gets handler-specified
            // semantics or the actix default. A miss is never
            // cached: a chunk absent mid-deploy arrives moments later.
            if !headers.contains_key(header::CACHE_CONTROL)
                && (path.starts_with("/static/") || path.starts_with("/pdfjs/"))
            {
                let found =
                    status.is_success() || status == actix_web::http::StatusCode::NOT_MODIFIED;
                headers.insert(
                    header::CACHE_CONTROL,
                    header::HeaderValue::from_static(if found {
                        "public, max-age=31536000, immutable"
                    } else {
                        "no-store"
                    }),
                );
            }

            // An embedded page (widget, Teams tab) sets its own CSP naming the
            // hosts that may frame it; DENY would contradict that. Without its
            // own CSP (turned off, or no sites listed) it keeps DENY like
            // everything else. Read before the default CSP below is filled in.
            let framed_embed =
                is_embed_path(&path) && headers.contains_key(header::CONTENT_SECURITY_POLICY);

            // Content-Security-Policy. Skip if a handler set its
            // own (eg. a more-permissive policy for a specific
            // route); the default is restrictive enough that
            // overrides should be deliberate.
            if !headers.contains_key(header::CONTENT_SECURITY_POLICY) {
                let header_name = if report_only {
                    header::CONTENT_SECURITY_POLICY_REPORT_ONLY
                } else {
                    header::CONTENT_SECURITY_POLICY
                };
                if let Ok(value) = csp_value.parse() {
                    headers.insert(header_name, value);
                }
            }

            // X-Frame-Options is legacy compared to
            // frame-ancestors in CSP, but it's still honoured by
            // older browsers and adds zero cost.
            if !headers.contains_key(header::X_FRAME_OPTIONS) && !framed_embed {
                headers.insert(header::X_FRAME_OPTIONS, "DENY".parse().unwrap());
            }

            // A 429 always says when to come back (the middleware limiter
            // sends none; our own limiters set their own).
            if res.status() == actix_web::http::StatusCode::TOO_MANY_REQUESTS
                && !res.headers().contains_key(header::RETRY_AFTER)
            {
                res.headers_mut()
                    .insert(header::RETRY_AFTER, "60".parse().unwrap());
            }
            let headers = res.headers_mut();

            // Scripts and styles say they are UTF-8. actix-files adds the
            // charset to CSS but not to `text/javascript`.
            if let Some(ct) = headers
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .and_then(with_utf8_charset)
            {
                headers.insert(header::CONTENT_TYPE, ct);
            }

            // X-Content-Type-Options: nosniff. Always.
            if !headers.contains_key(header::X_CONTENT_TYPE_OPTIONS) {
                headers.insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
            }

            // Referrer-Policy. Same-origin gets the full referrer,
            // cross-origin gets just the origin (no path). Standard
            // OWASP recommendation. The /onboarding route is the lone
            // exception: it carries the bootstrap token in the query
            // string, so it gets `no-referrer` to keep the token from
            // leaking via the Referer header on any same-page subrequest
            // fired before the SPA strips it from the URL. The portal's
            // sign-in link page (`/sign-in`, `/portal/sign-in` self-hosted)
            // carries a sign-in token the same way.
            if !headers.contains_key(header::REFERRER_POLICY) {
                let policy = if path.starts_with("/onboarding")
                    || path.starts_with("/sign-in")
                    || path.starts_with("/portal/sign-in")
                {
                    "no-referrer"
                } else {
                    "strict-origin-when-cross-origin"
                };
                headers.insert(header::REFERRER_POLICY, policy.parse().unwrap());
            }

            // Permissions-Policy. Lock down powerful features the
            // app doesn't use. Microphone is permitted on self for
            // voice-note attachments, and the device's position while the
            // server draws maps (`permissions_policy`). Everything else is
            // closed. An embedded page never asks where the device is.
            if !headers.contains_key("Permissions-Policy") {
                let policy = if is_embed_path(&path) {
                    SecurityHeaders::permissions_policy_value(false)
                } else {
                    permissions_policy
                };
                if let Ok(value) = policy.parse::<header::HeaderValue>() {
                    headers.insert("Permissions-Policy".parse().unwrap(), value);
                }
            }

            // Cross-Origin-Opener-Policy: isolates the document
            // from cross-origin windows. Mitigates Spectre-class
            // cross-origin leaks.
            if !headers.contains_key("Cross-Origin-Opener-Policy") {
                headers.insert(
                    "Cross-Origin-Opener-Policy".parse().unwrap(),
                    "same-origin".parse().unwrap(),
                );
            }

            // Cross-Origin-Resource-Policy: prevents other origins
            // from loading our responses (no-cors fetch / image
            // embedding). Same-origin is the strict default; we
            // explicitly relax for /uploads/* later if a use case
            // emerges.
            if !headers.contains_key("Cross-Origin-Resource-Policy") {
                headers.insert(
                    "Cross-Origin-Resource-Policy".parse().unwrap(),
                    "same-origin".parse().unwrap(),
                );
            }

            // Strict-Transport-Security: production HTTPS only.
            // 1-year max-age with includeSubDomains. preload not
            // included until ownership of the apex domain is
            // confirmed (hsts preload is one-way for ~6 months).
            //
            // On a customer's custom domain the policy covers that
            // host only: `includeSubDomains` would assert HSTS over
            // `*.support.acme.com`, which is the customer's zone to
            // govern, not ours.
            if enable_hsts && !headers.contains_key(header::STRICT_TRANSPORT_SECURITY) {
                let value = if custom_domain_host {
                    "max-age=31536000"
                } else {
                    "max-age=31536000; includeSubDomains"
                };
                headers.insert(header::STRICT_TRANSPORT_SECURITY, value.parse().unwrap());
            }

            // X-XSS-Protection deliberately NOT set. Modern
            // browsers ignore it (Edge, Chrome >78, Firefox have
            // removed XSS auditors entirely), and the legacy
            // implementations had bugs that introduced new XSS
            // vectors. OWASP Secure Headers Project now recommends
            // omitting it.

            Ok(res)
        })
    }
}

// ---------------------------------------------------------------
// Tests
// ---------------------------------------------------------------

#[cfg(test)]
mod tests {

    /// The pages that carry a token in their query string send no referrer:
    /// onboarding, and the portal's sign-in link page.
    #[actix_web::test]
    async fn pages_carrying_a_token_send_no_referrer() {
        use actix_web::{test, web, App, HttpResponse};
        let app = test::init_service(
            App::new()
                .wrap(super::SecurityHeaders::default())
                .default_service(web::to(|| async { HttpResponse::Ok().finish() })),
        )
        .await;
        for (path, want) in [
            ("/sign-in?token=T", "no-referrer"),
            ("/portal/sign-in?token=T", "no-referrer"),
            ("/onboarding?token=T", "no-referrer"),
            ("/tickets", "strict-origin-when-cross-origin"),
        ] {
            let resp =
                test::call_service(&app, test::TestRequest::get().uri(path).to_request()).await;
            assert_eq!(
                resp.headers()
                    .get("referrer-policy")
                    .and_then(|v| v.to_str().ok()),
                Some(want),
                "{path}"
            );
        }
    }
    use super::*;

    fn parse_directives(csp: &str) -> std::collections::HashMap<String, Vec<String>> {
        csp.split(';')
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .filter_map(|p| {
                let mut parts = p.split_whitespace();
                let name = parts.next()?.to_string();
                let sources: Vec<String> = parts.map(String::from).collect();
                Some((name, sources))
            })
            .collect()
    }

    fn flags(csp: &str) -> std::collections::HashSet<String> {
        csp.split(';')
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .filter_map(|p| {
                if p.split_whitespace().count() == 1 {
                    Some(p.to_string())
                } else {
                    None
                }
            })
            .collect()
    }

    // ── HSTS scope ──────────────────────────────────────────────

    fn ctx(custom_domain: Option<&str>) -> crate::extractors::WorkspaceContext {
        crate::extractors::WorkspaceContext {
            workspace_id: 1,
            workspace_uuid: uuid::Uuid::nil(),
            slug: "acme".into(),
            name: "Acme".into(),
            custom_domain: custom_domain.map(str::to_string),
            organisation_id: None,
        }
    }

    fn response_for(host: &str, ctx: Option<crate::extractors::WorkspaceContext>) -> bool {
        use actix_web::HttpMessage;
        let req = actix_web::test::TestRequest::default()
            .insert_header((header::HOST, host))
            .to_srv_request();
        if let Some(c) = ctx {
            req.extensions_mut().insert(c);
        }
        let res = req.into_response(actix_web::HttpResponse::Ok().finish());
        served_on_custom_domain(&res)
    }

    /// `includeSubDomains` is ours to assert on platform hosts, not on a
    /// customer's domain.
    #[test]
    fn hsts_scope_follows_the_host_that_served_the_request() {
        assert!(response_for(
            "support.acme.com",
            Some(ctx(Some("support.acme.com")))
        ));
        assert!(response_for(
            "support.acme.com:443",
            Some(ctx(Some("support.acme.com")))
        ));
        assert!(response_for(
            "SUPPORT.acme.com",
            Some(ctx(Some("support.acme.com")))
        ));
        // The slug host of a workspace that also has a custom domain.
        assert!(!response_for(
            "acme.nosdesk.app",
            Some(ctx(Some("support.acme.com")))
        ));
        assert!(!response_for("acme.nosdesk.app", Some(ctx(None))));
        assert!(!response_for("app.nosdesk.com", None));
    }

    // ── Production policy ───────────────────────────────────────

    #[test]
    fn production_default_src_is_self() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        assert_eq!(dirs.get("default-src"), Some(&vec!["'self'".to_string()]));
    }

    #[test]
    fn production_script_src_has_no_unsafe_eval() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        let scripts = dirs.get("script-src").unwrap();
        assert!(!scripts.contains(&"'unsafe-eval'".to_string()));
    }

    #[test]
    fn production_script_src_allows_wasm_only() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        assert_eq!(
            dirs.get("script-src"),
            Some(&vec![
                "'self'".to_string(),
                "'wasm-unsafe-eval'".to_string()
            ])
        );
    }

    #[test]
    fn production_img_src_excludes_unrestricted_https() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        let img = dirs.get("img-src").unwrap();
        // Tightening from the prior `https:` wildcard. Should
        // only allow self + data + blob; if a future change adds
        // back a bare `https:` token this test fails.
        assert!(img.iter().all(|s| s != "https:"));
        assert!(img.contains(&"'self'".to_string()));
        assert!(img.contains(&"data:".to_string()));
        assert!(img.contains(&"blob:".to_string()));
    }

    #[test]
    fn production_connect_src_includes_wss_for_collab() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        let connect = dirs.get("connect-src").unwrap();
        assert!(
            connect.contains(&"wss:".to_string()),
            "production must include wss: for SSE + y-websocket over HTTPS",
        );
        assert!(
            !connect.contains(&"ws:".to_string()),
            "production must not include insecure ws:",
        );
    }

    #[test]
    fn production_has_upgrade_insecure_requests_flag() {
        let csp = production_policy(None).render();
        assert!(flags(&csp).contains("upgrade-insecure-requests"));
    }

    #[test]
    fn the_widget_policy_only_changes_frame_ancestors() {
        let app = parse_directives(&production_policy(None).render());
        let widget = parse_directives(
            &production_policy(None)
                .set(
                    Directive::FrameAncestors,
                    vec![Source::Host("https://help.acme.test".into())],
                )
                .render(),
        );
        assert_eq!(
            widget.get("frame-ancestors"),
            Some(&vec!["https://help.acme.test".to_string()])
        );
        for (name, sources) in &app {
            if name != "frame-ancestors" {
                assert_eq!(widget.get(name), Some(sources), "{name} unchanged");
            }
        }
    }

    #[test]
    fn production_frame_ancestors_blocks_clickjacking() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        assert_eq!(
            dirs.get("frame-ancestors"),
            Some(&vec!["'none'".to_string()]),
        );
    }

    #[test]
    fn production_object_src_is_none() {
        let csp = production_policy(None).render();
        let dirs = parse_directives(&csp);
        assert_eq!(dirs.get("object-src"), Some(&vec!["'none'".to_string()]));
    }

    #[test]
    fn production_includes_plugin_sandbox_origin_when_provided() {
        let csp = production_policy(Some("https://sandbox.example.com")).render();
        let dirs = parse_directives(&csp);
        assert!(dirs
            .get("frame-src")
            .unwrap()
            .contains(&"https://sandbox.example.com".to_string()),);
    }

    #[test]
    fn img_src_adds_the_avatar_origin_only_when_configured() {
        let base = parse_directives(&production_policy(None).render());
        let unset = parse_directives(&with_avatar_origin(production_policy(None), None).render());
        assert_eq!(unset, base, "no origin leaves the policy unchanged");

        let origin = "https://avatars.example.t3.tigrisfiles.io";
        let set =
            parse_directives(&with_avatar_origin(production_policy(None), Some(origin)).render());
        assert_eq!(
            set.get("img-src"),
            Some(&vec![
                "'self'".to_string(),
                "data:".to_string(),
                "blob:".to_string(),
                origin.to_string(),
            ])
        );
        for (name, sources) in &base {
            if name != "img-src" {
                assert_eq!(set.get(name), Some(sources), "{name} unchanged");
            }
        }
    }

    // ── Map tiles ───────────────────────────────────────────────

    /// Both policies gain exactly the tile origin in img-src and nothing
    /// else.
    #[test]
    fn the_tile_origin_is_one_more_img_src_in_both_policies() {
        let origin = "https://maps.nosdesk.com";
        for policy in [production_policy(None), development_policy(None)] {
            let base = parse_directives(&policy.clone().render());
            let set = parse_directives(&with_tile_origin(policy, Some(origin)).render());
            let mut want = base.get("img-src").cloned().expect("img-src");
            want.push(origin.to_string());
            assert_eq!(set.get("img-src"), Some(&want));
            for (name, sources) in &base {
                if name != "img-src" {
                    assert_eq!(set.get(name), Some(sources), "{name} unchanged");
                }
            }
        }
    }

    async fn csp_header(headers: SecurityHeaders, path: &str) -> String {
        use actix_web::{test, web, App, HttpResponse};
        let app = test::init_service(
            App::new()
                .wrap(headers)
                .default_service(web::to(|| async { HttpResponse::Ok().finish() })),
        )
        .await;
        let resp = test::call_service(&app, test::TestRequest::get().uri(path).to_request()).await;
        resp.headers()
            .get(header::CONTENT_SECURITY_POLICY)
            .or_else(|| {
                resp.headers()
                    .get(header::CONTENT_SECURITY_POLICY_REPORT_ONLY)
            })
            .and_then(|v| v.to_str().ok())
            .expect("a CSP header")
            .to_string()
    }

    /// Location off, the header is byte for byte the one sent with no map
    /// settings at all; on, it differs by the one img-src source.
    #[actix_web::test]
    async fn the_header_changes_only_while_location_is_on() {
        use crate::utils::map_tiles::{MapTiles, TileBase};
        let plain = csp_header(SecurityHeaders::default(), "/tickets").await;

        let off = csp_header(SecurityHeaders::with_map_tiles(MapTiles::off()), "/tickets").await;
        assert_eq!(off, plain);

        let on = MapTiles::on(TileBase::from_setting(None));
        let on = csp_header(SecurityHeaders::with_map_tiles(on), "/tickets").await;
        assert_ne!(on, plain);
        let (on_dirs, plain_dirs) = (parse_directives(&on), parse_directives(&plain));
        let mut want = plain_dirs.get("img-src").cloned().expect("img-src");
        want.push("https://maps.nosdesk.com".into());
        assert_eq!(on_dirs.get("img-src"), Some(&want));
        for (name, sources) in &plain_dirs {
            if name != "img-src" {
                assert_eq!(on_dirs.get(name), Some(sources), "{name} unchanged");
            }
        }
    }

    /// The device's position is closed to every page unless the server
    /// draws maps, and to embedded pages always.
    #[test]
    fn the_devices_position_is_the_apps_only_while_the_server_draws_maps() {
        use crate::utils::map_tiles::{MapTiles, TileBase};
        let closed = "geolocation=(), microphone=(self), camera=()";
        assert!(SecurityHeaders::default()
            .permissions_policy()
            .starts_with(closed));
        assert!(SecurityHeaders::with_map_tiles(MapTiles::off())
            .permissions_policy()
            .starts_with(closed));
        assert!(SecurityHeaders::with_map_tiles(MapTiles::on(None))
            .permissions_policy()
            .starts_with(closed));
        let on = SecurityHeaders::with_map_tiles(MapTiles::on(TileBase::from_setting(None)));
        assert!(on
            .permissions_policy()
            .starts_with("geolocation=(self), microphone=(self), camera=()"));
        assert!(SecurityHeaders::permissions_policy_value(false).starts_with(closed));
    }

    /// An operator's own tile server is named by its origin only.
    #[actix_web::test]
    async fn an_own_tile_server_is_named_by_origin() {
        use crate::utils::map_tiles::{MapTiles, TileBase};
        let tiles = MapTiles::on(TileBase::parse("https://tiles.example.com:8443/base/").ok());
        let csp = csp_header(SecurityHeaders::with_map_tiles(tiles), "/").await;
        let img = parse_directives(&csp)
            .get("img-src")
            .cloned()
            .unwrap_or_default();
        assert!(
            img.contains(&"https://tiles.example.com:8443".to_string()),
            "{img:?}"
        );
        assert!(!img.iter().any(|s| s.contains("/base")), "{img:?}");
    }

    /// Location on with tiles turned off (a blank `TILE_BASE`) adds nothing.
    #[actix_web::test]
    async fn no_tile_host_adds_nothing() {
        use crate::utils::map_tiles::MapTiles;
        let plain = csp_header(SecurityHeaders::default(), "/").await;
        assert_eq!(
            csp_header(SecurityHeaders::with_map_tiles(MapTiles::on(None)), "/").await,
            plain
        );
    }

    /// Embedded portal pages keep their own policy, with no tile host.
    #[test]
    fn embedded_pages_never_gain_the_tile_host() {
        let csp = embed_csp(&["https://example.com".to_string()]);
        assert!(!csp.contains("maps.nosdesk.com"));
    }

    // ── Development policy ──────────────────────────────────────

    #[test]
    fn development_allows_unsafe_eval_for_vite_hmr() {
        let csp = development_policy(None).render();
        let dirs = parse_directives(&csp);
        let scripts = dirs.get("script-src").unwrap();
        assert!(scripts.contains(&"'unsafe-eval'".to_string()));
    }

    #[test]
    fn development_allows_ws_for_vite_hmr() {
        let csp = development_policy(None).render();
        let dirs = parse_directives(&csp);
        let connect = dirs.get("connect-src").unwrap();
        assert!(connect.contains(&"ws:".to_string()));
    }

    // ── Builder shape ───────────────────────────────────────────

    #[test]
    fn empty_directive_sources_render_as_none() {
        let csp = Csp::new().add(Directive::ImgSrc, vec![]).render();
        assert!(csp.contains("img-src 'none'"));
    }

    #[test]
    fn flags_render_after_directives() {
        let csp = Csp::new()
            .add(Directive::DefaultSrc, vec![Source::SelfOrigin])
            .flag("upgrade-insecure-requests")
            .render();
        let semi = csp.find("default-src").unwrap();
        let flag = csp.find("upgrade-insecure-requests").unwrap();
        assert!(flag > semi);
    }

    // ── Wiring ──────────────────────────────────────────────────

    #[test]
    fn build_csp_value_produces_non_empty_header() {
        let (value, _) = SecurityHeaders::build_csp_value();
        assert!(!value.is_empty());
        assert!(value.contains("default-src"));
    }

    // ── Text asset charset ──────────────────────────────────────

    /// The built app's scripts and styles say they are UTF-8. A browser
    /// decodes a classic script with no charset in the encoding of the page
    /// that loads it, so a non-ASCII string in one would turn to mojibake on
    /// a page in another encoding.
    #[actix_web::test]
    async fn static_scripts_and_styles_declare_utf8() {
        use actix_web::{test, App};
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("main-abc.js"),
            "export const a = '\u{2192}'\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("main-abc.css"),
            "a::after { content: '\u{2192}' }\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("logo.png"), [0x89u8, b'P', b'N', b'G']).unwrap();
        let app = test::init_service(
            App::new()
                .wrap(SecurityHeaders::default())
                .service(actix_files::Files::new("/static", dir.path())),
        )
        .await;

        for (file, expected) in [
            ("main-abc.js", "text/javascript; charset=utf-8"),
            ("main-abc.css", "text/css; charset=utf-8"),
            ("logo.png", "image/png"),
        ] {
            let req = test::TestRequest::get()
                .uri(&format!("/static/{file}"))
                .to_request();
            let res = test::call_service(&app, req).await;
            assert!(res.status().is_success(), "{file}: {}", res.status());
            let ct = res.headers().get(header::CONTENT_TYPE).unwrap();
            assert_eq!(ct.to_str().unwrap(), expected, "{file}");
        }
    }

    /// Only a file that exists is immutable. A chunk can be missing for a
    /// moment during a deploy; a 404 cached for a year would keep the app
    /// blank in that browser after the file arrives.
    #[actix_web::test]
    async fn a_missing_static_asset_is_never_cached() {
        use actix_web::{test, App};
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("main-abc.js"), "export {}\n").unwrap();
        let app = test::init_service(
            App::new()
                .wrap(SecurityHeaders::default())
                .service(actix_files::Files::new("/static", dir.path())),
        )
        .await;

        let cache_control = |res: &actix_web::dev::ServiceResponse| {
            res.headers()
                .get(header::CACHE_CONTROL)
                .map(|v| v.to_str().unwrap().to_string())
        };

        let req = test::TestRequest::get()
            .uri("/static/main-abc.js")
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(
            cache_control(&res).as_deref(),
            Some("public, max-age=31536000, immutable")
        );

        let req = test::TestRequest::get()
            .uri("/static/main-gone.js")
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), actix_web::http::StatusCode::NOT_FOUND);
        assert_eq!(cache_control(&res).as_deref(), Some("no-store"));
    }

    #[test]
    fn charset_is_added_only_where_missing() {
        let added = |ct: &str| with_utf8_charset(ct).map(|v| v.to_str().unwrap().to_string());
        assert_eq!(
            added("application/javascript").as_deref(),
            Some("application/javascript; charset=utf-8")
        );
        assert_eq!(added("text/javascript; charset=utf-8"), None);
        assert_eq!(added("text/css; Charset=UTF-8"), None);
        assert_eq!(added("text/html"), None);
        assert_eq!(added("application/json"), None);
    }
}
