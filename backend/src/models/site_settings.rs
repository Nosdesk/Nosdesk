use chrono::{DateTime, NaiveDateTime, Utc};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// Site Settings - Branding and Customization
// ============================================================================

#[derive(Debug, Serialize, Deserialize, Identifiable, Queryable)]
#[diesel(table_name = crate::schema::site_settings)]
pub struct SiteSettings {
    pub id: i32,
    pub app_name: String,
    pub logo_url: Option<String>,
    pub logo_light_url: Option<String>,
    pub favicon_url: Option<String>,
    pub primary_color: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub updated_by: Option<Uuid>,
    pub guest_tickets_enabled: bool,
    pub guest_public_docs_enabled: bool,
    pub guest_kb_search_enabled: bool,
    pub guest_help_page_enabled: bool,
    pub guest_ticket_default_priority: Option<String>,
    pub guest_ticket_rate_limit_per_hour: i32,
    pub guest_ticket_email_verification: bool,
    pub guest_ticket_attachments_enabled: bool,
    pub guest_ticket_intro_message: Option<String>,
    /// Whether to send a one-off "thanks, we got your message" reply
    /// when a channel message opens a fresh ticket. Defaults true.
    pub channel_auto_ack_enabled: bool,
    /// Admin-overridden template for the auto-ack body. `None` uses
    /// the built-in default (see
    /// [`crate::services::channels::auto_ack::DEFAULT_TEMPLATE`]).
    pub channel_auto_ack_template: Option<String>,
    /// Workspace-level feature flag defaults. JSONB shape
    /// `{ "<flag_name>": <boolean | string | object>, ... }`. Empty
    /// object = all flags at code-default. Per-user overrides on the
    /// `users` table merge on top at request time.
    pub feature_flags: serde_json::Value,
    /// System-wide default BCP-47 locale used when the user has no
    /// preference and (for guests) when the inbound mail's
    /// `Content-Language` was missing or unsupported. Defaults to
    /// `en-US`; operator can change via admin settings.
    pub default_locale: String,
    /// System-wide default IANA timezone used when the user has no
    /// preference. Defaults to `UTC`; operator typically sets this
    /// to the team's working zone (e.g. `Australia/Sydney`).
    pub default_timezone: String,
    pub workspace_id: i32,
    /// Workspace-wide default email signature. The outbound channel
    /// reply pipeline appends this when an agent has not set a
    /// personal signature in `user_preferences.signature`. `None` =
    /// no org default; reply goes out unsigned, matching the pre-
    /// migration behaviour.
    pub signature_default: Option<String>,
    /// Whether to render the anti-phishing security note in the
    /// transactional email footer. Defaults false: the note is
    /// brand-specific, so it stays opt-in until an admin enables it.
    pub email_security_note_enabled: bool,
    /// Admin-overridden security-note body. `None` uses the built-in
    /// localized default (FTL key `email-security-note-default`).
    /// Supports `{{app_name}}` and `{{domain}}` placeholders.
    pub email_security_note_template: Option<String>,
    /// Requesters also see (read only) requests from people at their verified
    /// email domain. Free-mail domains never share.
    pub portal_share_by_domain: bool,
    /// How a ticket waiting for approval shows to staff: `badge` (in the
    /// queues, marked) or `held` (kept out of the working queues).
    pub approval_waiting_display: String,
    /// Who may skip a pending approval: `nobody`, `admins` or `agents`.
    pub approval_skip_by: String,
    /// An unanswered approval approves itself after this many days; `None` = never.
    pub approval_auto_approve_days: Option<i32>,
    /// The email-ready copy of `logo_url`, an
    /// [`EmailLogo`](crate::utils::email_logo::EmailLogo). `None` until made.
    pub email_logo: Option<serde_json::Value>,
    /// The email-ready copy of `logo_light_url`.
    pub email_logo_light: Option<serde_json::Value>,
    /// With `portal_share_by_domain` on, also share requests raised by staff
    /// (`tickets.raised_by_staff`). Off: a request an agent or admin raised
    /// under their own name (offboarding, incident follow-ups) stays out of the
    /// shared view.
    pub portal_share_staff_requests: bool,
    /// What requester-role members see of the workspace's assets:
    /// [`RequesterAssetVisibility`] as its stored name.
    pub requester_asset_visibility: String,
    /// The ISO 4217 code money fields offer by default; `None` until an
    /// admin picks one. See [`crate::utils::money`].
    pub currency_code: Option<String>,
    /// Whether a requester hears "we've received your request" when one is
    /// filed for them (the portal, the request form, the API). The email
    /// channel's acknowledgement is `channel_auto_ack_enabled`. Defaults true.
    pub requester_ack_enabled: bool,
    /// Admin-written body for that acknowledgement, with the auto-ack's
    /// variables. `None` uses the built-in wording.
    pub requester_ack_template: Option<String>,
    /// The organisation's email domains an admin listed, lowercased, never a
    /// free-mail domain. With the requester sign-in provider's domains, they
    /// are the domains inbound mail treats as the organisation's (see
    /// [`crate::repository::site_settings::organisation_domains`]).
    pub organisation_domains: Vec<Option<String>>,
    /// What an erasure does with the tickets the person requested: `keep`
    /// (the default; their requester shows as an erased person) or `delete`.
    pub erasure_requested_tickets: String,
    /// The workspace's country, ISO 3166-1 alpha-2; `None` until an admin
    /// picks one. Read through [`crate::services::regional`], never directly.
    pub country_code: Option<String>,
    /// When an admin last saved the regional settings. `None` means never
    /// set: `default_locale` and `default_timezone` still hold what Nosdesk
    /// started with.
    pub regional_confirmed_at: Option<DateTime<Utc>>,
    pub regional_confirmed_by: Option<Uuid>,
    /// Which rates the workspace converts totals with: `off`, `ecb` or
    /// `manual`. `None` follows the deployment. Read through
    /// [`crate::services::exchange_rates::source_of`], never directly.
    pub exchange_rates: Option<String>,
    /// When the workspace part of the setup flow was done, by the first admin
    /// to finish or leave it. `None` offers it to the next admin who lands.
    /// Written only by [`crate::repository::site_settings::mark_workspace_set_up`].
    pub workspace_setup_at: Option<DateTime<Utc>>,
}

