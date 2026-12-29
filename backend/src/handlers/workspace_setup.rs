//! `GET /api/admin/setup`: everything the Setup page shows, in one read.
//!
//! Setup is the one place an admin confirms how the workspace is set up and,
//! later, sees what the product notices (`docs/plans/onboarding-1.2/05`
//! section 3, `account-and-settings-1.2/01-plan.md` section 6). The answer is
//! facts with their dates, never prose and never a score: the page writes the
//! words, so a later slice adds a field rather than reshaping a sentence.
//! Where the product has no evidence yet, the fact says so (`evidence`).

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::db::DbConnection;
use crate::errors::ApiError;
use crate::extractors::{AuthContext, TenantConn};
use crate::models::{
    workspace_email_sending_mode, workspace_email_verification_status, Feature, FeatureKind,
    FeatureState, RuleState, WorkspaceRole, CHANNEL_PROVIDER_EMAIL_FORWARD,
    CHANNEL_PROVIDER_EMAIL_IMAP, CHANNEL_PROVIDER_EMAIL_MANAGED,
};
use crate::repository::workspace_setup as facts;
use crate::services::notifications::preferences::PreferenceService;
use crate::services::notifications::types::NotificationTypeCode;
use crate::utils::rbac::require_workspace_role;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/admin/setup", web::get().to(get_setup)).route(
        "/admin/setup/workspace-done",
        web::post().to(mark_workspace_done),
    );
}

/// How Setup knows what a section says (05 section 1, "Say how we know").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// The product saw it happen: real mail arrived.
    Observed,
    /// Set up, with nothing seen yet.
    NotChecked,
}

/// One address customers can write to.
#[derive(Debug, Serialize)]
pub struct AddressRow {
    /// `None` for the workspace's own address before its first message
    /// creates the channel that receives it.
    pub channel_id: Option<i32>,
    /// `managed` (the workspace's own address), `forward`, `imap`, `other`.
    pub kind: &'static str,
    pub name: Option<String>,
    /// The address mail is sent to: the managed address, the mailbox an IMAP
    /// channel reads, or the address a forward points at.
    pub address: Option<String>,
    pub enabled: bool,
    pub last_received_at: Option<DateTime<Utc>>,
}

/// What happens to the next new request, read from the workspace's rules
/// as they are now. Nothing is stored for it: turn a rule off and the next
/// read says Triage again (`routing-defaults-1.2` section 4.3).
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NewMailGoesTo {
    /// No live rule assigns a new request: it waits unassigned in Triage
    /// for whoever picks it up.
    Triage {
        /// Routing rules in dry run: they record what they would do and
        /// assign nothing.
        trying_out: Vec<RuleRef>,
    },
    /// Live rules assign new requests as they arrive, in the order they
    /// run. Whatever they don't assign waits in Triage.
    Rules {
        rules: Vec<RoutingRuleRow>,
        trying_out: Vec<RuleRef>,
    },
}

/// A rule, by name.
#[derive(Debug, Serialize)]
pub struct RuleRef {
    pub id: i32,
    pub name: String,
}

/// A live rule that routes new requests.
#[derive(Debug, Serialize)]
pub struct RoutingRuleRow {
    pub id: i32,
    pub name: String,
    /// The rule couldn't assign some requests in the last 7 days.
    pub failed_recently: Option<RuleFailure>,
}

#[derive(Debug, Serialize)]
pub struct RuleFailure {
    /// Requests it failed on, each counted once.
    pub count: i64,
    /// Why the newest of them failed: `no_assignable_team_member` (the team
    /// has no one who can work tickets), `ineligible_assignee` (the person
    /// named can't be assigned tickets) or `other` (Rule activity says).
    pub reason: &'static str,
}

/// The reason code for a recorded failure, from how its text ends.
fn failure_reason_code(reason: Option<&str>) -> &'static str {
    match reason {
        Some(r) if r.ends_with(crate::repository::rules::NO_ASSIGNABLE_TEAM_MEMBER) => {
            "no_assignable_team_member"
        }
        Some(r) if r.ends_with(crate::repository::tickets::INELIGIBLE_ASSIGNEE) => {
            "ineligible_assignee"
        }
        _ => "other",
    }
}

