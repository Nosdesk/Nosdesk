//! Platform-provisioning auth for the `/api/internal/v1/*` control-plane
//! surface.
//!
//! The hosted control plane (`~/dev/nosdesk-com`) signs a short-lived
//! EdDSA JWT and presents it as a `Bearer` token. Verification happens
//! against the operator-provided public key, with no DB lookup and no
//! `api_token` involvement:
//!
//!   * **404** if the instance isn't running in hosted mode
//!     (`NOSDESK_DEPLOYMENT_MODE != "hosted"`). Self-hosted instances
//!     don't expose this surface, so we don't even admit the route
//!     exists.
//!   * **401** if the server isn't configured to verify platform tokens
//!     (`PLATFORM_PUBLIC_KEY` / `PLATFORM_ISSUER` unset or unusable), or
//!     the presented token is missing / malformed / invalid.
//!
//! A valid token must be `EdDSA`-signed by the key matching
//! `PLATFORM_PUBLIC_KEY` (SPKI PEM), carry the configured `iss`, an
//! unexpired `exp`, and the scope of the surface it calls:
//!
//!   * `/workspaces/{slug}/support/*`: `platform:support`, carrying both
//!     the operator `act` claim and the customer grant `sup` claim
//!     (docs/plans/support-access.md §3, §7). Anything else is 401.
//!   * `/workspaces/{slug}/ops/*`: `platform:ops`, carrying `act`, the
//!     `ops` claim naming the one workspace it may use, and no `sup`.
//!     Calls that need no grant: aggregate reads, which run read-only, and
//!     one recorded write, the answer to a request someone in that workspace
//!     sent Nosdesk from the Help page (`OpsContext::answer_feedback`).
//!     Missing `act` or `ops` is 401; a `sup` here is 403.
//!   * `/ops/*`: `platform:ops`, carrying `act` and neither `ops` nor `sup`:
//!     an operator's read across every workspace of what was sent to
//!     Nosdesk itself (the Help page requests). Attributed like any operator
//!     call, and the handler logs the operator. An `ops` or `sup` here is
//!     403; a missing `act` is 401.
//!   * every other route: `platform:provision`, as before. A validly signed
//!     operator token (one with `sup`, or an operator scope) is 403 here,
//!     so a grant can't open the provisioning surface.
//!
//! Operator tokens (support and ops) live 60 seconds: they must carry
//! `iat`, `exp - iat` may not exceed 60, and the clock leeway is 5
//! seconds rather than jsonwebtoken's default 60, which would otherwise let
//! a revoked grant's last token work for two minutes. When `PLATFORM_KEY_ID`
//! is set, an operator token's header `kid` must match it.
//!
//! ## Middleware + extractor split
//!
//! [`platform_auth_middleware`] is the gate: it verifies the token once
//! at the scope boundary (so it runs *before* the idempotency
//! middleware, and an unauthenticated request never touches the
//! idempotency cache) and stamps a [`PlatformVerified`] marker into the
//! request. The [`PlatformAuth`] extractor then just reads that marker,
//! giving handlers a compile-checked `_: PlatformAuth` contract with no
//! second verification. The extractor fails closed: if a handler is ever
//! mounted on a scope that the middleware doesn't wrap, the marker is
//! absent and the extractor rejects with 401.

use std::future::{ready, Ready};

use actix_web::body::MessageBody;
use actix_web::dev::{Payload, ServiceRequest, ServiceResponse};
use actix_web::middleware::Next;
use actix_web::{Error, FromRequest, HttpMessage, HttpRequest, HttpResponse, ResponseError};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::warn;
use uuid::Uuid;

use crate::middleware::DeploymentMode;

/// The scope a control-plane provisioning token carries.
pub const PROVISION_SCOPE: &str = "platform:provision";
/// The scope of a per-record support call under a customer grant.
pub const SUPPORT_SCOPE: &str = "platform:support";
/// The scope of an operator's call that needs no grant: a workspace's
/// aggregates and Help page answers, or the Help page requests across
/// workspaces.
pub const OPS_SCOPE: &str = "platform:ops";

