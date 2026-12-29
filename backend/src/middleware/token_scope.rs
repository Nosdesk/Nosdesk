//! API token scope enforcement.
//!
//! This module owns the route policy that maps an incoming request to
//! the scope it requires, plus the predicate that enforces it against a
//! narrowed token's `ScopeSet`. The predicate is called from
//! `api_token::finalize`, so every authenticated request is checked at one
//! point instead of wherever a wrap happens to be stacked.
//!
//! Design:
//!   * `full` credentials (every cookie session and every un-narrowed
//!     token) pass every route except the MCP endpoint, which is its own
//!     permission model and needs an explicit `mcp:read` or `mcp:write`
//!     (`ScopeSet::grants`). Otherwise only deliberately-narrowed API
//!     tokens are constrained.
//!   * The policy returns a `ScopeRequirement`. Anything not explicitly
//!     mapped defaults to `Full`, which a narrowed token can never
//!     satisfy, so a new or cross-cutting route fail-closes rather than
//!     silently widening a narrowed token's reach.
//!   * Scope is a second, orthogonal layer: the handler's existing role
//!     gate still runs. A request must pass both.

use actix_web::http::Method;

use crate::models::Claims;
use crate::utils::scopes::{Action, Domain, ScopeSet};

/// What a request requires of a narrowed token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeRequirement {
    /// Any authenticated credential, including the most narrowly-scoped
    /// token. For identity / self routes that expose only the caller's
    /// own context (who am I), which is not a resource domain.
    Any,
    /// The token's `ScopeSet` must grant `(domain, action)`.
    Capability(Domain, Action),
    /// Only a `full` credential may call this route. The default for
    /// any path not explicitly mapped (sync data-plane, file serving,
    /// image proxy, and anything new), so unmapped routes fail-closed
    /// for narrowed tokens.
    Full,
}

/// The `/api/files` routes that serve a stored file, one per kind of owner.
/// Everything else under `/api/files` (minting a file token) is not a read.
const FILE_SERVE_PREFIXES: &[&str] = &[
    "/api/files/tickets/",
    "/api/files/collab/",
    "/api/files/assets/",
    "/api/files/temp/",
];

/// Whether a request reads a stored file: GET or HEAD on a file serve route.
/// The only requests a file token may make.
pub fn is_file_read(method: &Method, path: &str) -> bool {
    matches!(*method, Method::GET | Method::HEAD)
        && FILE_SERVE_PREFIXES.iter().any(|p| path.starts_with(p))
}