fn new_mail_goes_to(
    conn: &mut DbConnection,
    workspace_id: i32,
) -> diesel::QueryResult<NewMailGoesTo> {
    let since = Utc::now() - facts::ROUTING_FAILURE_WINDOW;
    let (live, trying): (Vec<_>, Vec<_>) = facts::routing_rules(conn, workspace_id, since)?
        .into_iter()
        .partition(|r| r.state == RuleState::Live);
    let trying_out = trying
        .into_iter()
        .map(|r| RuleRef {
            id: r.id,
            name: r.name,
        })
        .collect();
    if live.is_empty() {
        return Ok(NewMailGoesTo::Triage { trying_out });
    }
    let rules = live
        .into_iter()
        .map(|r| RoutingRuleRow {
            failed_recently: (r.failed_tickets > 0).then(|| RuleFailure {
                count: r.failed_tickets,
                reason: failure_reason_code(r.last_failure_reason.as_deref()),
            }),
            id: r.id,
            name: r.name,
        })
        .collect();
    Ok(NewMailGoesTo::Rules { rules, trying_out })
}

#[derive(Debug, Serialize)]
pub struct EmailSection {
    pub addresses: Vec<AddressRow>,
    /// The address replies leave from, by the queue worker's own choice.
    /// `None` when outgoing mail would wait for an identity.
    pub sends_from: Option<String>,
    /// `fallback` (the server's default), `verified_domain`, `smtp_relay`.
    pub sending_mode: String,
    /// The sending domain passed its DNS check.
    pub domain_verified: bool,
    pub last_received_at: Option<DateTime<Utc>>,
    pub last_sent_at: Option<DateTime<Utc>>,
    pub new_mail_goes_to: NewMailGoesTo,
    /// A forwarding channel can be made here (the server has an inbound
    /// domain).
    pub can_forward: bool,
    pub evidence: Evidence,
}

#[derive(Debug, Serialize)]
pub struct NotificationsSection {
    /// The ways a new request reaches an owner or admin who has made no
    /// choice of their own: `in_app`, `email`, `push` (push once they have the app
    /// on a phone).
    pub new_request_delivery: Vec<&'static str>,
    /// Staff the defaults apply to.
    pub staff: usize,
    /// Nothing proves delivery yet (O3).
    pub evidence: Evidence,
}