/// The longest an operator token may live, `exp - iat`, in seconds.
pub const OPERATOR_TOKEN_MAX_LIFETIME_SECS: i64 = 60;
/// Clock leeway for operator tokens, in seconds.
const OPERATOR_LEEWAY_SECS: u64 = 5;

/// Who is calling: the operator attribution claim, on every operator call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActClaim {
    /// The control plane's operator id. Never a product user id.
    pub operator: Uuid,
    /// How the customer sees them, such as "Kyle, Nosdesk support".
    pub operator_label: String,
    /// The control plane's support session, when one is open.
    pub session: Option<Uuid>,
    /// The control plane's id for this one call. Single use.
    pub request_id: Uuid,
    /// `console` or `mcp`.
    pub channel: String,
}

/// The customer's grant, on per-record support calls only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupClaim {
    pub grant: Uuid,
    /// `granted` (approved by the customer); `break_glass` is slice 2.
    pub origin: String,
    /// `view` or `fix`.
    pub scope: String,
    /// The one workspace the grant names.
    pub workspace_uuid: Uuid,
    /// Why support asked, shown to the customer verbatim.
    pub reason: String,
}

/// The workspace an ops (Tier A) token may read. The ops surface's answer to
/// `sup.workspace_uuid`: one token, one workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpsClaim {
    pub workspace_uuid: Uuid,
}

/// Claims we read off the token. Issuer and expiry are validated by
/// `jsonwebtoken` itself (see [`verify_token`]). `act` and `sup` are read
/// raw first, so a malformed one still counts as present.
#[derive(Debug, Deserialize)]
struct PlatformClaims {
    scope: String,
    #[serde(default)]
    iat: Option<i64>,
    exp: i64,
    #[serde(default)]
    act: Option<serde_json::Value>,
    #[serde(default)]
    sup: Option<serde_json::Value>,
    #[serde(default)]
    ops: Option<serde_json::Value>,
}

/// Which internal surface a request path is on. Decides the scope and
/// claims its token must carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Surface {
    Provision,
    Support,
    Ops,
    /// `/api/internal/v1/ops/*`: an operator call naming no workspace.
    PlatformOps,
}

impl Surface {
    /// `/api/internal/v1/workspaces/{slug}/support[/...]` and
    /// `/api/internal/v1/workspaces/{slug}/ops[/...]`; everything else is
    /// the provisioning surface. A disguised path (an encoded segment) lands
    /// on `Provision`, whose marker the support and ops extractors refuse,
    /// so a misclassification fails closed.
    pub(crate) fn of(path: &str) -> Self {
        if path.starts_with("/api/internal/v1/ops/") {
            return Self::PlatformOps;
        }
        let Some(rest) = path.strip_prefix("/api/internal/v1/workspaces/") else {
            return Self::Provision;
        };
        let mut segments = rest.split('/');
        let _slug = segments.next();
        match segments.next() {
            Some("support") => Self::Support,
            Some("ops") => Self::Ops,
            _ => Self::Provision,
        }
    }
}

/// What the middleware verified, stamped into the request for the
/// extractors. Module-visible to the support gate.
#[derive(Debug, Clone)]
pub(crate) enum Verified {
    Provision,
    Support { act: ActClaim, sup: SupClaim },
    Ops { act: ActClaim, ops: OpsClaim },
    PlatformOps { act: ActClaim },
}

/// The verified support claims, for the support gate. Only the platform
/// middleware inserts this, and only on the support surface.
#[derive(Debug, Clone)]
pub(crate) struct VerifiedSupport {
    pub act: ActClaim,
    pub sup: SupClaim,
}

/// The verified operator attribution on an ops call.
#[derive(Debug, Clone)]
pub(crate) struct VerifiedOps {
    pub act: ActClaim,
    pub ops: OpsClaim,
}

/// What a handler on the `/ops/*` surface gets: the operator's verified
/// attribution. Extracting it anywhere else fails 401.
#[derive(Debug, Clone)]
pub struct OperatorAuth {
    pub act: ActClaim,
}