/// Resolve the scope a request requires from its method and path.
///
/// `path` is the concrete request path (e.g. `/api/tickets/5`), matched
/// on the first segment after `/api/` with a few longest-prefix
/// overrides. Returns `Full` for anything unmapped.
pub fn required_scope(method: &Method, path: &str) -> ScopeRequirement {
    let rest = match path.strip_prefix("/api/") {
        Some(r) => r,
        // Not under /api (or already stripped): be safe.
        None => return ScopeRequirement::Full,
    };

    // --- longest-prefix overrides (checked before the segment map) ---

    // The audit log lives under /api/admin/audit* but is its own domain:
    // an `audit:read` SIEM token must reach it WITHOUT the broad `admin`
    // scope. Must come before the generic `admin -> Admin` rule below.
    if rest.starts_with("admin/audit") {
        return ScopeRequirement::Capability(Domain::Audit, Action::Read);
    }
    // Full search reindex is a platform-admin operation; keep narrowed
    // non-admin tokens out (the role gate also restricts it).
    if rest.starts_with("search/rebuild") {
        return ScopeRequirement::Capability(Domain::Admin, Action::Write);
    }
    // Staging a reply or note attachment: the upload is a draft only its
    // uploader can attach, and only to a comment, so it is a ticket write.
    // This exact route only; other uploads (files, sync, events) stay full.
    if *method == Method::POST && rest == "upload" {
        return ScopeRequirement::Capability(Domain::Tickets, Action::Write);
    }

    // The MCP endpoint: every call is a POST whatever the tool does, so the
    // route asks only whether the token may use MCP at all, which only an
    // explicit MCP scope answers (not `full`, not `*:read`). The tool registry
    // checks `mcp:write` for each write tool (`services::tools`).
    if rest.split(['/', '?']).next() == Some("mcp") {
        return ScopeRequirement::Capability(Domain::Mcp, Action::Read);
    }

    let action = action_for(method, rest);
    // The workspace's feature map is what a ticket integration reads to know
    // whether SLA runs; its writes live under /admin/ and need `admin`.
    // Other `workspace/*` routes (export, import) stay full.
    if action == Action::Read && rest.split('?').next() == Some("workspace/features") {
        return ScopeRequirement::Capability(Domain::Tickets, Action::Read);
    }
    // A ticket's place (`tickets/{id}/place`, and its refresh) is a place:
    // the copied address can be someone's home, so a token scoped to
    // tickets alone doesn't read or write it.
    let mut parts = rest.split('?').next().unwrap_or("").split('/');
    if parts.next() == Some("tickets") && parts.nth(1) == Some("place") {
        return ScopeRequirement::Capability(Domain::Places, action);
    }
    let segment = rest.split(['/', '?']).next().unwrap_or("");

    // Identity / self routes: reading your own context needs only
    // authentication (any token), while editing your own profile is a
    // users-domain write so a read-only token can't do it.
    if segment == "me" {
        return match action {
            Action::Read => ScopeRequirement::Any,
            Action::Write => ScopeRequirement::Capability(Domain::Users, Action::Write),
        };
    }

    // (read_domain, write_domain). They differ only for "broadly-read,
    // admin-managed" metadata: everything that files a ticket reads
    // categories / workflow states, but only admins manage them, so the
    // write requires the `admin` scope. Splitting read from write keeps
    // the scope honest on its own rather than leaning on the role gate
    // to compensate (defence in depth = two real layers).
    let (read_domain, write_domain) = match segment {
        // Admin / config surface (also role-gated; the scope keeps a
        // data-scoped token like tickets:write from reaching it).
        "admin" | "rules" | "rule-applications" | "plugins" | "sla" | "integrations"
        | "msgraph" | "channels" | "webhooks" | "feature-flags" | "email" | "backup"
        | "scheduler" | "branding" | "import" => (Domain::Admin, Domain::Admin),

        // Read by ticket automations, managed only by admins.
        "categories" | "workflow-states" => (Domain::Tickets, Domain::Admin),

        // Ticket workspace (saved-views are per-user, so their writes
        // stay in Tickets; canned-response management lives under
        // /admin/ and is matched as Admin above).
        "tickets" | "comments" | "tags" | "saved-views" | "canned-responses" => {
            (Domain::Tickets, Domain::Tickets)
        }

        // Asset inventory (assets/{id}/audit is the ASSET audit trail,
        // handled here, not the security log).
        "assets" | "devices" => (Domain::Assets, Domain::Assets),

        "documentation" | "docs" | "knowledge-gaps" => (Domain::Docs, Domain::Docs),

        "projects" | "cycles" => (Domain::Projects, Domain::Projects),

        "users" | "groups" => (Domain::Users, Domain::Users),

        "notifications" => (Domain::Notifications, Domain::Notifications),

        // Places: sites and their locations, clients, and address search
        // (`/location/search`, a read though it is a POST).
        "places" | "location" | "clients" => (Domain::Places, Domain::Places),

        "dashboard" | "analytics" | "search" => (Domain::Analytics, Domain::Analytics),

        "audit" => (Domain::Audit, Domain::Audit),

        // sync (whole-workspace data plane), files, image-proxy, events,
        // anything else under `upload`, and anything unrecognised: require
        // full (fail-closed).
        _ => return ScopeRequirement::Full,
    };

    let domain = match action {
        Action::Read => read_domain,
        Action::Write => write_domain,
    };
    ScopeRequirement::Capability(domain, action)
}

/// Read for GET/HEAD, write for mutations, with an override for the
/// handful of endpoints that mutate nothing despite using POST (batch
/// fetch, search query, sync snapshot) so a read-only token can use
/// them. `rest` is the path with the `/api/` prefix already stripped.
fn action_for(method: &Method, rest: &str) -> Action {
    if matches!(*method, Method::GET | Method::HEAD) {
        return Action::Read;
    }
    if *method == Method::POST {
        let first = rest.split('/').next().unwrap_or("");
        let last = rest
            .split(['/', '?'])
            .rfind(|s| !s.is_empty())
            .unwrap_or("");
        if last == "batch" || last == "search" || first == "search" || first == "sync" {
            return Action::Read;
        }
    }
    Action::Write
}