impl SiteSettings {
    /// [`Self::organisation_domains`] without nulls or blanks.
    pub fn listed_organisation_domains(&self) -> Vec<String> {
        self.organisation_domains
            .iter()
            .flatten()
            .map(|d| d.trim().to_lowercase())
            .filter(|d| !d.is_empty())
            .collect()
    }
}

/// What requester-role members (role `user`) may see of the workspace's
/// assets. Staff always see every asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequesterAssetVisibility {
    /// Every asset, as staff do.
    All,
    /// The assets their client owns (`assets.client_id`, location 1.2, P16),
    /// and no other: an asset of another client's, or the workspace's own,
    /// reaches them as `None` would have it. A requester in no client sees
    /// none.
    Client,
    /// No asset: not in their sync pool, not on any asset route, not embedded
    /// in a ticket, group or profile.
    None,
}

impl RequesterAssetVisibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Client => "client",
            Self::None => "none",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "all" => Some(Self::All),
            "client" => Some(Self::Client),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, AsChangeset)]
#[diesel(table_name = crate::schema::site_settings)]
pub struct UpdateSiteSettings {
    pub app_name: Option<String>,
    pub logo_url: Option<Option<String>>,
    pub logo_light_url: Option<Option<String>>,
    pub favicon_url: Option<Option<String>>,
    pub primary_color: Option<Option<String>>,
    pub updated_by: Option<Uuid>,
    pub guest_tickets_enabled: Option<bool>,
    pub guest_public_docs_enabled: Option<bool>,
    pub guest_kb_search_enabled: Option<bool>,
    pub guest_help_page_enabled: Option<bool>,
    pub guest_ticket_default_priority: Option<Option<String>>,
    pub guest_ticket_rate_limit_per_hour: Option<i32>,
    pub guest_ticket_email_verification: Option<bool>,
    pub guest_ticket_attachments_enabled: Option<bool>,
    pub guest_ticket_intro_message: Option<Option<String>>,
    pub channel_auto_ack_enabled: Option<bool>,
    pub channel_auto_ack_template: Option<Option<String>>,
    pub default_locale: Option<String>,
    pub default_timezone: Option<String>,
    /// `Option<Option<String>>`: outer `None` = leave as-is,
    /// `Some(None)` = clear back to NULL (no org default),
    /// `Some(Some(_))` = set the org-wide template.
    pub signature_default: Option<Option<String>>,
    pub email_security_note_enabled: Option<bool>,
    /// Same `Option<Option<String>>` clear semantics as the auto-ack
    /// template: `Some(None)` reverts to the built-in default.
    pub email_security_note_template: Option<Option<String>>,
    pub portal_share_by_domain: Option<bool>,
    pub portal_share_staff_requests: Option<bool>,
    pub approval_waiting_display: Option<String>,
    pub approval_skip_by: Option<String>,
    pub approval_auto_approve_days: Option<Option<i32>>,
    pub requester_asset_visibility: Option<String>,
    /// `Some(None)` clears the workspace currency.
    pub currency_code: Option<Option<String>>,
    pub requester_ack_enabled: Option<bool>,
    /// `Some(None)` reverts to the built-in wording.
    pub requester_ack_template: Option<Option<String>>,
    /// Cleaned by [`crate::utils::email_domains::clean_domains`] first.
    pub organisation_domains: Option<Vec<Option<String>>>,
    pub erasure_requested_tickets: Option<String>,
    /// `Some(None)` clears the country.
    pub country_code: Option<Option<String>>,
    pub regional_confirmed_at: Option<DateTime<Utc>>,
    pub regional_confirmed_by: Option<Uuid>,
    pub exchange_rates: Option<Option<String>>,
}

