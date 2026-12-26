use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Feedback (the `bug_reports` table)
// ---------------------------------------------------------------------------
//
// What a person sends from the Help page: a problem report, a feature request
// or a request for help. One row per submission, workspace-scoped via RLS,
// with a state and an answer. Only a problem carries the page and recent steps
// it was sent from. See `repository/bug_reports.rs`,
// `handlers/bug_reports.rs` and `services/feedback.rs`.

/// What a request is. Kept in step with `bug_reports_kind_check`.
pub mod feedback_kind {
    pub const PROBLEM: &str = "problem";
    pub const FEATURE: &str = "feature";
    pub const HELP: &str = "help";
    pub const ALL: &[&str] = &[PROBLEM, FEATURE, HELP];
}

/// Where a request stands. Kept in step with `bug_reports_state_check`.
pub mod feedback_state {
    /// Sent, and nobody has read it yet.
    pub const RECEIVED: &str = "received";
    /// A person has read it.
    pub const SEEN: &str = "seen";
    pub const ANSWERED: &str = "answered";
    pub const PLANNED: &str = "planned";
    pub const SHIPPED: &str = "shipped";
    pub const DECLINED: &str = "declined";
    pub const ALL: &[&str] = &[RECEIVED, SEEN, ANSWERED, PLANNED, SHIPPED, DECLINED];
    /// The states an answer may come with (`bug_reports_answer_state`).
    pub const ANSWERING: &[&str] = &[ANSWERED, PLANNED, SHIPPED, DECLINED];
    /// The states that name a release (`bug_reports_release_state`).
    pub const WITH_RELEASE: &[&str] = &[PLANNED, SHIPPED];
}

#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Identifiable)]
#[diesel(table_name = crate::schema::bug_reports)]
pub struct BugReport {
    pub id: i64,
    pub workspace_id: i32,
    pub user_uuid: Option<Uuid>,
    pub session_id: Uuid,
    pub description: String,
    pub url: Option<String>,
    pub breadcrumbs: serde_json::Value,
    pub build_sha: String,
    pub user_agent: Option<String>,
    pub viewport: Option<serde_json::Value>,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
    pub received_at: chrono::DateTime<chrono::Utc>,
    pub kind: String,
    pub query: Option<String>,
    pub state: String,
    pub state_changed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub answer: Option<String>,
    pub answered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub link: Option<String>,
    pub release_version: Option<String>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = crate::schema::bug_reports)]
pub struct NewBugReport {
    pub session_id: Uuid,
    pub user_uuid: Option<Uuid>,
    pub kind: String,
    pub description: String,
    pub query: Option<String>,
    pub url: Option<String>,
    pub breadcrumbs: serde_json::Value,
    pub build_sha: String,
    pub user_agent: Option<String>,
    pub viewport: Option<serde_json::Value>,
    pub occurred_at: chrono::DateTime<chrono::Utc>,
}

/// A request as the person who sent it sees it in Your requests: what they
/// wrote, where it stands and the answer. Never the technical context.
#[derive(Debug, Clone, Serialize, Deserialize, Queryable, Selectable)]
#[diesel(table_name = crate::schema::bug_reports)]
pub struct OwnFeedback {
    pub id: i64,
    pub kind: String,
    #[serde(rename = "body")]
    pub description: String,
    pub query: Option<String>,
    pub state: String,
    pub state_changed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub answer: Option<String>,
    pub answered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub link: Option<String>,
    pub release_version: Option<String>,
    pub received_at: chrono::DateTime<chrono::Utc>,
}

impl From<&BugReport> for OwnFeedback {
    fn from(r: &BugReport) -> Self {
        OwnFeedback {
            id: r.id,
            kind: r.kind.clone(),
            description: r.description.clone(),
            query: r.query.clone(),
            state: r.state.clone(),
            state_changed_at: r.state_changed_at,
            answer: r.answer.clone(),
            answered_at: r.answered_at,
            link: r.link.clone(),
            release_version: r.release_version.clone(),
            received_at: r.received_at,
        }
    }
}

/// The state and answer an operator sets on a request, all at once.
#[derive(Debug, Clone, AsChangeset)]
#[diesel(table_name = crate::schema::bug_reports, treat_none_as_null = true)]
pub struct FeedbackAnswerChangeset {
    pub state: String,
    pub state_changed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub answer: Option<String>,
    pub answered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub link: Option<String>,
    pub release_version: Option<String>,
}