/// Enforce API-token scopes on the protected `/api` scope. Runs after
/// `dual_auth_middleware` (so `Claims` are in extensions). Cookie
/// sessions and un-narrowed tokens carry `full` and short-circuit; a
/// narrowed token must satisfy the route's `required_scope`. Denials are
/// a 403. The handler's existing role gate still runs, so a request must
/// pass both layers. (The control-plane provisioning surface is a
/// separate scope with its own EdDSA-JWT auth, not an api_token, so it
/// never reaches this middleware.)
/// Whether a credential's scope permits this request.
///
/// Enforcement is called from `api_token::finalize`, the one point every
/// authenticated request passes, rather than from a middleware a new scope
/// has to remember to stack. It used to be a wrap, stacked on `/api` and
/// `/api/files` and nowhere else; `/api/collaboration` is registered as its
/// own top-level scope with only the auth wrap, so a deliberately narrowed
/// token reached `POST /api/collaboration/token` and traded itself for an
/// unrestricted `collab` JWT. Nothing had to be wrong for that to happen,
/// only forgotten, which is the argument for the funnel over the wrap.
pub fn claims_may_call(claims: &Claims, method: &Method, path: &str) -> bool {
    // A file token reads file bytes and does nothing else.
    if claims.scope == crate::utils::jwt::FILES_SCOPE {
        return is_file_read(method, path);
    }
    // Cookie sessions and un-narrowed tokens carry `full`, which `grants`
    // honours for every domain but MCP.
    let scopes = ScopeSet::parse(&claims.scope);
    match required_scope(method, path) {
        ScopeRequirement::Any => true,
        ScopeRequirement::Full => scopes.is_full(),
        ScopeRequirement::Capability(domain, action) => scopes.grants(domain, action),
    }
}

