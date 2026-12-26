//! Feedback state and answers: the one place a request's state changes.
//!
//! An operator sets a request's state, answer, link and release, all at once,
//! through [`set_state_and_answer`]. Two callers reach it: the control plane's
//! operator console on Cloud (`handlers::internal_feedback`) and the platform
//! admin's list on a self-hosted server (`handlers::bug_reports`). Nothing
//! else moves a state: a request stays `received` until someone sets `seen`.
//!
//! The person who sent the request hears about it once per answer: the answer
//! email is queued in the same transaction as the write when the answer text
//! changes, or when the request moves to `shipped`.

use diesel::result::Error as DieselError;

use crate::db::DbConnection;
use crate::models::{feedback_kind, feedback_state, BugReport, FeedbackAnswerChangeset};
use crate::repository::bug_reports as repo;

/// Longest answer, in characters (the column allows 16 KiB).
pub const MAX_ANSWER_LEN: usize = 4000;
/// Longest link, in bytes.
pub const MAX_LINK_LEN: usize = 2048;
/// Longest release name, in characters.
pub const MAX_RELEASE_LEN: usize = 64;

/// What an operator sets: the whole state of the answer, not a patch. An
/// absent answer, link or release clears it.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerRequest {
    pub state: String,
    #[serde(default)]
    pub answer: Option<String>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub release_version: Option<String>,
}

#[derive(Debug)]
pub enum FeedbackError {
    /// The workspace has no such request.
    NotFound,
    /// The change is not one a request can take.
    Invalid(&'static str),
    Db(DieselError),
}

impl From<DieselError> for FeedbackError {
    fn from(e: DieselError) -> Self {
        FeedbackError::Db(e)
    }
}

impl From<FeedbackError> for crate::errors::ApiError {
    fn from(e: FeedbackError) -> Self {
        match e {
            FeedbackError::NotFound => crate::errors::ApiError::NotFound("Request".into()),
            FeedbackError::Invalid(msg) => crate::errors::ApiError::BadRequest(msg.into()),
            FeedbackError::Db(e) => crate::errors::ApiError::Database(e),
        }
    }
}

/// The request after the write, and whether its sender was mailed.
#[derive(Debug)]
pub struct Answered {
    pub report: BugReport,
    pub mailed: bool,
}

/// A validated change, ready to write.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Validated {
    state: String,
    answer: Option<String>,
    link: Option<String>,
    release_version: Option<String>,
}

fn validate(req: AnswerRequest) -> Result<Validated, FeedbackError> {
    let state = req.state.trim().to_string();
    if !feedback_state::ALL.contains(&state.as_str()) {
        return Err(FeedbackError::Invalid("Unknown state"));
    }
    let answer = req
        .answer
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty());
    if let Some(a) = &answer {
        if a.chars().count() > MAX_ANSWER_LEN {
            return Err(FeedbackError::Invalid("Answer is too long"));
        }
        if !feedback_state::ANSWERING.contains(&state.as_str()) {
            return Err(FeedbackError::Invalid(
                "An answer needs the state answered, planned, shipped or declined",
            ));
        }
    }
    let link = req
        .link
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty());
    if let Some(l) = &link {
        let parsed = url::Url::parse(l).map_err(|_| FeedbackError::Invalid("Invalid link"))?;
        if parsed.scheme() != "https" && parsed.scheme() != "http" {
            return Err(FeedbackError::Invalid("A link must be http or https"));
        }
        if l.len() > MAX_LINK_LEN {
            return Err(FeedbackError::Invalid("Link is too long"));
        }
    }
    let release_version = req
        .release_version
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty());
    if let Some(r) = &release_version {
        if !feedback_state::WITH_RELEASE.contains(&state.as_str()) {
            return Err(FeedbackError::Invalid(
                "A release goes with the state planned or shipped",
            ));
        }
        let well_formed = r.chars().count() <= MAX_RELEASE_LEN
            && r.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
        if !well_formed {
            return Err(FeedbackError::Invalid("Invalid release"));
        }
    }
    Ok(Validated {
        state,
        answer,
        link,
        release_version,
    })
}

/// Whether the sender hears about this change: a new or changed answer, or
/// the move to `shipped`.
fn tells_the_sender(before: &BugReport, after: &Validated) -> bool {
    let new_answer = after.answer.is_some() && after.answer != before.answer;
    let shipped_now = after.state == feedback_state::SHIPPED && before.state != after.state;
    new_answer || shipped_now
}