// API response for site settings (without internal fields)
#[derive(Debug, Serialize, Deserialize)]
pub struct SiteSettingsResponse {
    pub app_name: String,
    pub logo_url: Option<String>,
    pub logo_light_url: Option<String>,
    pub favicon_url: Option<String>,
    pub primary_color: Option<String>,
    pub updated_at: NaiveDateTime,
    pub guest_tickets_enabled: bool,
    pub guest_public_docs_enabled: bool,
    pub guest_kb_search_enabled: bool,
    pub guest_help_page_enabled: bool,
    pub guest_ticket_default_priority: Option<String>,
    pub guest_ticket_rate_limit_per_hour: i32,
    pub guest_ticket_email_verification: bool,
    pub guest_ticket_attachments_enabled: bool,
    pub guest_ticket_intro_message: Option<String>,
    /// Workspace-wide default email signature. Admin-visible only;
    /// excluded from `PublicSiteSettings` since it isn't relevant
    /// to anonymous guest views.
    pub signature_default: Option<String>,
    /// Whether to send the "we got your message" auto-acknowledgement
    /// when a channel message opens a new ticket. See
    /// `services::channels::auto_ack`.
    pub channel_auto_ack_enabled: bool,
    /// Admin-overridden template for the auto-ack body. `None` =
    /// use the built-in FTL default for the resolved locale.
    pub channel_auto_ack_template: Option<String>,
    /// Whether the anti-phishing security note renders in the email
    /// footer. See `utils::email_branding::resolve_security_note`.
    pub email_security_note_enabled: bool,
    /// Admin-overridden security-note body. `None` = use the built-in
    /// localized default.
    pub email_security_note_template: Option<String>,
    /// See [`SiteSettings::portal_share_by_domain`].
    pub portal_share_by_domain: bool,
    /// See [`SiteSettings::portal_share_staff_requests`].
    pub portal_share_staff_requests: bool,
    /// See [`SiteSettings::requester_ack_enabled`].
    pub requester_ack_enabled: bool,
    /// See [`SiteSettings::requester_ack_template`].
    pub requester_ack_template: Option<String>,
    /// See [`SiteSettings::organisation_domains`].
    pub organisation_domains: Vec<String>,
}

impl From<SiteSettings> for SiteSettingsResponse {
    fn from(settings: SiteSettings) -> Self {
        let organisation_domains = settings.listed_organisation_domains();
        SiteSettingsResponse {
            app_name: settings.app_name,
            logo_url: settings.logo_url,
            logo_light_url: settings.logo_light_url,
            favicon_url: settings.favicon_url,
            primary_color: settings.primary_color,
            updated_at: settings.updated_at,
            guest_tickets_enabled: settings.guest_tickets_enabled,
            guest_public_docs_enabled: settings.guest_public_docs_enabled,
            guest_kb_search_enabled: settings.guest_kb_search_enabled,
            guest_help_page_enabled: settings.guest_help_page_enabled,
            guest_ticket_default_priority: settings.guest_ticket_default_priority,
            guest_ticket_rate_limit_per_hour: settings.guest_ticket_rate_limit_per_hour,
            guest_ticket_email_verification: settings.guest_ticket_email_verification,
            guest_ticket_attachments_enabled: settings.guest_ticket_attachments_enabled,
            guest_ticket_intro_message: settings.guest_ticket_intro_message,
            signature_default: settings.signature_default,
            channel_auto_ack_enabled: settings.channel_auto_ack_enabled,
            channel_auto_ack_template: settings.channel_auto_ack_template,
            email_security_note_enabled: settings.email_security_note_enabled,
            email_security_note_template: settings.email_security_note_template,
            portal_share_by_domain: settings.portal_share_by_domain,
            portal_share_staff_requests: settings.portal_share_staff_requests,
            requester_ack_enabled: settings.requester_ack_enabled,
            organisation_domains,
            requester_ack_template: settings.requester_ack_template,
        }
    }
}