impl FromRequest for OperatorAuth {
    type Error = PlatformAuthError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        ready(
            req.extensions()
                .get::<OperatorAuth>()
                .cloned()
                .ok_or_else(|| {
                    warn!(path = %req.path(), "OperatorAuth extracted without a verified operator token");
                    PlatformAuthError::Unauthorized
                }),
        )
    }
}

/// Zero-sized extractor: add `_: PlatformAuth` to a handler signature to
/// require a verified control-plane provisioning request. Successful
/// extraction is the only signal; there's nothing to read off it. The
/// actual verification is done once by [`platform_auth_middleware`]; the
/// extractor reads the [`PlatformVerified`] marker it leaves behind.
pub struct PlatformAuth;

/// Marker inserted into request extensions by [`platform_auth_middleware`]
/// once a request's platform JWT has been verified. Module-private: the
/// only producer is the middleware and the only consumer is the
/// [`PlatformAuth`] extractor.
#[derive(Clone, Copy)]
struct PlatformVerified;

#[derive(Debug)]
pub enum PlatformAuthError {
    /// Not a hosted deployment — surfaced as 404 so a self-hosted
    /// instance never reveals the provisioning route exists.
    NotHosted,
    /// Missing config, or a missing / malformed / invalid token. All
    /// collapse to 401 with a generic body so we don't leak which.
    Unauthorized,
    /// A genuine operator token on a surface it may not use: a grant on a
    /// provisioning route, or a grant on an ops route.
    Forbidden,
}

impl std::fmt::Display for PlatformAuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotHosted => write!(f, "not found"),
            Self::Unauthorized => write!(f, "unauthorized"),
            Self::Forbidden => write!(f, "forbidden"),
        }
    }
}

impl ResponseError for PlatformAuthError {
    fn error_response(&self) -> HttpResponse {
        match self {
            Self::NotHosted => crate::errors::not_found_msg("Not found"),
            // `message` stays for control planes that read it.
            Self::Unauthorized => {
                let mut resp = crate::errors::with_fields(
                    actix_web::http::StatusCode::UNAUTHORIZED,
                    "AUTH_REQUIRED",
                    "Unauthorized",
                    json!({ "message": "invalid or missing platform credential" }),
                );
                resp.headers_mut().insert(
                    actix_web::http::header::WWW_AUTHENTICATE,
                    actix_web::http::header::HeaderValue::from_static("Bearer"),
                );
                resp
            }
            Self::Forbidden => crate::errors::forbidden_with_code(
                "This credential may not call this route",
                "PLATFORM_SCOPE_FORBIDDEN",
            ),
        }
    }
}

impl FromRequest for PlatformAuth {
    type Error = PlatformAuthError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        // Read the marker the middleware left. We do NOT re-verify here:
        // the middleware is the single verification point. Absence of the
        // marker means the handler is mounted on a scope that isn't gated
        // by `platform_auth_middleware` — fail closed.
        // The marker is only stamped for a provisioning-scope token, so an
        // operator token never satisfies this extractor.
        let verified = req.extensions().get::<PlatformVerified>().is_some();
        ready(if verified {
            Ok(PlatformAuth)
        } else {
            warn!(
                path = %req.path(),
                "PlatformAuth extractor reached without platform verification; \
                 is the scope wrapped by platform_auth_middleware?"
            );
            Err(PlatformAuthError::Unauthorized)
        })
    }
}

/// Scope-level gate for the control-plane provisioning surface. Verifies
/// the platform JWT and, on success, stamps [`PlatformVerified`] into the
/// request before calling downstream layers. Wrap this **outside** the
/// idempotency middleware so authentication runs first and an
/// unauthenticated request never reaches the idempotency cache.
///
/// A verification failure renders the [`PlatformAuthError`] response
/// (404 on self-hosted, 401 otherwise) and short-circuits the chain.
pub async fn platform_auth_middleware(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    match verify(req.request())? {
        Verified::Provision => {
            req.extensions_mut().insert(PlatformVerified);
        }
        Verified::Support { act, sup } => {
            req.extensions_mut().insert(VerifiedSupport { act, sup });
        }
        Verified::Ops { act, ops } => {
            req.extensions_mut().insert(VerifiedOps { act, ops });
        }
        Verified::PlatformOps { act } => {
            req.extensions_mut().insert(OperatorAuth { act });
        }
    }
    next.call(req).await
}

