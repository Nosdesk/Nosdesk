//! Actor context threaded through every repository write.
//!
//! Repository helpers no longer fetch "current user" from a request;
//! the handler builds an `ActorContext` once per request from the JWT
//! claims and passes it through. Background jobs and migrations build
//! an `ActorContext` with `kind = System` instead. Plugin-emitted
//! events build one with `kind = Plugin`.
//!
//! The same context drives the Postgres GUCs (`app.actor_uuid`,
//! `app.correlation_id`) used by the audit_log trigger, so trigger
//! rows and `sync_actions` rows agree on who did what.

use uuid::Uuid;

/// The single workspace that exists on every self-hosted install.
/// Used by bootstrap / pre-request paths that need to pin GUCs
/// before any request resolves a WorkspaceContext.
///
/// In hosted mode this constant is still meaningful (the platform's
/// "control plane" workspace), but per-tenant code paths MUST NOT
/// reach for it. They resolve workspace_id from the request's
/// WorkspaceContext or from a workspace_members lookup.
pub const BOOTSTRAP_WORKSPACE_ID: i32 = 1;

/// The `actor_ref` prefix every import writes under: a helpdesk import, a
/// spreadsheet or documentation import, mail a mailbox held before its channel
/// connected. The notification, rule and webhook outbox triggers skip a
/// `sync_actions` row whose `actor_ref` starts with it
/// (`2026-11-26-085040_helpdesk_import`), so imported history notifies nobody,
/// fires no rule and calls no webhook, while the sync pool, the activity feed,
/// search and plugins still see it. This is the one place an import is told
/// apart from live work at write time; SQL that reads it (the triggers,
/// `repository::import_source_ids`) matches `LIKE 'import:%'`.
pub const IMPORT_REF_PREFIX: &str = "import:";

/// The `actor_ref` of an import run: [`IMPORT_REF_PREFIX`] and the run, such
/// as its `import_jobs` id.
pub fn import_reference(run: impl std::fmt::Display) -> String {
    format!("{IMPORT_REF_PREFIX}{run}")
}

/// Whether `actor_ref` marks an import's write.
pub fn is_import_reference(actor_ref: Option<&str>) -> bool {
    actor_ref.is_some_and(|r| r.starts_with(IMPORT_REF_PREFIX))
}

/// The `actor_ref` prefix of a change an AI agent made over MCP with a person's
/// token: [`MCP_REF_PREFIX`] and the token's uuid. The actor is still the
/// person, whose access the agent uses; this is what says they didn't make the
/// change themselves. Only `handlers::mcp` writes it, from the token it
/// authenticated, and only [`ActorVia`] reads it.
const MCP_REF_PREFIX: &str = "mcp:";

/// How a person's change was made when they didn't make it in the app
/// themselves. `actor_ref` is free text with one spelling per writer; this is
/// the closed set a reader may show, so no screen parses a reference (or shows
/// a token's uuid) to find out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ActorVia {
    /// An AI agent, over MCP.
    Mcp,
}