/// The message for a request [`claims_may_call`] refused. The MCP endpoint
/// names the scope it takes, since a `full` token is refused there too.
pub fn refusal_message(method: &Method, path: &str) -> &'static str {
    match required_scope(method, path) {
        ScopeRequirement::Capability(Domain::Mcp, _) => {
            "The MCP endpoint needs a token with the mcp:read or mcp:write scope"
        }
        _ => "API token scope does not permit this request",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ScopeRequirement::Capability;

    fn req(method: Method, path: &str) -> ScopeRequirement {
        required_scope(&method, path)
    }

    fn claims_scoped(scope: &str) -> Claims {
        Claims {
            sub: uuid::Uuid::new_v4().to_string(),
            name: "Token".to_string(),
            email: String::new(),
            platform_role: "user".to_string(),
            scope: scope.to_string(),
            sid: None,
            workspace_uuid: None,
            exp: 0,
            iat: 0,
            file_path: None,
        }
    }

    /// The bypass this enforcement point exists to close. `/api/collaboration`
    /// is its own top-level scope carrying only the auth wrap, so while
    /// enforcement was a separate middleware stacked on `/api` and
    /// `/api/files`, a token narrowed to something harmless reached
    /// `POST /api/collaboration/token` and traded itself for an unrestricted
    /// `collab` JWT, and from there a read/write socket on every document its
    /// owner could see.
    #[test]
    fn a_narrowed_token_cannot_mint_a_collab_credential() {
        let narrow = claims_scoped("notifications:read");
        assert!(
            !claims_may_call(&narrow, &Method::POST, "/api/collaboration/token"),
            "a narrowed token must not mint a collab credential"
        );
        assert!(
            !claims_may_call(&narrow, &Method::GET, "/api/collaboration/article/abc"),
            "nor read a document body through the same unmapped tree"
        );
    }

    /// A file token reads file bytes on the serve routes and nothing else: not
    /// a write there, not the mint beside them, not any other API.
    #[test]
    fn a_file_token_only_reads_files() {
        let files = claims_scoped(crate::utils::jwt::FILES_SCOPE);
        for path in [
            "/api/files/tickets/5/x.mp4",
            "/api/files/tickets/5/notes/x.png",
            "/api/files/temp/x.mov",
            "/api/files/assets/1/media/y.webp",
            "/api/files/collab/doc/019eb4e2-dbaa-75e5-9eb2-aa3dc7d8a7cb/x.png",
        ] {
            assert!(claims_may_call(&files, &Method::GET, path), "GET {path}");
            assert!(claims_may_call(&files, &Method::HEAD, path), "HEAD {path}");
            assert!(!claims_may_call(&files, &Method::POST, path), "POST {path}");
            assert!(
                !claims_may_call(&files, &Method::DELETE, path),
                "DELETE {path}"
            );
        }
        for path in [
            "/api/files/token",
            "/api/collaboration/token",
            "/api/events/token",
            "/api/tickets/5",
            "/api/me",
            "/api/sync/bootstrap",
        ] {
            assert!(!claims_may_call(&files, &Method::GET, path), "GET {path}");
            assert!(!claims_may_call(&files, &Method::POST, path), "POST {path}");
        }
    }

    #[test]
    fn full_credentials_are_unaffected() {
        let full = claims_scoped("full");
        // Cookie sessions and un-narrowed tokens carry `full`; every API
        // path, mapped or not, must stay open to them or this move would
        // have logged out the whole product. A token that adds an MCP scope
        // beside `full` keeps all of it.
        let full_mcp = claims_scoped("full mcp:write");
        for path in [
            "/api/collaboration/token",
            "/api/tickets/5",
            "/api/files/tickets/x.png",
            "/api/some/route/added/tomorrow",
        ] {
            assert!(
                claims_may_call(&full, &Method::GET, path),
                "full credential refused at {path}"
            );
            assert!(claims_may_call(&full, &Method::POST, path));
            assert!(claims_may_call(&full_mcp, &Method::GET, path));
            assert!(claims_may_call(&full_mcp, &Method::POST, path));
        }
    }

    #[test]
    fn the_mcp_endpoint_needs_an_mcp_scope() {
        for scope in ["mcp:read", "mcp:write", "full mcp:read", "*:read mcp:write"] {
            let claims = claims_scoped(scope);
            assert!(
                claims_may_call(&claims, &Method::POST, "/api/mcp"),
                "{scope} should reach the MCP endpoint"
            );
        }
        // MCP is its own permission model: full API access is not MCP access.
        for scope in [
            "full",
            "*:read",
            "tickets:write",
            "docs:read",
            "analytics:read",
            "admin",
        ] {
            let claims = claims_scoped(scope);
            assert!(
                !claims_may_call(&claims, &Method::POST, "/api/mcp"),
                "{scope} must not reach the MCP endpoint"
            );
        }
        // The MCP scope opens nothing else.
        let mcp = claims_scoped("mcp:write");
        assert!(!claims_may_call(&mcp, &Method::GET, "/api/tickets/5"));
        assert!(!claims_may_call(&mcp, &Method::POST, "/api/tickets"));
        assert!(!claims_may_call(&mcp, &Method::GET, "/api/sync/bootstrap"));
        assert!(claims_may_call(&mcp, &Method::GET, "/api/me"));
    }

    #[test]
    fn a_narrowed_token_still_reaches_what_it_was_scoped_for() {
        let reader = claims_scoped("tickets:read");
        assert!(claims_may_call(&reader, &Method::GET, "/api/tickets/5"));
        assert!(!claims_may_call(&reader, &Method::POST, "/api/tickets"));
    }

    /// A ticket reader reads the feature map; changing it is an admin write,
    /// and the rest of `workspace/*` stays behind a full credential.
    #[test]
    fn the_feature_map_is_a_ticket_read_and_its_writes_are_admin() {
        let reader = claims_scoped("tickets:read");
        assert!(claims_may_call(
            &reader,
            &Method::GET,
            "/api/workspace/features"
        ));
        assert!(!claims_may_call(
            &reader,
            &Method::GET,
            "/api/workspace/export"
        ));
        assert!(!claims_may_call(
            &reader,
            &Method::PATCH,
            "/api/admin/workspace/features"
        ));
        let admin = claims_scoped("admin:write");
        assert!(claims_may_call(
            &admin,
            &Method::PATCH,
            "/api/admin/workspace/features"
        ));
    }

    #[test]
    fn ticket_routes_map_to_tickets_with_method_action() {
        assert_eq!(
            req(Method::GET, "/api/tickets/5"),
            Capability(Domain::Tickets, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/tickets"),
            Capability(Domain::Tickets, Action::Write)
        );
        assert_eq!(
            req(Method::DELETE, "/api/tickets/5"),
            Capability(Domain::Tickets, Action::Write)
        );
        // ticket metadata read by ticket automations
        assert_eq!(
            req(Method::GET, "/api/categories"),
            Capability(Domain::Tickets, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/workflow-states"),
            Capability(Domain::Tickets, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/comments/9"),
            Capability(Domain::Tickets, Action::Write)
        );
    }

    #[test]
    fn asset_records_are_assets_and_their_type_admin_is_admin() {
        let reader = claims_scoped("assets:read");
        assert!(claims_may_call(
            &reader,
            &Method::GET,
            "/api/assets/5/records"
        ));
        assert!(claims_may_call(
            &reader,
            &Method::GET,
            "/api/assets/record-types"
        ));
        assert!(!claims_may_call(
            &reader,
            &Method::POST,
            "/api/assets/5/records"
        ));
        assert!(!claims_may_call(
            &reader,
            &Method::POST,
            "/api/assets/record-types/catalogue/repair"
        ));
        assert_eq!(
            req(Method::POST, "/api/admin/asset-record-types"),
            Capability(Domain::Admin, Action::Write)
        );
    }

    #[test]
    fn domain_segment_mapping() {
        assert_eq!(
            req(Method::GET, "/api/assets/1"),
            Capability(Domain::Assets, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/devices"),
            Capability(Domain::Assets, Action::Read)
        );
        // asset audit trail is Assets, NOT the security audit log
        assert_eq!(
            req(Method::GET, "/api/assets/1/audit"),
            Capability(Domain::Assets, Action::Read)
        );
        assert_eq!(
            req(Method::PUT, "/api/documentation/3"),
            Capability(Domain::Docs, Action::Write)
        );
        assert_eq!(
            req(Method::GET, "/api/knowledge-gaps"),
            Capability(Domain::Docs, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/projects"),
            Capability(Domain::Projects, Action::Write)
        );
        assert_eq!(
            req(Method::GET, "/api/cycles/2"),
            Capability(Domain::Projects, Action::Read)
        );
        assert_eq!(
            req(Method::PATCH, "/api/users/abc"),
            Capability(Domain::Users, Action::Write)
        );
        assert_eq!(
            req(Method::GET, "/api/groups"),
            Capability(Domain::Users, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/notifications"),
            Capability(Domain::Notifications, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/dashboard/kpi"),
            Capability(Domain::Analytics, Action::Read)
        );
    }

    #[test]
    fn me_is_any_for_reads_and_users_write_for_self_edit() {
        // Identity reads need only authentication, so even a narrowly
        // scoped token can ask who it is.
        assert_eq!(req(Method::GET, "/api/me"), ScopeRequirement::Any);
        assert_eq!(
            req(Method::GET, "/api/me/workspaces"),
            ScopeRequirement::Any
        );
        // Editing your own profile is a users-domain write.
        assert_eq!(
            req(Method::PATCH, "/api/me"),
            Capability(Domain::Users, Action::Write)
        );
    }

    #[test]
    fn admin_managed_metadata_reads_as_tickets_writes_as_admin() {
        // Read by everything that files a ticket...
        assert_eq!(
            req(Method::GET, "/api/categories"),
            Capability(Domain::Tickets, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/workflow-states"),
            Capability(Domain::Tickets, Action::Read)
        );
        // ...but managed only by admins, so a tickets:write token can't
        // touch them; the write needs the admin scope.
        assert_eq!(
            req(Method::POST, "/api/categories"),
            Capability(Domain::Admin, Action::Write)
        );
        assert_eq!(
            req(Method::PUT, "/api/workflow-states/3"),
            Capability(Domain::Admin, Action::Write)
        );
    }

    #[test]
    fn admin_surface_maps_to_admin() {
        for p in [
            "/api/admin/email/config",
            "/api/admin/backup/export",
            "/api/admin/channels",
            "/api/admin/regional",
            "/api/admin/setup",
            "/api/webhooks",
            "/api/sla/workspace-summary",
            "/api/plugins",
            "/api/rules",
            "/api/integrations/graph",
            "/api/feature-flags/x",
        ] {
            assert_eq!(
                required_scope(&Method::GET, p),
                Capability(Domain::Admin, Action::Read),
                "{p} should be Admin read"
            );
        }
        assert_eq!(
            req(Method::POST, "/api/admin/channels"),
            Capability(Domain::Admin, Action::Write)
        );
        assert_eq!(
            req(Method::PATCH, "/api/admin/regional"),
            Capability(Domain::Admin, Action::Write)
        );
        assert_eq!(
            req(Method::PUT, "/api/admin/exchange-rates/manual/USD/AUD"),
            Capability(Domain::Admin, Action::Write)
        );
    }

    #[test]
    fn audit_log_is_its_own_domain_even_under_admin() {
        // The security audit log: an audit:read SIEM token must reach it
        // without the broad admin scope.
        assert_eq!(
            req(Method::GET, "/api/admin/audit-log"),
            Capability(Domain::Audit, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/admin/audit/export"),
            Capability(Domain::Audit, Action::Read)
        );
    }

    #[test]
    fn search_query_is_analytics_read_but_rebuild_is_admin_write() {
        assert_eq!(
            req(Method::GET, "/api/search?q=x"),
            Capability(Domain::Analytics, Action::Read)
        );
        // POST search mutates nothing
        assert_eq!(
            req(Method::POST, "/api/search"),
            Capability(Domain::Analytics, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/search/rebuild"),
            Capability(Domain::Admin, Action::Write)
        );
    }

    #[test]
    fn address_search_is_a_places_read() {
        assert_eq!(
            req(Method::POST, "/api/location/search"),
            Capability(Domain::Places, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/places/sites"),
            Capability(Domain::Places, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/places/sites"),
            Capability(Domain::Places, Action::Write)
        );
        for brief in [
            "/api/places/sites/3/brief",
            "/api/places/sites/3/timeline?sources=move",
            "/api/places/locations/9/brief",
            "/api/places/locations/9/timeline",
            "/api/places/pins?bbox=144,-38,146,-37&layers=sites,jobs",
            "/api/places/nearby?lat=-37.8&lon=144.9",
        ] {
            assert_eq!(
                req(Method::GET, brief),
                Capability(Domain::Places, Action::Read),
                "{brief}"
            );
        }
        assert_eq!(
            req(Method::PATCH, "/api/clients/5"),
            Capability(Domain::Places, Action::Write)
        );
    }

    #[test]
    fn map_credits_are_a_places_read_and_admin_places_is_admin() {
        assert_eq!(
            req(Method::GET, "/api/location/credits"),
            Capability(Domain::Places, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/admin/places"),
            Capability(Domain::Admin, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/admin/places/backfill/retry"),
            Capability(Domain::Admin, Action::Write)
        );
    }

    #[test]
    fn a_tickets_place_is_a_places_route_and_the_ticket_stays_a_tickets_one() {
        assert_eq!(
            req(Method::GET, "/api/tickets/7/place"),
            Capability(Domain::Places, Action::Read)
        );
        assert_eq!(
            req(Method::PUT, "/api/tickets/7/place"),
            Capability(Domain::Places, Action::Write)
        );
        assert_eq!(
            req(Method::DELETE, "/api/tickets/7/place?x=1"),
            Capability(Domain::Places, Action::Write)
        );
        assert_eq!(
            req(Method::POST, "/api/tickets/7/place/refresh"),
            Capability(Domain::Places, Action::Write)
        );
        assert_eq!(
            req(Method::GET, "/api/tickets/7/place/brief"),
            Capability(Domain::Places, Action::Read)
        );
        assert_eq!(
            req(Method::POST, "/api/tickets/7/place/keep"),
            Capability(Domain::Places, Action::Write)
        );
        assert_eq!(
            req(Method::PATCH, "/api/tickets/7/place"),
            Capability(Domain::Places, Action::Write)
        );
        assert_eq!(
            req(Method::GET, "/api/tickets/7/place/suggestion"),
            Capability(Domain::Places, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/tickets/7"),
            Capability(Domain::Tickets, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/tickets/paginated?siteId=3"),
            Capability(Domain::Tickets, Action::Read)
        );
        assert_eq!(
            req(Method::GET, "/api/tickets/7/places"),
            Capability(Domain::Tickets, Action::Read)
        );
    }

    #[test]
    fn read_via_post_overrides() {
        // batch fetch and search mutate nothing
        assert_eq!(
            req(Method::POST, "/api/users/batch"),
            Capability(Domain::Users, Action::Read)
        );
    }

    #[test]
    fn unmapped_and_cross_cutting_routes_require_full() {
        for p in [
            "/api/sync/bootstrap",
            "/api/sync/delta",
            "/api/files/tickets/5/x.png",
            "/api/image-proxy/sig/enc",
            "/api/events/stream",
            "/api/widgets-not-a-real-domain",
        ] {
            assert_eq!(
                required_scope(&Method::POST, p),
                ScopeRequirement::Full,
                "{p} should require full"
            );
        }
    }

    #[test]
    fn staging_an_attachment_is_a_ticket_write() {
        assert_eq!(
            req(Method::POST, "/api/upload"),
            Capability(Domain::Tickets, Action::Write)
        );
        let write = claims_scoped("tickets:write");
        assert!(claims_may_call(&write, &Method::POST, "/api/upload"));
        assert!(!claims_may_call(
            &claims_scoped("tickets:read"),
            &Method::POST,
            "/api/upload"
        ));
        // Only that route: other uploads and other methods stay full.
        for (m, p) in [
            (Method::GET, "/api/upload"),
            (Method::POST, "/api/upload/x"),
            (Method::POST, "/api/files/token"),
            (Method::POST, "/api/sync/push"),
            (Method::POST, "/api/events/stream"),
        ] {
            assert_eq!(req(m.clone(), p), ScopeRequirement::Full, "{m} {p}");
            assert!(!claims_may_call(&write, &m, p), "{m} {p}");
        }
    }

    #[test]
    fn non_api_path_requires_full() {
        assert_eq!(req(Method::GET, "/health"), ScopeRequirement::Full);
    }
}

#[cfg(test)]
mod enforcement_tests {
    //! Exercises the middleware's allow/deny decisions in isolation
    //! (no dual_auth, no role gate): we insert `Claims` directly, the way dual_auth would, and assert the status. The
    //! handler role gate is a separate, unchanged layer; a real request
    //! must pass both.
    use super::*;
    use crate::models::Claims;
    use actix_web::http::StatusCode;
    use actix_web::middleware::from_fn;
    use actix_web::{test as actix_test, web, App, HttpMessage, HttpResponse};

    fn claims(scope: &str) -> Claims {
        Claims {
            sub: "11111111-1111-1111-1111-111111111111".into(),
            name: "t".into(),
            email: "t@example.com".into(),
            platform_role: "user".into(),
            scope: scope.into(),
            sid: None,
            workspace_uuid: None,
            exp: 0,
            iat: 0,
            file_path: None,
        }
    }

    /// Mirrors what `api_token::finalize` does with the predicate, so these
    /// end-to-end cases keep testing enforcement after it moved out of a
    /// middleware of its own. Claims absent means the real funnel was never
    /// reached, which is an allow here for the same reason it was before.
    async fn scope_gate(
        req: actix_web::dev::ServiceRequest,
        next: actix_web::middleware::Next<impl actix_web::body::MessageBody>,
    ) -> Result<actix_web::dev::ServiceResponse<impl actix_web::body::MessageBody>, actix_web::Error>
    {
        let allowed = req
            .extensions()
            .get::<Claims>()
            .map(|c| claims_may_call(c, req.method(), req.path()))
            .unwrap_or(true);
        if allowed {
            next.call(req).await
        } else {
            Err(crate::errors::forbidden_error(
                "API token scope does not permit this request",
            ))
        }
    }

    /// Drive a request through an app wrapped only in the scope gate; the
    /// default handler returns 200, so the status is the gate's decision
    /// (200 allow / 403 deny).
    async fn status_for(scope: Option<&str>, method: Method, path: &str) -> StatusCode {
        let app = actix_test::init_service(
            App::new()
                .wrap(from_fn(scope_gate))
                .default_service(web::to(|| async { HttpResponse::Ok().finish() })),
        )
        .await;
        let req = actix_test::TestRequest::default()
            .method(method)
            .uri(path)
            .to_request();
        if let Some(s) = scope {
            req.extensions_mut().insert(claims(s));
        }
        // try_call_service (not call_service): a denied request returns
        // Err(ErrorForbidden), which actix renders as a 403 in
        // production but which call_service treats as a test panic.
        match actix_test::try_call_service(&app, req).await {
            Ok(resp) => resp.status(),
            Err(e) => e.error_response().status(),
        }
    }

    #[actix_web::test]
    async fn full_token_allowed_everywhere() {
        assert_eq!(
            status_for(Some("full"), Method::POST, "/api/admin/channels").await,
            StatusCode::OK
        );
        assert_eq!(
            status_for(Some("full"), Method::GET, "/api/admin/audit-log").await,
            StatusCode::OK
        );
    }

    #[actix_web::test]
    async fn session_with_no_claims_passes_through() {
        // Defensive: enforcement now lives inside the auth funnel, which only
        // runs with claims in hand. A request that somehow arrives without
        // them was never authenticated, so it is not ours to block.
        assert_eq!(
            status_for(None, Method::POST, "/api/tickets").await,
            StatusCode::OK
        );
    }

    #[actix_web::test]
    async fn tickets_read_token_matrix() {
        assert_eq!(
            status_for(Some("tickets:read"), Method::GET, "/api/tickets/5").await,
            StatusCode::OK
        );
        // write denied
        assert_eq!(
            status_for(Some("tickets:read"), Method::POST, "/api/tickets").await,
            StatusCode::FORBIDDEN
        );
        // other domain denied
        assert_eq!(
            status_for(Some("tickets:read"), Method::GET, "/api/assets/1").await,
            StatusCode::FORBIDDEN
        );
        // admin denied
        assert_eq!(
            status_for(Some("tickets:read"), Method::GET, "/api/admin/channels").await,
            StatusCode::FORBIDDEN
        );
    }

    #[actix_web::test]
    async fn tickets_write_implies_read() {
        assert_eq!(
            status_for(Some("tickets:write"), Method::POST, "/api/tickets").await,
            StatusCode::OK
        );
        assert_eq!(
            status_for(Some("tickets:write"), Method::GET, "/api/tickets/5").await,
            StatusCode::OK
        );
        // ...but cannot manage admin-owned metadata (write is admin scope)
        assert_eq!(
            status_for(Some("tickets:write"), Method::POST, "/api/categories").await,
            StatusCode::FORBIDDEN
        );
    }

    #[actix_web::test]
    async fn star_read_reads_everything_except_audit() {
        assert_eq!(
            status_for(Some("*:read"), Method::GET, "/api/assets/1").await,
            StatusCode::OK
        );
        assert_eq!(
            status_for(Some("*:read"), Method::GET, "/api/admin/channels").await,
            StatusCode::OK
        );
        // no writes
        assert_eq!(
            status_for(Some("*:read"), Method::POST, "/api/tickets").await,
            StatusCode::FORBIDDEN
        );
        // and not the security audit log
        assert_eq!(
            status_for(Some("*:read"), Method::GET, "/api/admin/audit-log").await,
            StatusCode::FORBIDDEN
        );
    }

    #[actix_web::test]
    async fn audit_read_token_reaches_only_the_audit_log() {
        assert_eq!(
            status_for(Some("audit:read"), Method::GET, "/api/admin/audit-log").await,
            StatusCode::OK
        );
        assert_eq!(
            status_for(Some("audit:read"), Method::GET, "/api/tickets/5").await,
            StatusCode::FORBIDDEN
        );
    }

    #[actix_web::test]
    async fn identity_route_allowed_for_any_narrowed_token() {
        assert_eq!(
            status_for(Some("tickets:read"), Method::GET, "/api/me").await,
            StatusCode::OK
        );
    }

    #[actix_web::test]
    async fn full_requirement_denies_narrowed_token() {
        // sync data-plane (and anything unmapped) requires full
        assert_eq!(
            status_for(Some("tickets:write"), Method::POST, "/api/sync/bootstrap").await,
            StatusCode::FORBIDDEN
        );
    }

    #[actix_web::test]
    async fn file_serving_requires_full_scope() {
        // Tenant file downloads map to Full: even a token that can read the
        // ticket the file belongs to cannot fetch the file itself with a
        // narrowed scope. Guards the /api/files scope wiring (the routes used
        // to sit outside any scope-enforced tree).
        assert_eq!(
            status_for(
                Some("tickets:read"),
                Method::GET,
                "/api/files/tickets/5/x.png"
            )
            .await,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            status_for(
                Some("*:read"),
                Method::GET,
                "/api/files/assets/1/media/y.webp"
            )
            .await,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            status_for(
                Some("*:read"),
                Method::GET,
                "/api/files/collab/doc/019eb4e2-dbaa-75e5-9eb2-aa3dc7d8a7cb/x.png"
            )
            .await,
            StatusCode::FORBIDDEN
        );
        // A full credential (cookie session / un-narrowed token) still reaches
        // the file handler.
        assert_eq!(
            status_for(Some("full"), Method::GET, "/api/files/tickets/5/x.png").await,
            StatusCode::OK
        );
    }
}