/// Required env var, treated as unset when empty/whitespace.
fn required_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn verify(req: &HttpRequest) -> Result<Verified, PlatformAuthError> {
    // (a) Self-hosted instances don't have this surface at all.
    if DeploymentMode::from_env() != DeploymentMode::Hosted {
        return Err(PlatformAuthError::NotHosted);
    }

    // (b) Verification material must be configured. Fail closed (401) if
    // not — including the issuer, which is part of the trust check.
    let public_key = required_env("PLATFORM_PUBLIC_KEY").ok_or_else(|| {
        warn!("PLATFORM_PUBLIC_KEY is not set; rejecting platform request");
        PlatformAuthError::Unauthorized
    })?;
    let issuer = required_env("PLATFORM_ISSUER").ok_or_else(|| {
        warn!("PLATFORM_ISSUER is not set; rejecting platform request");
        PlatformAuthError::Unauthorized
    })?;

    // (c) Pull and verify the Bearer token.
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or(PlatformAuthError::Unauthorized)?;

    let key_id = required_env("PLATFORM_KEY_ID");
    verify_token(
        token,
        &public_key,
        &issuer,
        key_id.as_deref(),
        Surface::of(req.path()),
    )
}

/// Verify a presented JWT against the platform key + issuer, for the
/// surface it was presented on. Pure (no env, no request), so the trust
/// check is unit-testable.
fn verify_token(
    token: &str,
    public_key_pem: &str,
    issuer: &str,
    key_id: Option<&str>,
    surface: Surface,
) -> Result<Verified, PlatformAuthError> {
    let key = DecodingKey::from_ed_pem(public_key_pem.as_bytes()).map_err(|e| {
        warn!(error = %e, "PLATFORM_PUBLIC_KEY is not a usable EdDSA public key");
        PlatformAuthError::Unauthorized
    })?;

    let operator_surface = surface != Surface::Provision;
    if operator_surface {
        if let Some(expected) = key_id {
            let kid = jsonwebtoken::decode_header(token).ok().and_then(|h| h.kid);
            if kid.as_deref() != Some(expected) {
                warn!("operator token carries the wrong key id");
                return Err(PlatformAuthError::Unauthorized);
            }
        }
    }
    let mut validation = Validation::new(Algorithm::EdDSA);
    validation.validate_exp = true;
    validation.validate_aud = false; // provisioning tokens carry no audience
    validation.set_issuer(&[issuer]);
    if operator_surface {
        validation.leeway = OPERATOR_LEEWAY_SECS;
        validation.set_required_spec_claims(&["exp", "iss", "iat"]);
    } else {
        validation.set_required_spec_claims(&["exp", "iss"]);
    }

    let claims = decode::<PlatformClaims>(token, &key, &validation)
        .map_err(|e| {
            warn!(error = %e, "platform token failed verification");
            PlatformAuthError::Unauthorized
        })?
        .claims;

    match surface {
        Surface::Provision => {
            // A genuine operator token is refused outright on the
            // provisioning surface, whatever else it carries.
            if claims.sup.is_some()
                || claims.ops.is_some()
                || claims.scope == SUPPORT_SCOPE
                || claims.scope == OPS_SCOPE
            {
                warn!(scope = %claims.scope, "operator token presented on a provisioning route");
                return Err(PlatformAuthError::Forbidden);
            }
            if claims.scope != PROVISION_SCOPE {
                warn!(scope = %claims.scope, "platform token carries the wrong scope");
                return Err(PlatformAuthError::Unauthorized);
            }
            Ok(Verified::Provision)
        }
        Surface::Support => {
            check_operator_lifetime(&claims)?;
            if claims.scope != SUPPORT_SCOPE {
                warn!(scope = %claims.scope, "support route called without a support token");
                return Err(PlatformAuthError::Unauthorized);
            }
            let act = parse_claim::<ActClaim>(claims.act, "act")?;
            let sup = parse_claim::<SupClaim>(claims.sup, "sup")?;
            Ok(Verified::Support { act, sup })
        }
        Surface::Ops => {
            check_operator_lifetime(&claims)?;
            if claims.sup.is_some() {
                warn!("grant presented on an ops route");
                return Err(PlatformAuthError::Forbidden);
            }
            if claims.scope != OPS_SCOPE {
                warn!(scope = %claims.scope, "ops route called without an ops token");
                return Err(PlatformAuthError::Unauthorized);
            }
            let act = parse_claim::<ActClaim>(claims.act, "act")?;
            let ops = parse_claim::<OpsClaim>(claims.ops, "ops")?;
            Ok(Verified::Ops { act, ops })
        }
        Surface::PlatformOps => {
            check_operator_lifetime(&claims)?;
            if claims.sup.is_some() || claims.ops.is_some() {
                warn!("workspace-bound operator token presented on a platform ops route");
                return Err(PlatformAuthError::Forbidden);
            }
            if claims.scope != OPS_SCOPE {
                warn!(scope = %claims.scope, "platform ops route called without an ops token");
                return Err(PlatformAuthError::Unauthorized);
            }
            let act = parse_claim::<ActClaim>(claims.act, "act")?;
            Ok(Verified::PlatformOps { act })
        }
    }
}