impl ActorVia {
    /// As stored in `comments.via`, whose check constraint lists the same.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
        }
    }

    pub fn of_reference(actor_ref: Option<&str>) -> Option<Self> {
        actor_ref?.starts_with(MCP_REF_PREFIX).then_some(Self::Mcp)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActorKind {
    /// A human user acting through the app. The default so that a
    /// notification actor deserialized from a pre-`kind` payload reads as
    /// a person (the common case) rather than a system actor.
    #[default]
    User,
    System,
    Plugin,
    /// Nosdesk support acting under a customer's grant, brokered by the
    /// control plane (docs/plans/support-access.md §3). Never a person in
    /// the workspace: `uuid` stays `None`, and the grant id is the
    /// reference and the correlation id. Shown as "Nosdesk support".
    Operator,
}

impl ActorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::System => "system",
            Self::Plugin => "plugin",
            Self::Operator => "operator",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActorContext {
    pub kind: ActorKind,
    /// User UUID (when `kind = User`) or plugin owner UUID (when
    /// `kind = Plugin`). `None` for unattributed system actors.
    pub uuid: Option<Uuid>,
    /// Free-form reference for plugin / system actors: plugin slug,
    /// scheduler job id, etc. `None` for human users.
    pub reference: Option<String>,
    /// Correlation id stitches multi-request causal chains together.
    /// Set per request from the inbound `X-Correlation-Id` header or
    /// generated if absent.
    pub correlation_id: Option<Uuid>,
    /// Optional client-supplied transaction id; the sync engine uses
    /// it for idempotent retry dedup.
    pub client_tx_id: Option<String>,
    /// Workspace this action runs against. Set by the request
    /// pipeline from the resolved `WorkspaceContext` (see
    /// `middleware::workspace_context`); `None` for super-admin /
    /// platform-level paths that legitimately operate across
    /// workspaces. Drives the `app.workspace_id` Postgres GUC the
    /// Phase 3 RLS policies read.
    pub workspace_id: Option<i32>,
}

impl ActorContext {
    /// Construct an actor context for a JWT-authenticated user.
    /// Workspace defaults to `None`; the request pipeline calls
    /// `.with_workspace(...)` after constructing if a workspace
    /// context is resolved (almost always true for user actions).
    pub fn user(uuid: Uuid, correlation_id: Option<Uuid>) -> Self {
        Self {
            kind: ActorKind::User,
            uuid: Some(uuid),
            reference: None,
            correlation_id,
            client_tx_id: None,
            workspace_id: None,
        }
    }

    /// Construct an actor context for an unattributed system action
    /// (background job, migration, scheduler). Most system actions
    /// are workspace-scoped (per-workspace jobs); the caller pins
    /// the workspace with `.with_workspace(ws_id)`. The handful of
    /// genuinely cross-workspace jobs (registry sync, partition
    /// rotation) leave it as `None`.
    pub fn system(reference: impl Into<String>) -> Self {
        Self {
            kind: ActorKind::System,
            uuid: None,
            reference: Some(reference.into()),
            correlation_id: None,
            client_tx_id: None,
            workspace_id: None,
        }
    }

    /// Construct an actor context for a plugin-emitted event.
    pub fn plugin(plugin_uuid: Uuid, plugin_slug: impl Into<String>) -> Self {
        Self {
            kind: ActorKind::Plugin,
            uuid: Some(plugin_uuid),
            reference: Some(plugin_slug.into()),
            correlation_id: None,
            client_tx_id: None,
            workspace_id: None,
        }
    }

    /// Construct an actor context for Nosdesk support under a grant, pinned
    /// to the grant's workspace. No uuid: the operator holds no user row
    /// here, and a control-plane id must never sit in a column that means a
    /// product user. The grant id is the correlation id, so every row it
    /// touches joins back to the grant and to the access log.
    pub fn operator(grant: Uuid, workspace_id: i32) -> Self {
        Self {
            kind: ActorKind::Operator,
            uuid: None,
            reference: Some(format!("support:{grant}")),
            correlation_id: Some(grant),
            client_tx_id: None,
            workspace_id: Some(workspace_id),
        }
    }

    /// System actor pinned to the bootstrap workspace. Use for any
    /// code that runs outside an authenticated request but writes to
    /// audited tables: admin_setup, env-var seed, default content
    /// seeding, bootstrap-time plugin install, CLI tools.
    ///
    /// `reference` should name the call site (e.g. "admin_setup",
    /// "cli:import_tickets") so the audit row's actor_kind="system" +
    /// actor_ref="<name>" tells a reviewer who wrote the row.
    pub fn bootstrap(reference: impl Into<String>) -> Self {
        Self::system(reference).with_workspace(BOOTSTRAP_WORKSPACE_ID)
    }

    /// Authenticated-user actor pinned to a specific workspace. Use
    /// from credential-verified-but-pre-session flows: mfa_enable_login,
    /// password reset confirm, invitation accept, OAuth callback's
    /// existing-user update step. The workspace_id comes from a
    /// workspace_members lookup against the verified user (see
    /// `repository::workspaces::primary_workspace_for_user`).
    pub fn user_at_workspace(user_uuid: Uuid, workspace_id: i32) -> Self {
        Self::user(user_uuid, None).with_workspace(workspace_id)
    }

    /// A system actor for an import run with no person behind each write (a
    /// helpdesk import, mail a mailbox held before its channel connected):
    /// its writes are quiet ([`IMPORT_REF_PREFIX`]).
    pub fn import(run: impl std::fmt::Display) -> Self {
        Self::system(import_reference(run))
    }

    /// This actor writing an import run: the same person, workspace and audit
    /// attribution, with the reference that keeps the writes quiet
    /// ([`IMPORT_REF_PREFIX`]). For a spreadsheet or documentation import an
    /// admin commits.
    pub fn importing(mut self, run: impl std::fmt::Display) -> Self {
        self.reference = Some(import_reference(run));
        self
    }

    /// Mark this actor's writes as an AI agent's, made over MCP with
    /// `token_uuid`: same person, same access ([`ActorVia::Mcp`]).
    pub fn set_through_mcp(&mut self, token_uuid: Uuid) {
        self.reference = Some(format!("{MCP_REF_PREFIX}{token_uuid}"));
    }

    /// Builder that pins the workspace for this actor context.
    /// Called by the request pipeline after `ActorContext::user(...)`
    /// once the `WorkspaceContext` middleware has resolved one. The
    /// take-by-value + return-Self shape matches the rest of the
    /// codebase's builder pattern and avoids forcing every existing
    /// `ActorContext::user(...)` call site to pass a workspace they
    /// haven't computed yet.
    pub fn with_workspace(mut self, workspace_id: i32) -> Self {
        self.workspace_id = Some(workspace_id);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_is_a_system_actor_pinned_to_workspace_one() {
        let actor = ActorContext::bootstrap("admin_setup");
        assert_eq!(actor.kind, ActorKind::System);
        assert_eq!(actor.uuid, None);
        assert_eq!(actor.reference.as_deref(), Some("admin_setup"));
        assert_eq!(actor.workspace_id, Some(BOOTSTRAP_WORKSPACE_ID));
    }

    #[test]
    fn operator_carries_no_uuid_and_correlates_to_the_grant() {
        let grant = Uuid::now_v7();
        let actor = ActorContext::operator(grant, 9);
        assert_eq!(actor.kind, ActorKind::Operator);
        assert_eq!(actor.kind.as_str(), "operator");
        assert_eq!(actor.uuid, None);
        assert_eq!(actor.reference, Some(format!("support:{grant}")));
        assert_eq!(actor.correlation_id, Some(grant));
        assert_eq!(actor.workspace_id, Some(9));
        // Fits sync_actions.actor_kind varchar(16).
        assert!(actor.kind.as_str().len() <= 16);
    }

    #[test]
    fn an_import_is_marked_by_its_reference_alone() {
        let admin = Uuid::now_v7();
        let job = Uuid::now_v7();
        let actor = ActorContext::user_at_workspace(admin, 3).importing(job);
        assert_eq!(actor.kind, ActorKind::User);
        assert_eq!(actor.uuid, Some(admin));
        assert_eq!(actor.workspace_id, Some(3));
        assert_eq!(actor.reference, Some(format!("import:{job}")));
        assert!(is_import_reference(actor.reference.as_deref()));

        let run = ActorContext::import("mailbox:7");
        assert_eq!(run.kind, ActorKind::System);
        assert_eq!(run.reference.as_deref(), Some("import:mailbox:7"));
        assert!(!is_import_reference(Some("channels:inbound")));
        assert!(!is_import_reference(None));
    }

    #[test]
    fn a_change_over_mcp_says_so_and_stays_the_persons() {
        let person = Uuid::now_v7();
        let mut actor = ActorContext::user_at_workspace(person, 3);
        assert_eq!(ActorVia::of_reference(actor.reference.as_deref()), None);
        actor.set_through_mcp(Uuid::now_v7());
        assert_eq!(actor.kind, ActorKind::User);
        assert_eq!(actor.uuid, Some(person));
        assert_eq!(
            ActorVia::of_reference(actor.reference.as_deref()),
            Some(ActorVia::Mcp)
        );
        for other in ["import:7", "support:x", "reopened_by_reply", "mcp"] {
            assert_eq!(ActorVia::of_reference(Some(other)), None, "{other}");
        }
    }

    /// The triggers match the prefix in SQL; this keeps the two spellings
    /// one.
    #[test]
    fn the_outbox_triggers_skip_the_same_prefix() {
        let sql = include_str!("../../migrations/2026-11-26-085040_helpdesk_import/up.sql");
        let pattern = format!("NEW.actor_ref LIKE '{IMPORT_REF_PREFIX}%'");
        assert_eq!(
            sql.matches(&pattern).count(),
            3,
            "one skip per outbox trigger"
        );
    }

    #[test]
    fn user_at_workspace_carries_uuid_and_workspace() {
        let user_uuid = Uuid::now_v7();
        let actor = ActorContext::user_at_workspace(user_uuid, 7);
        assert_eq!(actor.kind, ActorKind::User);
        assert_eq!(actor.uuid, Some(user_uuid));
        assert_eq!(actor.reference, None);
        assert_eq!(actor.workspace_id, Some(7));
    }
}