/// Set request `request_id`'s state and answer. `conn` runs inside a
/// transaction pinned to `workspace_id` (`with_actor_context`); a request of
/// another workspace is [`FeedbackError::NotFound`]. `fallback_base` is the
/// instance's `FRONTEND_URL`, for the link in the answer email.
pub fn set_state_and_answer(
    conn: &mut DbConnection,
    workspace_id: i32,
    request_id: i64,
    req: AnswerRequest,
    fallback_base: &str,
) -> Result<Answered, FeedbackError> {
    let change = validate(req)?;
    let before =
        repo::lock_in_workspace(conn, workspace_id, request_id)?.ok_or(FeedbackError::NotFound)?;
    let now = chrono::Utc::now();
    let changeset = FeedbackAnswerChangeset {
        state_changed_at: if change.state == before.state {
            before.state_changed_at
        } else {
            Some(now)
        },
        answered_at: match &change.answer {
            None => None,
            Some(a) if Some(a) == before.answer.as_ref() => before.answered_at,
            Some(_) => Some(now),
        },
        state: change.state.clone(),
        answer: change.answer.clone(),
        link: change.link.clone(),
        release_version: change.release_version.clone(),
    };
    let tell = tells_the_sender(&before, &change);
    let report = repo::set_answer(conn, request_id, &changeset)?;
    let mailed = if tell {
        enqueue_answer_mail(conn, &report, fallback_base)?
    } else {
        false
    };
    Ok(Answered { report, mailed })
}

/// Queue the answer email to the request's sender, at their mail address in
/// the request's workspace, in their language. `false` when there is no one
/// to write to: an erased sender, or no address.
fn enqueue_answer_mail(
    conn: &mut DbConnection,
    report: &BugReport,
    fallback_base: &str,
) -> Result<bool, DieselError> {
    let Some(person) = report.user_uuid else {
        return Ok(false);
    };
    // Someone who has left the workspace, lost their staff seat or closed
    // their account keeps the answer on the request, unmailed.
    if !crate::repository::bug_reports::sender_is_current_staff(conn, report.workspace_id, person)?
    {
        return Ok(false);
    }
    let Some(recipient) =
        crate::repository::addresses::mail_address(conn, report.workspace_id, person)?
    else {
        return Ok(false);
    };
    let link_base = crate::services::notifications::channels::email::recipient_link_base(
        conn,
        report.workspace_id,
        person,
        fallback_base,
    )
    .map_or_else(|| fallback_base.to_string(), |(base, _)| base);
    let settings = crate::repository::site_settings::get_site_settings(conn)?;
    let note = crate::utils::email_branding::security_note(
        conn,
        &settings,
        &link_base,
        crate::utils::email_branding::SentFrom::Instance,
    );
    let locale = crate::utils::locale::effective_locale(
        crate::repository::user_locale::user_locale_preference(conn, person).as_deref(),
        &settings.default_locale,
    );
    let row = crate::services::transactional_email::prepare_feedback_answer(
        &recipient,
        report,
        &locale,
        &format!(
            "{}{}/requests/{}",
            link_base.trim_end_matches('/'),
            HELP_PAGE_PATH,
            report.id
        ),
        crate::middleware::DeploymentMode::current() == crate::middleware::DeploymentMode::Hosted,
        note.as_deref(),
    );
    crate::repository::outbound_emails::enqueue_idempotent(conn, row)?;
    Ok(true)
}

/// The app's Help page, under the agent app's base. The guest help centre
/// keeps `/help`.
pub const HELP_PAGE_PATH: &str = "/help-and-feedback";

/// Whether `kind` is one a person may send.
pub fn is_kind(kind: &str) -> bool {
    feedback_kind::ALL.contains(&kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(state: &str) -> AnswerRequest {
        AnswerRequest {
            state: state.into(),
            answer: None,
            link: None,
            release_version: None,
        }
    }

    #[test]
    fn unknown_state_is_refused() {
        assert!(matches!(
            validate(req("closed")),
            Err(FeedbackError::Invalid(_))
        ));
    }

    #[test]
    fn an_answer_needs_an_answering_state() {
        let mut r = req("seen");
        r.answer = Some("Thanks".into());
        assert!(validate(r).is_err());
        let mut r = req("answered");
        r.answer = Some("  Thanks  ".into());
        assert_eq!(validate(r).unwrap().answer.as_deref(), Some("Thanks"));
    }

    #[test]
    fn a_blank_answer_clears_it() {
        let mut r = req("seen");
        r.answer = Some("   ".into());
        assert_eq!(validate(r).unwrap().answer, None);
    }

    #[test]
    fn a_release_goes_with_planned_or_shipped() {
        let mut r = req("answered");
        r.release_version = Some("1.2.1".into());
        assert!(validate(r).is_err());
        let mut r = req("shipped");
        r.release_version = Some("1.2.1".into());
        assert!(validate(r).is_ok());
        let mut r = req("shipped");
        r.release_version = Some("1.2 <b>".into());
        assert!(validate(r).is_err());
    }

    #[test]
    fn a_link_is_http_or_https() {
        let mut r = req("planned");
        r.link = Some("javascript:alert(1)".into());
        assert!(validate(r).is_err());
        let mut r = req("planned");
        r.link = Some("https://nosdesk.com/roadmap/csat".into());
        assert!(validate(r).is_ok());
    }
}