/// An operator token lives a minute at most, and wasn't issued in the
/// future.
fn check_operator_lifetime(claims: &PlatformClaims) -> Result<(), PlatformAuthError> {
    let Some(iat) = claims.iat else {
        return Err(PlatformAuthError::Unauthorized);
    };
    let now = chrono::Utc::now().timestamp();
    if claims.exp - iat > OPERATOR_TOKEN_MAX_LIFETIME_SECS {
        warn!("operator token lives longer than a minute");
        return Err(PlatformAuthError::Unauthorized);
    }
    if iat > now + OPERATOR_LEEWAY_SECS as i64 {
        warn!("operator token issued in the future");
        return Err(PlatformAuthError::Unauthorized);
    }
    Ok(())
}

/// A required operator claim, parsed. Absent or malformed is 401.
fn parse_claim<T: serde::de::DeserializeOwned>(
    raw: Option<serde_json::Value>,
    name: &'static str,
) -> Result<T, PlatformAuthError> {
    let raw = raw.ok_or_else(|| {
        warn!(claim = name, "operator token lacks a required claim");
        PlatformAuthError::Unauthorized
    })?;
    serde_json::from_value(raw).map_err(|e| {
        warn!(claim = name, error = %e, "operator token claim is malformed");
        PlatformAuthError::Unauthorized
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{encode, EncodingKey, Header};

    // Throwaway Ed25519 keypair, generated only for these tests. NOT the
    // production key.
    const TEST_PRIV: &str = "-----BEGIN PRIVATE KEY-----\n\
        MC4CAQAwBQYDK2VwBCIEIO6Su/YmjzEi0murpwXB/YjsQHnYIjRqJDJaxagBTQ88\n\
        -----END PRIVATE KEY-----\n";
    const TEST_PUB: &str = "-----BEGIN PUBLIC KEY-----\n\
        MCowBQYDK2VwAyEAbQxmQHWB+LZXvtyh54SrZM41ptz/WroW9djdAx1HPZQ=\n\
        -----END PUBLIC KEY-----\n";
    const TEST_ISS: &str = "https://control.test";

    #[derive(serde::Serialize)]
    struct MintClaims<'a> {
        iss: &'a str,
        scope: &'a str,
        exp: usize,
    }

    /// Sign a token with the test private key. `exp_offset` seconds from
    /// now (negative = already expired).
    fn mint(iss: &str, scope: &str, exp_offset: i64) -> String {
        let exp = (chrono::Utc::now().timestamp() + exp_offset).max(0) as usize;
        encode(
            &Header::new(Algorithm::EdDSA),
            &MintClaims { iss, scope, exp },
            &EncodingKey::from_ed_pem(TEST_PRIV.as_bytes()).expect("encode key"),
        )
        .expect("mint token")
    }

    #[test]
    fn accepts_valid_provision_token() {
        let token = mint(TEST_ISS, PROVISION_SCOPE, 300);
        assert!(verify_token(&token, TEST_PUB, TEST_ISS, None, Surface::Provision).is_ok());
    }

    #[test]
    fn rejects_wrong_issuer() {
        let token = mint("https://evil.test", PROVISION_SCOPE, 300);
        assert!(verify_token(&token, TEST_PUB, TEST_ISS, None, Surface::Provision).is_err());
    }

    #[test]
    fn rejects_wrong_scope() {
        let token = mint(TEST_ISS, "platform:other", 300);
        assert!(verify_token(&token, TEST_PUB, TEST_ISS, None, Surface::Provision).is_err());
    }

    #[test]
    fn rejects_expired_token() {
        let token = mint(TEST_ISS, PROVISION_SCOPE, -300);
        assert!(verify_token(&token, TEST_PUB, TEST_ISS, None, Surface::Provision).is_err());
    }

    #[test]
    fn rejects_tampered_signature() {
        let token = mint(TEST_ISS, PROVISION_SCOPE, 300);
        let last = token.chars().last().unwrap();
        let repl = if last == 'a' { 'b' } else { 'a' };
        let tampered = format!("{}{repl}", &token[..token.len() - 1]);
        assert!(verify_token(&tampered, TEST_PUB, TEST_ISS, None, Surface::Provision).is_err());
    }

    /// An operator token's claims, signed. `lifetime` is `exp - iat`;
    /// `exp_offset` is `exp` relative to now.
    fn mint_operator(scope: &str, act: bool, sup: bool, exp_offset: i64, lifetime: i64) -> String {
        let now = chrono::Utc::now().timestamp();
        let exp = now + exp_offset;
        let mut claims = serde_json::json!({
            "iss": TEST_ISS,
            "sub": "control-plane",
            "scope": scope,
            "iat": exp - lifetime,
            "exp": exp,
        });
        if act {
            claims["act"] = serde_json::json!({
                "operator": Uuid::now_v7(),
                "operator_label": "Kyle, Nosdesk support",
                "session": null,
                "request_id": Uuid::now_v7(),
                "channel": "console",
            });
        }
        if scope == OPS_SCOPE {
            claims["ops"] = serde_json::json!({ "workspace_uuid": Uuid::now_v7() });
        }
        if sup {
            claims["sup"] = serde_json::json!({
                "grant": Uuid::now_v7(),
                "origin": "granted",
                "scope": "view",
                "workspace_uuid": Uuid::now_v7(),
                "reason": "help",
            });
        }
        encode(
            &Header::new(Algorithm::EdDSA),
            &claims,
            &EncodingKey::from_ed_pem(TEST_PRIV.as_bytes()).expect("encode key"),
        )
        .expect("mint token")
    }

    fn check(token: &str, surface: Surface) -> Result<Verified, PlatformAuthError> {
        verify_token(token, TEST_PUB, TEST_ISS, None, surface)
    }

    #[test]
    fn surfaces_follow_the_path() {
        assert_eq!(
            Surface::of("/api/internal/v1/workspaces/acme/support/tickets"),
            Surface::Support
        );
        assert_eq!(
            Surface::of("/api/internal/v1/workspaces/acme/support"),
            Surface::Support
        );
        assert_eq!(
            Surface::of("/api/internal/v1/workspaces/acme/ops/setup"),
            Surface::Ops
        );
        assert_eq!(
            Surface::of("/api/internal/v1/ops/feedback"),
            Surface::PlatformOps
        );
        for p in [
            "/api/internal/v1/ops",
            "/api/internal/v1/%6Fps/feedback",
            "/api/internal/v1/workspaces/create",
            "/api/internal/v1/workspaces/acme/activation",
            "/api/internal/v1/workspaces/acme/support-access-log",
            "/api/internal/v1/workspaces/support/activation",
            "/api/internal/v1/workspaces/acme/%73upport/tickets",
            "/api/internal/v1/other",
        ] {
            assert_eq!(Surface::of(p), Surface::Provision, "{p}");
        }
    }

    #[test]
    fn a_platform_ops_route_takes_an_unbound_operator_token_only() {
        // A workspace-bound ops token or a grant is refused; so is a
        // provisioning token, which names no operator.
        let bound = mint_operator(OPS_SCOPE, true, false, 60, 60);
        assert!(matches!(
            check(&bound, Surface::PlatformOps),
            Err(PlatformAuthError::Forbidden)
        ));
        let grant = mint_operator(SUPPORT_SCOPE, true, true, 60, 60);
        assert!(matches!(
            check(&grant, Surface::PlatformOps),
            Err(PlatformAuthError::Forbidden)
        ));
        let provision = mint(TEST_ISS, PROVISION_SCOPE, 300);
        assert!(matches!(
            check(&provision, Surface::PlatformOps),
            Err(PlatformAuthError::Unauthorized)
        ));
    }

    #[test]
    fn a_support_route_needs_a_support_token_with_both_claims() {
        let good = mint_operator(SUPPORT_SCOPE, true, true, 60, 60);
        assert!(matches!(
            check(&good, Surface::Support),
            Ok(Verified::Support { .. })
        ));
        for (token, why) in [
            (mint(TEST_ISS, PROVISION_SCOPE, 300), "provisioning token"),
            (mint_operator(OPS_SCOPE, true, false, 60, 60), "ops token"),
            (mint_operator(SUPPORT_SCOPE, false, true, 60, 60), "no act"),
            (mint_operator(SUPPORT_SCOPE, true, false, 60, 60), "no sup"),
        ] {
            assert!(
                matches!(
                    check(&token, Surface::Support),
                    Err(PlatformAuthError::Unauthorized)
                ),
                "{why}"
            );
        }
    }

    #[test]
    fn an_operator_token_lives_a_minute_with_five_seconds_of_leeway() {
        // Expired ten seconds ago: past the 5 s leeway, inside the default 60.
        let expired = mint_operator(SUPPORT_SCOPE, true, true, -10, 60);
        assert!(check(&expired, Surface::Support).is_err());
        let ops_expired = mint_operator(OPS_SCOPE, true, false, -10, 60);
        assert!(check(&ops_expired, Surface::Ops).is_err());
        // Longer than a minute, though unexpired.
        let long = mint_operator(SUPPORT_SCOPE, true, true, 60, 61);
        assert!(check(&long, Surface::Support).is_err());
        // Issued in the future.
        let future = mint_operator(SUPPORT_SCOPE, true, true, 120, 30);
        assert!(check(&future, Surface::Support).is_err());
    }

    #[test]
    fn an_operator_token_is_forbidden_on_the_provisioning_surface() {
        for token in [
            mint_operator(SUPPORT_SCOPE, true, true, 60, 60),
            mint_operator(OPS_SCOPE, true, false, 60, 60),
            // A grant smuggled under the provisioning scope.
            mint_operator(PROVISION_SCOPE, true, true, 60, 60),
        ] {
            assert!(matches!(
                check(&token, Surface::Provision),
                Err(PlatformAuthError::Forbidden)
            ));
        }
    }

    #[test]
    fn an_ops_route_needs_act_and_refuses_a_grant() {
        let good = mint_operator(OPS_SCOPE, true, false, 60, 60);
        assert!(matches!(
            check(&good, Surface::Ops),
            Ok(Verified::Ops { .. })
        ));
        let no_act = mint_operator(OPS_SCOPE, false, false, 60, 60);
        assert!(matches!(
            check(&no_act, Surface::Ops),
            Err(PlatformAuthError::Unauthorized)
        ));
        let provision = mint(TEST_ISS, PROVISION_SCOPE, 300);
        assert!(matches!(
            check(&provision, Surface::Ops),
            Err(PlatformAuthError::Unauthorized)
        ));
        let with_sup = mint_operator(SUPPORT_SCOPE, true, true, 60, 60);
        assert!(matches!(
            check(&with_sup, Surface::Ops),
            Err(PlatformAuthError::Forbidden)
        ));
    }

    /// Sign `claims` with a header `kid`, or none.
    fn sign_with_kid(claims: &serde_json::Value, kid: Option<&str>) -> String {
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = kid.map(str::to_string);
        encode(
            &header,
            claims,
            &EncodingKey::from_ed_pem(TEST_PRIV.as_bytes()).expect("encode key"),
        )
        .expect("mint token")
    }

    fn operator_claims(scope: &str) -> serde_json::Value {
        let now = chrono::Utc::now().timestamp();
        let mut claims = serde_json::json!({
            "iss": TEST_ISS,
            "sub": "control-plane",
            "scope": scope,
            "iat": now,
            "exp": now + 60,
            "act": {
                "operator": Uuid::now_v7(),
                "operator_label": "Kyle, Nosdesk support",
                "session": null,
                "request_id": Uuid::now_v7(),
                "channel": "console",
            },
        });
        if scope == OPS_SCOPE {
            claims["ops"] = serde_json::json!({ "workspace_uuid": Uuid::now_v7() });
        } else {
            claims["sup"] = serde_json::json!({
                "grant": Uuid::now_v7(),
                "origin": "granted",
                "scope": "view",
                "workspace_uuid": Uuid::now_v7(),
                "reason": "help",
            });
        }
        claims
    }

    #[test]
    fn an_operator_token_without_iat_is_refused() {
        for (scope, surface) in [(SUPPORT_SCOPE, Surface::Support), (OPS_SCOPE, Surface::Ops)] {
            let mut claims = operator_claims(scope);
            claims.as_object_mut().unwrap().remove("iat");
            assert!(matches!(
                check(&sign_with_kid(&claims, None), surface),
                Err(PlatformAuthError::Unauthorized)
            ));
        }
    }

    #[test]
    fn an_ops_token_must_name_its_workspace() {
        let mut claims = operator_claims(OPS_SCOPE);
        claims.as_object_mut().unwrap().remove("ops");
        assert!(matches!(
            check(&sign_with_kid(&claims, None), Surface::Ops),
            Err(PlatformAuthError::Unauthorized)
        ));
        claims["ops"] = serde_json::json!({ "workspace_uuid": "not-a-uuid" });
        assert!(matches!(
            check(&sign_with_kid(&claims, None), Surface::Ops),
            Err(PlatformAuthError::Unauthorized)
        ));
    }

    #[test]
    fn a_configured_key_id_must_match_on_operator_tokens() {
        for (scope, surface) in [(SUPPORT_SCOPE, Surface::Support), (OPS_SCOPE, Surface::Ops)] {
            let claims = operator_claims(scope);
            let run = |kid: Option<&str>, expected: Option<&str>| {
                verify_token(
                    &sign_with_kid(&claims, kid),
                    TEST_PUB,
                    TEST_ISS,
                    expected,
                    surface,
                )
            };
            assert!(run(Some("platform-1"), Some("platform-1")).is_ok());
            assert!(run(Some("platform-2"), Some("platform-1")).is_err());
            assert!(run(None, Some("platform-1")).is_err());
            // Unconfigured: not checked.
            assert!(run(None, None).is_ok());
            assert!(run(Some("anything"), None).is_ok());
        }
        // Provisioning tokens are unchanged.
        let provision = mint(TEST_ISS, PROVISION_SCOPE, 300);
        assert!(verify_token(
            &provision,
            TEST_PUB,
            TEST_ISS,
            Some("platform-1"),
            Surface::Provision
        )
        .is_ok());
    }

    #[test]
    fn rejects_garbage_and_bad_key() {
        assert!(verify_token("not-a-jwt", TEST_PUB, TEST_ISS, None, Surface::Provision).is_err());
        let token = mint(TEST_ISS, PROVISION_SCOPE, 300);
        assert!(verify_token(&token, "not-a-pem", TEST_ISS, None, Surface::Provision).is_err());
    }
}