#[derive(Debug, Serialize)]
pub struct MobileAppSection {
    /// The platform of each phone the viewing admin has the app on here.
    pub devices: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct StaffRow {
    pub uuid: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct TeamSection {
    pub staff_count: usize,
    /// The first few staff, oldest first: enough to name them.
    pub staff: Vec<StaffRow>,
    pub pending_invites: i64,
    pub oldest_invite_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct RegionalSection {
    pub language: String,
    pub time_zone: String,
    pub country: Option<String>,
    pub currency: Option<String>,
    /// `None` until an admin saves Regional settings.
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct FeaturesSection {
    /// Areas tucked away, in the Features page's order.
    pub tucked: Vec<&'static str>,
    pub sla_on: bool,
}

#[derive(Debug, Serialize)]
pub struct RequestFormSection {
    pub enabled: bool,
    /// Requests from the form wait for the sender to confirm their address.
    pub email_verification: bool,
}

#[derive(Debug, Serialize)]
pub struct PortalSignInSection {
    /// Requester sign-in providers that are on, by their button label.
    /// Emailed sign-in links work for everyone besides.
    pub providers: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ImportsSection {
    pub completed: i64,
    pub last_completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct SetupResponse {
    /// No tickets and nothing imported: the page offers bringing a helpdesk
    /// in, once, under its title.
    pub untouched: bool,
    /// When the first admin finished or left the workspace part of the setup
    /// flow; null offers it to the next admin who lands while `untouched`.
    pub workspace_setup_at: Option<DateTime<Utc>>,
    pub email: EmailSection,
    pub notifications: NotificationsSection,
    pub mobile_app: MobileAppSection,
    pub team: TeamSection,
    pub regional: RegionalSection,
    pub features: FeaturesSection,
    pub request_form: RequestFormSection,
    pub portal_sign_in: PortalSignInSection,
    pub imports: ImportsSection,
    pub checked_at: DateTime<Utc>,
}

/// Staff named on the Team row.
const NAMED_STAFF: usize = 3;

fn channel_kind(provider: &str) -> &'static str {
    match provider {
        CHANNEL_PROVIDER_EMAIL_MANAGED => "managed",
        CHANNEL_PROVIDER_EMAIL_FORWARD => "forward",
        CHANNEL_PROVIDER_EMAIL_IMAP => "imap",
        _ => "other",
    }
}

fn inbound_domain() -> Option<String> {
    std::env::var("NOSDESK_INBOUND_DOMAIN")
        .ok()
        .filter(|d| !d.is_empty())
}

/// The address mail reaches a channel at.
fn channel_address(f: &facts::ChannelFacts, managed: Option<&str>) -> Option<String> {
    let ch = &f.channel;
    match ch.provider.as_str() {
        CHANNEL_PROVIDER_EMAIL_MANAGED => managed.map(str::to_string),
        CHANNEL_PROVIDER_EMAIL_FORWARD => f
            .forward_token
            .as_deref()
            .zip(inbound_domain())
            .map(|(token, domain)| format!("{token}@{domain}")),
        CHANNEL_PROVIDER_EMAIL_IMAP => ch
            .config
            .get("username")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|u| u.contains('@'))
            .map(str::to_string),
        _ => None,
    }
}

fn email(conn: &mut DbConnection, workspace_id: i32) -> diesel::QueryResult<EmailSection> {
    // On Cloud the workspace has its own address from the start; the channel
    // that receives it is made by its first message.
    let managed = crate::utils::tenant_origin::tenant_domain().and_then(|domain| {
        crate::repository::workspaces::find_by_id(conn, workspace_id)
            .ok()
            .flatten()
            .map(|ws| crate::utils::tenant_origin::managed_email_address(&ws.slug, &domain))
    });
    let channels = facts::channels(conn, workspace_id)?;
    let mut addresses: Vec<AddressRow> = Vec::new();
    if let Some(address) = &managed {
        if !channels
            .iter()
            .any(|f| f.channel.provider == CHANNEL_PROVIDER_EMAIL_MANAGED)
        {
            addresses.push(AddressRow {
                channel_id: None,
                kind: "managed",
                name: None,
                address: Some(address.clone()),
                enabled: true,
                last_received_at: None,
            });
        }
    }
    for f in &channels {
        addresses.push(AddressRow {
            channel_id: Some(f.channel.id),
            kind: channel_kind(&f.channel.provider),
            name: Some(f.channel.name.clone()),
            address: channel_address(f, managed.as_deref()),
            enabled: f.channel.enabled,
            last_received_at: f.last_received_at,
        });
    }
    // The managed address first: it is the one the workspace came with.
    addresses.sort_by_key(|a| a.kind != "managed");

    let settings = crate::repository::workspace_email_settings::get(conn)?;
    let sending_mode = settings
        .as_ref()
        .map(|s| s.sending_mode.clone())
        .unwrap_or_else(|| workspace_email_sending_mode::FALLBACK.to_string());
    let domain_verified = settings.as_ref().is_some_and(|s| {
        s.sending_mode == workspace_email_sending_mode::VERIFIED_DOMAIN
            && s.verification_status == workspace_email_verification_status::VERIFIED
    });
    let sends_from = match crate::services::outbound_email::process_resolver() {
        Some(resolver) => resolver.workspace_from_address(conn, workspace_id)?,
        None => None,
    };

    let last_received_at = channels.iter().filter_map(|f| f.last_received_at).max();
    Ok(EmailSection {
        addresses,
        sends_from,
        sending_mode,
        domain_verified,
        last_received_at,
        last_sent_at: facts::last_outbound(conn, workspace_id)?,
        new_mail_goes_to: new_mail_goes_to(conn, workspace_id)?,
        can_forward: inbound_domain().is_some(),
        evidence: if last_received_at.is_some() {
            Evidence::Observed
        } else {
            Evidence::NotChecked
        },
    })
}

fn features(conn: &mut DbConnection, workspace_id: i32) -> diesel::QueryResult<FeaturesSection> {
    let map = crate::repository::workspace_features::resolve(conn, workspace_id)?;
    Ok(FeaturesSection {
        tucked: Feature::ALL
            .into_iter()
            .filter(|f| f.kind() == FeatureKind::Area && map.state(*f) == FeatureState::Tucked)
            .map(Feature::key)
            .collect(),
        sla_on: map.state(Feature::Sla) != FeatureState::Off,
    })
}

fn read(
    conn: &mut DbConnection,
    workspace_id: i32,
    viewer: Uuid,
) -> diesel::QueryResult<SetupResponse> {
    let email = email(conn, workspace_id)?;

    let team = facts::team(conn, workspace_id)?;
    let new_request_delivery = match facts::notification_defaults(
        conn,
        workspace_id,
        NotificationTypeCode::TicketAwaitingTriage.as_str(),
    )? {
        Some((defaults, interrupts, rows)) => PreferenceService::workspace_default_delivery(
            NotificationTypeCode::TicketAwaitingTriage.as_str(),
            interrupts,
            &defaults,
            rows,
        )
        .into_iter()
        .map(|c| c.as_str())
        .collect(),
        None => Vec::new(),
    };

    let settings = crate::repository::site_settings::get_site_settings(conn)?;
    let r = crate::services::regional::resolve(&settings);
    let imports = facts::imports(conn, workspace_id)?;
    let untouched = !imports.any && !facts::has_tickets(conn, workspace_id)?;

    Ok(SetupResponse {
        untouched,
        workspace_setup_at: settings.workspace_setup_at,
        email,
        notifications: NotificationsSection {
            new_request_delivery,
            staff: team.staff.len(),
            evidence: Evidence::NotChecked,
        },
        mobile_app: MobileAppSection {
            devices: facts::device_platforms(conn, workspace_id, viewer)?,
        },
        team: TeamSection {
            staff_count: team.staff.len(),
            staff: team
                .staff
                .into_iter()
                .take(NAMED_STAFF)
                .map(|s| StaffRow {
                    uuid: s.uuid,
                    name: s.name,
                })
                .collect(),
            pending_invites: team.pending_invites,
            oldest_invite_at: team.oldest_invite_at,
        },
        regional: RegionalSection {
            language: r.language,
            time_zone: r.time_zone,
            country: r.country.map(|(code, _)| code),
            currency: r.currency.map(|(code, _)| code),
            confirmed_at: r.confirmed_at,
        },
        features: features(conn, workspace_id)?,
        request_form: RequestFormSection {
            enabled: settings.guest_tickets_enabled,
            email_verification: settings.guest_ticket_email_verification,
        },
        portal_sign_in: PortalSignInSection {
            providers: facts::requester_sign_in(conn, workspace_id)?,
        },
        imports: ImportsSection {
            completed: imports.completed,
            last_completed_at: imports.last_completed_at,
        },
        checked_at: Utc::now(),
    })
}

pub async fn get_setup(
    mut tc: TenantConn,
    req: HttpRequest,
    auth: AuthContext,
) -> Result<HttpResponse, ApiError> {
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let workspace_id = tc
        .workspace_id()
        .ok_or_else(|| ApiError::BadRequest("No workspace".into()))?;
    let body = tc
        .run(|conn| read(conn, workspace_id, auth.user_uuid))
        .map_err(|e| {
            tracing::error!(error = ?e, "setup: read failed");
            ApiError::Internal("Failed to load setup".into())
        })?;
    Ok(HttpResponse::Ok().json(body))
}

#[derive(Debug, Serialize)]
pub struct WorkspaceDone {
    pub workspace_setup_at: DateTime<Utc>,
}

/// `POST /api/admin/setup/workspace-done`: a workspace admin finished or left
/// the workspace part of the setup flow. The first stamp stays; a repeat
/// answers with it. A person's act, so an API token can't make it.
pub async fn mark_workspace_done(
    mut tc: TenantConn,
    req: HttpRequest,
) -> actix_web::Result<HttpResponse> {
    crate::extractors::refuse_api_token(&req)?;
    require_workspace_role(&req, WorkspaceRole::Admin)?;
    let at = tc
        .run(crate::repository::site_settings::mark_workspace_set_up)
        .map_err(|e| {
            tracing::error!(error = ?e, "setup: marking the workspace set up failed");
            ApiError::Internal("Failed to record the workspace setup".into())
        })?;
    Ok(HttpResponse::Ok().json(WorkspaceDone {
        workspace_setup_at: at,
    }))
}