/// What the branding routes for pages (`/api/branding`, `/api/workspace/branding`)
/// return: only what a page displays. Its own type, so a new `site_settings`
/// column stays off those routes unless it is added here.
#[derive(Debug, Serialize, Deserialize)]
pub struct PublicBranding {
    pub app_name: String,
    pub logo_url: Option<String>,
    pub logo_light_url: Option<String>,
    pub favicon_url: Option<String>,
    pub primary_color: Option<String>,
    /// `None` for the built-in branding.
    pub updated_at: Option<NaiveDateTime>,
}

impl PublicBranding {
    /// The built-in branding, for a request that resolves no workspace.
    pub fn built_in() -> Self {
        PublicBranding {
            app_name: "Nosdesk".to_string(),
            logo_url: None,
            logo_light_url: None,
            favicon_url: None,
            primary_color: None,
            updated_at: None,
        }
    }
}

impl From<SiteSettings> for PublicBranding {
    fn from(settings: SiteSettings) -> Self {
        PublicBranding {
            app_name: settings.app_name,
            logo_url: settings.logo_url,
            logo_light_url: settings.logo_light_url,
            favicon_url: settings.favicon_url,
            primary_color: settings.primary_color,
            updated_at: Some(settings.updated_at),
        }
    }
}

// Public subset — safe to expose on /api/public/settings (no auth required)
#[derive(Debug, Serialize, Deserialize)]
pub struct PublicSiteSettings {
    pub app_name: String,
    pub logo_url: Option<String>,
    pub logo_light_url: Option<String>,
    pub favicon_url: Option<String>,
    pub primary_color: Option<String>,
    pub guest_tickets_enabled: bool,
    pub guest_public_docs_enabled: bool,
    pub guest_kb_search_enabled: bool,
    pub guest_help_page_enabled: bool,
    pub guest_ticket_attachments_enabled: bool,
    pub guest_ticket_intro_message: Option<String>,
}

impl From<&SiteSettings> for PublicSiteSettings {
    fn from(s: &SiteSettings) -> Self {
        PublicSiteSettings {
            app_name: s.app_name.clone(),
            logo_url: s.logo_url.clone(),
            logo_light_url: s.logo_light_url.clone(),
            favicon_url: s.favicon_url.clone(),
            primary_color: s.primary_color.clone(),
            guest_tickets_enabled: s.guest_tickets_enabled,
            guest_public_docs_enabled: s.guest_public_docs_enabled,
            guest_kb_search_enabled: s.guest_kb_search_enabled,
            guest_help_page_enabled: s.guest_help_page_enabled,
            guest_ticket_attachments_enabled: s.guest_ticket_attachments_enabled,
            guest_ticket_intro_message: s.guest_ticket_intro_message.clone(),
        }
    }
}

/// What a workspace's regional settings may be set to (`GET /api/admin/regional`,
/// and the first admin's setup form).
#[derive(Debug, Serialize)]
pub struct RegionalOptions {
    /// The languages Nosdesk ships.
    pub languages: Vec<&'static str>,
    pub countries: Vec<CountryOption>,
    /// The currencies a workspace can pick.
    pub currencies: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct CountryOption {
    pub code: &'static str,
    /// The currency the country uses, which it suggests.
    pub currency: Option<&'static str>,
}

/// A change to the settings: a field left out keeps its value; `null` clears
/// the country or the currency, which then follow the resolver.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegionalUpdate {
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub time_zone: Option<String>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub country: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::utils::double_option::deserialize")]
    pub currency: Option<Option<String>>,
}
