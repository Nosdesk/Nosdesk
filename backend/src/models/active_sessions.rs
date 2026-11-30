use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ===== SESSION MANAGEMENT MODELS =====

/// Active user sessions for session management and revocation
#[derive(Debug, Serialize, Deserialize, Identifiable, Queryable)]
#[diesel(table_name = crate::schema::active_sessions)]
pub struct ActiveSession {
    pub id: i32,
    pub user_uuid: Uuid,
    pub device_name: Option<String>,
    pub ip_address: Option<ipnetwork::IpNetwork>,
    pub user_agent: Option<String>,
    pub location: Option<String>,
    pub created_at: chrono::NaiveDateTime,
    pub last_active: chrono::NaiveDateTime,
    pub expires_at: chrono::NaiveDateTime,
    pub session_id: Uuid,
    /// OIDC id_token from login, kept for RP-initiated logout (id_token_hint).
    /// NULL for local/password logins.
    pub oidc_id_token: Option<String>,
    /// When the session last proved who is using it (see
    /// `services::step_up`). Queryable is positional, so the fields follow
    /// the schema's column order.
    pub confirmed_at: Option<chrono::NaiveDateTime>,
    /// A portal session opened from a ticket's link reaches only that ticket
    /// (`handlers::portal::PortalScope`). NULL for every other session.
    pub scope_ticket_id: Option<i32>,
    /// How the identity provider checked who signed in (its `amr`), on a
    /// session opened through the provider; empty when it didn't say. NULL
    /// for every other sign-in.
    pub provider_amr: Option<Vec<Option<String>>>,
    /// The workspace whose portal the session opened, which the portal
    /// middleware holds it to. Always set on a vouched session; NULL on the
    /// agent app's sessions.
    pub workspace_id: Option<i32>,
    /// How the sign-in was proven ([`ProvenBy`]).
    pub proven_by: String,
}

/// How a session's sign-in was proven (design 3.6). Set once, when the
/// session is made; what the session may change follows from it
/// (`handlers::account::AccountSession`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProvenBy {
    /// The account's own sign-in: a password, a passkey, a deployment
    /// identity, the control plane, or mailbox proof of one of the account's
    /// own trusted addresses.
    Account,
    /// A workspace's vouch or a proof in it: its SSO, Teams, the widget, a
    /// ticket's or an approval's link, or a link to an address only the
    /// workspace recorded. Always bound to that workspace, and confined to
    /// its portal as that person.
    WorkspaceVouch,
}

impl ProvenBy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::WorkspaceVouch => "workspace_vouch",
        }
    }

    /// The stored value read back; anything unknown is a vouch, the
    /// narrower of the two.
    pub fn from_db(value: &str) -> Self {
        match value {
            "account" => Self::Account,
            _ => Self::WorkspaceVouch,
        }
    }
}

/// New active session for creation
#[derive(Debug, Serialize, Deserialize, Insertable)]
#[diesel(table_name = crate::schema::active_sessions)]
pub struct NewActiveSession {
    pub user_uuid: Uuid,
    pub device_name: Option<String>,
    pub ip_address: Option<ipnetwork::IpNetwork>,
    pub user_agent: Option<String>,
    pub location: Option<String>,
    pub expires_at: chrono::NaiveDateTime,
    /// See `ActiveSession::oidc_id_token`. Set by the OIDC login paths only.
    pub oidc_id_token: Option<String>,
    /// See `ActiveSession::confirmed_at`.
    pub confirmed_at: Option<chrono::NaiveDateTime>,
    /// See `ActiveSession::provider_amr`.
    pub provider_amr: Option<Vec<Option<String>>>,
}
