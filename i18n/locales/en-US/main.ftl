## Shared Fluent message catalogue for en-US.
##
## Loaded by both the Rust backend (via include_str! in
## backend/src/utils/i18n.rs) and the Vue frontend (via Vite glob
## import in frontend/src/i18n/index.ts). The .ftl format is
## Mozilla's Fluent. Keep keys kebab-case, group by feature
## prefix (e.g. password-reset-*, ticket-*) so call sites stay
## predictable.

# Generic
greeting = Hello, { $name }.
unread-count = { $count ->
    [0] No new messages.
    [one] One new message.
   *[other] { $count } new messages.
}

# Transactional email subjects. $app interpolates the configured
# workspace name from EmailBranding so the line reads "Reset Your
# Acme Helpdesk Password" rather than the literal product name.
password-reset-subject = Reset Your { $app } Password
# Password-reset email body. The HTML strings carry inline
# <strong> tags for typographic emphasis; translators preserve
# them as opaque markers around the words they wrap. The plain-
# text variant is one Fluent multi-line value so translators see
# the full prose at once. $name and $app are already HTML-escaped
# by the caller in HTML contexts and passed raw in plaintext.
password-reset-title = Password Reset Request
password-reset-greeting = Hello <strong>{ $name }</strong>,
password-reset-intro = We received a request to reset your password for your <strong>{ $app }</strong> account. If you didn't make this request, you can safely ignore this email.
password-reset-action-prompt = To reset your password, click the button below:
password-reset-cta-label = Reset Password
password-reset-notice-expiry = This link will expire in <strong>1 hour</strong>
password-reset-notice-single-use = This link can only be used <strong>once</strong>
password-reset-notice-never-share = Never share this link with anyone
password-reset-notice-account-security = If you didn't request this reset, please secure your account immediately
password-reset-footer = If you have any questions, please contact your system administrator.
password-reset-body-text =
    Hello { $name },

    We received a request to reset your password for your { $app } account. If you didn't make this request, you can safely ignore this email.

    To reset your password, open this link in your browser:

    { $link }

    Security notes:
      - This link will expire in 1 hour.
      - This link can only be used once.
      - Never share this link with anyone.
      - If you didn't request this reset, secure your account.

    If you have any questions, please contact your system administrator.

    -- { $app }
invitation-subject = You've Been Invited to { $app } - Set Up Your Account
# Invitation email body. HTML keys carry inline <strong>
# emphasis around variables; variables themselves are HTML-
# escaped at the Rust boundary. Plaintext body is one Fluent
# multi-line value carrying the same prose.
invitation-title = Welcome to { $app }!
invitation-greeting = Hello <strong>{ $name }</strong>,
invitation-intro = You've been invited to join <strong>{ $app }</strong> by <strong>{ $by }</strong>.
# Account mail to an address nobody has confirmed carries no names a
# workspace or a form supplied: these replace the greeting, the invitation's
# intro and the plain-text bodies then.
email-greeting-anonymous = Hello,
invitation-intro-anonymous = You've been invited to join <strong>{ $app }</strong>.
invitation-body-text-anonymous =
    Hello,

    You've been invited to join { $app }.

    To complete your account setup and create your password, open this link in your browser:

    { $link }

    A few things to know:
      - This invitation will expire in 7 days.
      - You'll create a password during setup.
      - Choose a strong password with at least 8 characters.
      - If you didn't expect this invitation, you can safely ignore this email.
password-reset-body-text-anonymous =
    Hello,

    We received a request to reset your password for your { $app } account. If you didn't make this request, you can safely ignore this email.

    To reset your password, open this link in your browser:

    { $link }

    Security notes:
      - This link will expire in 1 hour.
      - This link can only be used once.
      - Never share this link with anyone.
      - If you didn't request this reset, secure your account.

    If you have any questions, please contact your system administrator.
invitation-action-prompt = To complete your account setup and create your password, click the button below:
invitation-cta-label = Set Up Your Account
invitation-notice-expiry = This invitation link will expire in <strong>7 days</strong>
invitation-notice-create-password = You'll need to create a password during setup
invitation-notice-strong-password = Choose a strong password with at least 8 characters
invitation-notice-unexpected = If you didn't expect this invitation, you can safely ignore this email
invitation-footer = If you have any questions, please contact your system administrator.
invitation-body-text =
    Hello { $name },

    You've been invited to join { $app } by { $by }.

    To complete your account setup and create your password, open this link in your browser:

    { $link }

    A few things to know:
      - This invitation will expire in 7 days.
      - You'll create a password during setup.
      - Choose a strong password with at least 8 characters.
      - If you didn't expect this invitation, you can safely ignore this email.

    -- { $app }

# Customer-portal passwordless sign-in email. Same HTML/plaintext
# split as the invitation: HTML keys carry inline <strong> emphasis,
# variables are HTML-escaped at the Rust boundary.
route-title-verify-email = Confirm email
verify-email-working = Confirming your address…
verify-email-success-title = Address confirmed
verify-email-success-body = This address is now confirmed on your account.
verify-email-success-body-address = { $address } is now confirmed on your account.
verify-email-failed-title = Couldn't confirm this address
verify-email-failed-body = This confirmation link is invalid or has expired.
verify-email-failed-hint = Confirmation links expire after 24 hours and can be used once. You can send a new one from your profile.
verify-email-missing-token = This link is missing its confirmation code.
verify-email-continue = Continue
verify-email-confirm-title = Confirm this address
verify-email-confirm-body = Press the button to confirm this address on your account.
verify-email-confirm-button = Confirm address
settings-emails-resend = Resend confirmation
settings-emails-resend-sending = Sending…
settings-emails-resend-sent = Confirmation sent
settings-emails-resend-error = Could not send the confirmation email.

email-verify-subject = Confirm your email address for { $app }
email-verify-title = Confirm your email address
email-verify-greeting = Hello <strong>{ $name }</strong>,
email-verify-intro = Use the button below to confirm <strong>{ $address }</strong> so it can be used with your <strong>{ $app }</strong> account.
email-verify-cta-label = Confirm this address
email-verify-notice-expiry = This link expires in <strong>24 hours</strong> and can be used once
email-verify-notice-unexpected = If you didn't add this address, you can safely ignore this email
email-verify-body-text =
    Hello { $name },

    Use this link to confirm { $address } so it can be used with your account:

    { $link }

    A few things to know:
      - This link expires in 24 hours and can be used once.
      - If you didn't add this address, you can safely ignore this email.

    -- { $app }

portal-magic-link-subject = Sign in to { $app } support
portal-magic-link-title = Sign in to { $app }
portal-magic-link-greeting = Hello <strong>{ $name }</strong>,
portal-magic-link-intro = Use the button below to sign in to the <strong>{ $app }</strong> support portal and view your tickets.
portal-magic-link-cta-label = Sign in
portal-magic-link-notice-expiry = This link and code expire in <strong>20 minutes</strong> and work once
portal-magic-link-code = Or enter this code on the sign-in page: <strong>{ $code }</strong>
portal-magic-link-code-text = Or enter this code on the sign-in page: { $code }
portal-magic-link-notice-unexpected = If you didn't request this, you can safely ignore this email
portal-magic-link-body-text =
    Hello { $name },

    Use this link to sign in to the { $app } support portal and view your tickets:

    { $link }

    A few things to know:
      - This sign-in link expires in 20 minutes and can be used once.
      - If you didn't request this, you can safely ignore this email.

    -- { $app }

# Notification email subjects. Each stamps the workspace name in
# brackets so inbox grouping by sender + subject prefix still
# works. $title is the entity (ticket title / doc page title);
# $actor only fires for the Mentioned variant.
notif-ticket-assigned = [{ $app }] You've been assigned: { $title }
notif-ticket-status-changed = [{ $app }] Status changed: { $title }
notif-comment-added = [{ $app }] New comment on: { $title }
notif-mentioned = [{ $app }] { $actor } mentioned you
notif-ticket-referenced = [{ $app }] { $actor } mentioned your ticket
notif-ticket-created-requester = [{ $app }] We've received your request #{ $number }
# Subject and body of automatic mail that names a request only by its
# number: a stranger may have filed it, and the requester hasn't confirmed
# their address since.
notif-ticket-redacted = [{ $app }] Update on request #{ $number }
notif-redacted-body = There's an update on request #{ $number }.
notif-doc-page-updated = [{ $app }] Page updated: { $title }
notif-asset-low-stock = [{ $app }] Low stock: { $title }
notif-sla-breached = [{ $app }] SLA breached: { $title }
notif-loan-due-soon = [{ $app }] Loan due soon: { $title }
notif-loan-overdue = [{ $app }] Loan overdue: { $title }
# Notification email body. The user-authored payload (`body`)
# stays verbatim, escaped at the Rust boundary. Only the
# connector copy below gets translated.
notif-body-fallback = You have a new notification.
notif-from-row = <strong>From:</strong> { $actor }
notif-cta-view-in = View in { $app }
notif-feedback-question = Is it fixed?
notif-feedback-fixed = Yes, it's fixed
notif-feedback-not-fixed = No, I still need help
participant-added-subject = [{ $app }] { $adder } added you to a request: { $title }
participant-added-title = You've been added to a request
participant-added-body = { $adder } added you to request #{ $id }: { $title }.
participant-added-replies = You'll get the team's replies by email, and you can reply to them.
participant-added-cta = View request
participant-added-subject-redacted = [{ $app }] You've been added to request #{ $id }
participant-added-body-redacted = You've been added to request #{ $id }.
notif-footer-preferences = You're receiving this because of your notification preferences.
# Notification digest: one plain-text summary per workspace of the
# notifications someone chose to get as a digest.
notif-digest-subject = [{ $app }] { $count ->
    [one] { $count } new notification
   *[other] { $count } new notifications
}
notif-digest-intro = { $count ->
    [one] You have { $count } new notification in { $app }:
   *[other] You have { $count } new notifications in { $app }:
}
notif-digest-view = View them: { $url }
notif-body-text =
    { $title }

    { $body }

    From: { $actor }

    { $cta_label }: { $cta }

    -- You're receiving this because of your notification preferences in { $app }.

notif-body-text-no-actor =
    { $title }

    { $body }

    { $cta_label }: { $cta }

    -- You're receiving this because of your notification preferences in { $app }.

# Login + MFA challenge view. First contact for every user;
# the strings here are deliberately conservative — short
# CTAs, clear field labels, no idioms a translator has to
# wrestle with.
login-subtitle = Sign in to your account
login-title = Welcome back
# Brand hero pill on the onboarding page.
auth-hero-pill = Self-hosted
# Native-app first-run "choose your Nosdesk server" screen.
connect-title = Connect to Nosdesk
connect-subtitle = Choose the server to sign in to.
connect-hero-title = Your helpdesk, everywhere
connect-hero-subtitle = Connect the app to Nosdesk Cloud or your own self-hosted instance.
connect-cloud = Nosdesk Cloud
connect-self-hosted = Use a self-hosted server
connect-server-label = Server address
connect-server-placeholder = help.yourcompany.com
connect-submit = Connect
connect-back = Back
connect-no-account = You need a Nosdesk workspace to sign in. Learn more at nosdesk.com.
connect-switch-server = Switch server
connect-update-app = Update the app
login-email-label = Email
login-email-placeholder = Enter your email
login-password-label = Password
login-password-placeholder = Enter your password
login-password-show = Show password
login-password-hide = Hide password
login-forgot-password = Forgot password?
login-submit = Sign in
login-submitting = Signing in...
login-passkey-cta = Sign in with passkey
login-passkey-authenticating = Authenticating...
login-microsoft-cta = Sign in with Microsoft Entra
login-microsoft-connecting = Connecting...
login-microsoft-logout-title = Sign out of Microsoft account
login-oidc-cta = Sign in with { $provider }
login-oidc-logout-title = Sign out of { $provider } account
login-oidc-connecting = Connecting...
login-divider-or = or
# Denial codes bounced from the OAuth callback (`/login?auth_error=<code>`).
login-error-no-seat = This account doesn't have access to a workspace yet. Ask your administrator to grant you access, then sign in again.
login-error-no-email = Your identity provider didn't share an email address for this account. Ask your administrator to check the sign-in configuration.
login-error-email-unverified = Your identity provider hasn't verified your email address, so it can't be used to sign in here. Verify it with the provider, then try again.
login-error-generic = Sign-in failed. Please try again.
login-error-state-expired = Your sign-in took too long. Please sign in again.
login-error-provider-denied = Sign-in was cancelled.
login-error-signin-failed = Sign-in couldn't be completed. Please try again.
login-error-provider-mfa = Staff sign-in needs multi-factor authentication at your identity provider. Set it up there, or ask your administrator.
login-mfa-title = Two-Factor Authentication
login-mfa-subtitle = Please enter your authentication code
login-mfa-code-label = Authentication Code
login-mfa-code-help = Enter the 6-digit code from your authenticator app or an 8-character backup code
login-mfa-back = Back
login-mfa-verify = Verify & Sign In
login-mfa-verifying = Verifying...
login-passkey-mfa-verified = Password verified for { $email }
login-passkey-mfa-verify-cta = Verify with passkey
login-passkey-mfa-use-recovery = Use a recovery code
login-passkey-mfa-back-to-login = Back to login
login-recovery-code-label = Recovery Code
login-recovery-code-placeholder = Enter recovery code
login-recovery-code-help = Enter one of the 8-character recovery codes you saved during setup

# Forgot-password modal — opens from the LoginView "Forgot
# password?" link. Submits an email, then shows a success state
# with rate-limit + spam-folder reminders.
forgot-password-title = Reset Your Password
forgot-password-close-modal = Close modal
forgot-password-intro = Enter your email address and we'll send you a link to reset your password.
forgot-password-email-label = Email Address
forgot-password-email-placeholder = you@example.com
forgot-password-cancel = Cancel
forgot-password-submit = Send Reset Link
forgot-password-submitting = Sending...
forgot-password-error-default = Failed to send reset email. Please try again.
forgot-password-success-title = Check Your Email
forgot-password-success-body = If an account with that email exists, we've sent a password reset link to { $email }
forgot-password-success-important = Important:
forgot-password-success-tip-expiry = The link will expire in <strong>1 hour</strong>
forgot-password-success-tip-spam = Check your spam folder if you don't see it
forgot-password-success-tip-close = You can close this window now
forgot-password-success-done = Done

# Profile settings tabs (top-level navigation on the settings
# view). Page-title strings reuse the same labels and append
# "Settings" / locale-equivalent.
settings-tab-profile = Profile
settings-tab-appearance = Appearance
settings-tab-language = Language
settings-tab-notifications = Notifications
settings-tab-security = Security
settings-sidebar-heading = Settings
settings-subtitle = Manage your profile, preferences, and security settings
settings-loading-user = Loading User Settings...
settings-user-heading = User settings
settings-section-suffix = Settings

# Dashboard greeting + subtitle. The English variety pool
# (HAL, Christmas, standard) stays in useDashboardGreeting for
# en-* locales because the personality reads as deliberate.
# Other locales render a single canonical greeting per period
# from these keys, falling through to en-US naturally.
dashboard-greeting-morning = Good morning, { $name }.
dashboard-greeting-afternoon = Good afternoon, { $name }.
dashboard-greeting-evening = Good evening, { $name }.
dashboard-greeting-late-night = Hello { $name }, it's getting late.
dashboard-subtitle = Welcome to your { $app } dashboard
dashboard-edit-button = Edit dashboard
dashboard-guest-fallback = Guest

# Empty-state copy across major list views. Admin-only views
# (audit log, email queue, suppressions, plugin registry) stay
# in English for now — they're operator surfaces with technical
# language that doesn't carry the same UX cost as customer-
# facing screens.
empty-documentation-grid-title = No documentation yet
empty-documentation-grid-description = Create your first documentation page to get started.
empty-documentation-index-title = Start your knowledge base
empty-documentation-index-description = Documentation pages are how your team captures runbooks, FAQs, and policies. Create the first page to get going.
empty-documentation-archived-title = No archived pages
empty-documentation-archived-description = Archived pages will appear here.
empty-documentation-trash-title = Trash is empty
empty-documentation-trash-description = Deleted pages will appear here.
empty-project-search-title = No projects found
empty-project-search-description = Try adjusting your search criteria
empty-project-available-title = No projects available
empty-project-available-description = Create a project to get started
empty-asset-search-prompt-title = Search for assets
empty-asset-search-prompt-description = Start typing to find assets by name, serial number, or user
empty-asset-search-title = No assets found
empty-asset-search-description = Try adjusting your search criteria
empty-users-default-title = No users found
empty-users-default-description = Invite users to get started
empty-users-deleted-title = No deleted users
empty-users-deleted-description = Users you delete appear here for 30 days, where you can restore them before they're permanently removed.
empty-users-search-title = No users match your search
empty-users-search-description = Try adjusting your search criteria
empty-assets-default-title = No assets found
empty-assets-default-description = Add your first asset to get started
empty-assets-search-title = No assets match your search
empty-assets-search-description = Try adjusting your search or filters
empty-groups-title = No groups yet
empty-groups-description = Create your first group to organize users
empty-webhooks-title = No webhooks
empty-webhooks-description = Create a webhook to send events to external services
empty-api-tokens-title = No API tokens
empty-api-tokens-description = Create an API token to enable programmatic access to the API
empty-categories-title = No categories yet
empty-categories-description = Create categories to organize tickets
empty-plugins-installed-title = No plugins installed
empty-plugins-installed-description = Plugins extend { $app } with custom integrations and features. Browse the registry for one-click installs.

# Persistent shell — strings that render on every page.
nav-group-work = Work
nav-group-resources = Resources
nav-group-plugins = Plugins
nav-dashboard = Dashboard
nav-tickets = Tickets
nav-triage-count-label = { $count ->
    [one] 1 ticket waiting for triage
   *[other] { $count } tickets waiting for triage
}
nav-projects = Projects
nav-assets = Assets
nav-asset-planner = Asset Planner

# Tab strip across the top of the asset section. Used in place
asset-tabs-inventory = Inventory
asset-tabs-catalog = Catalog
asset-tabs-groups = Groups
asset-tabs-aria = Asset section views
nav-users = People
nav-documentation = Documentation
nav-inbox = Inbox
nav-collapse = Collapse
nav-search = Search
nav-more = More
nav-primary = Main navigation
nav-expand-sidebar = Expand sidebar
nav-collapse-sidebar = Collapse sidebar
nav-search-with-shortcut = Search ({ $shortcut })
nav-secondary = Secondary navigation
nav-pins-edit = Edit
nav-pins-done = Done
nav-pins-reset = Reset
nav-pins-edit-hint = { $remaining } of { $max } slots left
nav-pins-pin = Pin { $name } to the bottom bar
nav-pins-unpin = Unpin { $name } from the bottom bar
user-menu-aria = User menu
user-menu-view-profile = View Profile
user-menu-workspaces = Workspaces
user-menu-workspace-current = Current
user-menu-account = Account
user-menu-administration = Administration
user-menu-team = Team
user-menu-plan-billing = Plan and billing
user-menu-help = Help
user-menu-sign-out = Sign out
user-menu-guest-name = Guest

# Cloud trial reminders, for the workspace owner only. $date arrives
# formatted for the locale; $days counts calendar days, 0 is today.
trial-notice-menu-line = { $days ->
    [0] Trial ends today
    [1] Trial ends tomorrow, { $date }
   *[other] Trial ends { $date }, in { $days } days
}
trial-notice-menu-line-cancelled = Trial ends { $date }, won't continue
trial-notice-soon-title = Your trial ends { $date }, in { $days } days.
trial-notice-soon-body = Your plan and the option to cancel are under Manage billing, in your Nosdesk account. Nothing changes in your workspace before then.
trial-notice-imminent-title = { $days ->
    [0] Your trial ends today.
    [1] Your trial ends tomorrow, { $date }.
   *[other] Your trial ends in { $days } days, on { $date }.
}
trial-notice-imminent-body = If you haven't decided yet, your plan and the option to cancel are under Manage billing, in your Nosdesk account. Everything you've set up stays as it is until then.
trial-notice-cancelled-title = Your trial ends { $date } and won't continue.
trial-notice-cancelled-body = There's nothing you need to do. If you'd like to keep Nosdesk after all, you can from Manage billing, in your Nosdesk account, any time before then.
trial-notice-manage-billing = Manage billing
trial-notice-manage-billing-aria = Manage billing, opens your Nosdesk account in a new tab
trial-notice-opens-account = Opens your Nosdesk account in a new tab
trial-notice-dismiss = Dismiss trial reminder

# Help: the one place for help, problem reports, feature requests and the
# person's own requests (the Help page, its form and Your requests).
nav-help = Help
help-page-title = Help
help-page-description = Find an answer, report a problem, ask for a feature or ask for help. What you send shows below with its answer.
help-row-docs-title = Search the documentation
help-row-docs-description = This workspace's own pages
help-row-guide-title = The Nosdesk guide
help-row-problem-title = Report a problem
help-row-problem-description = Something broke or looks wrong
help-row-feature-title = Ask for a feature
help-row-feature-description = Something Nosdesk doesn't do yet
help-row-help-title = Get help
help-row-help-description-hosted = Write to Nosdesk support. The answer comes by email and on this page.
help-row-help-description-self-hosted = Ask the people who run this server. The answer comes by email and on this page.
help-row-github-title = Nosdesk on GitHub
help-row-github-description = Public issues, where the project's requests live
help-terms = Nosdesk answers when it can. There is no promised response time. Guaranteed support is sold separately.
help-terms-link = Support plans
help-account-questions = For your account, plan or billing, email
help-requests-title = Your requests
help-requests-empty = Nothing sent yet. What you send from this page shows here, with its answer.
help-requests-error = Couldn't load your requests.
help-requests-sent = Sent { $date }
help-requests-answer-label = Answered { $date }
help-requests-searched = Searched for "{ $query }"
help-requests-link = More about this
help-requests-shipped-in = Shipped in { $release }
help-requests-planned-for = Planned for { $release }
help-state-received = Received
help-state-seen = Seen
help-state-answered = Answered
help-state-planned = Planned
help-state-shipped = Shipped
help-state-declined = Declined
help-kind-problem = Problem
help-kind-feature = Feature request
help-kind-help = Help
feedback-form-title-problem = Report a problem
feedback-form-title-feature = Ask for a feature
feedback-form-title-help = Get help
feedback-form-label-problem = What happened?
feedback-form-label-feature = What would you like Nosdesk to do?
feedback-form-label-help = What do you need help with?
feedback-form-placeholder-problem = e.g. tried to save a comment and saw a red banner; was on the assignee dropdown just before.
feedback-form-placeholder-feature = e.g. send a short survey when a ticket is closed
feedback-form-placeholder-help = e.g. replies from one customer don't reach their ticket
feedback-form-hint = A sentence or two is plenty.
feedback-form-context-problem-hosted = We attach the page you came from, the build version, and the last few navigations and API calls. It goes to the Nosdesk team.
feedback-form-context-problem-self-hosted = We attach the page you came from, the build version, and the last few navigations and API calls. It stays on this server, for its administrators to read.
feedback-form-to-hosted = It goes to the Nosdesk team.
feedback-form-to-self-hosted = It stays on this server, for its administrators to read.
feedback-form-cancel = Cancel
feedback-form-send = Send
feedback-form-error = Couldn't send. Try again in a moment.
feedback-form-too-long = This is too long to send. Shorten it a little.
# The email that brings a person the answer to what they sent.
feedback-answer-subject = { $from ->
    [hosted] Nosdesk
   *[other] This server's administrators
} answered your { $kind ->
    [problem] problem report
    [feature] feature request
   *[other] request for help
}
feedback-answer-shipped-in = Shipped in { $release }.
feedback-answer-shipped = Shipped.
feedback-answer-you-asked = You wrote:
feedback-answer-view = Your requests and their answers: { $url }

# Contact support (Cloud only).
contact-support-title = Contact support
contact-support-body = For questions about your account, plan or billing, email the Nosdesk team.
support-address-copy = Copy address
support-address-copied = Address copied

# Tickets list — empty states + bulk-action bar + chrome.
ticket-list-loading = Loading tickets…
ticket-list-view-loading = Loading this view…
ticket-list-view-not-found-title = This view isn't available
ticket-list-view-not-found-description = It may have been deleted, or it can't be shown as a list. Pick another view.
ticket-list-view-unsupported-title = This view uses a filter the list can't apply
ticket-list-view-unsupported-description = No tickets are shown rather than the wrong ones. Pick another view, or delete this one and save it again.
ticket-list-view-load-failed-title = Saved views couldn't be loaded
ticket-list-load-failed-title = Tickets couldn't be loaded
ticket-list-load-failed-description = Check your connection, then try again.
ticket-list-retry = Try again
ticket-list-load-partial = Couldn't finish loading.
ticket-list-empty-no-assigned-message = No open tickets assigned to you.
ticket-list-empty-showing-all-active = Showing all active tickets instead.
ticket-list-empty-no-match-title = No tickets match.
ticket-list-empty-no-match-description = Remove some filters to see more.
ticket-list-empty-triage-clear-title = Nothing is waiting for triage.
ticket-list-empty-triage-clear-description = New requests wait here until someone assigns them, moves them to another status or marks them triaged.
ticket-list-empty-all-caught-up-title = All caught up.
ticket-list-empty-all-caught-up-description = You have no open tickets assigned to you.
ticket-list-empty-no-active-title = No active tickets.
ticket-list-empty-no-active-description = Every ticket has been resolved or cancelled.
ticket-list-empty-all-tickets-title = No tickets yet.
ticket-list-empty-all-tickets-description = Tickets created in this workspace will appear here.
ticket-list-empty-unassigned-title = Everything has an owner.
ticket-list-empty-unassigned-description = No active tickets are waiting to be assigned.
ticket-list-empty-overdue-title = Nothing overdue.
ticket-list-empty-overdue-description = Every active ticket is still within its due date.
ticket-list-empty-no-in-view-title = No tickets in this view.
ticket-list-empty-no-in-view-description = Adjust the view filter or pick a different view.

# First run: the queue before any ticket has ever existed.
ticket-list-first-title = No tickets yet.
ticket-list-first-body-admin = Tickets arrive three ways.
ticket-list-first-body = Create the first one, or wait for one to arrive.
ticket-list-first-guide = How it works
ticket-list-first-connect-mailbox = Connect a mailbox
ticket-list-first-share-form = Share the request form
ticket-list-first-form-copied = Request form link copied
ticket-list-first-create = Create one
ticket-list-first-invite = Invite your team
ticket-list-bulk-actions-aria = Bulk actions
ticket-list-bulk-status = Status
ticket-list-bulk-priority = Priority
ticket-list-bulk-assign = Assign
ticket-list-bulk-mark-triaged = Mark as triaged
ticket-list-bulk-merge = Merge
ticket-list-bulk-clear-title = Clear selection (Esc)
ticket-list-bulk-clear = Clear

# A change the server refused and the app rolled back. The title names the
# change; the message says why.
sync-rejected-assign = { $count ->
    [one] Couldn't assign 1 ticket
   *[other] Couldn't assign { $count } tickets
}
sync-rejected-status = { $count ->
    [one] Couldn't change the status of 1 ticket
   *[other] Couldn't change the status of { $count } tickets
}
sync-rejected-priority = { $count ->
    [one] Couldn't change the priority of 1 ticket
   *[other] Couldn't change the priority of { $count } tickets
}
sync-rejected-rename = { $count ->
    [one] Couldn't rename 1 ticket
   *[other] Couldn't rename { $count } tickets
}
sync-rejected-tags = { $count ->
    [one] Couldn't change the tags on 1 ticket
   *[other] Couldn't change the tags on { $count } tickets
}
sync-rejected-dates = { $count ->
    [one] Couldn't change the dates of 1 ticket
   *[other] Couldn't change the dates of { $count } tickets
}
sync-rejected-ticket = { $count ->
    [one] Couldn't update 1 ticket
   *[other] Couldn't update { $count } tickets
}
sync-rejected-project = { $count ->
    [one] Couldn't update 1 project
   *[other] Couldn't update { $count } projects
}
sync-rejected-other = { $count ->
    [one] Couldn't save 1 change
   *[other] Couldn't save { $count } changes
}
sync-rejected-reason-invalid-assignee = Only agents and admins can be assigned tickets.
sync-rejected-reason-forbidden = You don't have permission to make this change.
sync-rejected-reason-ticket-merged = Merged tickets can't be changed.
sync-rejected-reason-approval-pending = Requests waiting for approval stay open. Approve or skip the approval first.
sync-rejected-reason-invalid-reference = The change refers to something that no longer exists.
sync-rejected-reason-not-found = { $count ->
    [one] It was deleted, or you can no longer see it.
   *[other] They were deleted, or you can no longer see them.
}
sync-rejected-reason-internal = Something went wrong on the server. Try again.
sync-rejected-reason-unsupported = This change can't be saved from here. Reload the page and try again.
sync-rejected-reason-generic = The server didn't accept the change.
ticket-list-context-copy-number = Copy ticket number
ticket-list-context-assign-to-me = Assign to me
ticket-list-context-actions-heading = Actions
ticket-list-context-selection-heading = Selection
ticket-list-context-select = Select
ticket-list-context-deselect = Deselect
ticket-list-context-merge-into = Merge into #{ $number }…
ticket-list-context-merge-hint = Select at least 2 tickets to merge
ticket-list-context-flagged-toast = Flagged for documentation
ticket-flag-already-documented = Already documented in “{ $title }”
ticket-flag-failed = Could not flag the ticket.
ticket-list-row-density-aria = Row density
ticket-list-save-view-title = Save current state as a private view
ticket-list-recurring-title = Recurring ticket
ticket-list-sla-breached-title = SLA breached

# Ticket detail — sidebar properties, section headers, danger zone.
ticket-detail-reconnecting-title = Reconnecting to live updates
ticket-detail-connecting = Connecting...
ticket-detail-more-actions = More actions
ticket-detail-back-to-tickets = Back to tickets
ticket-detail-section-details = Ticket Details
ticket-detail-section-notes = Ticket Notes
ticket-detail-section-comments = Comments and Attachments
ticket-detail-prop-title = Title
ticket-detail-prop-requester = Requester
ticket-detail-prop-assignee = Assignee
ticket-detail-prop-status = Status
ticket-detail-prop-priority = Priority
ticket-detail-prop-category = Category
ticket-detail-prop-created = Created
ticket-detail-prop-last-modified = Last Modified
ticket-detail-delete-title = Delete ticket
ticket-detail-delete-confirm-heading = Delete this ticket?
ticket-detail-delete-confirm-body = This action cannot be undone. The ticket and its history will be removed.
ticket-detail-delete-cancel = Cancel
ticket-detail-delete-confirm = Delete
ticket-delete-failed = The ticket wasn't deleted. Only admins can delete tickets.

# Localization settings panel. Every string in
# components/settings/LocalizationSettings.vue resolves through
# this section, so flipping the active locale immediately re-
# renders the picker that flipped it.
settings-localization-title = Language and time zone
settings-localization-help = Affects message language and how dates render. Site default applies when you don't pick one explicitly.
settings-language-label = Language
settings-timezone-label = Timezone
settings-locale-site-default = Site default
settings-locale-en-US = English (United States)
settings-locale-en-GB = English (United Kingdom)
settings-locale-en-AU = English (Australia)
settings-locale-fr-FR = French (France)
settings-locale-nl-NL = Dutch (Netherlands)
settings-timezone-browser-detected = Browser-detected ({ $tz })
settings-timezone-use-device = Use device timezone
settings-timezone-search-placeholder = Search city or offset (e.g. Sydney, UTC+10)
settings-timezone-no-matches = No timezones match that search
settings-save = Save
settings-saving = Saving...
settings-localization-saved = Language and timezone preferences saved
settings-localization-save-failed = Failed to save preferences

# The currency a person reads totals in (display only).
settings-display-currency-title = Currency
settings-display-currency-label = Show totals in
settings-display-currency-follow = Workspace currency
settings-display-currency-workspace-none = Not set for this workspace
settings-display-currency-effect = Amounts always show in their own currency, and new amounts start in the workspace's. While exchange rates are on, totals in other currencies also show an approximate total in this currency.
settings-display-currency-search-placeholder = Search currencies
settings-display-currency-no-matches = No currencies match that search
settings-display-currency-saved = Currency preference saved
settings-display-currency-save-failed = Failed to save the currency preference

# Footer on an agent reply sent with no email channel (replies to it are lost).
reply-email-reply-elsewhere = Replies to this email don't reach us. To reply, open your request:
reply-email-view-request = View your request
reply-email-redacted-body = There's a new reply on request #{ $number }.

# Default body for the channel auto-acknowledgement reply when no
# admin-customised template is set. Picked by the inbound's
# Content-Language so a French-written ticket gets a French ack.
# Admin customisation in `site_settings.channel_auto_ack_template`
# bypasses this entirely (custom copy is the source of truth).
auto-ack-default-template = Your request (#{ $ticket_id }) has been received and is being reviewed by our support team. To add additional comments, reply to this email.
ack-known-issue = We're aware of an issue that may be related: { $title }

# Sent to a customer when their ticket is merged into another, only if
# the agent ticks "Tell the customer" in the merge dialog.
merge-notification-customer-template = We're combining your request with a related ticket so our team can respond once. We'll continue to update you on this thread.

# Ticket merge dialog + activity surfaces.
ticket-merge-dialog-title = Merge { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  }
ticket-merge-destination-label = Destination ticket
ticket-merge-reason-label = Reason (optional)
ticket-merge-reason-placeholder = What ties these tickets together?
ticket-merge-notify-customer-label = Tell the customer their ticket was merged
ticket-merge-notify-customer-help = Sends a templated reply on each source ticket's existing channel thread. Off by default.
ticket-merge-submit-button = Merge { $count } tickets
ticket-merge-cancel-button = Cancel
ticket-merge-conflict-toast = Some of these tickets changed since you opened this dialog. Refresh and retry.
ticket-merge-error-toast = Could not merge the tickets. Please try again.
ticket-merge-success-toast = Merged { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } into #{ $target_id }
ticket-merge-marker-comment-header = Merged { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } into this one
ticket-merge-marker-incoming-from = Incoming from:
ticket-merge-banner-merged-into = This ticket was merged into #{ $target_id } by { $actor } on { $when }.
ticket-merge-banner-merged-into-another = This ticket was merged into another ticket by { $actor } on { $when }.
ticket-merge-banner-merged-into-no-actor = This ticket was merged into #{ $target_id } on { $when }.
ticket-merge-banner-merged-into-another-no-actor = This ticket was merged into another ticket on { $when }.
ticket-merge-banner-open-destination = Open destination
ticket-merge-sidebar-merged-in = Merged in
ticket-merge-toast-just-merged = This ticket was just merged into #{ $target_id }.

# Inbox-time connecting copy. The bare time string ("3:42 PM"),
# weekday ("Mon"), and relative phrases ("5 minutes ago") all
# come from Intl.DateTimeFormat / Intl.RelativeTimeFormat in the
# active locale; these keys are just the glue that strings them
# together for "today" / "yesterday" / "this week" buckets.
inbox-time-just-now = Just now
inbox-time-yesterday = Yesterday at { $time }
inbox-time-weekday = { $day } at { $time }

# First-run admin onboarding (OnboardingView). Bootstrap token,
# admin form, fallback / completion screens, migration hint.
onboarding-welcome-title = Set up Nosdesk
onboarding-welcome-subtitle = Start with your administrator account. It manages the workspace and invites everyone else.
onboarding-hero-title = Your helpdesk starts here
onboarding-hero-subtitle = Create the administrator account, add a second factor, and land in your workspace.
onboarding-hero-subtitle-no-mfa = Create the administrator account and land in your workspace.
onboarding-error-setup-status = Failed to verify setup status. Please try again.
onboarding-success-fallback = Account created successfully. Please log in with your credentials.
onboarding-success-fallback-redirect = Account created successfully. Please log in.
onboarding-error-setup-failed = Setup failed. Please try again.
onboarding-error-unexpected = An unexpected error occurred. Please try again.
onboarding-validation-token = Bootstrap token is required
onboarding-validation-name = Administrator name is required
onboarding-validation-email = Email address is required
onboarding-validation-email-format = Please enter a valid email address
onboarding-validation-password-length = Password must be at least 8 characters long
onboarding-validation-password-mismatch = Passwords do not match
onboarding-error-token-required = A setup token is required. Check the server startup logs for the setup URL, or paste the token shown there.
onboarding-error-token-expired = This setup link has expired. Restart the server to generate a fresh setup link, then use that to finish creating your admin account.
onboarding-error-token-mismatch = The setup token is incorrect. Check the token in the server startup logs and try again.
onboarding-error-token-not-present = This setup link is no longer valid. Restart the server to generate a fresh setup link, then use that to finish creating your admin account.
onboarding-error-validation = Please correct the highlighted fields and try again.
onboarding-error-email-taken = That email address is already in use.
onboarding-error-setup-complete = Setup has already been completed. This page is no longer available.
onboarding-token-label = Bootstrap Token
onboarding-token-placeholder = Paste the one-shot token from the server
onboarding-token-hint = Check the server startup logs for a setup URL, or retrieve manually with
onboarding-name-label = Administrator Name
onboarding-name-placeholder = Enter your full name
onboarding-email-label = Email Address
onboarding-email-placeholder = Enter your email address
onboarding-password-label = Password
onboarding-password-placeholder = Choose a secure password (8+ characters)
onboarding-confirm-password-label = Confirm Password
onboarding-confirm-password-placeholder = Confirm your password
onboarding-submit = Create Administrator Account
onboarding-submit-loading = Creating Administrator...
onboarding-progress-title = Signing you in
onboarding-progress-subtitle = Your administrator account is created. This takes a moment.
onboarding-complete-title = Welcome to Nosdesk
onboarding-complete-subtitle = Your account is set up and you are signed in.
onboarding-complete-eyebrow = Setup complete
onboarding-complete-role = Owner
onboarding-complete-hero-title = Your helpdesk is ready
onboarding-complete-hero-subtitle = Invite the team, connect a mailbox and take the first ticket from the workspace.
onboarding-complete-opening = Opening your workspace

# MFA setup wizard (MFASetupView). Method-choice screen, post-
# setup offer screens, navigation labels.
mfa-setup-header-default = Complete Your Account Setup
mfa-setup-header-offer = Add Another Method?
mfa-setup-header-additional = Add Backup Method
mfa-setup-subtitle-default = Your account type requires multi-factor authentication for security
mfa-setup-subtitle-choose = Choose your preferred authentication method
mfa-setup-subtitle-offer-passkey = Passkeys provide a faster, passwordless sign-in experience
mfa-setup-subtitle-offer-totp = An authenticator app provides a backup if you lose your passkey
mfa-setup-subtitle-passkey-additional = Set up a passkey for faster sign-in
mfa-setup-subtitle-totp-additional = Set up an authenticator app as a backup
mfa-setup-totp-name = Authenticator App
mfa-setup-totp-description = Use an app like Google Authenticator, Authy, or 1Password to generate time-based codes
mfa-setup-passkey-name = Passkey
mfa-setup-passkey-description = Use biometrics like Face ID, Touch ID, or a hardware security key for passwordless login
mfa-setup-which-title = Which should I choose?
mfa-setup-which-passkey-label = Passkeys
mfa-setup-which-passkey-body = are more secure and convenient, just use your fingerprint or face.
mfa-setup-which-totp-label = Authenticator apps
mfa-setup-which-totp-body = work on any device and don't require biometrics.
mfa-setup-totp-success-title = Authenticator App Set Up!
mfa-setup-totp-success-body = Would you also like to add a passkey for faster, passwordless sign-in?
mfa-setup-passkey-success-title = Passkey Created!
mfa-setup-passkey-success-body = Would you also like to set up an authenticator app as a backup method?
mfa-setup-add-passkey-title = Add a Passkey
mfa-setup-add-passkey-description = Use Face ID, Touch ID, or a security key
mfa-setup-add-totp-title = Set Up Authenticator App
mfa-setup-add-totp-description = Use as a backup if you lose access to your passkey
mfa-setup-skip-now = Skip for now
mfa-setup-back-to-login = Back to Login
mfa-setup-back-skip = Skip
mfa-setup-back-different = Choose Different Method
mfa-setup-error-session-expired = Session expired. Please log in again to set up MFA.
mfa-setup-error-invalid-access = Invalid access. Redirecting to login...

# Password reset (PasswordResetView). Reached from the email link;
# form takes a new password + confirmation, then routes to login.
password-reset-page-title = Reset Your Password
password-reset-subtitle = Enter your new password below
password-reset-success-title = Password Reset Complete!
password-reset-success-body = Your password has been successfully updated. You can now log in with your new password.
password-reset-success-cta = Go to Login
password-reset-field-new = New Password
password-reset-field-new-placeholder = Enter new password
password-reset-field-confirm = Confirm New Password
password-reset-field-confirm-placeholder = Confirm new password
password-reset-req-length = At least 8 characters
password-reset-match-yes = Passwords match
password-reset-match-no = Passwords do not match
password-reset-submit = Reset Password
password-reset-submit-loading = Resetting Password...
password-reset-back-to-login = Back to Login
password-reset-error-no-token = Invalid or missing reset token. Please request a new password reset.
password-reset-error-failed = Failed to reset password. The link may have expired.

# Invitation / guest-ticket accept (AcceptInvitationView). Same
# form serves invitations and guest-ticket confirmations; copy
# pivots on `context`.
accept-invitation-heading-validating = Just a moment…
accept-invitation-heading-guest = Confirm your ticket submission
accept-invitation-heading-welcome = Welcome to { $app }
accept-invitation-heading-added = { $inviter } added you to { $workspace }
accept-invitation-heading-workspace = You've been added to { $workspace }
accept-invitation-subheading-validating = Verifying your link.
accept-invitation-subheading-guest = Set a password to release your ticket.
accept-invitation-subheading-guest-confirm = Confirm your email address to send your request to the team.
accept-invitation-submit-guest-confirm = Confirm my request
accept-invitation-confirmed-guest = Your request is with the team. Replies will arrive by email.
accept-invitation-subheading-invitation = Set a password and you're in.
accept-invitation-checking = Checking your link…
accept-invitation-invalid-title-guest = This confirmation link is no longer valid
accept-invitation-invalid-title-invitation = Invitation invalid
accept-invitation-go-to-signin = Go to sign in
accept-invitation-activating-title-guest = Releasing your ticket…
accept-invitation-activating-title-invitation = Activating your account…
accept-invitation-signing-in = Signing you in…
accept-invitation-success-title-guest = You're all set
accept-invitation-success-title-invitation = Welcome to { $app }
accept-invitation-manual-login = Please sign in with the password you just set.
accept-invitation-password-label = Password
accept-invitation-password-placeholder = At least 8 characters
accept-invitation-confirm-label = Confirm password
accept-invitation-confirm-placeholder = Enter it again
accept-invitation-req-length = At least 8 characters
accept-invitation-match-yes = Passwords match
accept-invitation-match-no = Passwords do not match
accept-invitation-show-password = Show password
accept-invitation-hide-password = Hide password
accept-invitation-submit-guest = Confirm & release ticket
accept-invitation-submit-loading-guest = Confirming…
accept-invitation-submit-invitation = Set password and sign in
accept-invitation-submit-loading-invitation = Activating…
accept-invitation-back-to-signin = Back to sign in
accept-invitation-error-missing-token = Invalid or missing confirmation link.
accept-invitation-error-default = This link is invalid or has expired.
accept-invitation-error-validation-failed = Failed to validate link. Please try again later.
accept-invitation-error-submit = Failed to complete confirmation. The link may have expired.

# Admin: audit log (AuditLogView). Forensic record of who changed
# what across audited tier-1 tables.
admin-audit-title = Audit log
admin-audit-description = Forensic record of who changed what across audited entities. Defaults to the last 7 days and the most recent 50 entries; refine with the filters below.
admin-audit-filter-entity = Entity
admin-audit-filter-any = Any
admin-audit-filter-entity-id = Entity ID
admin-audit-filter-entity-id-placeholder = e.g. 42
admin-audit-filter-actor = Actor UUID
admin-audit-filter-actor-placeholder = e.g. 0192…
admin-audit-clear-filters = Clear filters
admin-audit-empty-title = No audit entries
admin-audit-empty-description = Either no audited entities have changed in the selected window, or the filters exclude every row.
admin-audit-by = by
admin-audit-corr = corr
admin-audit-diff-field = Field
admin-audit-diff-old = Old
admin-audit-diff-new = New
admin-audit-no-diff = No field-level diff for this entry.
admin-audit-op-created = Created
admin-audit-op-updated = Updated
admin-audit-op-deleted = Deleted
admin-audit-actor-system = System
admin-audit-actor-support = Nosdesk support
admin-audit-actor-token = API token
admin-audit-actor-anonymous = Anonymous
admin-audit-col-event = Event
admin-audit-col-actor = Actor
admin-audit-col-target = Target
admin-audit-col-time = Time
admin-audit-source-field = Source
admin-audit-actor-any = Any actor
admin-audit-redacted = [redacted]
admin-audit-col-details = Details
admin-audit-copy = Copy
admin-audit-live-count = { $count ->
    [one] { $count } event
   *[other] { $count } events
}
admin-audit-live-loaded = { $count ->
    [one] { $count } more event loaded
   *[other] { $count } more events loaded
}
admin-audit-day-today = Today
admin-audit-day-yesterday = Yesterday
admin-audit-empty-filtered-title = No matching events
admin-audit-empty-filtered-description = No events match these filters. Try clearing or broadening them.
admin-audit-load-more = Load more
admin-audit-loading-more = Loading…
admin-audit-error-load = Failed to load audit log
admin-audit-error-load-more = Failed to load more audit log entries
admin-audit-tier-all = All
admin-audit-tier-app = App
admin-audit-tier-auth = Auth
admin-audit-tier-change = Changes
admin-audit-filter-event = Event type
admin-audit-filter-event-placeholder = e.g. auth.
admin-audit-filter-severity = Severity
admin-audit-severity-any = Any
admin-audit-export = Export JSON
admin-audit-exporting = Exporting…
admin-audit-payload = Payload
admin-audit-target = Target
admin-audit-source-ip = Source IP
admin-audit-source-tier1 = App
admin-audit-source-tier2 = Auth
admin-audit-source-tier3 = Change

# Admin: email suppression list (EmailSuppressionsView).
admin-suppressions-title = Email suppression list
admin-suppressions-description = Addresses we won't attempt to deliver to. Hard bounces (5xx SMTP / 5.x.x enhanced status) land here automatically; add manually for compliance or complaint-driven blocks. Soft bounces (4xx, transient) never auto-suppress.
admin-suppressions-count-singular = suppression
admin-suppressions-count-plural = suppressions
admin-suppressions-add-title = Add a suppression
admin-suppressions-add-email-placeholder = user@example.com
admin-suppressions-add-note-placeholder = Optional note (compliance request, etc.)
admin-suppressions-adding = Adding…
admin-suppressions-add = Add
admin-suppressions-empty-title = No suppressions
admin-suppressions-empty-description = Hard-bounced recipients and manually-added addresses will appear here.
admin-suppressions-bounce-count-title = Bounced { $count } times
admin-suppressions-remove = Remove
admin-suppressions-confirm-title = Remove from suppression list?
admin-suppressions-confirm-message = Future sends to this address will be attempted normally. If the original failure was a hard bounce, they'll likely fail and re-suppress.
admin-suppressions-confirm-keep = Keep suppressed
admin-suppressions-load-more = Load more
admin-suppressions-show-all = Show all
admin-suppressions-loading-more = Loading…
admin-suppressions-error-load = Failed to load suppressions
admin-suppressions-error-load-more = Failed to load more
admin-suppressions-error-add = Failed to add suppression
admin-suppressions-error-remove = Failed to remove
admin-suppressions-reason-hard-bounce = hard bounce
admin-suppressions-reason-manual = manual
admin-suppressions-erased-address = Erased address

# Admin: outbound email queue (EmailQueueView).
admin-email-queue-title = Outbound email queue
admin-email-queue-description = Durable record of every reply we've tried to send. The worker drains pending rows every few seconds; failed sends retry with exponential backoff. Use this view to investigate why a notification didn't fire.
admin-email-queue-stat-pending = Pending
admin-email-queue-stat-oldest = Oldest: { $age }
admin-email-queue-stat-sent = Sent
admin-email-queue-stat-failed = Failed (retrying)
admin-email-queue-stat-dead = Dead (no retry)
admin-email-queue-filter-status = Status
admin-email-queue-filter-ticket = Ticket number
admin-email-queue-filter-ticket-placeholder = 42
admin-email-queue-filter-domain = Recipient domain
admin-email-queue-filter-domain-placeholder = example.com
admin-email-queue-clear-filters = Clear filters
admin-email-queue-status-pending = pending
admin-email-queue-status-sending = sending
admin-email-queue-status-sent = sent
admin-email-queue-status-failed = failed
admin-email-queue-status-dead = dead
admin-email-queue-status-suppressed = suppressed
admin-email-queue-empty-title = No outbound emails
admin-email-queue-empty-description = Either no replies have been sent recently, or the filters exclude every row.
admin-email-queue-bounced = Bounced
admin-email-queue-bounced-with-diagnostic = Bounced: { $diagnostic }
admin-email-queue-bounced-no-diagnostic = Bounced (no upstream diagnostic captured)
admin-email-queue-attempts-title = { $count } attempt(s)
admin-email-queue-retry-now = Retry now
admin-email-queue-cancel = Cancel
admin-email-queue-details = Details
admin-email-queue-hide = Hide
admin-email-queue-field-recipient = Recipient
admin-email-queue-field-channel = Channel
admin-email-queue-field-ticket = Ticket
admin-email-queue-field-comment = Comment
admin-email-queue-field-next-attempt = Next attempt
admin-email-queue-field-sent-at = Sent at
admin-email-queue-field-failed-at = Failed at
admin-email-queue-field-smtp-code = SMTP code
admin-email-queue-field-last-error = Last error
admin-email-queue-field-bounced-at = Bounced at
admin-email-queue-field-bounce-recipient = Bounce recipient
admin-email-queue-field-bounce-reason = Bounce reason
admin-email-queue-load-more = Load more
admin-email-queue-show-all = Show all
admin-email-queue-loading-more = Loading…
admin-email-queue-confirm-title = Cancel queued email?
admin-email-queue-confirm-message = The email will be marked suppressed and will not be sent.
admin-email-queue-confirm-yes = Cancel send
admin-email-queue-confirm-no = Keep it
admin-email-queue-error-load = Failed to load email queue
admin-email-queue-error-load-more = Failed to load more queue entries
admin-email-queue-error-stats = Failed to load queue stats
admin-email-queue-error-retry = Retry failed
admin-email-queue-error-cancel = Cancel failed

# Admin: workflow states (WorkflowStatesView). Operators name
# their ticket states within fixed categories.
admin-workflow-states-title = Workflow
admin-workflow-states-description = Add named ticket states inside the standard workflow categories. Categories are fixed so SLA, dashboards, and automation keep working consistently across teams. New tickets land in the state marked as default.
admin-workflow-states-count-singular = state
admin-workflow-states-count-plural = states
admin-workflow-states-default-badge = Default
admin-workflow-states-make-default = Make default
admin-workflow-states-archive-title = Archive state
admin-workflow-states-archive-disabled-title = Cannot archive the default state
admin-workflow-states-archive-confirm-title = Archive state?
admin-workflow-states-archive-confirm-label = Archive
admin-workflow-states-archive-confirm = Archive "{ $name }"? Existing tickets will keep this state.
admin-workflow-states-empty-category = No states in this category.
admin-workflow-states-add-placeholder = Add state name
admin-workflow-states-add = Add
admin-workflow-states-error-name-required = Name is required
admin-workflow-states-error-load = Failed to load workflow states
admin-workflow-states-error-save = Failed to save state
admin-workflow-states-error-default = Failed to set default
admin-workflow-states-error-archive = Failed to archive state
admin-workflow-states-error-promote-first = Promote another state as default before archiving this one.
admin-workflow-states-error-create = Failed to create state
admin-workflow-states-saved = Saved
admin-workflow-states-default-flash = { $name } is now the default for new tickets
admin-workflow-states-archived-flash = { $name } archived
admin-workflow-states-archived-heading = Archived
admin-workflow-states-archived-hint = Tickets already in an archived state keep it, but no one can pick it. Restore a state to make it available again.
admin-workflow-states-restore = Restore
admin-workflow-states-restore-label = Restore { $name }
admin-workflow-states-restored-flash = { $name } is back in { $category }
admin-workflow-states-error-restore = Failed to restore state
admin-workflow-states-added-flash = { $name } added to { $category }
admin-workflow-states-sla-paused = Pauses SLA
admin-workflow-states-sla-running = Runs SLA
admin-workflow-states-sla-paused-title = Tickets in this state pause the SLA clock. Click to let it run.
admin-workflow-states-sla-running-title = Tickets in this state run the SLA clock. Click to pause it.
admin-workflow-states-sla-now-paused-flash = { $name } now pauses the SLA clock
admin-workflow-states-sla-now-running-flash = { $name } now runs the SLA clock
# The colour token "gray" draws amber; labels name what the swatch shows.
admin-workflow-states-color-slate = Slate
admin-workflow-states-color-gray = Amber
admin-workflow-states-color-blue = Blue
admin-workflow-states-color-purple = Purple
admin-workflow-states-color-green = Green
admin-workflow-states-color-subtle = Muted

# Admin: asset-kinds registry (AssetKindsView). Admins define the
# kinds of assets they track and the attributes each kind carries.
admin-asset-kinds-title = Asset kinds
admin-asset-kinds-description = Define the kinds of assets you track. Each kind has a slug (used internally), a label, and an attribute schema in the JSON Schema subset that describes the fields you want to collect when an asset of that kind is created.

# Asset groups management (agent-facing, /assets/groups)
admin-asset-groups-new = New group
admin-asset-groups-filter-all = All
admin-asset-groups-filter-active = Active
admin-asset-groups-filter-archived = Archived
admin-asset-groups-filter-empty = No groups match this filter.
admin-asset-groups-col-members = Assets
admin-asset-groups-error-load = Failed to load asset groups
admin-asset-groups-error-save = Failed to save asset group
admin-asset-groups-error-archive = Failed to archive asset group
admin-asset-groups-error-restore = Failed to restore asset group
admin-asset-groups-empty-title = No asset groups yet
admin-asset-groups-empty-description = Create a group to organize assets, then assign assets to it from their detail pages.
admin-asset-groups-member-count =
    { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
admin-asset-groups-action-edit = Edit group
admin-asset-groups-action-archive = Archive group
admin-asset-groups-action-restore = Restore
admin-asset-groups-modal-create-title = New asset group
admin-asset-groups-modal-edit-title = Edit asset group
admin-asset-groups-field-name = Name
admin-asset-groups-field-name-placeholder = e.g. Loaner pool
admin-asset-groups-field-description = Description
admin-asset-groups-field-description-placeholder = Optional
admin-asset-groups-field-color = Color
admin-asset-kinds-builtin-heading = Built-in kinds
admin-asset-kinds-builtin-description = These kinds ship with Nosdesk. You can edit the label, description, and attribute schema, but the slug stays fixed so existing assets keep resolving.
admin-asset-kinds-builtin-tag = built-in
admin-asset-kinds-custom-heading = Custom kinds
admin-asset-kinds-custom-description = Admin-defined kinds for whatever you need to track (materials, vehicles, licenses, anything). Slug is immutable once created.
admin-asset-kinds-custom-empty = No custom kinds yet. Use the form below to add one.
admin-asset-kinds-create-heading = Create a new kind
admin-asset-kinds-create-button = Create kind
admin-asset-kinds-edit = Edit
admin-asset-kinds-edit-schema = Edit
admin-asset-kinds-delete = Delete
admin-asset-kinds-save = Save
admin-asset-kinds-cancel = Cancel
admin-asset-kinds-field-slug = Slug
admin-asset-kinds-field-slug-placeholder = e.g. office_supply
admin-asset-kinds-field-label = Label
admin-asset-kinds-field-description = Description
admin-asset-kinds-field-icon = Icon name
admin-asset-kinds-field-sort-order = Sort order
admin-asset-kinds-field-category = Category
admin-asset-kinds-field-attribute-schema = Attribute schema (JSON)
admin-asset-kinds-category-it = IT device
admin-asset-kinds-category-logical = Logical (license, subscription)
admin-asset-kinds-category-physical = Physical (vehicle, equipment)
admin-asset-kinds-category-bulk = Bulk (measured by quantity + unit)
admin-asset-kinds-category-generic = Generic
admin-asset-kinds-saved = Saved

# Schema-conflict surface when an attribute_schema change would invalidate existing rows.
admin-asset-kinds-conflict-heading = { $count } existing asset(s) would no longer validate against this schema:
admin-asset-kinds-conflict-help = Fix the listed assets first, or click Force save to apply the schema change anyway. Force-saved assets stay in the database with their old attributes; the asset detail page will flag them.
admin-asset-kinds-force-save = Force save
admin-asset-kinds-created = Kind created
admin-asset-kinds-deleted = { $label } deleted
admin-asset-kinds-error-load = Failed to load asset kinds
admin-asset-kinds-error-save = Failed to save asset kind
admin-asset-kinds-error-create = Failed to create asset kind
admin-asset-kinds-error-delete = Failed to delete asset kind
admin-asset-kinds-error-slug-required = Slug is required
admin-asset-kinds-error-label-required = Label is required
admin-asset-kinds-error-bad-schema-json = Attribute schema is not valid JSON: { $error }
admin-asset-kinds-delete-confirm-title = Delete asset kind?
admin-asset-kinds-delete-confirm = Delete "{ $label }"? Any existing assets with this kind will keep the value, but you will not be able to create new ones until you add the kind back.

# Asset Kinds — additions for the list/editor split (registry
# polish pass). The list view shows builtin + custom groups with
# search + usage-aware delete; create + edit live on a dedicated
# editor route.
admin-asset-kinds-new = New kind
admin-asset-kinds-back-label = Back to asset kinds
admin-asset-kinds-search-placeholder = Search by label, slug, or description...
admin-asset-kinds-loading = Loading asset kinds...
admin-asset-kinds-empty-title = No asset kinds yet
admin-asset-kinds-empty-description = Create your first asset kind to describe what your team tracks.
admin-asset-kinds-no-matches-title = No matching kinds
admin-asset-kinds-no-matches-description = Nothing matches "{ $query }". Try a different word.
admin-asset-kinds-updated = Updated { $when }
admin-asset-kinds-delete-aria = Delete kind { $label }
admin-asset-kinds-delete-confirm-zero = Delete "{ $label }"? No assets currently use this kind.
admin-asset-kinds-delete-confirm-with-count = Delete "{ $label }"? { $count } existing asset(s) reference this kind. They will keep the slug value, but you won't be able to create new ones until the kind is added back.
admin-asset-kinds-builtin-no-delete = Built-in kinds can't be deleted
admin-asset-kinds-create-title = New asset kind
admin-asset-kinds-edit-title = Edit asset kind
admin-asset-kinds-edit-not-found = That asset kind wasn't found. It may have been deleted in another tab.
admin-asset-kinds-prettify = Prettify JSON
admin-asset-kinds-field-slug-hint = Lowercase letters, digits, and underscores. Used internally; cannot be changed once the kind exists.
admin-asset-kinds-field-slug-locked = Slug is locked after creation so existing asset rows keep resolving.
admin-asset-kinds-field-icon-hint = Optional icon name (e.g. "monitor", "phone"). Shown in the asset picker.
admin-asset-kinds-field-attribute-schema-hint = JSON Schema subset. The Builder view is the default; switch to View JSON for hand-edits.
admin-asset-kinds-view-builder = View builder
admin-asset-kinds-view-json = View JSON
asset-access-title = Requester access
asset-access-description = What people with the requester role see of this workspace's assets. Staff always see every asset.
asset-access-all = All assets
asset-access-none = None
asset-access-client = Their client's
asset-access-all-hint = Requesters see every asset, including ones they don't hold, in their app and on the asset pages.
asset-access-none-hint = Requesters see no assets at all: not the asset list, not assets linked to their tickets, and not the devices or loans on their own profile.
asset-access-client-hint = Requesters see only the assets their client owns: in the asset list, on their tickets and on their own profile. Someone in no client sees none.
asset-access-saved = Requester access saved
asset-access-save-failed = Couldn't save requester access
asset-currency-title = Currency
asset-currency-description = The currency costs are entered in by default. Each cost keeps the currency it was entered in, so changing this never changes costs already recorded.
asset-currency-not-set = Not set
asset-currency-set-hint = New costs default to { $code }.
asset-currency-suggested-hint = Not set. Until you pick one, cost fields suggest { $code }, from the workspace's default language.
asset-currency-unset-hint = Not set. Pick the currency your team pays in.
asset-currency-search-placeholder = Search currencies
asset-currency-no-matches = No currencies match
asset-currency-saved = Currency saved
asset-currency-save-failed = Couldn't save the currency

# Asset records: the catalogue names of the built-in record types, their
# fields and outcomes, and why Remove keeps an asset with records.
asset-record-type-repair = Repair
asset-record-type-inspection = Inspection
asset-record-type-preventative_maintenance = Preventative maintenance
asset-record-type-firmware_update = Firmware update
asset-record-field-repair-fault = Fault
asset-record-field-repair-offsite = Sent offsite
asset-record-field-repair-expected_return = Expected back
asset-record-field-repair-serial_received = Serial number received
asset-record-field-inspection-inspector_certificate = Inspector's certificate
asset-record-field-inspection-next_due = Next due
asset-record-field-preventative_maintenance-tasks_done = Tasks done
asset-record-field-firmware_update-from_version = From version
asset-record-field-firmware_update-to_version = To version
asset-record-outcome-repair-repaired = Repaired
asset-record-outcome-repair-replaced = Replaced
asset-record-outcome-repair-beyond_repair = Beyond repair
asset-record-outcome-repair-no_fault_found = No fault found
asset-record-outcome-inspection-passed = Passed
asset-record-outcome-inspection-passed_with_notes = Passed with notes
asset-record-outcome-inspection-failed = Failed
asset-record-outcome-preventative_maintenance-completed = Completed
asset-record-outcome-preventative_maintenance-partially_completed = Partly completed
asset-record-outcome-firmware_update-updated = Updated
asset-record-outcome-firmware_update-failed = Failed
asset-record-outcome-firmware_update-rolled_back = Rolled back
import-remove-reason-records = { $count ->
    [one] Has 1 service record
   *[other] Has { $count } service records
   }
import-remove-group-records = { $count } with service records

# Asset record types in Settings: the list, the catalogue of built-ins,
# and the editor (fields, outcomes, shared fields, asset kinds).
route-title-admin-asset-record-types = Record types
route-title-admin-asset-record-types-new = New record type
route-title-admin-asset-record-types-edit = Edit record type
admin-nav-asset-record-types-title = Asset record types
admin-nav-asset-record-types-description = The kinds of work your team records on assets, with their fields and outcomes
admin-asset-record-types-title = Asset record types
admin-asset-record-types-description = The kinds of work your team records on assets, such as repairs and inspections. Each type has its own fields and outcomes.
admin-asset-record-types-back-label = Back to admin
admin-asset-record-types-back-to-list = Back to record types
admin-asset-record-types-new = New record type
admin-asset-record-types-workspace-heading = Your record types
admin-asset-record-types-none = No record types yet. Add a built-in type below, or create your own.
admin-asset-record-types-show-archived = Show archived ({ $count })
admin-asset-record-types-builtin-tag = built-in
admin-asset-record-types-record-count = { $count ->
    [0] No records
    [one] 1 record
   *[other] { $count } records
   }
admin-asset-record-types-archived-heading = Archived
admin-asset-record-types-archived-hint = Records keep an archived type, but no one can pick it for new work. Open one to restore it.
admin-asset-record-types-archived-tag = Archived
admin-asset-record-types-catalogue-heading = Add from the catalogue
admin-asset-record-types-catalogue-hint = Built-in types, ready to use. Once added, you can rename and change one like your own; until you rename it, its name follows each person's language.
admin-asset-record-types-catalogue-outcomes = Outcomes:
admin-asset-record-types-add = Add
admin-asset-record-types-add-aria = Add { $name }
admin-asset-record-types-added = { $name } added
admin-asset-record-types-error-load = Couldn't load the record types
admin-asset-record-types-error-add = Couldn't add the record type
admin-asset-record-types-create-title = New record type
admin-asset-record-types-edit-title = Edit record type
admin-asset-record-types-not-found = This record type doesn't exist, or was deleted.
admin-asset-record-types-field-name = Name
admin-asset-record-types-field-name-builtin-hint = Leave empty to use the built-in name, shown in each person's language.
admin-asset-record-types-reset-name = Use the built-in name ({ $name })
admin-asset-record-types-field-slug = Slug
admin-asset-record-types-field-slug-hint = Lower case letters, digits and underscores. Imports and the API use it, and it can't change later.
admin-asset-record-types-field-slug-locked = The slug stays fixed so imports and the API keep finding this type.
admin-asset-record-types-field-description = Description
admin-asset-record-types-look-heading = Icon and color
admin-asset-record-types-field-icon = Icon
admin-asset-record-types-field-color = Color
admin-asset-record-types-color-add = Add a color
admin-asset-record-types-color-remove = Remove color
admin-asset-record-types-fields-heading = Fields
admin-asset-record-types-fields-hint = The details a record of this type collects. They appear in this order on the record form and in import templates.
admin-asset-record-types-fields-empty-title = No fields yet
admin-asset-record-types-fields-empty-description = Add a field to collect another detail on every record of this type.
admin-asset-record-types-fields-add = Add field
admin-asset-record-types-outcomes-heading = Outcomes
admin-asset-record-types-outcomes-hint = How the work ended. Each outcome has a category, which reports group by and which decides what the outcome does.
admin-asset-record-types-outcomes-empty = No outcomes. Records of this type won't ask how the work ended.
admin-asset-record-types-outcome-name = Name
admin-asset-record-types-outcome-name-placeholder = For example, Passed
admin-asset-record-types-outcome-category = Category
admin-asset-record-types-outcome-move-up = Move up
admin-asset-record-types-outcome-move-down = Move down
admin-asset-record-types-outcome-remove = Remove outcome
admin-asset-record-types-outcome-add = Add outcome
admin-asset-record-types-category-done = Done
admin-asset-record-types-category-done-hint = The work was done.
admin-asset-record-types-category-not_done = Not done
admin-asset-record-types-category-not_done-hint = The work wasn't finished, or the asset failed.
admin-asset-record-types-category-no_fault = No fault
admin-asset-record-types-category-no_fault-hint = Nothing was wrong, so nothing needed doing.
admin-asset-record-types-category-replaced = Replaced
admin-asset-record-types-category-replaced-hint = The asset was swapped for another, which the record can link to.
admin-asset-record-types-core-heading = Shared fields
admin-asset-record-types-core-hint = Every record type has these, so reports can compare them across types. Hide the ones this type doesn't use.
admin-asset-record-types-core-mode-hidden = Hidden
admin-asset-record-types-core-mode-optional = Optional
admin-asset-record-types-core-mode-required = Required
admin-asset-record-types-core-summary = Summary
admin-asset-record-types-core-summary-hint = A short note on what was done.
admin-asset-record-types-core-outcome = Outcome
admin-asset-record-types-core-outcome-hint = One of the outcomes above.
admin-asset-record-types-core-vendor = Vendor
admin-asset-record-types-core-vendor-hint = Who did the work: a company, or your own technician.
admin-asset-record-types-core-reference = Reference
admin-asset-record-types-core-reference-hint = A job, RMA or invoice number.
admin-asset-record-types-core-cost = Cost
admin-asset-record-types-core-cost-hint = What the work cost.
admin-asset-record-types-core-ticket = Ticket
admin-asset-record-types-core-ticket-hint = The ticket the work was for.
admin-asset-record-types-core-holder = Holder
admin-asset-record-types-core-holder-hint = Who had the asset at the time.
admin-asset-record-types-core-location = Location
admin-asset-record-types-core-location-hint = Where the asset was at the time.
admin-asset-record-types-kinds-heading = Asset kinds
admin-asset-record-types-kinds-hint = The assets that offer this type when someone adds a record.
admin-asset-record-types-kinds-all = Every kind
admin-asset-record-types-kinds-some = Chosen kinds
admin-asset-record-types-conflict-heading = { $count ->
    [one] 1 record of this type would no longer fit this change.
   *[other] { $count } records of this type would no longer fit this change.
   }
admin-asset-record-types-conflict-asset-tagged = { $name } ({ $tag })
admin-asset-record-types-conflict-help = Save anyway to keep the change: the records keep what they have, and you can fix them afterwards. Or undo the change and save again.
admin-asset-record-types-force-save = Save anyway
admin-asset-record-types-cancel = Cancel
admin-asset-record-types-save = Save
admin-asset-record-types-create = Create record type
admin-asset-record-types-created = Record type created
admin-asset-record-types-saved = Record type saved
admin-asset-record-types-archive = Archive
admin-asset-record-types-restore = Restore
admin-asset-record-types-archived = { $name } archived
admin-asset-record-types-restored = { $name } restored
admin-asset-record-types-delete = Delete
admin-asset-record-types-delete-title = Delete record type
admin-asset-record-types-delete-confirm = Delete { $name }? No records use it.
admin-asset-record-types-deleted = { $name } deleted
admin-asset-record-types-error-save = Couldn't save the record type
admin-asset-record-types-error-delete = Couldn't delete the record type
admin-asset-record-types-error-name-required = Give the record type a name.
admin-asset-record-types-error-slug-required = Give the record type a slug.
admin-asset-record-types-error-outcome-name = Give every outcome a name.
admin-asset-record-types-error-kinds = Choose at least one asset kind, or offer the type for every kind.
admin-asset-record-types-error-slug-taken = Another record type already uses that slug.
admin-asset-record-types-error-slug-reserved = That slug belongs to a built-in type. Add it from the catalogue instead.
admin-asset-record-types-error-schema-json = The fields aren't valid JSON: { $error }

# Asset Kinds — typed attribute builder (AttributeEditor +
# AttributeRow). Replaces the raw JSON textarea for the common
# cases (Text, Number, Date, Boolean, Select, Multi-select,
# Email, URL). Reference attribute types (User, Asset) ship in
# follow-up commits.
asset-kind-attribute-editor-add = Add attribute
asset-kind-attribute-editor-empty-title = No attributes yet
asset-kind-attribute-editor-empty-description = Click "Add attribute" to describe a field the asset form should collect.
asset-kind-attribute-editor-parse-error = Schema could not be parsed: { $error }. Switch to View JSON to fix it directly.
asset-kind-attribute-row-move = Position
asset-kind-attribute-row-move-up = Move up
asset-kind-attribute-row-move-down = Move down
asset-kind-attribute-row-remove = Remove attribute
asset-kind-attribute-row-name = Name
asset-kind-attribute-row-name-placeholder = e.g. serial_number
asset-kind-attribute-row-name-hint = Lowercase letters, digits, and underscores. Used as the JSON key.
asset-kind-attribute-row-name-invalid = Must be lowercase letters, digits, or underscores, and start with a letter.
asset-kind-attribute-row-kind = Type
asset-kind-attribute-row-required = Required
asset-kind-attribute-row-description = Description
asset-kind-attribute-row-description-placeholder = Optional helper text shown under the field
asset-kind-attribute-row-raw-warning = Unrecognised property shape. Edit this attribute via View JSON; the builder preserves it on save.
asset-kind-attribute-row-max-length = Max length
asset-kind-attribute-row-pattern = Pattern (regex)
asset-kind-attribute-row-pattern-hint = Optional. Use POSIX regex; e.g. ^[A-Z0-9-]+$ for uppercase + digits.
asset-kind-attribute-row-minimum = Minimum
asset-kind-attribute-row-maximum = Maximum
asset-kind-attribute-row-enum-values = Allowed values
asset-kind-attribute-row-enum-remove = Remove value { $value }
asset-kind-attribute-row-enum-add-placeholder = Type a value, press Enter
asset-kind-attribute-row-enum-empty = Add at least one allowed value.
asset-kind-attribute-kind-text = Text
asset-kind-attribute-kind-email = Email
asset-kind-attribute-kind-url = URL
asset-kind-attribute-kind-number = Number (integer)
asset-kind-attribute-kind-decimal = Decimal
asset-kind-attribute-kind-boolean = Yes / No
asset-kind-attribute-kind-date = Date
asset-kind-attribute-kind-datetime = Date and time
asset-kind-attribute-kind-select = Single choice
asset-kind-attribute-kind-multi_select = Multiple choice
asset-kind-attribute-kind-user = User reference
asset-kind-attribute-kind-asset = Asset reference
asset-kind-attribute-kind-raw = Custom (read-only)
asset-kind-attribute-user-loading = Loading users...
asset-kind-attribute-user-none = No user selected
asset-kind-attribute-user-load-error = Failed to load users
asset-kind-attribute-row-asset-scope = Scope to asset kind
asset-kind-attribute-row-asset-scope-any = Any kind
asset-kind-attribute-row-asset-scope-hint = Limits the data-entry picker to assets of the chosen kind. Leave as "Any kind" to allow references to any asset.
asset-kind-attribute-asset-loading = Loading assets...
asset-kind-attribute-asset-none = No asset selected
asset-kind-attribute-asset-load-error = Failed to load assets
asset-kind-attribute-asset-empty-for-scope = No assets of kind "{ $kind }" yet.

# Admin chrome — sidebar header, search, breadcrumb, index page
# title and copy, group labels and 19 nav items (title + blurb).
admin-back-to-dashboard = Back to dashboard
admin-heading = Administration
admin-search-placeholder = Search settings...
admin-search-empty = No settings match "{ $query }"
admin-clear-search = Clear search
admin-index-subtitle = Manage your system settings, integrations, and workspace configuration


admin-nav-groups-title = Groups
admin-nav-groups-description = Manage user groups and memberships
admin-nav-categories-title = Categories
admin-nav-categories-description = Configure ticket categories and group visibility
admin-nav-user-fields-title = User fields
admin-nav-user-fields-description = Define custom contact fields that appear on every user's profile

# User fields (admin) + user contact profile
route-title-admin-user-fields = User fields
admin-user-fields-title = User fields
admin-user-fields-description = Define the custom contact fields on every user's profile. Standard fields (name, email, phone, address, title, department) are always available; add your own here. Fields fed by directory sync are read-only.
admin-user-fields-back-label = Back to administration
admin-user-fields-saved = User fields saved
admin-user-fields-error-load = Failed to load user fields
admin-user-fields-error-save = Failed to save user fields
admin-user-fields-conflict-title = Existing values affected
admin-user-fields-conflict-message = { $count } user profile(s) have values that no longer match this schema. Save anyway? You can fix or clear the affected values afterwards.
admin-user-fields-conflict-confirm = Save anyway
user-contact-title = Contact details
user-contact-synced-badge = Synced from directory
user-contact-field-job-title = Job title
user-contact-field-organization = Organization
user-contact-field-department = Department
user-contact-no-custom-fields = No custom fields defined. Admins can add them under User fields.
user-contact-saved = Contact details saved
user-contact-error-load = Failed to load contact details
user-contact-error-save = Failed to save contact details
user-phones-title = Phone numbers
user-phones-add = Add phone
user-phones-add-placeholder = Phone number
user-phones-primary = Primary
user-phones-set-primary = Make primary
user-phones-empty = No phone numbers.
user-phones-type-work = Work
user-phones-type-mobile = Mobile
user-phones-type-other = Other
user-phones-confirm-title = Remove phone number
user-phones-confirm-message = Remove { $phone }?
user-phones-error-load = Failed to load phone numbers
user-phones-error-save = Failed to save phone number
user-phones-error-delete = Failed to remove phone number
user-addresses-title = Addresses
user-addresses-add = Add address
user-addresses-primary = Primary
user-addresses-set-primary = Make primary
user-addresses-empty = No addresses.
user-addresses-type-work = Work
user-addresses-type-home = Home
user-addresses-type-other = Other
user-addresses-field-street = Street
user-addresses-field-city = City
user-addresses-field-region = State / region
user-addresses-field-postal = Postal code
user-addresses-field-country = Country
user-addresses-confirm-title = Remove address
user-addresses-confirm-message = Remove this address?
user-addresses-error-load = Failed to load addresses
user-addresses-error-save = Failed to save address
user-addresses-error-delete = Failed to remove address
admin-nav-rules-title = Rules
admin-nav-rules-description = Steps that run on tickets, on their own or when an agent applies them
admin-nav-workflow-title = Workflow
admin-nav-workflow-description = Add named ticket states inside the standard workflow categories
admin-nav-asset-kinds-title = Asset kinds
admin-nav-asset-kinds-description = Define the kinds of assets you track and the attributes each kind carries
admin-nav-sla-title = SLA
admin-nav-sla-description = Service-level policies and working-hours calendars
admin-nav-canned-responses-title = Saved replies
admin-nav-canned-responses-description = Reusable reply templates with substituted variables
admin-nav-api-tokens-title = API tokens
admin-nav-api-tokens-description = Manage API tokens for programmatic access
admin-nav-webhooks-title = Webhooks
admin-nav-webhooks-description = Configure webhooks to send events to external services
admin-nav-plugins-title = Plugins
admin-nav-plugins-description = Manage installed plugins and integrations
admin-nav-data-import-title = Data import
admin-nav-data-import-description = Import from spreadsheets, documentation exports or another Nosdesk, and sync with a directory
admin-nav-ldap-title = LDAP / Active Directory
admin-nav-ldap-description = Sync users and groups from an LDAP or Active Directory server
admin-nav-audit-log-title = Audit log
admin-nav-audit-log-description = Forensic record of who changed what, drawn from per-table triggers
admin-nav-branding-title = Branding
admin-nav-branding-description = Customize the appearance and branding of the application
admin-nav-workspaces-title = Workspaces

# Admin: verified sending domain (EmailSendingDomainView)
route-title-admin-email-sending-domain = Sending domain
email-domain-setup-intro = Enter the address your helpdesk should send from. We'll give you one DNS record to publish.
email-domain-from-name-label = From name
email-domain-from-name-placeholder = Acme Support
email-domain-from-email-label = From address
email-domain-from-email-placeholder = support@yourcompany.com
email-domain-from-email-help = We'll sign mail for this address's domain.
email-domain-setup-button = Set up sending domain
email-domain-status-verified = Verified
email-domain-status-pending = Pending verification
email-domain-record-instructions = Add this TXT record at your DNS provider, then check verification.
email-domain-record-name-label = Record name
email-domain-record-value-label = Record value
email-domain-copy = Copy
email-domain-copied = Copied to clipboard
email-domain-dns-propagation-note = DNS changes can take a little while to propagate.
email-domain-verify-button = Check verification
email-domain-test-button = Send test email
email-domain-remove-button = Remove
email-domain-setup-success = Sending domain set up. Publish the DNS record, then verify.
email-domain-verified-success = Your sending domain is verified.
email-domain-pending-still = Not verified yet. The DNS record may still be propagating.
email-domain-removed = Sending domain removed.
email-domain-error-load = Could not load sending domain settings.
email-domain-error-setup = Could not set up the sending domain.
email-domain-error-verify = Could not verify the sending domain.
email-domain-error-test = Could not send the test email.
email-domain-error-remove = Could not remove the sending domain.
email-domain-dns-title = DNS health
email-domain-dns-description = Live check of this domain's email authentication records.
email-domain-dns-check-button = Check DNS
email-domain-dns-dkim = DKIM
email-domain-dns-dmarc = DMARC
email-domain-dns-spf = SPF
email-domain-dns-mx = MX
email-domain-error-dns-check = Could not run the DNS check.

email-mode-heading = How this workspace sends
email-mode-subtitle = Choose the address and server your helpdesk mail goes out through. Each option keeps its settings, so you can switch back at any time.
email-mode-in-use = In use
email-mode-default-title = Server default
email-mode-default-body = The SMTP server set in this server's environment.
email-mode-default-body-managed = Nosdesk sends from your workspace's built-in address.
email-mode-domain-title = Your domain
email-mode-domain-body = Send from your own address through the server's SMTP, signed with DKIM.
email-mode-domain-body-managed = Send from your own address through Nosdesk, signed with DKIM.
email-mode-relay-title = Your SMTP server
email-mode-relay-body = Send through Microsoft 365, Google Workspace, Amazon SES or any SMTP server.
email-mode-error-switch = Could not switch how this workspace sends.
email-mode-cancel = Cancel
email-default-env-note = Set by the server's operator in its environment. Change these in the .env file or Docker environment and restart.
email-default-managed-note = Mail goes out from your workspace's built-in address, delivered by Nosdesk. Customers can reply to it directly.
email-default-not-configured = The server has no SMTP settings, so nothing sends in this mode. Set the variables below, or choose another option.
email-default-env-vars = Environment variables
email-default-auth-label = Sign-in
email-default-auth-password = Username and password
email-default-auth-none = No authentication
email-default-auth-ignored = Credentials ignored on a plaintext connection
email-default-config-error = The server's SMTP settings can't be used: { $error }
email-default-use-button = Use the server default
email-default-now-active = This workspace now sends with the server default.
email-domain-setup-intro-self-hosted = Enter the address your helpdesk should send from. Mail goes through the server's SMTP settings, signed for your domain, and you publish one DNS record.
email-domain-use-button = Send from this domain
email-domain-now-active = This workspace now sends from its domain.
email-domain-pending-fallback-note = Until the domain is verified, mail goes out with the server default.
email-domain-error-from-moved = The From address is no longer on this domain. Set the domain up again to send from it.
email-domain-remove-confirm-title = Remove the sending domain?
email-domain-remove-confirm-message = Its DKIM key is deleted and the workspace goes back to the server default. Setting the domain up again needs a new DNS record.
email-domain-connect-intro = { $provider } hosts this domain's DNS and can add the record for you.
email-domain-connect-button = Connect { $provider }
email-domain-connect-manual = Or add the record yourself:
email-domain-connect-dmarc-intro = This domain has no DMARC record. { $provider } can add one that only monitors (p=none), so nothing is rejected.
email-domain-connect-dmarc-button = Add DMARC with { $provider }
email-domain-connect-verified = The record was added and your sending domain is verified.
email-domain-connect-pending = The record was added. Verification can take a few minutes while DNS updates; check again shortly.
email-domain-connect-dmarc-added = The DMARC record was added. DNS health shows it once DNS updates.
email-domain-connect-cancelled = DNS setup was cancelled. You can add the record yourself instead.
email-domain-connect-failed = Your DNS provider couldn't add the record. You can add it yourself instead.
email-domain-connect-error-start = Could not start the DNS setup.
email-domain-connect-error-return = Could not finish the DNS setup.
email-domain-connect-blocked = Another TXT record already sits at this record name. Replace it with the record below at your DNS provider; adding ours beside it would break DKIM.
email-domain-dkim-conflict = More than one TXT record is published at this record name, so receivers can't check DKIM. Delete the others so only the record below remains.
email-domain-connect-dmarc-conflict = The domain now has more than one DMARC record. Delete the extra one at your DNS provider so only one remains.
email-domain-connect-retry = Try again
email-relay-provider-label = Provider
email-relay-preset-other = Other
email-relay-preset-m365-help = The mailbox needs SMTP AUTH turned on. Microsoft turns off password sign-in for SMTP by default from the end of 2026, so check your tenant still allows it.
email-relay-preset-google-help = Sign in with the account's address and an app password (needs 2-Step Verification). For Google's IP-allowlisted relay, use smtp-relay.gmail.com and leave the username blank.
email-relay-preset-ses-help = Use your region's endpoint and the SMTP credentials from the SES console (not your AWS access keys). The From domain must be verified in SES.
email-relay-preset-mailgun-help = Use the SMTP credentials from your domain's settings. Domains in the EU region use smtp.eu.mailgun.org.
email-relay-preset-postmark-help = Use a server API token as both the username and the password.
email-relay-host-label = Server
email-relay-port-label = Port
email-relay-security-label = Security
email-relay-security-none = None
email-relay-username-label = Username
email-relay-password-label = Password
email-relay-password-stored = Stored. Leave blank to keep it.
email-relay-password-remove = Remove stored password
email-relay-password-removed = Stored password removed.
email-relay-no-username-warning = Blank sends without signing in. Your server must accept mail from this server's address.
email-relay-from-help = Your SMTP server must allow sending as this address.
email-relay-port-465-needs-tls = Port 465 needs TLS. Use 587 for STARTTLS.
email-relay-port-587-needs-starttls = Port 587 needs STARTTLS. Use 465 for TLS.
email-relay-port-25-warning = Port 25 is for server-to-server relay and is often blocked. Prefer 587 or 465.
email-relay-plaintext-warning = Without security, the password and mail cross the network unencrypted. Use only for a relay on a trusted network.
email-relay-test-and-use = Test and use
email-relay-test-and-save = Test and save
email-relay-test-only = Send test only
email-relay-test-note = Tests send one message to you.
email-relay-save-anyway = Save anyway
email-relay-saved = SMTP server saved.
email-relay-now-active = This workspace now sends through your SMTP server.
email-relay-error-save = Could not save the SMTP server.
email-relay-error-host = Enter a server name like smtp.example.com, without a port or https://.
email-relay-error-port = Enter a port between 1 and 65535.
email-relay-error-port-security = This port and security setting do not work together.
email-relay-error-from = Enter a valid From address.
email-relay-error-password-required = Enter the password. The stored one is only used for the saved server and username.
email-relay-error-rate-limited = Too many tests. Wait a few minutes and try again.
email-relay-dns-description = Live check of the From domain. Its SPF record should include your provider.
email-test-heading = Test sending
email-test-description = Sends a test message to you with whatever this workspace uses now.
email-test-ok-title = Accepted by the server
email-test-ok-hint = Check { $to } for the test message. Accepted means the server took it; it can still take a minute to arrive, or land in spam.
email-test-dns-title = Server not found
email-test-dns-hint = Check the server name for typos.
email-test-egress-blocked-title = Connection not allowed
email-test-egress-blocked-hint = Private and internal addresses are blocked. The server's operator can allow a host with NOSDESK_OUTBOUND_ALLOWED_HOSTS.
email-test-egress-blocked-hosted-hint = Private and internal addresses are blocked. Use your provider's public server name.
email-test-connect-title = Could not connect
email-test-connect-hint = Check the port, and that outbound connections on it are allowed.
email-test-tls-title = Secure connection failed
email-test-tls-hint = Check the security setting matches the port: STARTTLS on 587, TLS on 465.
email-test-auth-title = Sign-in refused
email-test-auth-hint = Check the username and password. Many providers need an app password, or SMTP sign-in turned on for the mailbox.
email-test-rejected-title = Message refused
email-test-rejected-hint = The server may not allow sending from this From address.
email-test-timeout-title = No answer in time
email-test-timeout-hint = Check the port, and any firewall between the two servers.
email-test-incomplete-title = Nothing to send with
email-test-incomplete-hint = This workspace has no working sending setup yet.
email-test-invalid-title = Settings incomplete
email-test-invalid-hint = Check the fields above.
email-test-unknown-title = The test failed
email-test-unknown-hint = The server's reply is below.

imap-preset-google-help = Turn on IMAP in Gmail's settings, then sign in with an app password (needs 2-Step Verification).
imap-preset-m365-help = Microsoft 365 no longer accepts passwords over IMAP, so its mailboxes can't be checked this way. Forward the mailbox to a workspace address instead.
imap-preset-m365-forwarding-link = Set up forwarding
imap-test-ok-title = Signed in
imap-test-ok-hint = The server accepted the sign-in and the mailbox opened.
imap-test-dns-title = Server not found
imap-test-dns-hint = Check the server name for typos.
imap-test-egress-blocked-title = Connection not allowed
imap-test-connect-title = Could not connect
imap-test-connect-hint = Check the port (usually 993), and that outbound connections on it are allowed.
imap-test-tls-title = Secure connection failed
imap-test-tls-hint = The server must offer TLS on this port. Most use 993.
imap-test-auth-title = Sign-in refused
imap-test-auth-hint = Check the username and password. Many providers need an app password, and IMAP turned on for the mailbox.
imap-test-mailbox-title = Mailbox not found
imap-test-mailbox-hint = Check the mailbox name. Most servers use INBOX.
imap-test-timeout-title = No answer in time
imap-test-timeout-hint = Check the port, and any firewall between the two servers.
imap-test-invalid-title = Settings incomplete
imap-test-invalid-hint = Check the fields above.
imap-test-unknown-title = The test failed
imap-test-unknown-hint = The server's reply is below.
admin-nav-workspaces-description = Create, archive, and manage tenant workspaces and their members.

# Admin: Workspaces (AdminWorkspacesView). Tenant lifecycle —
# create, rename, archive, restore, hard-delete.
admin-workspaces-title = Workspaces
admin-workspaces-description = Create and manage tenant workspaces. Slugs are permanent identifiers; archive a workspace before permanently deleting it.
admin-workspaces-create = New workspace
admin-workspaces-community-cap = This self-hosted deployment is limited to { $max } workspace. A license lifts the limit.
admin-workspaces-include-archived = Include archived
admin-workspaces-loading = Loading workspaces…
admin-workspaces-error-load = Failed to load workspaces
admin-workspaces-col-slug = Slug
admin-workspaces-col-name = Name
admin-workspaces-col-plan = Plan
admin-workspaces-col-domain = Custom domain
admin-workspaces-col-status = Status
admin-workspaces-col-members = Members
admin-workspaces-status-active = Active
admin-workspaces-status-archived = Archived
admin-workspaces-domain-none = —
admin-workspaces-members-link = Manage
admin-workspaces-action-rename = Rename
admin-workspaces-archive = Archive
admin-workspaces-restore = Restore
admin-workspaces-delete = Permanently delete
admin-workspaces-delete-not-archived-hint = Archive this workspace before permanent deletion
admin-workspaces-modal-create-title = Create workspace
admin-workspaces-modal-rename-title = Rename workspace
admin-workspaces-field-slug = Slug
admin-workspaces-field-slug-placeholder = e.g. acme-corp
admin-workspaces-field-slug-hint = Lowercase letters, numbers, and hyphens. Cannot be changed later.
admin-workspaces-field-name = Display name
admin-workspaces-field-name-placeholder = Acme Corporation
admin-workspaces-rename-slug-note = Slug { $slug } cannot be changed.
admin-workspaces-rename-submit = Save name
admin-workspaces-cancel = Cancel
admin-workspaces-created-success = Workspace { $slug } created
admin-workspaces-error-create = Failed to create workspace
admin-workspaces-error-archive = Failed to archive workspace
admin-workspaces-error-restore = Failed to restore workspace
admin-workspaces-error-rename = Failed to rename workspace
admin-workspaces-error-delete = Failed to permanently delete workspace
admin-workspaces-error-slug-required = Slug is required
admin-workspaces-error-name-required = Name is required
admin-workspaces-archive-confirm-title = Archive workspace?
admin-workspaces-archive-confirm-message = Archive { $name }? Members lose access until you restore it. You can permanently delete it after archiving.
admin-workspaces-archive-confirm-label = Archive
admin-workspaces-delete-title = Permanently delete workspace?
admin-workspaces-delete-message = Permanently delete { $name } and all of its data? This cannot be undone.
admin-workspaces-delete-confirm = Permanently delete
admin-workspaces-delete-type-label = Type { $slug } to confirm

empty-workspaces-title = No workspaces yet
empty-workspaces-description = Create a workspace to onboard a new tenant.

# Admin: Workspace members (AdminWorkspaceMembersView).
admin-workspace-members-title = Members
admin-workspace-members-back = Back to workspaces
admin-workspace-members-workspace-label = { $name } ({ $slug })
admin-workspace-members-workspace-fallback = Workspace #{ $id }
admin-workspace-members-description = Invite users and manage their roles in this workspace.
admin-workspace-members-loading = Loading members…
admin-workspace-members-error-load = Failed to load members
admin-workspace-members-archived-notice = This workspace is archived. Restore it before adding new members.
admin-workspace-members-invite-heading = Add member
admin-workspace-members-invite-user-label = User
admin-workspace-members-invite-user-placeholder = Search by name or email…
admin-workspace-members-invite-role-label = Role
admin-workspace-members-invite-submit = Add member
admin-workspace-members-col-user = User
admin-workspace-members-col-role = Role
admin-workspace-members-col-invited = Invited
admin-workspace-members-col-accepted = Accepted
admin-workspace-members-accepted-pending = Pending
admin-workspace-members-role-owner = Owner
admin-workspace-members-role-admin = Admin
admin-workspace-members-role-agent = Agent
admin-workspace-members-role-member = Member
admin-workspace-members-remove = Remove member
admin-workspace-members-remove-confirm-title = Remove member?
admin-workspace-members-remove-confirm-message = Remove { $name } from this workspace? They will lose access immediately.
admin-workspace-members-remove-confirm-label = Remove
admin-workspace-members-last-owner-hint = Promote another member to owner before changing or removing the only owner.
admin-workspace-members-error-last-owner = Cannot change or remove the only owner. Promote another member to owner first.
admin-workspace-members-error-archived = Cannot add members to an archived workspace.
admin-workspace-members-error-user-required = Select a user to invite.
admin-workspace-members-already-member = That user is already a member of this workspace.
admin-workspace-members-added-success = { $name } added to the workspace
admin-workspace-members-error-add = Failed to add member
admin-workspace-members-error-role = Failed to update role
admin-workspace-members-error-remove = Failed to remove member

empty-workspace-members-title = No members yet
empty-workspace-members-description = Use the form above to add the first member.

# Tenant self-serve workspace member management (P1.3)
route-title-workspace-members = Team
workspace-members-title = Team
workspace-members-invite = Invite teammate
workspace-members-manage-in-control-plane = Manage staff on your Nosdesk account
workspace-members-staff-role-hint = Their role is a seat in your Nosdesk account. Change it there.
workspace-members-empty-description = Invite teammates to collaborate in this workspace.
workspace-members-error-forbidden = You can only manage agents and members. Managing admins or owners requires the owner role.
workspace-members-you = (you)
workspace-members-search-placeholder = Search teammates…
workspace-members-col-status = Status
workspace-members-col-joined = Joined
workspace-members-status-active = Active
workspace-members-invited-label = Invited
workspace-members-role-trigger = Change the role for { $name } (currently { $role })
workspace-members-empty-search-title = No teammates match
workspace-members-empty-search-description = Try a different name or email address.

admin-nav-guest-access-title = Guest access
admin-nav-guest-access-description = Control what unauthenticated visitors can see and submit
admin-nav-auth-providers-title = Sign-in providers
admin-nav-auth-providers-description = Configure SSO, Microsoft Entra, and local authentication
admin-nav-search-title = Search
admin-nav-search-description = Manage the search index and view indexing statistics
admin-nav-system-settings-title = System settings
admin-nav-system-settings-description = Manage storage, cleanup stale files, and system maintenance
admin-nav-backup-restore-title = Backup and restore
admin-nav-backup-restore-description = Export and restore system data and attachments

# Admin: System Settings (SystemSettingsView). Storage cleanup
# and system info card.
admin-system-title = System settings
admin-system-storage-title = Storage management
admin-system-storage-description = Remove old user profile images and avatars that are no longer needed to free up disk space.
admin-system-storage-clean = Clean up
admin-system-storage-cleaning = Cleaning...
admin-system-storage-confirm-title = Clean up stale images?
admin-system-storage-confirm-message = This action cannot be undone.
admin-system-storage-confirm-label = Clean up
admin-system-cleanup-success = Cleanup complete
admin-system-cleanup-failed = Cleanup failed
admin-system-cleanup-stat-avatars = Avatars:
admin-system-cleanup-stat-banners = Banners:
admin-system-cleanup-stat-thumbnails = Thumbnails:
admin-system-cleanup-stat-checked = Checked:
admin-system-cleanup-stat-errors = Errors:
admin-system-cleanup-view-errors = View Errors ({ $count })
admin-system-cleanup-error-unexpected = An unexpected error occurred while cleaning up images

# Admin: System Settings. Avatar thumbnail regeneration. Rebuilds
# thumbnails missing on disk or unset in the database (e.g. after a
# restore, which doesn't ship thumbnails). Idempotent and safe to run.
admin-system-thumbnails-title = Profile image thumbnails
admin-system-thumbnails-description = Rebuild avatar thumbnails that are missing or out of date. Restores omit thumbnails to save space, so run this if profile images look broken after a restore. Safe to run anytime; it only regenerates what is missing.
admin-system-thumbnails-action = Regenerate
admin-system-thumbnails-running = Regenerating...
admin-system-thumbnails-success = Thumbnails regenerated
admin-system-thumbnails-failed = Regeneration failed
admin-system-thumbnails-stat-checked = Checked:
admin-system-thumbnails-stat-regenerated = Regenerated:
admin-system-thumbnails-stat-failed = Failed:
admin-system-thumbnails-error-unexpected = An unexpected error occurred while regenerating thumbnails

# Admin: Search Index Management (SearchManagementView).
admin-search-mgmt-title = Search index management
admin-search-mgmt-description = Manage the full-text search index for tickets, documentation, assets, and users.
admin-search-mgmt-stats-title = Index statistics
admin-search-mgmt-refresh = Refresh
admin-search-mgmt-stats-loading = Loading search index stats
admin-search-mgmt-total-documents = Total documents
admin-search-mgmt-index-size = Index size
admin-search-mgmt-status = Status
admin-search-mgmt-status-rebuilding = Rebuilding
admin-search-mgmt-status-ready = Ready
admin-search-mgmt-entity-types = Entity types
admin-search-mgmt-stats-error = Failed to fetch search index statistics
admin-search-mgmt-rebuild-title = Rebuild search index
admin-search-mgmt-rebuild-description = Rebuilds the entire search index from the database. Re-indexes all tickets, comments, documentation pages, attachments, assets, and users. Use this if search results are missing or outdated.
admin-search-mgmt-rebuild = Rebuild index
admin-search-mgmt-rebuilding = Rebuilding...
admin-search-mgmt-rebuild-success = Index rebuilt
admin-search-mgmt-rebuild-failed = Rebuild failed
admin-search-mgmt-rebuild-stat-tickets = Tickets:
admin-search-mgmt-rebuild-stat-comments = Comments:
admin-search-mgmt-rebuild-stat-docs = Docs:
admin-search-mgmt-rebuild-stat-attachments = Attachments:
admin-search-mgmt-rebuild-stat-devices = Assets:
admin-search-mgmt-rebuild-stat-users = Users:
admin-search-mgmt-rebuild-stat-projects = Projects:
admin-search-mgmt-rebuild-stat-total = Total:
admin-search-mgmt-rebuild-confirm-title = Rebuild the search index?
admin-search-mgmt-rebuild-confirm-message = This may take a few moments depending on the amount of data.
admin-search-mgmt-rebuild-confirm-label = Rebuild
admin-search-mgmt-rebuild-error-unexpected = An unexpected error occurred while rebuilding the index

# Admin: Email Configuration (EmailSettingsView). Read-only view
# of SMTP env vars plus a "send test" form.
# Hosted only: shown instead of the platform SMTP relay (Nosdesk-managed infra).
# Email delivery: the consolidated outbound-email admin page + its nav group.
admin-nav-email-delivery-title = Email delivery
admin-nav-email-delivery-description = Sending identity, domain, and delivery activity
route-title-admin-email-delivery = Email delivery
admin-email-delivery-title = Email delivery
admin-email-delivery-description = How this workspace sends email, and how delivery is going.
admin-email-delivery-tab-setup = Setup
admin-email-delivery-tab-activity = Activity
# Channels list (inbound sources) + the add-channel type picker.
admin-nav-channels-title = Channels
admin-nav-channels-description = Inbound sources that become tickets
route-title-admin-channels = Channels
admin-channels-list-title = Channels
admin-channels-list-description = Inbound sources that turn messages into tickets.
admin-channels-add = Add channel
admin-channels-add-prompt = Choose a channel type
admin-channels-type-email-imap = Email (IMAP)
admin-channels-type-email-imap-description = Poll a mailbox and turn messages into tickets
admin-channels-type-email-managed = Workspace email address
admin-channels-type-email-managed-description = Your built-in support address; receives customer email and sends your replies
admin-channels-type-email-forward = Email forwarding
admin-channels-type-email-forward-description = Forward your support inbox to an address we generate; no credentials
admin-channels-forwarding-title = Email forwarding
admin-channels-forwarding-description = Forward your support mailbox to a generated address and new mail becomes tickets. No mailbox credentials needed.
admin-channels-forwarding-not-enabled = Email forwarding is not available on this instance.
admin-channels-forwarding-create-heading = Set up forwarding
admin-channels-forwarding-create-description = Create the channel to generate your forwarding address.
admin-channels-forwarding-name-placeholder = Channel name (optional)
admin-channels-forwarding-default-name = Email forwarding
admin-channels-forwarding-create-button = Create forwarding address
admin-channels-forwarding-creating = Creating...
admin-channels-forwarding-error-create = Failed to create the forwarding channel
admin-channels-forwarding-address-heading = Your forwarding address
admin-channels-forwarding-address-description = Forward your support mailbox to this address.
admin-channels-forwarding-copy = Copy
admin-channels-forwarding-copied = Copied
admin-channels-forwarding-instructions-heading = How to forward
admin-channels-forwarding-instructions-body = In your mail provider, add a rule that forwards your support inbox to the address above. New messages then arrive as tickets.
admin-channels-held-heading = Our own mail, sent back
admin-channels-held-description = These messages came back to this channel from an address we send from, or carry the mark our own mail carries, so nothing was created for them. That usually means a mailbox forwards our mail back here. Process one anyway if it is real mail.
admin-channels-held-process = Process anyway
admin-channels-held-no-subject = (no subject)
admin-channels-held-no-sender = (no sender)
admin-channels-held-reason-origin-marker = Sent by this workspace
admin-channels-held-reason-own-address = From our sending address
admin-channels-held-reason-own-address-dmarc-fail = Forged from our sending address
admin-channels-held-reason-claims-account = A forwarder names a staff member or verified account
admin-channels-held-result-ticket = Opened ticket #{ $number }.
admin-channels-held-result-reply = Added as a reply on ticket #{ $number }.
admin-channels-held-result-nothing = Processed; nothing was created.
admin-channels-held-error = Could not process the message
admin-nav-unrouted-inbound-title = Unrouted inbound
admin-nav-unrouted-inbound-description = Forwarded mail that matched no address
admin-nav-bug-reports-title = Feedback
admin-nav-bug-reports-description = Problem reports, feature requests and requests for help from the Help page
route-title-admin-bug-reports = Feedback
admin-bug-reports-title = Feedback
admin-bug-reports-description = What people send from the Help page, newest first, across every workspace. Answer one to set its state; the person sees it in Your requests and gets the answer by email.
admin-bug-reports-forbidden = This view is available to platform operators only.
admin-bug-reports-error-load = Failed to load feedback
admin-bug-reports-empty-title = Nothing here
admin-bug-reports-empty-description = Problem reports, feature requests and requests for help from the Help page will appear here.
admin-bug-reports-anonymous = anon
admin-bug-reports-filter-label = Show
admin-bug-reports-filter-all = All
admin-bug-reports-filter-unread = Not read yet
admin-bug-reports-workspace = Workspace { $id }
admin-bug-reports-answered = Answer: { $answer }
admin-bug-reports-answer = Answer
admin-bug-reports-answer-title = Answer this request
admin-bug-reports-answer-state = State
admin-bug-reports-answer-text = Answer
admin-bug-reports-answer-hint = The person who sent it sees the state and answer in Your requests, and gets the answer by email.
admin-bug-reports-answer-needs-state = Set the state to answered, planned, shipped or declined to write an answer.
admin-bug-reports-answer-link = Link
admin-bug-reports-answer-release = Release
admin-bug-reports-answer-save = Save
admin-bug-reports-answer-error = Couldn't save the answer.
admin-bug-reports-send-to-nosdesk = Send to Nosdesk
admin-bug-reports-send-to-nosdesk-hint = Send to Nosdesk opens a new public issue on GitHub with the request's words and your Nosdesk version, nothing else. Read it, then post it under your own account. This server sends nothing.
admin-unrouted-title = Unrouted inbound mail
admin-unrouted-description = Forwarded mail that passed spam and virus scans but matched no active forwarding address, usually a mistyped or stale forward target.
admin-unrouted-count-label = in the last 7 days
admin-unrouted-empty-title = Nothing unrouted
admin-unrouted-empty-description = All forwarded mail has matched an address. A misconfigured forward would show up here.
admin-unrouted-col-recipient = Sent to
admin-unrouted-col-from = From
admin-unrouted-col-subject = Subject
admin-unrouted-col-received = Received
admin-unrouted-no-sender = (no sender)
admin-unrouted-no-subject = (no subject)
admin-unrouted-error-load = Failed to load unrouted mail
admin-channels-status-active = Active
admin-channels-status-disabled = Disabled
admin-channels-status-error = Error
admin-channels-empty-title = No channels yet
admin-channels-empty-description = Add a channel to start turning inbound messages into tickets.

# Admin: Guest Access (GuestAccessSettingsView). Public-feature
# toggles and public-form submission policy.
admin-guest-title = Guest access
admin-guest-description = Control what unauthenticated visitors can see and submit. All features are disabled by default.
admin-guest-loading = Loading guest settings...
admin-guest-features-title = Public features
admin-guest-toggle-tickets-label = Accept guest ticket submissions
admin-guest-toggle-tickets-description = Shows a public ticket form at { $url }.
admin-guest-toggle-public-docs-label = Public documentation
admin-guest-toggle-public-docs-description = Exposes pages marked 'public' at { $url } without requiring login.
admin-guest-toggle-kb-search-label = Public knowledge base search
admin-guest-toggle-kb-search-description = Search over public documentation. Requires 'Public documentation' on.
admin-guest-toggle-help-label = Self-service help page
admin-guest-toggle-help-description = A help page at { $url } with links to password reset and ticket submission.
admin-guest-toggle-share-domain-label = Share requests within an organisation
admin-guest-toggle-share-domain-description = Requesters also see, but can't reply to, requests from colleagues at the same verified email domain. Requests raised by staff aren't shared unless you include them below. Addresses at gmail.com, outlook.com and other free-mail providers never share.
admin-guest-toggle-share-staff-label = Include requests raised by staff
admin-guest-toggle-share-staff-description = Also share requests that agents and admins raised under their own name. Off by default.
admin-guest-org-domains-label = Organisation email domains
admin-guest-org-domains-description = When someone at one of these domains copies a colleague at the same domain on an email, that colleague sees the request in full. Your sign-in provider's domains count too. Personal email providers can't be listed.
admin-guest-org-domains-placeholder = example.com
admin-guest-org-domains-hint = One domain per line.
admin-guest-org-domains-sign-in = Already counted from your sign-in provider: { $domains }
admin-guest-submissions-title = Guest ticket submissions
admin-guest-submissions-description = Behavior for tickets submitted through the public form.
admin-guest-toggle-email-verification-label = Require email confirmation
admin-guest-toggle-email-verification-description = Hold submissions until the requester confirms via email. Also gives them portal access.
admin-guest-toggle-attachments-label = Allow attachments
admin-guest-toggle-attachments-description = Submitters can attach images, PDFs, and text/log files (≤10MB each, up to 5 per ticket).
admin-guest-default-priority-label = Default priority
admin-guest-default-priority-hint = Applied to every guest submission. Agents can re-triage after.
admin-guest-intro-message-label = Intro message
admin-guest-intro-message-optional = (optional)
admin-guest-intro-message-placeholder = e.g. We reply within one business day, Monday to Friday. For urgent outages, call 555-1234.
admin-guest-intro-message-hint = Shown above the public submit form. A good place to say how soon you reply. Plain text, line breaks preserved.
admin-guest-intro-message-count = { $count } / 500
admin-guest-rate-limit-label = Rate limit
admin-guest-rate-limit-suffix = per IP / hour
admin-guest-rate-limit-hint = Lower this if you see spam from shared IPs.
admin-guest-unsaved = Unsaved changes
admin-guest-save = Save settings
admin-guest-saving = Saving...
admin-guest-error-load = Failed to load guest settings
admin-guest-error-save = Failed to save guest settings
admin-guest-saved = Guest access settings saved

# Admin: Data Import hub (DataImportView). Landing page with
# tiles for the available import sources.
admin-data-import-title = Data import
admin-data-import-description = Bring data in from another tool once, or keep it in sync with a directory.
admin-data-import-notice = Imports can notify the people they affect. Spreadsheet imports and directory syncs update records that match; documentation and Nosdesk imports only add.
admin-data-import-group-once = Import once
admin-data-import-group-sync = Keep in sync
admin-data-import-status-available = Available
admin-data-import-status-coming-soon = Coming soon
admin-data-import-status-beta = Beta
admin-data-import-status-new = New
admin-data-import-docs-title = Documentation
admin-data-import-docs-description = Markdown files, or an export from BookStack, Confluence, Notion, Obsidian, GitBook or Nosdesk.
admin-data-import-microsoft-title = Microsoft Entra ID
admin-data-import-microsoft-description = Users, groups and devices from Microsoft Entra ID.
admin-data-import-csv-title = Spreadsheet
admin-data-import-csv-description = Assets, users, tickets and sites from a .csv or .xlsx file.
admin-data-import-ad-title = LDAP / Active Directory
admin-data-import-ad-description = Users and groups from Active Directory or another LDAP directory.

# Admin: Authentication Providers (AuthProvidersView).
admin-auth-providers-title = Sign-in providers
admin-auth-providers-env-notice-prefix = Authentication providers are configured through environment variables in your
admin-auth-providers-env-notice-suffix = file. Use the "Validate Config" button to check if each provider is properly configured.
admin-auth-providers-loading = Loading providers...
admin-auth-providers-default-badge = Default
admin-auth-providers-configured = Configured
admin-auth-providers-not-configured = Not configured
admin-auth-providers-enabled = Enabled
admin-auth-providers-client-id = Client ID
admin-auth-providers-tenant-id = Tenant ID
admin-auth-providers-redirect-uri = Redirect URI
admin-auth-providers-secret = Secret
admin-auth-providers-secret-not-set = Not set
admin-auth-providers-env-label = Env:
admin-auth-providers-empty-title = No authentication providers found
admin-auth-providers-empty-description = Configure authentication providers in your environment variables
admin-auth-providers-error-load = Failed to load authentication providers
admin-auth-providers-error-validate = Configuration validation failed

# Admin: API Tokens (ApiTokensView). Create, view, and revoke
# tokens that act-as a specific user.
admin-api-tokens-title = API tokens
admin-api-tokens-description = Manage API tokens for programmatic access
admin-api-tokens-create = Create token
admin-api-tokens-create-short = Create
admin-api-tokens-loading = Loading tokens...
admin-api-tokens-active-heading = Active tokens
admin-api-tokens-revoked-heading = Revoked tokens
admin-api-tokens-user-prefix = User:
admin-api-tokens-created-prefix = Created { $when }
admin-api-tokens-expires-prefix = Expires { $when }
admin-api-tokens-no-expiration = No expiration
admin-api-tokens-last-used-label = Last used:
admin-api-tokens-last-used-never = Never
admin-api-tokens-revoked-prefix = Revoked { $when }
admin-api-tokens-revoke-title = Revoke token
admin-api-tokens-error-load = Failed to load API tokens
admin-api-tokens-error-create = Failed to create token
admin-api-tokens-error-revoke = Failed to revoke token
admin-api-tokens-error-name-required = Token name is required
admin-api-tokens-error-user-required = Please select a user
admin-api-tokens-revoke-success = Token revoked successfully
admin-api-tokens-modal-create-title = Create API token
admin-api-tokens-modal-name-label = Token name
admin-api-tokens-modal-name-placeholder = e.g., CI/CD Pipeline
admin-api-tokens-modal-name-hint = A descriptive name to identify this token
admin-api-tokens-modal-user-label = User (acts as)
admin-api-tokens-modal-user-placeholder = Select a user...
admin-api-tokens-modal-user-hint = The token will have the same permissions as this user
admin-api-tokens-modal-expiration-label = Expiration
admin-api-tokens-modal-no-expiration-label = No expiration
admin-api-tokens-modal-expires-days-suffix = days
admin-api-tokens-modal-expires-hint = Token will expire after { $days } days
admin-api-tokens-modal-no-expiration-warning = Tokens without expiration are less secure
admin-api-tokens-modal-cancel = Cancel
admin-api-tokens-modal-creating = Creating...
admin-api-tokens-created-title = Token created
admin-api-tokens-created-warning = Copy this token now, it won't be shown again!
admin-api-tokens-copied = Copied!
admin-api-tokens-copy-title = Copy to clipboard
admin-api-tokens-bearer-hint-prefix = Use this token with the
admin-api-tokens-bearer-hint-suffix = header
admin-api-tokens-workspace-bound = This token works only in { $workspace }. Create a separate token for another workspace.
admin-api-tokens-done = Done
admin-api-tokens-revoke-modal-title = Revoke token
admin-api-tokens-revoke-confirm-message = Are you sure you want to revoke the token "{ $name }"?
admin-api-tokens-revoke-warning = This action cannot be undone. Any systems using this token will lose access.
admin-api-tokens-revoking = Revoking...
admin-api-tokens-modal-scopes-label = Permissions
admin-api-tokens-scope-access-full = Full access
admin-api-tokens-scope-access-full-desc = Everything the selected user can do through the API.
admin-api-tokens-scope-access-read = Read-only
admin-api-tokens-scope-access-read-desc = Read every area except the audit log.
admin-api-tokens-scope-access-custom = Custom
admin-api-tokens-scope-access-custom-desc = Grant specific areas only.
admin-api-tokens-scope-level-none = None
admin-api-tokens-scope-level-read = Read
admin-api-tokens-scope-level-write = Write
admin-api-tokens-scope-level-manage = Manage
admin-api-tokens-scope-domain-tickets = Tickets
admin-api-tokens-scope-domain-assets = Assets
admin-api-tokens-scope-domain-docs = Documentation
admin-api-tokens-scope-domain-projects = Projects
admin-api-tokens-scope-domain-users = Users
admin-api-tokens-scope-domain-notifications = Notifications
admin-api-tokens-scope-domain-places = Places
admin-api-tokens-scope-domain-analytics = Analytics
admin-api-tokens-scope-domain-admin = Admin settings
admin-api-tokens-scope-domain-audit = Audit log
admin-api-tokens-mcp-access = MCP access
admin-api-tokens-mcp-endpoint = MCP endpoint
admin-api-tokens-mcp-endpoint-hint = Give an AI agent this address and a token with MCP access. Read lets it search and read; write also lets it add internal notes and change or open tickets.
admin-api-tokens-scope-mcp-desc = Lets an AI agent use this token. Not included in Full access.
admin-api-tokens-scope-custom-empty = Select at least one permission.
admin-api-tokens-scope-chip-full = Full access
admin-api-tokens-scope-chip-readonly = Read-only
admin-api-tokens-error-scopes-required = Select at least one permission for a custom token.
admin-api-tokens-modal-expires-preset-days = { $days } days
admin-api-tokens-modal-expires-preset-custom = Custom

# Admin: Canned Responses (CannedResponsesView). Reusable reply
# templates the composer picker inserts on demand. Workspace-wide
# shared library; admin-only writes. The {{variable}} allow-list
# mirrors `CANNED_RESPONSE_VARIABLES` in the backend; keep both
# sides in sync when extending.
admin-canned-responses-title = Saved replies
admin-canned-responses-description = Reusable reply templates agents can insert into the ticket composer. Substitute {"{{"}variable{"}}"} tokens at insert time.
admin-canned-responses-loading = Loading templates...
admin-canned-responses-create = New saved reply
admin-canned-responses-create-title = New saved reply
admin-canned-responses-edit-title = Edit saved reply
admin-canned-responses-create-submit = Create
admin-canned-responses-save = Save changes
admin-canned-responses-cancel = Cancel
admin-canned-responses-search-placeholder = Search by title or body...
admin-canned-responses-search-aria = Search saved replies
admin-canned-responses-column-name = Name
admin-canned-responses-column-updated = Updated
admin-canned-responses-column-inserts = Inserts
admin-canned-responses-column-inserts-title = Times inserted in the last 30 days
admin-canned-responses-delete-title = Delete template
admin-canned-responses-delete-aria = Delete template { $name }
admin-canned-responses-delete-confirm-title = Delete saved reply
admin-canned-responses-delete-confirm-message = Permanently delete "{ $name }"? Agents will no longer see it in the composer picker.
admin-canned-responses-delete-confirm-button = Delete
admin-canned-responses-empty-title = No saved replies yet
admin-canned-responses-empty-description = Create your first reply template and agents can insert it from the ticket composer with one click.
admin-canned-responses-no-matches-title = No matching templates
admin-canned-responses-no-matches-description = Nothing matches "{ $query }". Try a different word.
admin-canned-responses-field-title = Title
admin-canned-responses-field-title-placeholder = e.g. Password reset
admin-canned-responses-field-body = Body
admin-canned-responses-field-body-placeholder = Hi {"{{"}customer_name{"}}"}, ...
admin-canned-responses-field-body-hint = Supported variables: { $variables }
admin-canned-responses-warn-unknown-variables = Unknown variables: { $names }. They will appear verbatim in customer replies; correct or remove them.
admin-canned-responses-error-load = Failed to load saved replies
admin-canned-responses-error-save = Failed to save saved reply
admin-canned-responses-error-delete = Failed to delete saved reply
admin-canned-responses-error-title-required = Title is required
admin-canned-responses-error-body-required = Body is required
admin-canned-responses-error-unknown-variables = Unknown variables: { $names }. Remove or correct them before saving.
admin-canned-responses-success-created = Saved reply created
admin-canned-responses-success-updated = Saved reply saved
admin-canned-responses-success-deleted = Saved reply deleted
admin-canned-responses-browse-starters = Browse starter replies
admin-canned-responses-editor-insert-label = Insert:
admin-canned-responses-edit-back-label = Back to saved replies
admin-canned-responses-editor-variable-aria = Variable: { $name }
admin-canned-responses-editor-insert-variable-aria = Insert variable { $name }
admin-canned-responses-edit-not-found = That saved reply wasn't found. It may have been deleted in another tab.
admin-canned-responses-preview-heading = Preview
admin-canned-responses-preview-empty = Body is empty. Start typing in the editor to see the preview.
admin-canned-responses-preview-hint = Rendered with sample values. Real tickets substitute the values the picker has at insert time.
admin-canned-responses-starters-title = Start from a template
admin-canned-responses-starters-description = Pick a starter as your starting point. You can edit anything before saving.
admin-canned-responses-starters-loading = Loading starters...
admin-canned-responses-starters-error-load = Failed to load starter templates
admin-canned-responses-starters-use = Use this

# Admin: SLA (SlaAdminView). Working calendars and SLA policies
# side by side; both have inline create-forms.
admin-sla-title = SLA
admin-sla-no-calendars-hint = No calendars. Add one below — every SLA policy needs a calendar to compute its targets.
admin-sla-no-policies-hint = No SLA policies. Add one below — without a policy tickets have no SLA pill.
admin-sla-description = Working calendars and SLA policies feed the per-ticket SLA pill. Nosdesk ships with a default Mon–Fri 9–5 UTC calendar and a 4 h response / 24 h resolution policy. Edit them below, or add new entries for specific categories or priorities.
admin-sla-switch-heading = SLA timing
admin-sla-switch-label = Time tickets against SLA targets
admin-sla-switch-on-desc = Every new ticket is timed against the policies below, and agents are told when a target passes.
admin-sla-switch-off-desc = No ticket is timed and no breach is flagged. Your calendars and policies are kept for when you turn SLA on.
admin-sla-default-prompt = SLA is timing every ticket against the default 4 h and 24 h targets on a Monday to Friday 9 to 5 UTC calendar.
admin-sla-default-prompt-action = Turn off
admin-sla-turn-on-title = Turn SLA on?
admin-sla-turn-on-message = SLA will time new tickets from now. Tickets you already have stay untimed; turn SLA on for any of them from the ticket.
admin-sla-turn-on-confirm = Turn on
admin-sla-turn-off-title = Turn SLA off?
admin-sla-turn-off-message = Tickets stop being timed and no breaches are flagged. Your calendars and policies are kept. If you turn SLA back on, it times new tickets only.
admin-sla-turn-off-confirm = Turn off
admin-sla-switch-error = Couldn't change SLA. Try again.
admin-sla-loading = Loading…
admin-sla-error-load = Failed to load SLA config
admin-sla-error-create = Create failed
admin-sla-error-delete = Delete failed
admin-sla-error-update = Update failed
admin-sla-calendars-heading = Working calendars
admin-sla-policies-heading = SLA policies
admin-sla-col-name = Name
admin-sla-col-tz = TZ
admin-sla-col-default = Default
admin-sla-col-targets = Targets (working time)
admin-sla-col-matches = Matches
admin-sla-matches-none = none
admin-sla-matches-total = { $count } matched
admin-sla-matches-at-risk = { $count } at risk
admin-sla-matches-breached = { $count } breached
admin-sla-matches-at-risk-title = Tickets within 25% of their response target.
admin-sla-matches-breached-title = Tickets past their response target.
admin-sla-col-calendar = Calendar
admin-sla-default-badge = Default
admin-sla-set-default = Set default
admin-sla-delete = Delete
admin-sla-edit = Edit
admin-sla-save = Save
admin-sla-cancel = Cancel
admin-sla-delete-confirm-title = Delete?
admin-sla-calendar-delete-confirm = Delete this calendar? Policies pointing at it will need a new calendar.
admin-sla-policy-delete-confirm = Delete this policy? Tickets that currently match it will lose their SLA pill until another policy matches them. This cannot be undone.
admin-sla-new-calendar-heading = New calendar
admin-sla-new-policy-heading = New policy
admin-sla-new-calendar-button = New calendar
admin-sla-new-policy-button = New policy
admin-sla-new-calendar-title = New working calendar
admin-sla-new-policy-title = New SLA policy
admin-sla-edit-policy-title = Edit SLA policy
admin-sla-error-save = Failed to save
admin-sla-form-conditions-heading = Conditions
admin-sla-form-targets-heading = Targets
admin-sla-field-name = Name
admin-sla-field-tz = Timezone
admin-sla-field-calendar = Calendar
admin-sla-calendar-workspace-default = Workspace default
admin-sla-field-response = Response (working minutes)
admin-sla-field-resolution = Resolution (working minutes)
admin-sla-field-priority = Priority filter
admin-sla-field-category = Category filter
admin-sla-field-assignee-group = Assignee group filter
admin-sla-placeholder-name = EU support hours
admin-sla-placeholder-tz = Select a timezone
admin-sla-tz-search-placeholder = Search timezones...
admin-sla-tz-no-matches = No matching timezones
admin-sla-policy-name-placeholder = Critical incidents
admin-sla-edit-calendar-title = Edit working calendar
admin-sla-field-schedule = Working hours
admin-sla-schedule-day-mon = Mon
admin-sla-schedule-day-tue = Tue
admin-sla-schedule-day-wed = Wed
admin-sla-schedule-day-thu = Thu
admin-sla-schedule-day-fri = Fri
admin-sla-schedule-day-sat = Sat
admin-sla-schedule-day-sun = Sun
admin-sla-schedule-remove-range-aria = Remove this range
admin-sla-schedule-resize-open-aria = Drag to change open time
admin-sla-schedule-resize-close-aria = Drag to change close time
admin-sla-schedule-timeline-hint = Click an empty track to add hours; drag a bar's edges to resize, or click the bar to type a precise time.
admin-sla-schedule-edit-range-aria = Edit time range
admin-sla-field-holidays = Holidays
admin-sla-holidays-empty-hint = No holidays yet. Add a date below to mark it as non-working.
admin-sla-holiday-date = Date
admin-sla-holiday-label = Label
admin-sla-holiday-placeholder = e.g. Bank holiday
admin-sla-holiday-add = Add
admin-sla-holiday-remove-aria = Remove this holiday
admin-sla-holiday-annual = Recurs annually
admin-sla-holiday-annual-hint = Repeat the same MM-DD every year (e.g. Christmas Day).
admin-sla-holiday-annual-badge = Annual
admin-sla-holiday-import-label = Import preset:
admin-sla-holiday-import-placeholder = Choose country...
admin-sla-holiday-import-summary = { $country }: added { $added }, skipped { $skipped } (already present)

# SLA "Why this SLA?" popover, opened by clicking the pill on the
# ticket detail sidebar. Makes the compute-on-read engine's
# reasoning visible in place rather than as a separate report.
sla-explain-aria = SLA explanation
sla-explain-title = Why this SLA?
sla-explain-error = Couldn't load SLA explanation.
sla-explain-no-policy = No SLA policy matched this ticket, so no targets apply.
sla-explain-default-badge = Workspace default
sla-explain-no-filters = Matched as the workspace default (no filters set).
sla-explain-filter-priority = Priority is { $value }
sla-explain-filter-category = Category is { $name }
sla-explain-filter-group = Assignee is in { $name }
sla-explain-calendar-label = Calendar
sla-explain-targets-label = Targets
sla-explain-targets = { $response } response · { $resolution } resolution
sla-explain-state-label = Status
sla-explain-state-running = Clock running ({ $state })
sla-explain-state-paused = Clock paused ({ $state })
sla-explain-state-stopped = Clock stopped ({ $state })
sla-explain-fmt-minutes = { $n }m
sla-explain-fmt-hours = { $n }h
sla-explain-fmt-days = { $n }d

ticket-detail-sla-explain-aria = Show why this SLA was picked

# Shared DatePicker + TimePicker primitive aria copy. The segment
# names label the spinbuttons of the segmented field; the range
# variants prefix them with which end of the range they belong to.
date-picker-prev-month-aria = Previous month
date-picker-next-month-aria = Next month
date-picker-open-calendar-aria = Open calendar
date-segment-day = Day
date-segment-month = Month
date-segment-year = Year
date-segment-hour = Hour
date-segment-minute = Minute
date-segment-second = Second
date-segment-day-period = AM/PM
date-range-start-segment = Start { $segment }
date-range-end-segment = End { $segment }
admin-sla-priority-any = Any
admin-sla-category-any = Any
admin-sla-assignee-group-any = Any
admin-sla-workspace-default = Workspace default
admin-sla-field-no-sla = No SLA
admin-sla-field-no-sla-hint = Tickets this policy matches get no SLA. Scope it with a filter above to remove SLAs from a class of tickets.
admin-sla-no-sla-label = No SLA
admin-sla-field-clock-start = Clock starts
admin-sla-field-clock-start-hint = From activation: the clock starts when the ticket first becomes active, so backlog time isn't counted. From submission: the clock runs from ticket creation.
admin-sla-clock-start-activated = From activation
admin-sla-clock-start-created = From submission
admin-sla-create = Create

# Admin: Branding (BrandingSettingsView). Custom app name, primary
# color, logo (dark + optional light) and favicon uploads.
admin-branding-title = Branding
admin-branding-description = Customize the appearance and branding of the application.
admin-branding-loading = Loading branding configuration...
admin-branding-general-heading = General settings
admin-branding-app-name-label = Application name
admin-branding-app-name-placeholder = Nosdesk
admin-branding-app-name-hint = This name appears in the header and browser tab
admin-branding-primary-color-label = Primary color
admin-branding-primary-color-hint = Hex color code for accent elements (e.g., #2C80FF)
admin-branding-signature-default-label = Default email signature
admin-branding-signature-default-placeholder = Best regards, The Support Team
admin-branding-signature-default-hint = Used for agents who haven't set a personal signature. Leave blank to send replies unsigned.
admin-branding-signature-default-variables-hint = Variables (filled in per reply):
admin-branding-save = Save settings
admin-branding-saving = Saving...
admin-branding-logo-heading = Logo
admin-branding-logo-dark-label = Dark theme logo
admin-branding-logo-light-label = Light theme logo (optional)
admin-branding-logo-upload = Upload logo
admin-branding-logo-uploading = Uploading...
admin-branding-logo-remove = Remove
admin-branding-logo-formats = PNG, JPEG, or WebP. Max 2MB.
admin-branding-logo-light-hint = Used when light theme is active. Falls back to main logo.
admin-branding-favicon-heading = Favicon
admin-branding-favicon-upload = Upload favicon
admin-branding-favicon-uploading = Uploading...
admin-branding-favicon-formats = ICO or PNG. Recommended size: 32x32 or 64x64 pixels.
admin-branding-preview-heading = Preview
admin-branding-primary-color-preview = Primary color
admin-branding-configured = Custom branding configured
admin-branding-success-saved = Branding settings saved successfully
admin-branding-success-logo = Logo uploaded successfully
admin-branding-success-logo-light = Light theme logo uploaded successfully
admin-branding-success-favicon = Favicon uploaded successfully
admin-branding-success-removed = { $asset } removed successfully
admin-branding-error-load = Failed to load branding configuration
admin-branding-error-save = Failed to save branding settings
admin-branding-error-invalid-file = Invalid file
admin-branding-error-upload-logo = Failed to upload logo
admin-branding-error-upload-logo-light = Failed to upload light theme logo
admin-branding-error-upload-favicon = Failed to upload favicon
admin-branding-error-delete = Failed to delete { $asset }
admin-branding-asset-logo = Logo
admin-branding-asset-logo-light = Light theme logo
admin-branding-asset-favicon = Favicon
admin-branding-confirm-title = Remove { $asset }?
admin-branding-confirm-message = This removes the uploaded image. You can re-upload at any time, but the previous file is not recoverable.
admin-branding-confirm-remove = Remove
# Email preview on the Branding page.
admin-branding-email-heading = Email
admin-branding-email-description = The top of every email this workspace sends, and the color of its buttons.
admin-branding-email-paper-label = Color mode
admin-branding-email-light = Light
admin-branding-email-dark = Dark
admin-branding-email-frame-title = Email preview
admin-branding-email-dark-hint = Mail apps that follow dark mode, such as Apple Mail, show this version. Gmail and Outlook darken the light one themselves.
admin-branding-email-test-description = Sends this email to you through this workspace's email setup.
admin-branding-email-error-load = Couldn't load the email preview.

# Admin: Backup & Restore (BackupRestoreView). Create backup +
# optional encrypted sensitive data, recent backups list,
# documentation export, and restore-from-zip flow.
admin-backup-title = Backup and restore
admin-backup-description = Export and restore system data and attachments
admin-backup-create-heading = Create backup
admin-backup-create-description = Export all system data and attachments to a ZIP archive
admin-backup-include-sensitive-label = Include sensitive data
admin-backup-include-sensitive-description = Passwords, MFA secrets, tokens and webhook secrets, encrypted with a password. Without them, a restored instance needs password resets and new MFA setup, and its webhooks are turned off.
admin-backup-encryption-warning = Sensitive data will be encrypted. If you lose the password, the data cannot be recovered.
admin-backup-encryption-password-label = Encryption password
admin-backup-encryption-password-placeholder = Enter encryption password
admin-backup-confirm-password-label = Confirm password
admin-backup-confirm-password-placeholder = Confirm encryption password
admin-backup-passwords-no-match = Passwords do not match
admin-backup-create-button = Create backup
admin-backup-creating = Creating Backup...
admin-backup-recent-heading = Recent backups
admin-backup-refresh = Refresh
admin-backup-empty = No backups yet. Create your first backup above.
admin-backup-encrypted-badge = Encrypted
admin-backup-creating-status = Creating...
admin-backup-download-title = Download
admin-backup-delete-title = Delete
admin-backup-docs-heading = Export documentation to Markdown
admin-backup-docs-description = Export all documentation pages as markdown files in a ZIP archive
admin-backup-docs-export = Export as Markdown
admin-backup-docs-preparing = Preparing...
admin-backup-docs-error = Failed to export documentation. Please check the console for details.
admin-backup-restore-heading = Restore from backup
admin-backup-restore-description = Upload a backup file to restore system data and attachments
admin-backup-restore-dnd = Drag and drop a backup file here, or
admin-backup-restore-browse = browse to select a file
admin-backup-details-heading = Backup details
admin-backup-detail-created = Created:
admin-backup-detail-version = Version:
admin-backup-detail-files = Files:
admin-backup-detail-size = Size:
admin-backup-detail-tables = Tables:
admin-backup-warnings-heading = Warnings
admin-backup-restore-upgrade = This backup was made by Nosdesk { $from }. Restoring it upgrades its data to Nosdesk { $to }.
admin-backup-restore-from-newer = This backup was made by a newer version of Nosdesk. Upgrade this server, then restore it.
admin-backup-restore-schema-unknown = This server can't restore this backup. It restores backups made by Nosdesk 1.0.0 or later, up to this server's version.
admin-backup-restore-needs-superuser = Restoring a backup from an earlier version builds a temporary database the way a fresh install does, so the database role it runs as must be a superuser, as for a fresh install. Nothing was changed. See the backup and restore guide.
admin-backup-restore-in-progress = Another restore of this server is running. Wait for it to finish, then check the result before restoring again.
admin-backup-restore-replaced-tables = These tables were added after Nosdesk { $from }, so the backup has nothing for them. Restoring replaces their current rows, and settings in them return to their defaults:
admin-backup-decryption-password-label = Decryption password
admin-backup-decryption-password-placeholder = Enter backup encryption password
admin-backup-restore-warning = Restoring will replace existing files. This action cannot be undone.
admin-backup-restore-locked = This backup is encrypted. Enter its password to see what it holds.
admin-backup-restore-unlock = Unlock
admin-backup-restore-wrong-password = That password doesn't open this backup
admin-backup-restore-unlock-error = Couldn't open the backup
admin-backup-restore-no-credentials = This backup was taken without sensitive data, so it holds no passwords or MFA. Restoring it clears every password and MFA enrolment on this server, yours included: nobody can sign in until their password is reset. An administrator can reset one on the server with nosdesk-cli admin reset-password.
admin-backup-restore-no-credentials-confirm = I understand that everyone, me included, will need a new password
admin-backup-restore-button = Restore files
admin-backup-restoring = Restoring...
admin-backup-cancel = Cancel
admin-backup-restore-not-zip = Please select a .zip backup file
admin-backup-upload-error = Failed to upload backup file
admin-backup-restore-success = Restore completed: { $files } files restored. { $message }
admin-backup-restore-error = Restore failed. Please check the console for details.
admin-backup-delete-confirm-title = Delete this backup?
admin-backup-delete-confirm-message = The backup file will be permanently removed.
admin-backup-delete-confirm-label = Delete

# Admin: Categories (CategoriesManagementView).
admin-categories-title = Categories
admin-categories-description = Manage ticket categories and group visibility
admin-categories-new = New category
admin-categories-info = Categories with no group restrictions are visible to all users. Assign groups to restrict visibility.
admin-categories-loading = Loading categories...
admin-categories-search-placeholder = Search categories...
admin-categories-filter-all = All categories
admin-categories-filter-active = Active only
admin-categories-filter-inactive = Inactive only
admin-categories-filter-public = Public only
admin-categories-filter-restricted = Restricted only
admin-categories-sort-custom = Custom order
admin-categories-sort-name = Name
admin-categories-sort-ascending = Ascending
admin-categories-sort-descending = Descending
admin-categories-drag-handle = Drag to reorder
admin-categories-badge-public = Public
admin-categories-badge-groups = { $count ->
    [one] { $count } group
   *[other] { $count } groups
    }
admin-categories-badge-inactive = Inactive
admin-categories-groups-more = +{ $count } more
admin-categories-action-deactivate = Deactivate
admin-categories-action-activate = Activate
admin-categories-action-edit = Edit category
admin-categories-action-delete = Delete category
admin-categories-no-search-results = No categories matching "{ $query }"
admin-categories-no-filter-results = No categories match the current filter
admin-categories-empty-action = Create category
admin-categories-modal-create-title = Create category
admin-categories-modal-edit-title = Edit category
admin-categories-modal-name-label = Name
admin-categories-modal-name-placeholder = Enter category name
admin-categories-modal-description-label = Description
admin-categories-modal-description-placeholder = Optional description
admin-categories-modal-icon-label = Icon
admin-categories-modal-color-label = Color
admin-categories-modal-active-label = Active
admin-categories-modal-visibility-label = Visible to groups
admin-categories-modal-visibility-hint = (leave empty for public)
admin-categories-modal-visibility-toggle-aria = Toggle visibility for { $name }
admin-categories-modal-group-members = { $count } members
admin-categories-modal-no-groups = No groups available.
admin-categories-modal-create-groups-link = Create groups
admin-categories-modal-create-groups-suffix = first.
admin-categories-modal-cancel = Cancel
admin-categories-modal-save = Save changes
admin-categories-modal-create = Create category
admin-categories-delete-title = Delete category
admin-categories-delete-message = Are you sure you want to delete the category "{ $name }"? Tickets using this category will have their category cleared.
admin-categories-delete-cancel = Cancel
admin-categories-delete-confirm = Delete category
admin-categories-error-name-required = Category name is required
admin-categories-error-load = Failed to load categories
admin-categories-error-reorder = Failed to reorder categories
admin-categories-error-save = Failed to save category
admin-categories-error-update = Failed to update category
admin-categories-error-delete = Failed to delete category
admin-categories-success-create = Category created successfully
admin-categories-success-update = Category updated successfully
admin-categories-success-delete = Category deleted successfully

# Admin: Email channels (ChannelsEmailSettingsView).
admin-channels-email-title = Email ingestion
admin-channels-email-description = Poll a support mailbox over IMAP and turn inbound messages into tickets. Replies from agents are relayed back through the same thread.
admin-channels-email-loading = Loading channel...
admin-channels-email-status-heading = Status
admin-channels-email-status-subtitle = Live view of what the ingestion worker last did.
admin-channels-email-status-enabled = Enabled
admin-channels-email-status-disabled = Disabled
admin-channels-email-status-last-polled = Last polled
admin-channels-email-status-never = never
admin-channels-email-status-last-uid = Last seen UID
admin-channels-email-status-uid-validity = UIDVALIDITY
admin-channels-email-status-last-error = Last error
admin-channels-email-status-last-error-hint = The worker will keep retrying with exponential backoff. Fix the underlying issue and it'll clear on the next successful poll.
admin-channels-email-form-heading-edit = Configuration
admin-channels-email-form-heading-create = Connect a mailbox
admin-channels-email-form-subtitle = IMAP over TLS only. For self-hosted test servers with a self-signed cert, see the advanced toggle below.
admin-channels-email-toggle-enabled-label = Enabled
admin-channels-email-toggle-enabled-description = When off, the worker stops polling but stored config and credentials are preserved.
admin-channels-email-field-name-label = Display name
admin-channels-email-field-name-placeholder = e.g. Support Inbox
admin-channels-email-field-name-hint = Only shown in the admin UI. Customers never see it.
admin-channels-email-field-host-label = IMAP host
admin-channels-email-field-host-placeholder = imap.example.com
admin-channels-email-field-port-label = Port
admin-channels-email-field-port-hint = 993 for IMAPS. 143 requires STARTTLS (not supported yet).
admin-channels-email-field-username-label = Username
admin-channels-email-field-username-placeholder = support@example.com
admin-channels-email-field-mailbox-label = Mailbox
admin-channels-email-field-mailbox-placeholder = INBOX
admin-channels-email-field-mailbox-hint = Gmail users may want "[Gmail]/All Mail".
admin-channels-email-field-reply-domain-label = Reply domain
admin-channels-email-field-reply-domain-placeholder = example.com
admin-channels-email-field-reply-domain-hint = Used when we stamp Message-IDs on outbound replies so the customer's reply threads back to the same ticket. Usually the same domain as the username.
admin-channels-email-field-password-label = Password
admin-channels-email-field-password-keep-existing = (leave blank to keep existing)
admin-channels-email-field-password-placeholder-stored = •••••••••• (stored)
admin-channels-email-field-password-placeholder-new = App password or account password
admin-channels-email-remove-password = Remove stored password
admin-channels-email-removing-password = Removing...
admin-channels-email-advanced = Advanced
admin-channels-email-toggle-insecure-label = Skip TLS certificate verification
admin-channels-email-toggle-insecure-description = ONLY for Greenmail or self-hosted test servers with a self-signed cert. Leave off in production.
admin-channels-email-test = Test connection
admin-channels-email-testing = Testing...
admin-channels-email-delete = Delete
admin-channels-email-deleting = Deleting...
admin-channels-email-save = Save changes
admin-channels-email-saving = Saving...
admin-channels-email-create = Create channel
admin-channels-email-creating = Creating...
admin-channels-email-clear-credential-title = Remove stored password?
admin-channels-email-clear-credential-message = The worker will stop authenticating until a new one is saved.
admin-channels-email-clear-credential-confirm = Remove
admin-channels-email-delete-title = Delete this email channel?
admin-channels-email-delete-message = Tickets already opened from it stay intact, but no new messages will be ingested. This cannot be undone.
admin-channels-email-delete-confirm = Delete channel
admin-channels-email-error-load = Failed to load email channel
admin-channels-email-success-update = Channel updated
admin-channels-email-success-create = Channel created
admin-channels-email-take-over-title = Make this the workspace's address?
admin-channels-email-take-over-person = Someone in this workspace uses this address. Connecting it makes it the workspace's own address, and mail from it will be held as the workspace's own.
admin-channels-email-take-over-staff = A team member uses this address. Connecting it makes it the workspace's own address, and they will stop getting this workspace's mail there.
admin-channels-email-take-over-confirm = Connect it
admin-channels-email-success-password-removed = Password removed
admin-channels-email-success-delete = Channel deleted
admin-channels-email-auto-ack-heading = Auto-acknowledgement
admin-channels-email-auto-ack-subtitle = When a new email opens a ticket, send a brief "we got your message" reply so the customer knows it landed.
admin-channels-email-auto-ack-toggle-label = Send auto-acknowledgement
admin-channels-email-auto-ack-toggle-description = Disable if your team prefers to reply manually within minutes.
admin-channels-email-auto-ack-template-label = Custom template
admin-channels-email-auto-ack-template-placeholder = Hi {"{{"}customer_name{"}}"}, we received your message and will be in touch shortly. (ref #{"{{"}ticket_id{"}}"})
admin-channels-email-auto-ack-template-hint = Leave blank to use the localized default. Plain text only.
admin-channels-email-auto-ack-variables-hint = Variables (filled in per ticket):
admin-channels-email-auto-ack-saving = Saving…
admin-channels-email-auto-ack-save = Save auto-ack
admin-channels-email-auto-ack-success-saved = Auto-acknowledgement updated
admin-channels-email-auto-ack-elsewhere = Auto-acknowledgement is set on the Email delivery page
admin-email-auto-ack-error-save = Could not save the auto-acknowledgement. Please try again.
# Request acknowledgement: the email a requester gets when a request is filed
# through the portal, the request form or the API.
admin-requester-ack-heading = Request acknowledgement
admin-requester-ack-subtitle = When a request is filed through the portal, the request form or the API, email the requester that it arrived.
admin-requester-ack-toggle-label = Send request acknowledgement
admin-requester-ack-toggle-description = An integration can skip it for one request by sending acknowledge set to false.
admin-requester-ack-template-label = Custom message
admin-requester-ack-template-placeholder = Hi {"{{"}customer_first_name{"}}"}, we've received your request #{"{{"}ticket_id{"}}"} and will be in touch.
admin-requester-ack-template-hint = Leave blank for the built-in message, which names the request by its number. Plain text only.
admin-requester-ack-unproven-hint = A request filed through the API, or through the request form without email confirmation, may come from anyone. Until the requester confirms their address, its title shows as its number and the name is left out.
admin-requester-ack-save = Save acknowledgement
admin-requester-ack-success-saved = Request acknowledgement updated
admin-requester-ack-error-save = Could not save the request acknowledgement. Please try again.
admin-email-security-note-heading = Security note
admin-email-security-note-subtitle = Add an anti-phishing line to the end of emails from this workspace, replies included, so recipients can tell a genuine message from a spoof.
admin-email-security-note-toggle-label = Show security note
admin-email-security-note-toggle-description = Off by default. Turn it on once your sending domain and branding are set.
admin-email-security-note-template-label = Custom note
admin-email-security-note-template-placeholder = {"{{"}brand_name{"}}"} will only ever email you from {"{{"}domain{"}}"}. We will never ask for your password by email.
admin-email-security-note-template-hint = Leave blank to use the default wording. Plain text only.
admin-email-security-note-variables-hint = Variables:
admin-email-security-note-saving = Saving…
admin-email-security-note-save = Save security note
admin-email-security-note-success-saved = Security note updated
admin-email-security-note-error-save = Could not save the security note. Please try again.

# Admin: Microsoft Graph (data import)
admin-msgraph-back = Back to data import
admin-msgraph-title = Microsoft Graph
admin-msgraph-subtitle = Manage data synchronization from Microsoft 365 services
admin-msgraph-sync-action = Sync data
admin-msgraph-syncing = Syncing...
admin-msgraph-api-name = Microsoft Graph API
admin-msgraph-status-connected = Connected
admin-msgraph-status-disconnected = Not connected
admin-msgraph-status-connecting = Connecting...
admin-msgraph-status-error = Error
admin-msgraph-config-valid = Configured
admin-msgraph-config-invalid = Not configured
admin-msgraph-field-client-id = Client ID
admin-msgraph-field-tenant-id = Tenant ID
admin-msgraph-field-secret = Secret
admin-msgraph-field-not-set = Not set
admin-msgraph-secret-configured = Configured
admin-msgraph-secret-not-set = Not set
admin-msgraph-last-synced = Last synchronized:
admin-msgraph-missing-config = Missing required configuration:
admin-msgraph-env-label = Env:
admin-msgraph-progress-title = Synchronizing
admin-msgraph-progress-step = Step { $current } of { $total }
admin-msgraph-progress-status-running = running
admin-msgraph-progress-status-starting = starting
admin-msgraph-progress-status-completed = completed
admin-msgraph-progress-status-completed-with-errors = Completed with errors
admin-msgraph-progress-status-cancelling = cancelling
admin-msgraph-progress-status-cancelled = cancelled
admin-msgraph-progress-status-error = error
admin-msgraph-cancel = Cancel
admin-msgraph-monitor = Monitor
admin-msgraph-delta-badge = Delta
admin-msgraph-last-sync-title = Last synchronization
admin-msgraph-last-sync-status-completed = Completed
admin-msgraph-last-sync-status-completed-with-errors = Completed with errors
admin-msgraph-last-sync-status-error = Error
admin-msgraph-last-sync-status-cancelled = Cancelled
admin-msgraph-last-sync-type = Type
admin-msgraph-last-sync-type-delta = Delta
admin-msgraph-last-sync-type-full = Full
admin-msgraph-last-sync-started = Started
admin-msgraph-last-sync-duration = Duration
admin-msgraph-last-sync-items-processed = Items processed
admin-msgraph-last-sync-cancelled-value = Cancelled
admin-msgraph-last-sync-failed-value = Failed
admin-msgraph-modal-title = Sync data from Microsoft Graph
admin-msgraph-modal-description = Select the data entities you want to import from Microsoft Graph:
admin-msgraph-entity-users-name = Users
admin-msgraph-entity-users-description = Import user accounts and profiles from Microsoft Entra ID
admin-msgraph-entity-devices-name = Devices
admin-msgraph-entity-devices-description = Import devices registered in Microsoft Entra ID
admin-msgraph-entity-groups-name = Groups
admin-msgraph-entity-groups-description = Import security and distribution groups from Microsoft Entra ID
admin-msgraph-modal-info = Synchronization will import the latest data from Microsoft services. This may take several minutes depending on the amount of data.
admin-msgraph-results-title = Sync results
admin-msgraph-results-items = { $processed } / { $total } items
admin-msgraph-results-percent = ({ $percent }%)
admin-msgraph-results-more-errors = ... and { $count } more errors
admin-msgraph-results-total-processed = Total processed:
admin-msgraph-results-total-processed-value = { $count } items
admin-msgraph-results-total-errors = Total errors:
admin-msgraph-full-sync = Full sync
admin-msgraph-start-sync = Start sync
admin-msgraph-starting = Starting...
admin-msgraph-sync-type-users = User accounts
admin-msgraph-sync-type-profile-photos = Profile photos
admin-msgraph-sync-type-devices = Managed devices
admin-msgraph-sync-type-groups = Security groups
admin-msgraph-time-just-now = Just now
admin-msgraph-time-minutes = { $count }m ago
admin-msgraph-time-hours = { $count }h ago
admin-msgraph-time-days = { $count }d ago
admin-msgraph-duration-seconds = { $seconds }s
admin-msgraph-duration-minutes = { $minutes }m { $seconds }s
admin-msgraph-duration-hours = { $hours }h { $minutes }m
admin-msgraph-error-validate-config = Failed to validate configuration
admin-msgraph-error-fetch-status = Failed to fetch connection status
admin-msgraph-error-start-sync = Failed to start sync
admin-msgraph-error-cancel-sync = Failed to cancel sync
admin-msgraph-success-sync-started = Sync started successfully
admin-msgraph-success-cancel-requested = Sync cancellation requested

# Admin: Plugin registry (browse and install)
admin-plugins-registry-back = Installed plugins
admin-plugins-registry-title = Plugin registry
admin-plugins-registry-subtitle-before = Browse and install plugins published to
admin-plugins-registry-subtitle-after = . Signatures are verified against the Nosdesk root key before any bundle executes.
admin-plugins-registry-refresh = Refresh
admin-plugins-registry-refreshing = Refreshing
admin-plugins-registry-loading = Loading registry...
admin-plugins-registry-disabled-title = Registry sync is disabled
admin-plugins-registry-disabled-description-sideload = This instance has NOSDESK_REGISTRY_URL set to empty, so it isn't fetching the published plugin catalog. You can still sideload a signed zip.
admin-plugins-registry-disabled-description-cli = This instance has NOSDESK_REGISTRY_URL set to empty, so it isn't fetching the published plugin catalog. Use the CLI to install local-signed plugins.
admin-plugins-registry-disabled-action = Sideload signed zip
admin-plugins-registry-pending-title = Registry is syncing
admin-plugins-registry-pending-description = The instance is fetching the published plugin catalog. This usually completes within a few seconds of boot.
admin-plugins-registry-failed-title = Registry sync failed
admin-plugins-registry-failed-description = { $reason }. Retry now to fetch again, or wait for the next scheduled attempt.
admin-plugins-registry-retry-now = Retry now
admin-plugins-registry-search-label = Search plugins
admin-plugins-registry-search-placeholder = Search plugins
admin-plugins-registry-filter-aria = Filter registry
admin-plugins-registry-trust-tier = Trust tier
admin-plugins-registry-tier-official = Official
admin-plugins-registry-tier-verified = Verified
admin-plugins-registry-tier-community = Community
admin-plugins-registry-tier-local = Local
admin-plugins-registry-reset-filters = Reset filters
admin-plugins-registry-snapshot-fetched = Snapshot fetched { $relative }
admin-plugins-registry-result-count = { $filtered } of { $total } { $total ->
    [one] plugin
   *[other] plugins
   }
admin-plugins-registry-no-matches = No plugins match those filters.
admin-plugins-registry-installed-badge = Installed
admin-plugins-registry-manage = Manage
admin-plugins-registry-install = Install
admin-plugins-registry-installing = Installing...
admin-plugins-registry-sr-plugin-name = Plugin name
admin-plugins-registry-sr-publisher = Publisher
admin-plugins-registry-sr-homepage = Homepage
admin-plugins-registry-by-publisher = by { $publisher }
admin-plugins-registry-homepage-link = Homepage
admin-plugins-registry-publisher-nosdesk = Nosdesk
admin-plugins-registry-publisher-unknown = Unknown publisher
admin-plugins-registry-modal-title = Install { $name }?
admin-plugins-registry-community-warning-strong = Community plugin.
admin-plugins-registry-community-warning-body = Nosdesk does not vouch for the safety of community plugins beyond verifying the publisher's signature. Review the source before trusting it with your data.
admin-plugins-registry-field-publisher = Publisher
admin-plugins-registry-field-fingerprint = Fingerprint
admin-plugins-registry-field-version = Version
admin-plugins-registry-type-to-confirm-before = Type
admin-plugins-registry-type-to-confirm-after = to confirm
admin-plugins-registry-cancel = Cancel
admin-plugins-registry-error-load = Failed to load the registry.
admin-plugins-registry-error-refresh = Failed to retry the registry sync.
admin-plugins-registry-error-confirm-name = Type the plugin name exactly to confirm installation.
admin-plugins-registry-error-install = Install failed.
admin-plugins-registry-success-installed = Installed { $name } v{ $version }
admin-plugins-registry-relative-just-now = just now
admin-plugins-registry-relative-minutes = { $count } min ago
admin-plugins-registry-relative-hours = { $count } hr ago
admin-plugins-registry-relative-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
   }

# Admin: Webhooks (manage outbound event delivery)
admin-webhooks-title = Webhooks
admin-webhooks-subtitle = Manage webhooks for external integrations
admin-webhooks-create = Create webhook
admin-webhooks-create-short = Create
admin-webhooks-loading = Loading webhooks...
admin-webhooks-section-active = Active webhooks
admin-webhooks-section-disabled = Disabled webhooks
admin-webhooks-status-active = Active
admin-webhooks-status-warning = Warning
admin-webhooks-status-failing = Failing
admin-webhooks-status-disabled = Disabled
admin-webhooks-failure-count = { $count ->
    [one] { $count } failure
   *[other] { $count } failures
   }
admin-webhooks-meta-secret = Secret:
admin-webhooks-meta-events = { $count ->
    [one] { $count } event
   *[other] { $count } events
   }
admin-webhooks-meta-last-triggered = Last triggered: { $when }
admin-webhooks-meta-never = Never
admin-webhooks-action-send-test = Send test event
admin-webhooks-action-view-deliveries = View deliveries
admin-webhooks-action-edit = Edit webhook
admin-webhooks-action-delete = Delete webhook
admin-webhooks-modal-create-title = Create webhook
admin-webhooks-modal-edit-title = Edit webhook
admin-webhooks-modal-secret-title = Webhook created
admin-webhooks-modal-regenerate-title = Regenerate secret
admin-webhooks-modal-delete-title = Delete webhook
admin-webhooks-modal-deliveries-title = Delivery History - { $name }
admin-webhooks-form-name-label = Name
admin-webhooks-form-name-placeholder = e.g., Slack Notifications
admin-webhooks-form-url-label = Payload URL
admin-webhooks-form-url-placeholder = https://example.com/webhook
admin-webhooks-form-url-hint = POST requests will be sent to this URL
admin-webhooks-form-events-label = Events
admin-webhooks-form-events-hint = Select which events trigger this webhook
admin-webhooks-form-events-count = { $selected }/{ $total }
admin-webhooks-form-headers-label = Custom headers
admin-webhooks-form-headers-add = + Add header
admin-webhooks-form-headers-name-placeholder = Header name
admin-webhooks-form-headers-value-placeholder = Value
admin-webhooks-form-headers-empty = No custom headers
admin-webhooks-form-enabled-label = Enabled
admin-webhooks-form-enabled-description = Webhook will receive events when enabled
admin-webhooks-form-secret-label = Secret
admin-webhooks-form-secret-regenerate = Regenerate
admin-webhooks-form-cancel = Cancel
admin-webhooks-form-create = Create webhook
admin-webhooks-form-creating = Creating...
admin-webhooks-form-save = Save changes
admin-webhooks-form-saving = Saving...
admin-webhooks-secret-warning = Copy this secret now, it won't be shown again!
admin-webhooks-secret-helper-before = Use this secret to verify webhook signatures via the
admin-webhooks-secret-helper-after = header
admin-webhooks-secret-copy = Copy to clipboard
admin-webhooks-secret-copied = Copied!
admin-webhooks-secret-done = Done
admin-webhooks-regenerate-question = Are you sure you want to regenerate the secret for { $name }?
admin-webhooks-regenerate-warning = The current secret will be invalidated. You'll need to update your integration with the new secret.
admin-webhooks-regenerate-confirm = Regenerate
admin-webhooks-regenerate-running = Regenerating...
admin-webhooks-delete-question = Are you sure you want to delete the webhook { $name }?
admin-webhooks-delete-warning = This action cannot be undone. All delivery history will be lost.
admin-webhooks-delete-confirm = Delete webhook
admin-webhooks-delete-running = Deleting...
admin-webhooks-deliveries-loading = Loading deliveries...
admin-webhooks-deliveries-empty-title = No deliveries yet
admin-webhooks-deliveries-empty-description = Deliveries will appear here once events are triggered
admin-webhooks-deliveries-status-error = Error
admin-webhooks-deliveries-status-pending = Pending
admin-webhooks-deliveries-attempt = Attempt { $number }
admin-webhooks-deliveries-duration = { $ms }ms
admin-webhooks-deliveries-close = Close
admin-webhooks-error-name-required = Webhook name is required
admin-webhooks-error-url-required = URL is required
admin-webhooks-error-event-required = At least one event must be selected
admin-webhooks-error-load = Failed to load webhooks
admin-webhooks-error-create = Failed to create webhook
admin-webhooks-error-update = Failed to update webhook
admin-webhooks-error-delete = Failed to delete webhook
admin-webhooks-error-test = Failed to send test event
admin-webhooks-error-regenerate = Failed to regenerate secret
admin-webhooks-success-update = Webhook updated successfully
admin-webhooks-success-delete = Webhook deleted successfully
admin-webhooks-success-test = Test event sent to webhook
admin-webhooks-success-regenerate = Secret regenerated, check webhook deliveries for the new signature
admin-webhooks-category-tickets = Tickets
admin-webhooks-category-comments = Comments
admin-webhooks-category-attachments = Attachments
admin-webhooks-category-assets = Assets
admin-webhooks-category-projects = Projects
admin-webhooks-category-documentation = Documentation
admin-webhooks-category-users = Users
admin-webhooks-category-places = Places
admin-webhooks-event-ticket-created = Ticket created
admin-webhooks-event-ticket-updated = Ticket updated
admin-webhooks-event-ticket-deleted = Ticket deleted
admin-webhooks-event-ticket-linked = Ticket linked
admin-webhooks-event-ticket-unlinked = Ticket unlinked
admin-webhooks-event-comment-added = Comment added
admin-webhooks-event-comment-deleted = Comment deleted
admin-webhooks-event-attachment-added = Attachment added
admin-webhooks-event-attachment-deleted = Attachment deleted
admin-webhooks-event-asset-linked = Asset linked
admin-webhooks-event-asset-unlinked = Asset unlinked
admin-webhooks-event-asset-updated = Asset updated
admin-webhooks-event-project-assigned = Project assigned
admin-webhooks-event-project-unassigned = Project unassigned
admin-webhooks-event-documentation-updated = Documentation updated
admin-webhooks-event-user-created = User created
admin-webhooks-event-user-updated = User updated
admin-webhooks-event-user-deleted = User deleted
admin-webhooks-event-person-erased = Person erased
admin-webhooks-event-ticket-sla-breached = Ticket SLA breached
admin-webhooks-event-asset-created = Asset created
admin-webhooks-event-asset-deleted = Asset deleted
admin-webhooks-event-documentation-created = Documentation created

# Users list (UsersListView): people directory with role filter,
# bulk role change, and bulk delete.
user-mgmt-search-placeholder = Search users...
user-mgmt-item-label = user
user-mgmt-filter-all-roles = All roles
user-mgmt-filter-name-label = Name
user-mgmt-filter-role-label = Role
user-mgmt-filter-deleted-label = Deleted
user-mgmt-filter-deleted-on = Show deleted
user-mgmt-tab-active = Active
user-mgmt-tab-deleted = Deleted
people-tab-team = Team
people-tab-requesters = Requesters
people-add-requester-title = Add requester
people-add-requester-description = Requesters are the customers who raise tickets. They don't use a staff seat.
people-add-requester-name-label = Name
people-add-requester-name-placeholder = Jane Doe (or a company name)
people-add-requester-email-label = Email
people-add-requester-email-placeholder = jane@example.com
people-add-requester-submit = Add requester
people-add-requester-invalid = Enter a name and a valid email address.
people-add-requester-success = { $name } added as a requester.
people-add-requester-error = Could not add the requester.
user-mgmt-grouping-role = Role
user-mgmt-grouping-status = Status
user-mgmt-grouping-status-active = Active
user-mgmt-grouping-status-deleted = Deleted
user-mgmt-grouping-joined = Joined
user-mgmt-grouping-joined-this-month = Last 30 days
user-mgmt-grouping-joined-this-year = This year
user-mgmt-grouping-joined-older = Earlier
user-mgmt-role-owner = Owner
user-mgmt-role-admin = Admin
user-mgmt-role-technician = Agent
user-mgmt-role-audit_reviewer = Audit reviewer
user-mgmt-role-user = User
user-mgmt-column-user = User
user-mgmt-column-email = Email
user-mgmt-no-email = No email
user-mgmt-column-role = Role
user-mgmt-column-tickets = Tickets
user-mgmt-column-assets = Assets
user-mgmt-column-joined = Joined
user-mgmt-invite-action = Invite user
user-mgmt-mobile-tickets = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
user-mgmt-mobile-assets = { $count ->
    [one] { $count } device
   *[other] { $count } devices
   }
user-mgmt-bulk-role = Role
user-mgmt-bulk-delete = Delete
user-mgmt-bulk-delete-count = Delete { $count }
user-mgmt-bulk-delete-title = { $count ->
    [one] Delete user?
   *[other] Delete { $count } users?
}
user-mgmt-bulk-delete-message = { $count ->
    [one] Delete one user? They will be restorable for 30 days, then permanently removed.
   *[other] Delete { $count } users? They will be restorable for 30 days, then permanently removed.
}
user-mgmt-bulk-action-error = Failed to perform bulk action. Please try again.
user-mgmt-bulk-deleted = { $count ->
    [one] Deleted one user. They can be restored from Deleted for 30 days.
   *[other] Deleted { $count } users. They can be restored from Deleted for 30 days.
}
user-mgmt-bulk-skipped-admin = { $count ->
    [one] One administrator wasn't deleted. Change their role first, then delete them.
   *[other] { $count } administrators weren't deleted. Change their role first, then delete them.
}
user-mgmt-bulk-skipped-staff = { $count ->
    [one] One staff member is managed in your Nosdesk account, so they weren't deleted here.
   *[other] { $count } staff members are managed in your Nosdesk account, so they weren't deleted here.
}
user-mgmt-bulk-skipped-elsewhere = { $count ->
    [one] One person also belongs to other workspaces, so they weren't deleted. Remove them from this workspace instead.
   *[other] { $count } people also belong to other workspaces, so they weren't deleted. Remove them from this workspace instead.
}
user-mgmt-bulk-delete-failed = { $count ->
    [one] One user couldn't be deleted. Try again.
   *[other] { $count } users couldn't be deleted. Try again.
}
user-mgmt-deleted-off = Show deleted
user-mgmt-deleted-on = Hide deleted
user-mgmt-deleted-badge = Deleted
user-mgmt-deleted-purges-on = Purges on { $date }
user-mgmt-restore = Restore user
user-mgmt-restored = { $name } restored
user-mgmt-hosted-add-in-control-plane = Staff are added on your Nosdesk account, under Workspaces and then Staff.
user-mgmt-restore-error = Failed to restore user.
user-mgmt-purge-now = Permanently delete
user-mgmt-purged = { $name } permanently deleted
user-mgmt-purge-error = Failed to permanently delete user.
user-mgmt-purge-title = Permanently delete user?
user-mgmt-purge-message = Permanently delete { $name }? This skips the 30-day restore window and cannot be undone.
user-mgmt-purge-confirm = Permanently delete
user-mgmt-role-modal-title = Set role
user-mgmt-role-modal-body = { $count ->
    [one] Update role for { $count } user
   *[other] Update role for { $count } users
   }

# User profile (UserProfileView): single user detail + create-user
# form, devices/groups panels, assigned & requested ticket panes.
user-profile-document-title = { $name }'s Profile | Nosdesk
user-profile-back-to-users = Back to Users
user-profile-action-profile-settings = Profile Settings
user-profile-action-user-settings = User Settings
user-profile-action-manage-in-control-plane = Manage in Nosdesk account
user-profile-create-title = Create New User
user-profile-create-subtitle = Add a new user to your organization
user-profile-section-basic-info = Basic Information
user-profile-field-name = Full Name
user-profile-field-name-placeholder = Enter full name
user-profile-field-email = Email Address
user-profile-field-email-placeholder = user@example.com
user-profile-field-role = Role
user-profile-field-role-placeholder = Select a role
user-profile-role-user = User
user-profile-role-technician = Agent
user-profile-role-audit_reviewer = Audit reviewer
user-profile-role-admin = Admin
user-profile-field-pronouns = Pronouns
user-profile-field-pronouns-placeholder = e.g., he/him, she/her, they/them
user-profile-section-account-setup = Account Setup
user-profile-smtp-warning-title = Email not configured
user-profile-smtp-warning-body = You must set a password manually since email invitations are unavailable.
user-profile-setup-method = Setup Method
user-profile-setup-invite-title = Send invitation email
user-profile-setup-invite-body = User will receive an email with a secure link to set their own password
user-profile-setup-password-title = Set password manually
user-profile-setup-password-body = Create a password for the user now and share it with them securely
user-profile-field-password = Password
user-profile-field-password-placeholder = Minimum 8 characters
user-profile-field-confirm-password = Confirm Password
user-profile-field-confirm-password-placeholder = Re-enter password
user-profile-passwords-match = Passwords match
user-profile-passwords-no-match = Passwords do not match
user-profile-required-note = Required fields
user-profile-action-cancel = Cancel
user-profile-action-create = Create User
user-profile-action-creating = Creating...
user-profile-assets-title = Assets
user-profile-assets-empty = No assets
user-profile-loans-heading = On loan
user-profile-asset-manufacturer-unknown = Unknown
user-profile-asset-last-updated = Last updated { $when }
user-profile-groups-title = Groups
user-profile-not-found = User not found
user-profile-error-no-create-permission = You do not have permission to create users
user-profile-error-missing-id = User ID is missing
user-profile-error-password-too-short = Password must be at least 8 characters long
user-profile-error-passwords-mismatch = Passwords do not match
user-profile-error-created-no-uuid = User created but navigation failed. Please go to Users list.
user-profile-error-save-generic = Failed to save user. Please try again.
user-profile-error-load = Failed to load user profile
user-profile-relative-just-now = just now
user-profile-relative-minutes-ago = { $count ->
    [one] { $count } minute ago
   *[other] { $count } minutes ago
   }
user-profile-relative-hours-ago = { $count ->
    [one] { $count } hour ago
   *[other] { $count } hours ago
   }
user-profile-relative-days-ago = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
   }

# Groups management (GroupsManagementView): list, search/sort,
# create modal, delete confirm, and member/device/group count chips.
groups-mgmt-title = Groups
groups-mgmt-subtitle = Manage user groups and memberships
groups-mgmt-action-new = New group
groups-mgmt-action-new-short = New
groups-mgmt-loading = Loading groups...
groups-mgmt-search-placeholder = Search groups...
groups-mgmt-sort-name = Name
groups-mgmt-sort-members = Members
groups-mgmt-sort-assets = Assets
groups-mgmt-sort-created = Date added
groups-mgmt-sort-ascending = Ascending
groups-mgmt-sort-descending = Descending
groups-mgmt-chip-members = { $count ->
    [one] { $count } member
   *[other] { $count } members
   }
groups-mgmt-chip-devices = { $count ->
    [one] { $count } device
   *[other] { $count } devices
   }
groups-mgmt-chip-groups = { $count ->
    [one] { $count } group
   *[other] { $count } groups
   }
groups-mgmt-action-open-full-page = Open full page
groups-mgmt-action-delete = Delete group
groups-mgmt-no-results = No groups matching "{ $query }"
groups-mgmt-empty-action = Create group
groups-mgmt-modal-create-title = Create group
groups-mgmt-field-name = Name
groups-mgmt-field-name-placeholder = Enter group name
groups-mgmt-field-description = Description
groups-mgmt-field-description-placeholder = Optional description
groups-mgmt-field-color = Color
groups-mgmt-action-cancel = Cancel
groups-mgmt-action-create = Create group
groups-mgmt-modal-delete-title = Delete group
groups-mgmt-delete-confirm-body = Are you sure you want to delete the group <strong class="text-primary">{ $name }</strong>? This will remove all member associations but will not delete the users.
groups-mgmt-action-delete-confirm = Delete group
groups-mgmt-error-name-required = Group name is required
groups-mgmt-error-load = Failed to load groups
groups-mgmt-error-create = Failed to create group
groups-mgmt-error-delete = Failed to delete group
groups-mgmt-success-created = Group created successfully
groups-mgmt-success-deleted = Group deleted successfully

# Group detail (GroupDetailView): per-group page showing
# sync status, members, devices, and creation metadata.
group-detail-error-invalid-id = Invalid group ID
group-detail-error-load = Failed to load group details
group-detail-sync-source-microsoft = Microsoft Entra ID
group-detail-type-security = Security
group-detail-type-mail-enabled = Mail-enabled
group-detail-type-standard = Standard
group-detail-synced-from = Synced from { $source }
group-detail-action-configure = Configure
group-detail-section-information = Group Information
group-detail-field-type = Type
group-detail-field-sync-source = Sync Source
group-detail-field-last-synced = Last Synced
group-detail-field-created = Created
group-detail-field-updated = Updated
group-detail-section-members = Members
group-detail-section-devices = Assets
group-detail-no-members = No members
group-detail-no-devices = No assets
group-detail-unknown-device = Unknown asset
group-detail-not-found = Group not found

# Devices list (DevicesListView): paginated table with warranty
# filter, sortable columns, bulk delete, and mobile row layout.
assets-list-search-placeholder = Search assets...
assets-list-item-label = asset
assets-list-filter-warranty-active = Active
assets-list-filter-warranty-warning = Warning
assets-list-filter-warranty-expired = Expired
assets-list-filter-warranty-unknown = Unknown
assets-list-filter-warranty-all = All Warranties
assets-list-filter-name-label = Name
assets-list-filter-status-label = Status
assets-list-filter-warranty-label = Warranty
assets-list-filter-low-stock-label = Low stock
assets-list-filter-location-label = Location
assets-list-filter-location-count =
    { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
assets-list-filter-groups-label = Group
assets-list-filter-import-label = Import
assets-list-filter-import-fallback = An import
assets-list-filter-groups-count =
    { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
assets-list-column-device = Asset
assets-list-column-serial = Serial
assets-list-column-hostname = Hostname
assets-list-column-model = Model
assets-list-column-location = Location
assets-list-column-user = User
assets-list-column-status = Status
assets-list-column-warranty = Warranty
assets-list-columns-attributes = Attributes
assets-list-attribute-yes = Yes
assets-list-attribute-no = No
assets-list-column-borrower = Borrower
assets-list-column-status-changed = Status changed
assets-list-status-changed-from = from { $status }
assets-list-status-changed-initial = first status
assets-list-borrower-unknown = Loaned
assets-list-borrower-unknown-title = On loan to an account that no longer exists
assets-list-borrower-title = Loaned { $loaned }
assets-list-borrower-title-due = Loaned { $loaned }, due back { $due }
assets-list-user-on-loan-title = On loan to { $name }
assets-list-user-assigned-title = Assigned to { $name }
assets-list-status-changed-by = { $when } by { $name }
assets-list-status-changed-reason = Reason: { $reason }

assets-list-column-stock = Stock
assets-list-filter-low-stock-all = All stock
assets-list-filter-low-stock-on = Low stock only
assets-list-add-action = Add asset
assets-list-export-csv = Export CSV
assets-list-export-history = Export history
assets-list-export-empty = No assets to export. Add assets first, or adjust your filters.
assets-list-export-failed = Failed to export assets. Please try again.
assets-list-unassigned = Unassigned
assets-list-warranty-unknown = Unknown
assets-list-bulk-delete = Delete
# Row right-click context menu.
assets-list-context-open = Open
assets-list-context-open-new-tab = Open in new tab
assets-list-context-copy-link = Copy link
assets-list-context-copy-id = Copy asset ID
assets-list-context-rollout = Create rollout
assets-list-context-delete = Delete
assets-list-bulk-delete-count = Delete { $count }
assets-list-bulk-delete-title = { $count ->
    [one] Delete device?
   *[other] Delete { $count } devices?
}
assets-list-bulk-delete-message = { $count ->
    [one] This will permanently delete one device. This action cannot be undone.
   *[other] This will permanently delete { $count } devices. This action cannot be undone.
}
assets-list-bulk-action-error = Failed to delete assets. Please try again.

# Device detail (DeviceView): per-device page covering name, hostname,
# hardware identifiers, warranty fields, primary user, Microsoft Intune
# integration, and the unmanage / create flows.
asset-detail-back-to-ticket = Back to Ticket #{ $id }
asset-detail-back-to-devices = Go back
asset-detail-readonly = Read-only
asset-detail-sync-source-intune = Synced from Intune
asset-detail-sync-source-entra = Synced from Microsoft Entra
asset-detail-sync-source-generic = Synced from external source
asset-detail-delete-item-name = Asset
asset-detail-error-invalid-id = Invalid asset ID
asset-detail-error-load = Failed to load asset details
asset-detail-error-create = Failed to create asset. Please try again.
asset-detail-error-delete = Failed to delete asset. Please try again.
asset-detail-error-unmanage = Failed to unmanage device. Please try again.
asset-detail-section-details = Asset details
asset-detail-section-notes = Notes
asset-detail-notes-placeholder = Add notes about this asset
asset-detail-section-kind = Asset Kind
asset-detail-field-kind = Kind
assets-list-create-error = Could not create a new asset. Please try again.
asset-detail-field-name = Name
asset-detail-field-name-placeholder-create = Enter asset name
asset-detail-field-name-placeholder-edit = Enter name...
asset-detail-field-hostname = Hostname
asset-detail-field-hostname-placeholder-create = Enter hostname
asset-detail-field-hostname-placeholder-edit = Enter hostname...
asset-detail-field-serial = Serial Number
asset-detail-field-serial-placeholder-create = Enter serial number
asset-detail-field-serial-placeholder-edit = Enter serial number...
asset-detail-field-manufacturer = Manufacturer
asset-detail-field-manufacturer-placeholder-create = e.g., Dell, HP, Apple
asset-detail-field-manufacturer-placeholder-edit = Enter manufacturer...
asset-detail-field-model = Model
asset-detail-field-model-placeholder-create = Enter asset model
asset-detail-field-model-placeholder-edit = Enter model...
asset-detail-field-warranty-status = Warranty Status
asset-detail-field-warranty-start = Warranty Start
asset-detail-field-warranty-end = Warranty End
asset-detail-field-purchase-date = Purchase Date
# Add-property group: reveals warranty status + start + end together.
asset-detail-group-warranty = Warranty
asset-detail-field-asset-tag = Asset Tag
asset-detail-field-asset-tag-placeholder-create = Enter asset tag
asset-detail-field-asset-tag-placeholder-edit = Enter asset tag...
asset-detail-field-location = Location
asset-detail-field-location-placeholder-create = e.g. Store room A, rack 3, Melbourne
asset-detail-field-location-placeholder-edit = Enter location...
asset-detail-location-suggestions = Known
asset-detail-warranty-active = Active
asset-detail-warranty-warning = Warning
asset-detail-warranty-expired = Expired
asset-detail-warranty-unknown = Unknown
asset-detail-section-primary-user = Primary User
asset-detail-section-managed-by = Managed by
asset-detail-action-assign-managed-by = Assign custodian
asset-detail-clear-managed-by = Clear custodian
asset-detail-record-card = Download record card
asset-detail-no-user-assigned = No user assigned to this asset
asset-detail-action-assign-user = Assign User
asset-detail-add-property = Add property
# Asset model catalog (make/model picker).
asset-model-label = Model
asset-model-change = Change
asset-model-clear = Remove model
asset-model-choose = Choose a model
asset-model-link = Link to catalog
asset-model-none = No model
asset-model-search-placeholder = Search models...
asset-model-create-new = + New model
asset-model-create-title = New model
asset-model-field-manufacturer = Manufacturer
asset-model-field-manufacturer-placeholder = Choose a manufacturer
asset-model-new-manufacturer = + New manufacturer
asset-model-new-manufacturer-placeholder = Manufacturer name
asset-model-field-name = Model name
asset-model-field-name-placeholder = e.g. Latitude 5540
asset-model-create-submit = Create model
asset-model-set-failed = Could not set the model. Please try again.
asset-model-clear-failed = Could not remove the model. Please try again.
asset-model-create-failed = Could not create the model. Please try again.
asset-detail-clear-user = Remove owner
asset-detail-action-change-user = Change User
asset-detail-action-track-stock = Track stock
asset-detail-section-device-information = Device Information
asset-detail-field-device-id = Device ID
asset-detail-section-record = Record
asset-detail-groups-title = Asset groups
asset-detail-groups-empty = Not in any group.
asset-detail-groups-add-placeholder = Add to a group
asset-detail-groups-create-new = New group
asset-detail-groups-create-placeholder = Group name
asset-detail-groups-create-confirm = Create
asset-detail-groups-create-error = Failed to create group
asset-detail-groups-remove = Remove from { $name }
asset-detail-groups-save-error = Failed to update asset groups
asset-detail-field-asset-id = Asset ID
asset-detail-field-created = Created
asset-detail-field-last-updated = Last Updated
asset-detail-manually-managed = Manually Managed
asset-detail-manually-managed-description = This device was created and is managed manually in Nosdesk
asset-detail-external-sync-note = Synced fields are read-only here and update on each sync.
asset-detail-section-microsoft-integration = Microsoft Integration
asset-detail-field-last-intune-check-in = Last Intune Check-in
asset-detail-action-view-in-intune = View in Intune
asset-detail-action-view-in-entra = View in Entra
asset-detail-action-unmanage = Unmanage from Intune/Entra
asset-detail-action-unmanage-processing = Processing...
asset-detail-action-unmanage-title = Remove from Microsoft Intune/Entra management
asset-detail-unmanage-conversion-note = This will convert the device to manual management
asset-detail-tech-details-show = Show Technical Details
asset-detail-tech-details-hide = Hide Technical Details
asset-detail-field-intune-id = Intune ID
asset-detail-field-entra-id = Entra ID
asset-detail-not-managed-by-intune = This device is not managed by Microsoft Intune
asset-detail-action-cancel = Cancel
asset-detail-action-create = Create asset
asset-detail-action-create-processing = Creating...
asset-detail-not-found = Asset not found
asset-detail-unmanage-modal-title = Unmanage Device
asset-detail-unmanage-heading = Unmanage from Microsoft
asset-detail-unmanage-confirm-body = Are you sure you want to unmanage <strong class="text-primary">{ $name }</strong> from Microsoft Intune/Entra?
asset-detail-unmanage-confirm-note = This will convert the device to manual management. You'll be able to edit all fields, but the device will no longer sync with Microsoft.
asset-detail-unmanage-action-confirm = Unmanage

# Projects list (ProjectsView): workspace-wide grid of projects
# rendered from the sync engine pool, with status pills and a
# short description per card.
projects-list-heading = Projects
projects-list-subheading = Group related tickets and track them together.
projects-list-no-description = No description
projects-empty-title = No projects yet
projects-empty-subtitle = Group related tickets into a project to plan and track them together.
projects-empty-cta = Create your first project
projects-create-title = New project
projects-create-name-label = Name
projects-create-name-placeholder = e.g. Q3 laptop rollout
projects-create-description-label = Description
projects-create-description-placeholder = Optional
projects-create-submit = Create project
projects-create-cancel = Cancel
projects-create-error = Couldn't create the project. Please try again.
projects-filter-status-all = All
projects-list-no-results = No projects match your filters.

# Projects list enrichment: status breakdown, active cycle, sort,
# and desktop column headers.
projects-no-active-cycle = No active cycle
projects-progress-done = { $done }/{ $total } done
projects-status-summary = { $done } done, { $doing } in progress, { $open } open of { $total }
projects-sort-label = Sort
projects-sort-name = Name
projects-sort-recent = Recent
projects-sort-progress = Progress
projects-sort-tickets = Tickets
projects-col-project = Project
projects-col-progress = Progress
projects-col-team = Team
projects-col-cycle = Cycle
projects-col-updated = Updated

# Project detail (ProjectDetailView): per-project kanban board
# with a header, status pill, ticket count, and a Group-by
# control on the kanban toolbar.
project-detail-loading-name = Loading…
project-actions-menu-trigger = Project actions
project-context-open = Open
project-actions-rename = Rename
project-actions-status-active = Active
project-actions-status-completed = Completed
project-actions-status-archived = Archived
project-actions-delete = Delete project
project-delete-confirm-title = Delete project?
project-delete-confirm-message = This permanently deletes "{ $name }" and unlinks its tickets. The tickets themselves are kept. This can't be undone.
project-delete-confirm-button = Delete
project-detail-ticket-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
project-detail-group-by-label = Group by
project-detail-group-by-status = Status only
project-detail-group-by-assignee = Status x Assignee
project-detail-group-by-priority = Status x Priority
project-detail-loading = Loading project…

# Project Gantt (ProjectGanttView): per-project Gantt timeline
# with a header summary of ticket and dependency-link counts.
project-gantt-fallback-name = Project
project-add-tickets = Add tickets
project-gantt-summary = { $tickets ->
    [one] { $tickets } ticket
   *[other] { $tickets } tickets
   } · { $links ->
    [one] { $links } link
   *[other] { $links } links
   }

# Project cycles (ProjectCyclesView): full-page cycles surface
# with active-cycle burndown, create form, and a list of every
# cycle for the project (planned / active / completed).
project-cycles-fallback-name = Project
project-cycles-count = { $count ->
    [one] { $count } cycle
   *[other] { $count } cycles
   }
project-cycles-new-button = New cycle
project-cycles-cancel-button = Cancel
project-cycles-date-missing = —
project-cycles-confirm-complete-title = Complete cycle?
project-cycles-confirm-archive-title = Archive cycle?
project-cycles-confirm-complete = Complete this cycle? The snapshot freezes once you do.
project-cycles-confirm-archive = Archive this cycle?
project-cycles-create-title = New cycle
project-cycles-field-name = Name
project-cycles-field-start = Start
project-cycles-field-end = End
project-cycles-name-placeholder = e.g. Sprint 14
project-cycles-create-submit = Create
project-cycles-velocity-hint = Recent velocity: ~{ $count } tickets per cycle
project-cycles-upcoming-title = Upcoming
project-cycles-completed-title = Completed
project-cycles-empty-title = No cycles yet
project-cycles-empty-description = Cycles are short, time-boxed iterations of work. Create one to start planning what ships next.
project-cycles-no-active-hint = No cycle is running. Start { $name } to make it the active cycle.
project-cycles-action-start = Start cycle
project-cycles-confirm-complete-carryover = { $count ->
    [one] Complete this cycle? { $count } open ticket will move to { $target }, and the snapshot freezes.
   *[other] Complete this cycle? { $count } open tickets will move to { $target }, and the snapshot freezes.
}
project-cycles-confirm-complete-backlog = { $count ->
    [one] Complete this cycle? { $count } open ticket will return to the backlog, and the snapshot freezes.
   *[other] Complete this cycle? { $count } open tickets will return to the backlog, and the snapshot freezes.
}
project-cycles-move-to = Move to { $name }
project-cycles-remove-from-cycle = Remove from cycle
project-cycles-ticket-menu = Ticket actions
# Shown when linking an existing ticket to a project fails (e.g. the user
# lacks agent privileges and the API answers 403).
project-link-ticket-failed = Could not add that ticket to the project
project-cycles-promote-blocked-title = A cycle is already active
project-cycles-promote-blocked = Only one cycle can be active per project. Complete or archive the current cycle first.
project-cycles-promote-blocked-ok = Got it
project-cycles-active-empty = Nothing in this cycle yet. Add tickets from the board, or use a ticket's cycle menu.
project-cycles-active-work-title = This cycle's work
project-cycles-ended-warning = This cycle ended on { $date } but hasn't been completed yet.
project-cycles-state-planned = planned
project-cycles-state-active = active
project-cycles-state-completed = completed
project-cycles-action-promote = Promote
project-cycles-action-complete = Complete
project-cycles-action-archive = Archive
# Cycle health: completed-vs-elapsed pace of an in-flight cycle.
project-cycles-health-on-track = On track
project-cycles-health-at-risk = At risk
project-cycles-health-behind = Behind
project-cycles-health-complete = Complete
project-cycles-health-not-started = Not started
project-cycles-health-empty = No tickets yet

# Cycle detail (CycleDetailView): Scrum board scoped to one
# cycle, with a burndown pinned above the kanban toolbar.
cycle-detail-back = ‹ Cycles
cycle-detail-loading-name = Loading…
cycle-detail-loading = Loading cycle…
cycle-detail-error-fallback = Failed to load cycle
cycle-detail-summary = { $state } · { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
cycle-detail-edit = Edit cycle
cycle-detail-edit-save = Save
cycle-detail-edit-saving = Saving…
cycle-detail-group-by-label = Group by
cycle-detail-group-by-status = Status only
cycle-detail-group-by-assignee = Status x Assignee
cycle-detail-group-by-priority = Status x Priority
cycle-detail-state-planned = Planned
cycle-detail-state-active = Active
cycle-detail-state-completed = Completed

# Documentation index (DocumentationIndexView): hub page listing
# recently updated, starred, collections, and status chips.
docs-index-title = Documentation
docs-index-new-page = New page

# Docs: documentation index toolbar (DocumentationIndexToolbar)
docs-index-toolbar-search = Search documentation
# Library ledger (CollectionBrowser)
docs-index-library-heading = Library
docs-index-library-count = { $count ->
    [one] { $count } collection
   *[other] { $count } collections
  }
docs-index-library-more-pages = { $count } more
docs-index-library-updated = updated { $time }
# Needs-attention rail card
docs-index-attention-heading = Needs attention
docs-index-attention-verification = Verification due
docs-index-attention-empty = Nothing needs attention right now.
docs-index-attention-gaps-link = View all gaps
docs-index-attention-totals = { $gaps } gaps · { $stale } due
docs-index-verification-never = never verified
# Drafts strip
docs-index-drafts-strip-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
  }
docs-index-drafts-strip-suffix = { $count ->
    [one] isn't in a collection yet
   *[other] aren't in a collection yet
  }
docs-index-drafts-strip-review = Review →
docs-index-toolbar-new-collection = New collection
docs-index-toolbar-more-aria = Documentation actions
docs-index-toolbar-scan-gaps = Scan for knowledge gaps
docs-index-toolbar-scan-no-results = No new gaps found
docs-index-toolbar-scan-success = { $created } new gaps · { $updated } updated
docs-index-toolbar-scan-error = Gap scan failed. Try again.
docs-index-toolbar-publish-heading = Publishing
docs-index-toolbar-admin-heading = Admin
docs-index-toolbar-public-site = View public site
docs-index-toolbar-guest-settings = Guest access settings
docs-index-toolbar-import = Import documents

# Docs: documentation export (DocumentationExportDialog)
docs-export-menu = Export documentation
docs-export-menu-busy = Preparing export…
docs-export-title = Export documentation
docs-export-intro = Download this workspace's documentation as a zip of Markdown files, one per page, with a manifest that keeps their place.
docs-export-included-heading = Included
docs-export-included-pages = { $count ->
    [one] { $count } page from Library and Drafts
   *[other] { $count } pages from Library and Drafts
  }
docs-export-included-structure = { $count ->
    [0] Page nesting and order
    [one] { $count } collection, with page nesting and order
   *[other] { $count } collections, with page nesting and order
  }
docs-export-included-images = Images shown on those pages
docs-export-excluded-heading = Not included
docs-export-excluded-archived = { $count ->
    [one] { $count } archived page
   *[other] { $count } archived pages
  }
docs-export-excluded-trash = { $count ->
    [one] { $count } page in Trash
   *[other] { $count } pages in Trash
  }
docs-export-excluded-history = Revision history and page access rules
docs-export-round-trip = The zip imports back into any Nosdesk workspace through Import documents, and opens in any Markdown editor.
docs-export-preparing-hint = A large library can take a minute. You can close this window; the download starts when the zip is ready.
docs-export-download = Download zip
docs-export-preparing = Preparing zip…
docs-export-close = Close
docs-export-done = Documentation exported
docs-export-error = The documentation couldn't be exported. Try again.
docs-export-forbidden = Only workspace admins and owners can export documentation.

# Docs: documentation index band tabs and actions
docs-index-tabs-aria = Documentation views
docs-index-tab-library = Library
docs-index-tab-drafts = Drafts
docs-index-tab-archived = Archived
docs-index-tab-trash = Trash
docs-index-toolbar-search-button = Search
docs-index-toolbar-more-actions = More actions
docs-index-toolbar-knowledge-heading = Knowledge

docs-index-stat-collections = { $count ->
    [one] { $count } collection
   *[other] { $count } collections
}
docs-index-stat-pages = { $count ->
    [one] { $count } page
   *[other] { $count } pages
}
docs-index-stat-starred = { $count ->
    [one] { $count } starred
   *[other] { $count } starred
}
docs-index-collections-subtitle = Browse documentation by topic, team, or audience. Each collection groups related pages.
docs-index-pages-heading = Pages
docs-index-pages-subtitle = Recently edited, starred, and pages that are not yet in a collection.
docs-index-general-pages = General pages
docs-index-general-pages-hint = Active pages not assigned to a collection yet.
docs-index-general-pages-view-all = View all
docs-index-page-children = { $count ->
    [one] 1 subpage
   *[other] { $count } subpages
}
docs-index-recently-updated = Recently updated
docs-index-recently-updated-count = Last { $count }
docs-index-no-recent-activity = No recent activity.
docs-index-starred = Starred
docs-index-starred-hint = Star a page from its row menu for quick access.
docs-index-browse-all = Browse all pages
docs-index-chip-drafts = { $count ->
    [one] { $count } draft
   *[other] { $count } drafts
   }
docs-index-chip-uncollected = { $count ->
    [one] { $count } uncollected
   *[other] { $count } uncollected
}
docs-index-chip-gaps = { $count ->
    [one] { $count } gap
   *[other] { $count } gaps
}
docs-index-chip-verification = { $count ->
    [one] { $count } needs review
   *[other] { $count } need review
}
docs-index-gaps-heading = Knowledge gaps
docs-index-gaps-view-all = View all
docs-index-gaps-loading = Loading gaps…
docs-index-gaps-empty = No open knowledge gaps. Flag a ticket from its sidebar to add one.
docs-index-gap-evidence = { $count ->
    [one] { $count } signal
   *[other] { $count } signals
}
docs-index-gap-impact-searches = { $count } searches
docs-index-gap-impact-tickets = { $count } tickets
docs-index-verification-heading = Needs verification
docs-index-verification-empty = Every active page is verified and up to date.
docs-index-verification-stale-meta = Stale · verified { $time }
docs-index-uncollected-heading = Uncollected
docs-index-uncollected-view-all = View all
docs-index-uncollected-empty = All active pages are assigned to a collection.
docs-index-chip-archived = { $count } archived
docs-index-chip-trash = { $count } in trash

# Documentation drafts (DocumentationDraftsView): pages not yet
# assigned to a collection.
docs-drafts-title = Not in a collection
docs-drafts-heading = Not in a collection
docs-drafts-description = Pages not yet assigned to a collection
docs-drafts-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }

# Documentation archived (DocumentationArchivedView): list of
# pages that have been archived, with a restore action.
docs-archived-title = Archived
docs-archived-heading = Archived
docs-archived-description = Pages that have been archived
docs-archived-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }
docs-archived-loading = Loading archived pages
docs-archived-archived-at = Archived { $date }
docs-archived-restore = Restore

# Documentation trash (DocumentationTrashView): deleted pages,
# with restore and permanent-delete actions.
docs-trash-title = Trash
docs-trash-heading = Trash
docs-trash-description = Deleted pages can be restored or permanently removed
docs-trash-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }
docs-trash-loading = Loading trashed pages
docs-trash-deleted-at = Deleted { $date }
docs-trash-restore = Restore
docs-trash-delete-forever = Delete forever
docs-trash-confirm-delete = Confirm delete?

# Documentation gaps (DocumentationGapsView): queue of open
# knowledge gaps with a list pane and detail pane.
docs-gaps-title = Knowledge Gaps
docs-gaps-heading = Knowledge Gaps
docs-gaps-back-docs = Docs
docs-gaps-back-list = Knowledge Gaps
docs-gaps-refresh = Refresh signals
docs-gaps-refreshing = Refreshing
docs-gaps-detect-no-results = Nothing new found
docs-gaps-detect-created = { $count } new
docs-gaps-detect-updated = { $count } updated
docs-gaps-detect-retired = { $count } cleared
docs-gaps-impact-search-count = { $count ->
    [one] { $count } search
   *[other] { $count } searches
   }
docs-gaps-impact-ticket-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
docs-gaps-impact-recent-ticket-count = { $count ->
    [one] { $count } recent ticket
   *[other] { $count } recent tickets
   }
docs-gaps-failed-search-people = { $count ->
    [one] { $count } person
   *[other] { $count } people
   }
docs-gaps-selected-count = { $count ->
    [one] { $count } gap selected
   *[other] { $count } gaps selected
   }
docs-gaps-aria-select = Select { $title }
docs-gaps-aria-dismiss = Dismiss { $title }
docs-gaps-dismissed-toast = { $count ->
    [one] Gap dismissed
   *[other] { $count } gaps dismissed
   }
docs-gaps-dismiss-failed = { $count ->
    [one] Could not dismiss the gap
   *[other] Could not dismiss the gaps
   }
docs-gaps-loading = Loading
docs-gaps-empty = No open knowledge gaps. Flag a ticket from its sidebar to add one. Clusters of similar tickets and searches that keep finding no docs show up here on their own.
docs-gaps-select-prompt = Select a gap from the list to see its evidence.
docs-gaps-status-label = Status:
docs-gaps-last-evidence = Last evidence: { $time }
docs-gaps-dismiss = Dismiss
docs-gaps-evidence-heading = Evidence
docs-gaps-evidence-empty = No evidence rows.
docs-gaps-signal-manual-flag = Manual flag
docs-gaps-signal-ticket-cluster = Ticket cluster
docs-gaps-signal-failed-search = Failed search
docs-gaps-signal-stale-doc = Stale doc
docs-gaps-signal-ai-suggested = AI suggestion
docs-gaps-cluster-fallback = Cluster
docs-gaps-cluster-via = via { $channel }
docs-gaps-cluster-more = { $count ->
    [one] and { $count } more
   *[other] and { $count } more
   }
docs-gaps-stale-untitled = Untitled doc
docs-gaps-stale-verified = Verified { $time }
docs-gaps-stale-verified-no-time = Verified
docs-gaps-stale-days-past-due = { $count ->
    [one] { $count } day past due
   *[other] { $count } days past due
   }
docs-gaps-stale-recent-tickets = { $count ->
    [one] ticket closed recently still cites this doc:
   *[other] tickets closed recently still cite this doc:
   }
docs-gaps-stale-plus-more = + { $count } more
docs-gaps-stale-auto-dismiss = Re-verifying the doc will auto-dismiss this gap.
docs-gaps-failed-search-count = { $count ->
    [one] { $count } search with no results
   *[other] { $count } searches with no results
   }
docs-gaps-failed-search-range = first { $first }, last { $last }
docs-gaps-flagged-by = Flagged by { $name }
docs-gaps-status-open = Open
docs-gaps-status-drafting = Drafting
docs-gaps-status-resolved = Resolved
docs-gaps-status-dismissed = Dismissed
docs-gaps-write-doc = Write this doc
docs-gaps-write-failed = Could not start the doc.
docs-gaps-draft-link = Being written in “{ $title }”
docs-gaps-draft-note = Publishing it resolves this gap and links it to every ticket above.
docs-gaps-resolve-existing = Or resolve it with a page that already exists
docs-gaps-resolve-pick = Choose a published page
docs-gaps-resolve-no-pages = No published pages yet
docs-gaps-resolve-button = Resolve
docs-gaps-resolved-toast = Gap resolved. The page is linked to its tickets.
docs-gaps-resolve-failed = Could not resolve the gap.
docs-gaps-detect-schedule = Checked every hour. Refresh to check now.
docs-gaps-resolve-heading = Resolve this gap
docs-gaps-resolve-body = Write the doc, or pick a page that already covers it. Either way the page is linked as resolving every ticket above.

# Document view (DocumentView): full-page editor for a single doc
# page (or a ticket note). Covers the header toolbar, metadata
# strip, save indicators, verification chips, panels, and toasts.
doc-detail-back-to-documentation = Back to Documentation
doc-detail-saving = Saving
doc-detail-publish = Publish
doc-detail-star = Star page
doc-detail-unstar = Unstar page
doc-detail-copy-link = Copy link
doc-detail-copied = Copied
doc-detail-untitled = Untitled
doc-detail-status-draft = Draft
doc-detail-status-archived = Archived
doc-detail-status-published = Published
# Phone only: the strip above the tab bar while a page is a draft.
doc-detail-draft-strip-title = Draft
doc-detail-draft-strip-body = Staff only until published.
doc-detail-needs-verification = Needs verification
doc-detail-needs-verification-title = Verify this page
doc-detail-verification-stale = Verification stale
doc-detail-verification-stale-title = Re-verify this page
doc-detail-live-active = Live updates active
doc-detail-live-connecting = Connecting
doc-detail-live-disconnected = Disconnected
doc-detail-history = History
doc-detail-history-title = Revision history
doc-detail-editor-placeholder = Enter documentation content here
doc-detail-not-found-title = Document not found
doc-detail-not-found-body = The document you're looking for doesn't exist or has been moved.
doc-detail-not-found-link = Go to Documentation Home
doc-detail-toast-deleting = Deleting document
doc-detail-toast-deleted = Document deleted successfully
doc-detail-toast-delete-error = Error deleting document
doc-detail-duplicate-suffix = { $title } (copy)

# devices, grouped by OS family, warranty bucket, or compliance
# state. Covers the header, sidebar filters, group columns, and
# device card chips.

# Collection view (CollectionView): documentation collection
# detail page with editable name/icon, an overview editor,
# visibility chips, an expandable list of pages with custom
# permissions, and the collection's page tree.
collection-back-to-documentation = Back to Documentation
collection-load-failed-heading = Couldn't load this collection
collection-load-failed-description = Check your connection and try again.
collection-load-failed-retry = Try again
collection-not-found-title = Collection Not Found
collection-action-delete = Delete
collection-action-manage-access = Manage Access
collection-action-new-page = New Page
collection-new-page-default-title = New Page
collection-not-found-heading = Collection not found
collection-not-found-description = This collection may have been moved or deleted.
collection-badge-system = System
collection-badge-restricted = Restricted
collection-badge-public = Everyone
collection-overview-heading = Overview
collection-overview-placeholder = Write an overview for this collection...
collection-overrides-summary = { $count ->
    [one] { $count } page with custom permissions
   *[other] { $count } pages with custom permissions
   }
collection-pages-heading = Pages
collection-page-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }
collection-delete-title = Delete { $name }?
collection-delete-title-fallback = Delete collection?
collection-delete-confirm = Delete

# CSV import (CsvImportView): the back link and the names of the
# import types.
csv-import-back = Back to Data Import

import-step-values = Match values
csv-import-type-assets = Assets
csv-import-type-users = Users
csv-import-type-tickets = Tickets

# Import wizard (Start, Upload, Map, Review, Done). Field labels
# (import-field-<type>-<id>) name the targets a column maps to; the
# backend sends the key with each field.
import-title = Import data
import-subtitle = Bring assets, users, tickets or sites in from a spreadsheet.
import-stepper-label = Import steps
import-step-start = Start
import-step-map = Map columns
import-step-review = Review
import-step-done = Done
import-step-progress = Step { $current } of { $total }: { $name }
import-resuming = Opening the import
import-resume-failed = This import can't be resumed. Start a new one.
import-error-generic = The import failed. Check the file and try again.
import-error-commit = Nothing was imported. Check the rows and try again.
import-review-plan-changed = Something changed since you checked, so nothing was imported. The plan below is the new one; review it and import again.
import-commit-still-running = Still importing. This page updates when the import finishes.
import-commit-not-finished = The import didn't finish and nothing was imported. Check the plan and import again.
import-commit-still-running-later = The import is taking longer than expected. Come back to this page later to see how it ended.
import-error-not-csv = { $name } isn't a .csv or .xlsx file.
import-refused-file-empty = The file is empty.
import-refused-file-too-large = This file is over { $max } MB. Split it and import it in smaller runs.
import-refused-xlsx-protected = This looks like a password-protected workbook or an old .xls file. Save it as .xlsx and try again.
import-refused-xlsx-unreadable = This workbook can't be read. Open it in Excel, save it as .xlsx and upload it again.
import-refused-xlsx-too-large = This workbook is too large once unpacked. Copy the sheet you need into a new workbook and upload that.
import-refused-xlsx-too-many-parts = This workbook holds more than { $max } parts, so it can't be imported. Copy the sheet you need into a new workbook and upload that.
import-refused-xlsx-no-rows = This workbook has no rows to import. Check that the data is on a worksheet and saved.
import-refused-sheets-hidden = The rows in this workbook are on hidden sheets. Unhide the sheet to import and upload the file again.
import-refused-sheet-unknown = This workbook has no sheet by that name.
import-refused-sheet-hidden = That sheet is hidden in the workbook. Unhide it and upload the file again.
import-refused-sheet-already-imported = That sheet was already imported from this file.
import-refused-sheet-empty = The sheet '{ $sheet }' is empty.
import-refused-header-row-empty = Row { $row } of '{ $sheet }' is empty. Choose the row that holds the column headers.
import-refused-sheet-too-many-rows = The sheet '{ $sheet }' has more than { $max } rows under its header. Split it into smaller sheets and import them one at a time.
import-refused-sheet-no-rows = There are no rows under the header row (row { $row }) of '{ $sheet }'.
import-refused-sheet-too-wide = The sheet '{ $sheet }' has more columns than an import takes. The limit is { $max }.
import-refused-header-too-long = The header in column { $column } is longer than { $max } characters.
import-refused-cell-too-long = Row { $row }, column '{ $column }' is longer than { $max } characters.
import-refused-csv-unreadable = This file can't be read as a CSV. Save it as CSV or .xlsx and upload it again.
import-refused-csv-not-utf8 = This CSV isn't UTF-8. Upload the .xlsx instead, or save the CSV as UTF-8.
import-refused-no-header = The file has no header row.
import-refused-header-duplicate = The column '{ $name }' appears more than once in the header row. Rename or remove one.
import-refused-header-blank = Column { $column } has values but no header. Name it or delete the column.
import-refused-too-many-columns = The file has { $count } columns. The limit is { $max }.
import-refused-too-many-rows = The file has more than { $max } data rows. Split it and import it in smaller runs.
import-refused-no-rows = The file has a header row and no data.
import-refused-timed-out = Reading this file took too long. Copy the sheet you need into a new file and upload that.
import-start-type-heading = What are you importing?
import-start-type-label = What to import
import-start-heading = Import from a spreadsheet
import-start-reading = Reading the file
import-template-heading = Start from a template
import-template-help = Headers in the template are field names like asset_tag. Keep them and matching is automatic. Your own headers work too.
import-template-download = Download template
import-template-kind-label = Kind
import-template-kind-none = Any kind (core columns only)
import-template-kind-help = Pick a kind to add its attribute columns. New rows that leave Kind blank take this kind.
import-template-format-label = Format
import-template-format-csv = CSV
import-template-format-excel = Excel
import-template-format-help = The Excel template adds dropdowns and a Fields sheet that describes each column.
import-template-failed = The template couldn't be downloaded. Try again.
import-drop-idle = Drop a .csv or .xlsx here, or tap to choose one
import-drop-release = Release to upload
import-drop-hint = .csv or .xlsx, up to 10 MB and 5,000 rows
import-sheet-heading = Sheet and header row
import-sheet-summary = Sheet: { $sheet } · header row { $row }
import-sheet-change = Change
import-sheet-done = Done
import-sheet-legend = Sheet to import
import-sheet-rows = { $count ->
    [one] 1 row
   *[other] { $count } rows
   }
import-sheet-rows-over = More than 5,000 rows
import-sheet-hidden = Hidden
import-sheet-header-label = Header row
import-sheet-header-help = The row with the column names. Rows above it are left out.
import-sheet-use-row = Use row { $row }
import-sheet-preview-caption = The top of { $sheet }, with the header row highlighted. Pick a row number to use that row instead.
import-sheet-preview-row = Row
import-sheet-preview-use = Use row { $row } as the header row
import-sheet-reading = Reading the sheet
import-sheet-help-heading = How a workbook is read
import-sheet-help-merged = A merged cell imports as its top-left cell. The other cells it covers are blank.
import-sheet-help-hidden = Hidden rows and columns import like any others.
import-sheet-help-zeros = Excel drops leading zeros from numbers before the file reaches Nosdesk. To keep a tag like 00123, format the column as text in Excel.
import-sheet-help-formulas = Formulas import as the value Excel last worked out.
import-loading-fields = Loading fields
import-map-caption = Column mapping: { $count } columns from { $file }
import-map-col-source = Source column
import-map-col-target = Imports as
import-map-samples-label = Samples:
import-map-blank-sample = (blank)
import-map-placeholder = Choose a field
import-map-select-label = Imports '{ $header }' as
import-map-group-core = Core
import-map-group-links = Links
import-map-group-lifecycle = Lifecycle
import-map-group-attribute = Attributes
import-map-group-attribute-kinds = Attributes: { $kinds }
import-map-group-ignore = Don't import
import-map-ignore = Don't import
import-map-ignore-description = Keep the column out of the import
import-map-required = Required
import-map-required-for = Required on create for { $kinds }
import-map-required-on-create = Required on create
import-map-kind-required = Required on create, or set it for every row below
import-map-mapped-from = Mapped from '{ $header }'
import-map-clash = Also mapped from { $headers }. Pick one.
import-map-summary-mapped = { $mapped } of { $total } columns mapped
import-map-summary-ignored = { $count } not imported
import-map-summary-problems = { $count ->
    [one] 1 problem
   *[other] { $count } problems
   }
import-map-filter-label = Show columns
import-map-filter-all = All
import-map-filter-attention = Needs attention
import-map-filter-ignored = Not imported
import-map-next-problem = Next problem
import-map-problems-heading = { $count ->
    [one] 1 problem stops the import
   *[other] { $count } problems stop the import
   }
import-map-problem-duplicate = { $count } columns map to { $field }: { $headers }.
import-map-problem-required = No column maps to { $field }.
import-map-problem-kind = Nothing gives the kind.
import-map-warnings-heading = Some columns are left out
import-map-warning-ignored = { $count ->
    [one] 1 column won't be imported.
   *[other] { $count } columns won't be imported.
   }
import-map-required-heading = Some kinds need attributes
import-map-warning-required-none = { $kind } rows need { $needed }. Nothing is mapped to { $count ->
    [one] it
   *[other] them
   }, so new { $kind } assets will be reported on Review.
import-map-warning-required-some = { $kind } rows need { $needed }. Nothing is mapped to { $missing }, so new { $kind } assets will be reported on Review.
import-map-create-heading-assets = New assets need { $fields }
import-map-create-heading-users = New people need { $fields }
import-map-create-assets = Nothing gives { $count ->
    [one] it
   *[other] them
   }, so rows that match an existing asset update it, and rows for new assets will be reported on Review.
import-map-create-users = Nothing gives { $count ->
    [one] it
   *[other] them
   }, so rows for existing members update them, and rows for new people will be reported on Review.
import-map-empty-filter = No columns match this filter.
import-map-change-file = Change file
import-map-change-file-title = Discard this file?
import-map-change-file-message = Columns with the same headers are matched again automatically.
import-map-change-file-confirm = Discard file
import-discard = Discard import
import-discard-title = Discard this import?
import-discard-message = The uploaded file and the choices made so far are deleted. Nothing has been imported.
import-discard-confirm = Discard import
import-map-detect-users = This file has { $headers } columns and no tag or serial. Importing users?
import-map-detect-assets = This file has { $headers } columns. Importing assets?
import-map-switch-users = Switch to users
import-map-switch-assets = Switch to assets
import-map-switch-users-help = Columns are matched again for users.
import-map-switch-assets-help = Columns are matched again for assets.
import-map-check = { $count ->
    [one] Check 1 row
   *[other] Check { $count } rows
   }
import-map-checking = Checking rows
import-map-pill-guessed = Guessed
import-map-pill-saved = Saved match
import-map-saved-you = From your import on { $date }
import-map-saved-from = From { $name }'s import on { $date }
import-map-saved-unknown = From an earlier import on { $date }
import-map-collapsed-you = { $count ->
    [one] 1 column matched from your import on { $date }
   *[other] All { $count } columns matched from your import on { $date }
   }
import-map-collapsed-from = { $count ->
    [one] 1 column matched from { $name }'s import on { $date }
   *[other] All { $count } columns matched from { $name }'s import on { $date }
   }
import-map-collapsed-unknown = { $count ->
    [one] 1 column matched from an earlier import on { $date }
   *[other] All { $count } columns matched from an earlier import on { $date }
   }
import-map-collapsed-names = { $count ->
    [one] 1 column matches a field name
   *[other] All { $count } columns match field names
   }
import-map-show-columns = Show columns
import-map-change = Change
import-map-problem-dates = Are these dates day first or month first? Every sample could be either.
import-map-summary-match-assets = { $key ->
    [serial_number] Matching by serial number
   *[other] Matching by asset tag
   }
import-map-summary-match-users = Matching by email
import-map-summary-match-tickets = Every row creates a ticket
import-map-summary-dates = { $order ->
    [dmy] Dates day first
    [mdy] Dates month first
   *[other] Dates year first
   }
import-map-summary-decimal = { $mark ->
    [comma] Decimal comma
   *[other] Decimal point
   }
import-map-blocked = { $count ->
    [one] Fix 1 problem to continue
   *[other] Fix { $count } problems to continue
   }
import-options-heading = How to import
import-options-match-label = { $type ->
    [users] Match existing users by
    [tickets] Existing tickets
    [sites] Find each row's site by
    [asset_records] Find each row's asset by
   *[other] Match existing assets by
   }
import-options-match-asset-tag = Asset tag
import-options-match-serial = Serial number
import-options-match-asset-tag-help = Rows with a tag that exists update that asset.
import-options-match-serial-help = Rows with a serial that exists update that asset.
import-options-match-users = Rows match existing people by email address.
import-options-match-tickets = Every row creates a new ticket.
import-options-date-label = Dates in the file
import-options-date-iso = ISO 2026-03-14
import-options-date-dmy = Day first 14/03/2026
import-options-date-mdy = Month first 03/14/2026
import-options-decimal-label = Decimal mark
import-options-decimal-dot = Point (12.5)
import-options-decimal-comma = Comma (12,5)
import-options-mode-label = Rows to import
import-options-mode-create-update = Create and update
import-options-mode-create-only = Only create new
import-options-mode-update-only = Only update existing
import-options-mode-create-update-help = Rows that match an asset update it. The others create one.
import-options-mode-create-only-help = Rows whose asset already exists are skipped. The others create one.
import-options-mode-update-only-help = Rows that match an asset update it. The others are skipped as not found.
import-options-date-fact = { $order ->
    [dmy] day first (14/03/2024)
    [mdy] month first (03/14/2024)
   *[other] year first (2024-03-14)
   }
import-options-decimal-fact = { $mark ->
    [comma] comma (12,5)
   *[other] point (12.5)
   }
import-constants-heading = Set for every row
import-constants-help = Fills a field the file lacks, on new rows. Not remembered for the next import.
import-constants-add = Add a value for every row
import-constants-field-label = Field
import-constants-field-placeholder = Choose a field
import-constants-pick-field = Pick a field first.
import-constants-value-label = Value
import-constants-value-placeholder = Choose a value
import-constants-apply-assets = Also apply to existing assets
import-constants-remove = Remove
import-constants-guessed-role = The safest role, pre-filled.
import-constants-yes = Yes
import-constants-no = No
import-constants-kind-label = Kind for every row
import-constants-kind-placeholder = Choose a kind
# Match values step
import-values-load-failed = The file's values couldn't be read. Go back to Map columns and check again.
import-values-loading = Reading the file's values
import-values-card-title = { $header } → { $field }
import-values-card-title-kind = { $header } → { $field } ({ $kind })
import-values-group-or = Or
import-values-replace = Replace with
import-values-leave-as-is = Leave as is
import-values-leave-as-is-help = Existing assets keep their kind. New rows without one are skipped.
import-values-status-leave-help = Existing assets keep their status. New ones start in service.
import-values-status-after-import = Set by a disposal or a loan after import
import-values-leave-blank = Leave blank
import-values-keep-text = Keep as text
import-values-leave-off = Leave off
import-values-skip = Skip these rows
import-values-close-to = close to '{ $label }'
import-values-consequence-skipped = would be skipped
import-values-consequence-blank = left blank
import-values-consequence-as-is = left as is
import-values-consequence-text = kept as text
import-values-consequence-off = left off
import-values-blank = (blank)
import-values-filter-no-match = No match { $count }
import-values-filter-guessed = Guessed { $count }
import-values-filter-all = All
import-values-filter-label = Filter values
import-values-bulk-skip = Skip all { $count }
import-values-bulk-blank = Leave all { $count } blank
import-values-bulk-as-is = Leave all { $count } as is
import-values-scale = { $total } distinct values. Exact matches are linked. Choose what happens to the other { $rest }.
import-values-scale-label = What happens to the other values
import-values-scale-download = Download these values
import-values-col-value = Value in the file
import-values-col-rows = Rows
import-values-col-becomes = Becomes
import-values-col-status = Match and what happens
import-values-all-matched = { $headers }: all values matched.
import-values-strip-checked = { $count ->
    [one] 1 row checked
   *[other] { $count } rows checked
}
import-values-strip-columns = { $count ->
    [one] 1 column needs an answer
   *[other] { $count } columns need answers
}
import-values-strip-skipped = { $count ->
    [one] 1 row would be skipped as things stand
   *[other] { $count } rows would be skipped as things stand
}
import-values-strip-none-skipped = No rows would be skipped
import-values-picker-label = What '{ $value }' becomes
import-values-replace-date = A date, YYYY-MM-DD
import-values-replace-number = A number
import-values-replace-label = What replaces '{ $value }'
import-values-replace-needed = Type what replaces it.
import-values-replace-missing = { $count ->
    [one] 1 value needs what replaces it
   *[other] { $count } values need what replaces them
}
import-values-pill-no-match = No match
import-values-row-count = { $count ->
    [one] 1 row
   *[other] { $count } rows
}
import-values-empty-filter = No values match this filter.
import-values-show-more = Show { $count } more
import-values-matched = { $count ->
    [one] 1 value matched
   *[other] { $count } values matched
}
import-values-show = Show
import-values-hide = Hide
import-values-back = Back to Map columns
import-values-check-again = Check again
import-values-create = Create '{ $value }'
import-values-create-anyway = Create '{ $value }' anyway
import-values-create-under = Create '{ $value }' under { $manufacturer }
import-values-needs-maker = Needs a manufacturer
import-values-leave-unassigned = Leave unassigned
import-values-consequence-unassigned = left unassigned
import-values-consequence-created = will be created
import-values-ambiguous = Matches more than one: { $labels }. Pick one.
import-values-both-new = Both would be created. Pick one spelling.
import-values-recomputed = Recomputed after your { $header } answers
import-values-preview-failed = Couldn't update the models for your { $header } answers. They may be out of date.
import-values-preview-retry = Try again
import-values-under = under { $manufacturer }
import-values-bulk-keep-text = Keep all { $count } as text
import-values-bulk-create-models = Create these { $count } models
import-values-bulk-create-manufacturers = Create these { $count } manufacturers
import-values-bulk-create-groups = Create these { $count } groups
import-values-bulk-off = Leave all { $count } off
import-values-bulk-unassigned = Leave all { $count } unassigned
import-values-scale-create = Create all
# Saved matches: the Match values footer, the Saved matches page
# (SavedMatchesView) and the hub card (SavedMatchesCard).
import-values-footer = Answers are saved when you press Import and used on the next { $noun } import.
import-values-footer-link = Saved matches
import-matches-noun = { $type ->
    [users] user
    [tickets] ticket
    [sites] site
    [asset_records] service history
   *[assets] asset
}
import-matches-nouns = { $type ->
    [users] users
    [tickets] tickets
    [documentation] documentation
    [sites] sites
    [asset_records] service history
   *[assets] assets
}
import-matches-title = Saved matches
import-matches-subtitle = What a spelling in your file becomes in the workspace. Saved the first time someone answers on Match values, then used on every later import of the same type until you delete it.
import-matches-back-hub = Back to Data import
import-matches-back-values = Back to Match values
import-matches-type-label = Import type
import-matches-type-option = { $type ->
    [users] Users
    [tickets] Tickets
    [sites] Sites
    [asset_records] Service history
   *[assets] Assets
} · { $count }
import-matches-values-title = Values · { $count }
import-matches-col-file = In your file
import-matches-col-workspace = In the workspace
import-matches-col-saved-by = Saved by
import-matches-becomes = becomes
import-matches-actions = Actions
import-matches-created = created
import-matches-kept-as-text = Kept as text
import-matches-left-as-is = Left as is
import-matches-left-off = Left off
import-matches-left-unassigned = Left unassigned
import-matches-left-blank = Left blank
import-matches-no-manufacturer = No manufacturer
import-matches-saved-by = { $name }, { $date }
import-matches-former-member = A former member
import-matches-open-import = Open that import
import-matches-delete = Delete
import-matches-delete-hint = The next import asks about this value again
import-matches-search = Search values and fields
import-matches-search-label = Search saved matches
import-matches-count = { $count } saved
import-matches-count-filtered = { $shown } of { $total } shown
import-matches-section-filtered = { $shown } of { $total }
import-matches-no-results = No saved match contains that.
import-matches-delete-all = { $count ->
    [one] Delete the saved match for { $nouns }
   *[other] Delete all { $count } saved matches for { $nouns }
}
import-matches-delete-all-hint = The next { $noun } import asks about every value again.
import-matches-delete-all-title = { $count ->
    [one] Delete the saved match for { $nouns }?
   *[other] Delete all { $count } saved matches for { $nouns }?
}
import-matches-delete-all-body = The next { $noun } import will ask about every value again. Column matching from your latest import is kept; the Columns card below shows it, and the next import's Map columns step replaces it.
import-matches-delete-all-confirm = Delete all
import-matches-deleted-all = Deleted. The next { $noun } import will ask about every value again.
import-matches-deleted-one = Deleted. The next { $noun } import will ask about '{ $value }' again.
import-matches-delete-failed = Couldn't delete. Try again.
import-matches-empty = Nothing saved yet. When an import asks what a value or column in your file means, the answer is saved here and used on the next import.
import-matches-load-failed = Saved matches didn't load.
import-matches-retry = Try again
import-matches-columns-title = Columns · { $count }
import-matches-columns-title-empty = Columns
import-matches-columns-from = { $count } columns from { $who }: { $mapped ->
    [one] 1 goes to a field.
   *[other] { $mapped } go to a field.
}
import-matches-columns-off = { $count } not imported ({ $list }).
import-matches-columns-replaces = Your next { $noun } import's Map columns step replaces this.
import-matches-columns-empty = No { $noun } import has been checked yet. The latest one sets how its column headers are matched next time.
import-matches-who = { $name }'s import on { $date }
import-matches-who-unknown = an earlier import on { $date }
import-matches-no-field = No field
import-matches-show-columns = Show columns
import-matches-hide-columns = Hide columns
import-matches-manage = Manage
import-matches-hub-more = and { $count } more
import-matches-hub-line = { $values ->
    [one] 1 value
   *[other] { $values } values
} and { $columns ->
    [one] 1 column
   *[other] { $columns } columns
} for { $nouns }, latest from { $who }.
import-matches-hub-line-values = { $values ->
    [one] 1 value
   *[other] { $values } values
} for { $nouns }.
import-review-values-matched = All values matched automatically
import-review-values-see = See them
import-review-checked = { $count ->
    [one] 1 row checked.
   *[other] { $count } rows checked.
   }
import-review-created = { $count } new
import-review-updated = { $count } updated
import-review-will-import = { $count } will be imported: { $parts }.
import-review-nothing = Nothing will be imported.
import-review-skipped = { $count } skipped.
import-review-top-problems = Top problems
import-review-problem-rows = { $count ->
    [one] 1 row
   *[other] { $count } rows
   }
import-review-whole-row = Whole row
import-review-col-row = Row
import-review-unchanged = { $count } unchanged.
import-review-tile-unchanged = Unchanged
import-review-notice-no-key = { $count ->
    [one] 1 row has no asset tag or serial number. Importing this file again would create it again.
   *[other] { $count } rows have no asset tag or serial number. Importing this file again would create them again.
   }
import-review-notice-restore-changed-since = { $count ->
    [one] 1 value changed since this import. It's left as it is.
   *[other] { $count } values changed since this import. They're left as they are.
   }
import-review-notice-location-snapped = { $count ->
    [one] 1 location matched an existing spelling.
   *[other] { $count } locations matched an existing spelling.
   }
import-review-rows-heading = Rows
import-review-download-report = Download error report (.csv)
import-review-filter-label = Show rows
import-review-filter-all = All ({ $count })
import-review-filter-skipped = Skipped ({ $count })
import-review-filter-create = New ({ $count })
import-review-filter-update = Updated ({ $count })
import-review-filter-unchanged = Unchanged ({ $count })
import-review-col-name = Name
import-review-outcome-create = New
import-review-outcome-update = Updated
import-review-outcome-unchanged = Unchanged
import-review-outcome-skipped = Skipped
import-review-rows-range = Rows { $from } to { $to } of { $total }
import-review-rows-previous = Previous
import-review-rows-next = Next
import-review-rows-loading = Loading rows
import-review-rows-none = No rows to show.
import-error-report-failed = The error report couldn't be downloaded. Try again.
import-review-back = Back to Map columns
import-review-skip-reason = { $count } will be skipped and listed in the error report.
import-review-nothing-to-import = Nothing to import
import-review-import = { $count ->
    [one] Import 1 row
   *[other] Import { $count } rows
   }
import-review-importing = Importing
import-review-confirm-title = { $count ->
    [one] Import 1 row?
   *[other] Import { $count } rows?
   }
import-review-confirm-skipped = { $count ->
    [one] 1 row with errors will be skipped.
   *[other] { $count } rows with errors will be skipped.
   }
import-review-tile-new = New
import-review-tile-updated = Updated
import-review-tile-skipped = Skipped
import-review-col-outcome = Outcome
import-review-col-detail = Detail
import-review-col-tag = Tag
import-review-col-serial = Serial
import-review-col-email = Email
import-review-row-number = Row { $row }
import-review-fix-values = Fix at Match values
import-review-fix-map = Fix at Map columns
import-review-download-rows = Download these rows
import-review-ni-title = Not imported from this file
import-review-ni-title-count = { $count ->
    [one] Not imported from this file (1 column)
   *[other] Not imported from this file ({ $count } columns)
   }
import-review-ni-none = Everything in the file lands somewhere.
import-review-ni-unmapped = { $count ->
    [one] 1 column with no field chosen
   *[other] { $count } columns with no field chosen
   }
import-review-ni-ignored = { $count ->
    [one] 1 value · Don't import
   *[other] { $count } values · Don't import
   }
import-review-ni-attribute-rows = { $count ->
    [one] 1 value on { $kind } rows
   *[other] { $count } values on { $kind } rows
   }
import-review-ni-attribute-reason = { $kind } assets have no { $header }, left out
import-review-ni-group-rows = { $count ->
    [one] '{ $value }' on 1 row
   *[other] '{ $value }' on { $count } rows
   }
import-review-ni-group-reason = unknown group, left off
import-review-ni-person-rows = { $values ->
    [one] 1 email
   *[other] { $values } emails
   } on { $count ->
    [one] 1 row
   *[other] { $count } rows
   }
import-review-ni-person-reason = { $values ->
    [one] not a member, left unassigned
   *[other] not members, left unassigned
   }
import-review-new-title = New in your workspace
import-review-new-manufacturers = Manufacturers ({ $count })
import-review-new-models = Models ({ $count })
import-review-new-groups = Groups ({ $count })
import-review-new-not-right = Not right?
import-review-new-change = Change the answers at Match values
import-review-changes-title = What changes
import-review-changes-records = { $type ->
    [users] { $count ->
        [one] 1 user
       *[other] { $count } users
       }
    [tickets] { $count ->
        [one] 1 ticket
       *[other] { $count } tickets
       }
    [sites] { $count ->
        [one] 1 place
       *[other] { $count } places
       }
    [asset_records] { $count ->
        [one] 1 record
       *[other] { $count } records
       }
   *[other] { $count ->
        [one] 1 asset
       *[other] { $count } assets
       }
   }
import-review-changes-constant = set for every row
import-review-changes-others = { $count ->
    [one] (and 1 other change)
   *[other] (and { $count } other changes)
   }
import-review-changes-new = New
import-review-changes-blanks = Blank cells never change an existing value. Columns set to Don't import are left alone.
import-review-empty-skipped = No skipped rows. Every row checks out.
import-review-empty-new = { $type ->
    [users] No new users. Every row matched an existing user.
    [tickets] No new tickets.
    [sites] No new sites or locations.
    [asset_records] No new records.
   *[other] No new assets. Every row matched an existing asset.
   }
import-review-empty-updated = No updates. Every matched row is unchanged.
import-review-detail-changes = Changes:
import-review-detail-none = No changes
import-review-detail-skipped = Skipped:
import-review-detail-left-out = { $fields } left out
import-review-blank = blank
import-review-keyboard = Keyboard
import-review-keyboard-help = j and k move the row highlight. The left and right arrows change the filter. Enter on a top problem runs its fix.
import-review-confirm-both = { $type ->
    [users] { $created ->
        [one] 1 person will be added and { $updated } updated.
       *[other] { $created } people will be added and { $updated } updated.
       }
    [sites] { $created ->
        [one] 1 place will be created and { $updated } updated.
       *[other] { $created } places will be created and { $updated } updated.
       }
    [asset_records] { $created ->
        [one] 1 record will be created and { $updated } updated.
       *[other] { $created } records will be created and { $updated } updated.
       }
   *[other] { $created ->
        [one] 1 asset will be created and { $updated } updated.
       *[other] { $created } assets will be created and { $updated } updated.
       }
   }
import-review-confirm-created = { $type ->
    [users] { $count ->
        [one] 1 person will be added.
       *[other] { $count } people will be added.
       }
    [tickets] { $count ->
        [one] 1 ticket will be created.
       *[other] { $count } tickets will be created.
       }
    [sites] { $count ->
        [one] 1 place will be created.
       *[other] { $count } places will be created.
       }
    [asset_records] { $count ->
        [one] 1 record will be created.
       *[other] { $count } records will be created.
       }
   *[other] { $count ->
        [one] 1 asset will be created.
       *[other] { $count } assets will be created.
       }
   }
import-review-confirm-updated = { $type ->
    [users] { $count ->
        [one] 1 person will be updated.
       *[other] { $count } people will be updated.
       }
    [sites] { $count ->
        [one] 1 place will be updated.
       *[other] { $count } places will be updated.
       }
    [asset_records] { $count ->
        [one] 1 record will be updated.
       *[other] { $count } records will be updated.
       }
   *[other] { $count ->
        [one] 1 asset will be updated.
       *[other] { $count } assets will be updated.
       }
   }
import-review-confirm-unchanged = { $type ->
    [users] { $count ->
        [one] 1 row matches an existing user and is unchanged.
       *[other] { $count } rows match existing users and are unchanged.
       }
    [sites] { $count ->
        [one] 1 row matches a place already there and is unchanged.
       *[other] { $count } rows match places already there and are unchanged.
       }
    [asset_records] { $count ->
        [one] 1 row matches a record already there and is unchanged.
       *[other] { $count } rows match records already there and are unchanged.
       }
   *[other] { $count ->
        [one] 1 row matches an existing asset and is unchanged.
       *[other] { $count } rows match existing assets and are unchanged.
       }
   }
import-review-count-manufacturers = { $count ->
    [one] 1 manufacturer
   *[other] { $count } manufacturers
   }
import-review-count-models = { $count ->
    [one] 1 model
   *[other] { $count } models
   }
import-review-count-groups = { $count ->
    [one] 1 group
   *[other] { $count } groups
   }
import-review-confirm-catalog = { $list } will be created.
import-review-confirm-columns = { $count ->
    [one] 1 column from the file won't be imported.
   *[other] { $count } columns from the file won't be imported.
   }
import-review-plan-changed-more = { $count ->
    [one] Something changed since you checked: 1 more row would be skipped. Review the new plan.
   *[other] Something changed since you checked: { $count } more rows would be skipped. Review the new plan.
   }
import-review-plan-changed-fewer = { $count ->
    [one] Something changed since you checked: 1 fewer row would be skipped. Review the new plan.
   *[other] Something changed since you checked: { $count } fewer rows would be skipped. Review the new plan.
   }
import-done-heading = Import complete
import-done-headline = { $count ->
    [one] 1 row imported: { $parts }.
   *[other] { $count } rows imported: { $parts }.
   }
import-done-created = { $type ->
    [users] { $count ->
        [one] 1 person added
       *[other] { $count } people added
       }
    [tickets] { $count ->
        [one] 1 ticket created
       *[other] { $count } tickets created
       }
    [sites] { $count ->
        [one] 1 place created
       *[other] { $count } places created
       }
    [asset_records] { $count ->
        [one] 1 record created
       *[other] { $count } records created
       }
   *[other] { $count ->
        [one] 1 asset created
       *[other] { $count } assets created
       }
   }
import-done-updated = { $count } updated
import-done-nothing = Nothing was imported.
import-done-fix-hint = Fix the rows in the report and upload it again. The Row and Errors columns are ignored, and columns with the same headers are matched again automatically.
import-done-imported-event = Created assets show 'Imported' in their status history.
import-done-created-title = Created in your workspace
import-done-view = { $type ->
    [users] View these users
    [tickets] View these tickets
    [sites] View Places
    [asset_records] View assets
   *[other] View these assets
   }
import-done-another = Import another file like this
import-done-next-sheet = Import the next sheet: { $sheet }
import-done-sign-in-pending =
    { $count ->
        [one] This person can't sign in yet.
       *[other] These { $count } people can't sign in yet.
    }
import-done-send-invites =
    { $count ->
        [one] Send invite
       *[other] Send invites
    }
import-done-sign-in-sso = They sign in with { $provider } once their accounts exist there.
import-done-invites-sent =
    { $count ->
        [one] Invite sent to 1 person.
       *[other] Invites sent to { $count } people.
    }
import-done-invites-email-off = Email isn't set up, so invites can't be sent.
import-done-invites-failed =
    { $count ->
        [one] 1 invite wasn't sent. Try again.
       *[other] { $count } invites weren't sent. Try again.
    }
import-done-invites-error = Couldn't send the invites. Try again.
import-history-title = Recent imports
import-history-empty = No imports yet. Your first import will show here with its counts, and you can come back to it for 30 days.
import-history-load-failed = Recent imports didn't load.
import-history-state-draft = Draft
import-history-state-imported = Imported
import-history-state-expired = Expired
import-history-state-removed = Removed
import-history-count-removed-pages = { $deleted } removed · { $kept } kept
import-history-draft-on-map = Draft on Map columns
import-history-draft-on-review = Draft on Review
import-history-draft-on-pages = Draft on Pages
import-history-docs-importing = Importing
import-history-count-new = { $count } new
import-history-count-updated = { $count } updated
import-history-count-unchanged = { $count } unchanged
import-history-count-skipped = { $count } skipped
import-history-count-none = Nothing imported
import-history-resume = Resume
import-history-view = View
import-history-cannot-resume = Cannot resume
import-history-expired-resume = This draft expired 30 days after its last change and can't be resumed. Upload the file again.
import-file-missing = This import's file is no longer available. Upload the file again.
import-history-options-constants = { $count ->
    [one] 1 value set for every row
   *[other] { $count } values set for every row
   }
import-detail-title = Import on { $date }
import-detail-state = State
import-detail-options = Options
import-detail-mapping = Mapping
import-detail-kept-30-days = Details kept for 30 days. Counts, options and the mapping stay.
import-detail-restores = Restores
import-detail-restored-by = Restored by
import-detail-expired = This draft wasn't imported and can't be resumed.
import-detail-load-failed = This import didn't load.
import-review-changes-blank-before = { $count ->
    [one] 1 field was blank before.
   *[other] { $count } fields were blank before.
   }
import-history-count-removed = { $created ->
    [one] { $deleted } of 1 asset removed
   *[other] { $deleted } of { $created } assets removed
   }
import-detail-state-removed = { $created ->
    [one] Imported · { $deleted } of 1 asset removed
   *[other] Imported · { $deleted } of { $created } assets removed
   }
import-remove-button = Remove imported assets
import-remove-window = Only assets nobody has changed since. Until { $date }.
import-remove-window-closed = Removal window closed { $date }.
import-remove-load-failed = Couldn't check the imported assets. Try again.
import-remove-failed = Removing the imported assets failed and nothing was deleted.
import-remove-already-removed = The assets this import created were already removed.
import-remove-nothing-none-created = This import created no assets, so there is nothing to remove.
import-remove-nothing-all-gone = The assets this import created were already deleted.
import-remove-nothing-all-changed = Every asset this import created has been changed since, so nothing was deleted.
import-remove-not-committed = This import wasn't committed, so it created nothing to remove.
import-remove-still-running = Still removing. This page updates when it finishes.
import-remove-still-running-later = Removing is taking longer than expected. Come back to this page later to see how it ended.
import-remove-title = { $count ->
    [one] Delete 1 asset?
   *[other] Delete { $count } assets?
   }
import-remove-title-none = Nothing to delete
import-remove-confirm = { $count ->
    [one] Delete 1 asset
   *[other] Delete { $count } assets
   }
import-remove-created = { $count ->
    [one] This import created 1 asset.
   *[other] This import created { $count } assets.
   }
import-remove-deletable = { $count ->
    [one] 1 has not been changed since and will be deleted.
   *[other] { $count } have not been changed since and will be deleted.
   }
import-remove-kept = { $count ->
    [one] 1 has been changed since and will be kept: { $reasons }.
   *[other] { $count } have been changed since and will be kept: { $reasons }.
   }
import-remove-gone = { $count ->
    [one] 1 was already deleted.
   *[other] { $count } were already deleted.
   }
import-remove-catalog = { $list } created by this import will be removed if nothing else uses them.
import-remove-which-kept = { $count ->
    [one] Which one is kept
   *[other] Which { $count } are kept
   }
import-remove-group-edited = { $count } edited
import-remove-group-photos = { $count } with photos
import-remove-group-files = { $count } with files
import-remove-group-ticket = { $count ->
    [one] 1 linked to a ticket
   *[other] { $count } linked to tickets
   }
import-remove-group-status-changed = { $count } with a status change
import-remove-group-loan = { $count } with a loan record
import-remove-group-disposed = { $count } disposed
import-remove-group-audited = { $count } audited
import-remove-group-usage = { $count } with usage logged
import-remove-group-group-added = { $count } added to a group
import-remove-group-directory = { $count } in a directory group
import-remove-group-synced = { $count } now synced
import-remove-group-referenced = { $count } referenced by another asset
import-remove-reason-edited = Edited on { $date }
import-remove-reason-edited-by = Edited on { $date } by { $name }
import-remove-reason-status-changed = Status changed since
import-remove-reason-loan = Has a loan record
import-remove-reason-disposed = Disposed
import-remove-reason-photos = { $count ->
    [one] Has 1 photo
   *[other] Has { $count } photos
   }
import-remove-reason-files = { $count ->
    [one] Has 1 file
   *[other] Has { $count } files
   }
import-remove-reason-audited = Audited on { $date }
import-remove-reason-usage = Usage logged
import-remove-reason-group-added = Added to a group since
import-remove-reason-ticket = Linked to ticket #{ $id }
import-remove-reason-directory = In a directory group
import-remove-reason-synced-intune = Now synced from Intune
import-remove-reason-synced-entra = Now synced from Microsoft Entra
import-remove-reason-synced-generic = Now synced from an external source
import-remove-reason-referenced = Referenced by '{ $name }'
import-remove-result = { $count ->
    [one] 1 asset deleted on { $date } by { $name }.
   *[other] { $count } assets deleted on { $date } by { $name }.
   }
import-remove-result-anonymous = { $count ->
    [one] 1 asset deleted on { $date }.
   *[other] { $count } assets deleted on { $date }.
   }
import-remove-result-kept = { $count } kept.
import-previous-download = Download previous values (.csv)
import-previous-help = Import this file to put the previous values back. A field that was blank before can't be restored this way, because blank cells never change a value.
import-previous-help-blank = { $count ->
    [one] Import this file to put the previous values back. A field that was blank before can't be restored this way, because blank cells never change a value; 1 such field is listed in the import's What changes card.
   *[other] Import this file to put the previous values back. A field that was blank before can't be restored this way, because blank cells never change a value; { $count } such fields are listed in the import's What changes card.
   }
import-previous-none = No updates in this import
import-previous-failed = Couldn't download the previous values.
import-restore = Restore previous values
import-restore-failed = Couldn't start the restore.
import-restore-nothing = Nothing to restore. Every value this import wrote has changed since, or was blank before.
import-restore-assets-only = Previous values are kept for asset imports only.
import-restore-not-committed = This import wasn't committed, so it changed nothing.
import-restore-busy = This import is being changed. Try again in a moment.
import-field-assets-name = Name
import-field-assets-kind = Kind
import-field-assets-asset-tag = Asset tag
import-field-assets-serial-number = Serial number
import-field-assets-status = Status
import-field-assets-status-label = Status name
import-field-assets-location = Location
import-field-assets-notes = Notes
import-field-assets-quantity = Quantity
import-field-assets-unit = Unit
import-field-assets-low-stock-threshold = Low stock threshold
import-field-assets-purchase-date = Purchase date
import-field-assets-purchase-cost = Purchase cost
import-field-assets-purchase-currency = Purchase currency
import-field-assets-site = Site
import-field-assets-site-location = Location in site
import-field-assets-usual-site = Usual site
import-field-assets-usual-site-location = Usual location in site
import-field-assets-primary-user = Primary user
import-field-assets-manufacturer = Manufacturer
import-field-assets-model = Model
import-field-assets-groups = Groups
import-field-users-email = Email
import-field-users-name = Name
import-field-users-first-name = First name
import-field-users-last-name = Last name
import-field-users-role = Role
import-field-users-pronouns = Pronouns
import-field-tickets-title = Title
import-field-tickets-workflow-state = Status
import-field-tickets-priority = Priority
import-field-tickets-due-date = Due date
import-field-tickets-requester-email = Requester email
import-field-tickets-assignee-email = Assignee email
import-field-tickets-category = Category

# Error page (ErrorView)
error-page-default-code = 404
error-page-default-message = Page not found
error-page-description = The page you're looking for doesn't exist or you may not have access to it.
error-page-go-back = Go back
error-page-go-home = Go to Dashboard
error-page-debug-title = Debug Controls (press 'd' to toggle)
error-page-debug-master-toggle = Master Effects Toggle

# No workspace access (NoWorkspaceAccessView)
no-workspace-access-title = No workspace yet
no-workspace-access-message = You're signed in, but this account hasn't been added to a workspace on this server.
no-workspace-access-account-label = Account
no-workspace-access-server-label = Server
no-workspace-access-description = An administrator adds people to workspaces. Once you've been added, check again to open yours.
no-workspace-access-check-again = Check again
no-workspace-access-wrong-account = Not your account?
no-workspace-access-sign-out = Sign out
# Where requesters find their requests, from the app.
requester-portal-link-toggle = Looking for your requests?
requester-portal-link-help = If you ask your organization for help, your requests are at its support portal. Enter its address, or its name on Nosdesk.
requester-portal-link-label = Support portal
requester-portal-link-placeholder = acme or support.acme.com
requester-portal-link-invalid = That doesn't look like an address.
requester-portal-link-open = Open in browser
requester-portal-title = Your requests are in the portal
requester-portal-message = This app is for your support team. Your requests and replies are in your organization's support portal, which has opened in your browser, already signed in.
requester-portal-open = Open the portal
requester-portal-another-account = Use another account
requester-portal-open-failed = The portal couldn't be opened. Try again.
route-title-requester-portal = Your requests
route-title-no-workspace-access = No workspace yet

# PDF viewer (PDFViewerView)
pdf-viewer-default-filename = Document
pdf-viewer-close = Close
pdf-viewer-copy-link = Copy link
pdf-viewer-link-copied = Link copied
pdf-viewer-link-copy-failed = Couldn't copy the link
pdf-viewer-error-title = Couldn't open the PDF
pdf-viewer-error-body = Something went wrong while opening it. Try again, or go back and download the file.
pdf-viewer-error-no-source = This link doesn't name a file to open.
pdf-viewer-not-found-title = This PDF isn't available
pdf-viewer-not-found-body = It may have been deleted, or you may not have access to it.
pdf-viewer-invalid-title = This file can't be shown
pdf-viewer-invalid-body = It isn't a valid PDF, or it's damaged. Go back and download it to open it in another app.
pdf-viewer-network-title = Couldn't download the PDF
pdf-viewer-network-body = Check your connection, then try again.
pdf-viewer-try-again = Try again
pdf-viewer-locked-title = This PDF is password protected
pdf-viewer-locked-body = Enter its password to open it.
pdf-viewer-locked-enter-password = Enter password
pdf-viewer-password-title = Password required
pdf-viewer-password-description = Enter the password for { $filename }.
pdf-viewer-password-label = Password
pdf-viewer-password-incorrect = That password isn't right. Try again.
pdf-viewer-password-cancel = Cancel
pdf-viewer-password-open = Open

# Settings: MFA (MFASettings) - two-factor authentication setup, verify, backup codes, disable
settings-mfa-title = Two-factor authentication
settings-mfa-title-success = Two-factor authentication is set up
settings-mfa-toggle-label = Turn on two-factor authentication
settings-mfa-toggle-description-enabled = Your account is protected with 2FA
settings-mfa-toggle-description-disabled = Secure your account with an authenticator app
settings-mfa-admin-status-enabled = Enabled
settings-mfa-admin-status-disabled = Not enabled
settings-mfa-admin-backup-codes-generated = · Backup codes generated
settings-mfa-admin-disable = Disable
settings-mfa-admin-disabling = Disabling...
settings-mfa-admin-note = MFA setup requires the account owner's authenticator app.
settings-mfa-admin-disable-success = Two-factor authentication has been disabled for this user
settings-mfa-admin-disable-error = Failed to disable MFA
settings-mfa-admin-load-error = Failed to load MFA status for this user
settings-mfa-setup-init-error = Failed to initialize MFA setup
settings-mfa-setup-not-ready = MFA setup not initialized properly
settings-mfa-manual-toggle = Can't scan? Enter the code manually
settings-mfa-manual-instructions = Enter this secret key in your authenticator app:
settings-mfa-copy-button = Copy
settings-mfa-copied-button = Copied!
settings-mfa-copy-tooltip = Copy to clipboard
settings-mfa-copied-tooltip = Copied to clipboard!
settings-mfa-copy-error = Failed to copy to clipboard
settings-mfa-verify-heading = Enter verification code
settings-mfa-verify-instructions = Enter the 6-digit code from your authenticator app:
settings-mfa-verify-aria-label = MFA verification code
settings-mfa-verify-button = Verify
settings-mfa-verifying-button = Verifying...
settings-mfa-verify-invalid-length = Please enter a valid 6-digit code
settings-mfa-verify-missing-secret = MFA secret is missing. Please restart the setup process.
settings-mfa-verify-invalid-code = Invalid verification code. Please try again.
settings-mfa-verify-incomplete-login = MFA enabled but login response was incomplete
settings-mfa-qr-alt = MFA QR Code
settings-mfa-verifying-heading = Verifying code
settings-mfa-verifying-message = Please wait while we verify your authenticator code...
settings-mfa-disable-password-prompt = Please enter your password to disable MFA:
settings-mfa-backup-codes-heading = Backup codes
settings-mfa-backup-codes-description = Save these backup codes in a secure location. You can use them to access your account if you lose your authenticator device.
settings-mfa-backup-codes-download = Download
settings-mfa-backup-codes-download-tooltip = Download backup codes as text file
settings-mfa-backup-codes-download-success = Backup codes downloaded successfully
# Recovery-codes .txt export, shared by MFA and passkey setup (see useRecoveryCodesFile).
recovery-codes-file-title = Nosdesk Recovery Codes
recovery-codes-file-warning = IMPORTANT: Save these recovery codes in a secure location.
recovery-codes-file-usage = Each code can only be used once to access your account if you lose your authenticator device or passkey.
recovery-codes-file-codes-heading = Recovery Codes:
recovery-codes-file-generated = Generated on: { $date }
settings-mfa-success-heading = Two-factor authentication is on
settings-mfa-success-message = Your account is now protected with 2FA. You'll need to enter a code from your authenticator app when signing in.
settings-mfa-success-cta = Start using Nosdesk

# Settings: auth methods (AuthMethodsSettings) - linked sign-in providers and active session management
settings-auth-methods-section-title = Sign-in methods
settings-auth-methods-type-local = Email and password
settings-auth-methods-type-microsoft = Microsoft
settings-auth-methods-primary-badge = Primary
settings-auth-methods-added-suffix = · Added { $date }
settings-auth-methods-remove = Remove
settings-auth-methods-connect-microsoft = Connect Microsoft account
settings-auth-methods-connect-microsoft-already = Already connected
settings-auth-methods-connect-microsoft-provider = Azure AD / Entra ID
settings-auth-methods-link-success = { $provider } account linked successfully
settings-auth-methods-link-error = Failed to link { $provider } account
settings-auth-methods-remove-success = Authentication method removed successfully
settings-auth-methods-remove-error = Failed to remove authentication method

# Shared common chrome — keys used by primitive components like
# Modal.vue. Kept under the "common-*" namespace so primitives
# don't depend on feature-specific FTL slices.
common-modal-close = Close modal
form-textarea-resize-grip-label = Drag to resize

# Editor: toolbar (CollaborativeEditor)
editor-toolbar-text-style = Text Style
editor-toolbar-bold = Bold
editor-toolbar-italic = Italic
editor-toolbar-bullet-list = Bullet List
editor-toolbar-numbered-list = Numbered List
editor-toolbar-insert = Insert
editor-toolbar-undo = Undo
editor-toolbar-redo = Redo
editor-toolbar-table = Table
editor-toolbar-done = Done
editor-toolbar-label = Formatting
editor-toolbar-revision-history = Revision History
editor-toolbar-editing-with = Editing with:
editor-toolbar-connection-connecting = Connecting...
editor-toolbar-connection-reconnecting = Reconnecting...
editor-toolbar-connection-disconnected = Disconnected
editor-toolbar-connection-signed-out = Signed out. Sign in again to save changes.
editor-toolbar-connection-no-access = No access. Changes here won't be saved.
editor-toolbar-connection-gone = Deleted. Changes here won't be saved.
# The server refused a page that needs a newer editor than this build's.
editor-outdated-reload = This page uses a newer version of Nosdesk. Reload to keep editing.
editor-outdated-reload-button = Reload
editor-outdated-update-app = Update the Nosdesk app to edit this page.
editor-toolbar-user-title = { $name }
editor-toolbar-user-title-uuid = { $name } (UUID: { $uuid })

# Editor: text style menu (CollaborativeEditor)
editor-type-menu-plain = Plain
editor-type-menu-heading-1 = Heading 1
editor-type-menu-heading-2 = Heading 2
editor-type-menu-heading-3 = Heading 3
editor-type-menu-blockquote = Blockquote
editor-type-menu-code-block = Code Block

# Editor: insert menu (CollaborativeEditor)
editor-insert-menu-bullet-list = Bullet List
editor-insert-menu-numbered-list = Numbered List
editor-insert-menu-blockquote = Blockquote
editor-insert-menu-code-block = Code Block
editor-insert-menu-link = Link
editor-insert-menu-embed-document = Embed Document
editor-insert-menu-image = Image
editor-insert-menu-take-photo = Take Photo
editor-insert-menu-table = Table

# Editor: table controls (TableControls, tableView, tableMenus)
editor-table-actions = Table actions
editor-table-add-row = Add row
editor-table-add-column = Add column
editor-table-insert-row-here = Insert row here
editor-table-insert-column-here = Insert column here
editor-table-row-actions = Row { $row } actions
editor-table-column-actions = Column { $column } actions
editor-table-menu-row = Row { $row }
editor-table-menu-column = Column { $column }
editor-table-menu-table = Table
editor-table-menu-cells = Selected cells
editor-table-insert-row-above = Insert row above
editor-table-insert-row-below = Insert row below
editor-table-insert-column-left = Insert column left
editor-table-insert-column-right = Insert column right
editor-table-move-up = Move up
editor-table-move-down = Move down
editor-table-move-left = Move left
editor-table-move-right = Move right
editor-table-header-row = Header row
editor-table-header-column = Header column
editor-table-align-left = Align left
editor-table-align-center = Align center
editor-table-align-right = Align right
editor-table-reset-width = Reset width
editor-table-reset-widths = Reset column widths
editor-table-clear = Clear contents
editor-table-delete-row = Delete row
editor-table-delete-column = Delete column
editor-table-delete-table = Delete table
editor-table-merge = Merge cells
editor-table-split = Split cell
editor-table-copy-markdown = Copy as Markdown
editor-table-bar-merge = Merge
editor-table-bar-split = Split
editor-table-bar-clear = Clear
editor-table-bar-clear-title = Clear contents (Backspace)
editor-table-bar-more = More
editor-table-deleted = Table deleted
editor-table-undo = Undo
editor-table-copied-markdown = Copied as Markdown
editor-table-copied-html = Copied as HTML
editor-table-copied-html-detail = This table holds more than a Markdown table can, such as merged cells or a header column, so it copies as an HTML table.
editor-table-copy-failed = Couldn't copy the table to the clipboard.

# Editor: code block language prompt (CollaborativeEditor)
editor-code-block-language-prompt = Enter language for syntax highlighting (optional):

# Editor: mention dropdown (CollaborativeEditor)
editor-mention-searching = Searching for "{ $query }"
editor-mention-no-results = No users found
editor-mention-hint-navigate = Navigate
editor-mention-hint-select = Select
editor-mention-hint-close = Close

# Editor: link tooltip (LinkTooltip)
editor-link-tooltip-placeholder = Enter URL...
editor-link-tooltip-apply = Apply
editor-link-tooltip-cancel = Cancel
editor-link-tooltip-edit = Edit link
editor-link-tooltip-remove = Remove link
editor-link-tooltip-refused = Links can go to a web, email or phone address.

# Editor: document picker (DocumentPicker)
editor-doc-picker-title = Embed Document
editor-doc-picker-close = Close
editor-doc-picker-search-placeholder = Search documents...
editor-doc-picker-empty = No documents found.

# Editor: revision history panel (RevisionHistory)
editor-revision-history-title = Revision History

# Editor: revision list (RevisionList)
editor-revisions-empty-title = No revisions yet
editor-revisions-empty-hint = Revisions are created when you make changes
editor-revisions-current-version = Current Version
editor-revisions-by = By:
editor-revisions-more-contributors = +{ $count }
editor-revisions-word-count = { $count } { $count ->
    [one] word
   *[other] words
  }
editor-revisions-restore-button = Restore This Version
editor-revisions-restoring = Restoring...
editor-revisions-unknown-user = Unknown
editor-revisions-load-error = Failed to load revisions
editor-revisions-restore-error = Failed to restore revision
editor-revisions-just-now = Just now
editor-revisions-minutes-ago = { $minutes }m ago
editor-revisions-hours-ago = { $hours }h ago
editor-revisions-days-ago = { $days }d ago
editor-revisions-confirm-title = Restore Revision?
editor-revisions-confirm-body = This will restore the ticket to revision { $revision }. This action will replace the current content with the selected revision.
editor-revisions-confirm-note = Note: A new revision will be created so you can always undo this change.
editor-revisions-confirm-cancel = Cancel
editor-revisions-confirm-restore = Restore
# Ticket media: attachment preview (AttachmentPreview)
ticket-media-attachment-voice-message = Voice message
ticket-media-attachment-file-fallback = File
ticket-media-attachment-pdf-document = PDF document.{ $ext }
ticket-media-attachment-video = Video.{ $ext }
ticket-media-attachment-audio = Audio.{ $ext }
ticket-media-attachment-image = Image.{ $ext }
ticket-media-attachment-file = File.{ $ext }
ticket-media-attachment-download = Download attachment
ticket-media-attachment-open = Open { $name }
ticket-media-attachment-download-image = Download image
ticket-media-attachment-download-animated = Download animated image
ticket-media-attachment-download-pdf = Download PDF
ticket-media-attachment-delete-audio = Delete audio
ticket-media-attachment-delete-video = Delete video
ticket-media-attachment-delete-image = Delete image
ticket-media-attachment-delete-pdf = Delete PDF
ticket-media-attachment-delete-file = Delete file
ticket-media-attachment-format-unsupported = This image format is not supported by your browser
ticket-media-attachment-loading-pdf = Loading PDF
ticket-media-attachment-pdf-label = PDF
ticket-media-attachment-animated-badge = ANIMATED
ticket-media-attachment-preview-title-animated = Animated image preview
ticket-media-attachment-preview-title-image = Image preview
ticket-media-attachment-preview-title-video = Video preview

# Ticket media: audio player (AudioPlayer)
ticket-media-audio-play = Play
ticket-media-audio-pause = Pause
ticket-media-audio-loading = Loading...
ticket-media-audio-transcription = Transcription

# Ticket media: voice recorder (VoiceRecorder)
ticket-media-voice-recording = Recording
ticket-media-voice-cancel = Cancel
ticket-media-voice-stop = Stop Recording
ticket-media-voice-mic-error = Could not access microphone. Please check your permissions.

# Ticket media: video player (VideoPlayer)
ticket-media-video-play = Play
ticket-media-video-pause = Pause
ticket-media-video-mute = Mute
ticket-media-video-unmute = Unmute
ticket-media-video-fullscreen-enter = Enter fullscreen
ticket-media-video-fullscreen-exit = Exit fullscreen

# Ticket media: PDF viewer (PDFViewer)
ticket-media-pdf-aria = PDF viewer
ticket-media-pdf-loading = Loading PDF...
ticket-media-pdf-zoom-out = Zoom out
ticket-media-pdf-zoom-in = Zoom in
ticket-media-pdf-download = Download PDF
ticket-media-pdf-toolbar = PDF controls
ticket-media-pdf-page-input = Page
ticket-media-pdf-page-total = of { $total }
ticket-media-pdf-page-status = Page { $page } of { $total }
ticket-media-pdf-zoom = Zoom
ticket-media-pdf-zoom-auto = Automatic
ticket-media-pdf-zoom-page-width = Page width
ticket-media-pdf-zoom-page-fit = Whole page
ticket-media-pdf-rotate = Rotate
ticket-media-pdf-find = Find in document
ticket-media-pdf-find-placeholder = Find
ticket-media-pdf-find-count = { $current } of { $total }
ticket-media-pdf-find-none = No matches
ticket-media-pdf-find-previous = Previous match
ticket-media-pdf-find-next = Next match
ticket-media-pdf-find-match-case = Match case
ticket-media-pdf-find-close = Close find
ticket-media-pdf-print = Print
ticket-media-pdf-print-preparing = Preparing to print: page { $done } of { $total }
ticket-media-pdf-print-cancel = Cancel
ticket-media-pdf-print-failed = Couldn't print the PDF
ticket-media-pdf-downloading-percent = Downloading: { $percent }%
ticket-media-pdf-downloading-size = Downloading: { $size } MB
ticket-media-pdf-page-landmark = Page { $page }
ticket-media-pdf-annotation-type = { $type } annotation
ticket-media-pdf-show-comment = Show comment
ticket-media-pdf-share = Share or save
ticket-media-pdf-share-failed = Couldn't open the share sheet

# Ticket media: generic file preview (FilePreview)
ticket-media-file-fallback = File
ticket-media-file-pdf = PDF document.{ $ext }
ticket-media-file-word = Word document.{ $ext }
ticket-media-file-excel = Excel spreadsheet.{ $ext }
ticket-media-file-powerpoint = Presentation.{ $ext }
ticket-media-file-image = Image.{ $ext }
ticket-media-file-archive = Archive.{ $ext }
ticket-media-file-text = Text document.{ $ext }
ticket-media-file-generic = File.{ $ext }
ticket-media-file-delete = Delete file
ticket-media-file-download = Download
ticket-media-file-image-error = Failed to load image
ticket-media-file-animated-badge = ANIMATED

# Ticket picker: user picker (UserPicker)
ticket-picker-user-placeholder-assignee = Assign to...
ticket-picker-user-placeholder-requester = Find a user...
ticket-picker-user-search-staff = Search staff...
ticket-picker-user-search-users = Search users...
ticket-picker-user-sheet-title-assignee = Assign to
ticket-picker-user-sheet-title-requester = Find user
ticket-picker-user-listbox-assignees = Assignable users
ticket-picker-user-listbox-users = Users
ticket-picker-user-loading-assignee = Loading assignees
ticket-picker-user-loading-requester = Loading requesters
ticket-picker-user-view-profile = View { $name }'s profile
ticket-picker-user-clear = Clear selection
ticket-picker-user-empty-assignees = No assignable users yet.
ticket-picker-user-empty-users = No users found.
ticket-picker-user-empty-search = No users match "{ $query }"
ticket-picker-user-section-selected-assignee = Currently assigned
ticket-picker-user-section-selected-requester = Current requester
ticket-picker-user-section-you = You
ticket-picker-user-section-recent = Recent
ticket-picker-user-section-results = Results
ticket-picker-user-section-staff = Staff
ticket-picker-user-section-all = All users
ticket-picker-user-you-suffix = (you)

# Ticket picker: linked ticket modal (LinkedTicketModal)
ticket-picker-linked-col-id = ID
ticket-picker-linked-col-title = Title
ticket-picker-linked-col-status = Status
ticket-picker-linked-col-requester = Requester
ticket-picker-linked-col-updated = Updated
ticket-picker-linked-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
}

# Ticket picker: canned response picker (CannedResponsePicker)
ticket-picker-canned-trigger-aria = Insert saved reply
ticket-picker-canned-trigger-title = Insert saved reply ({ $shortcut })
ticket-picker-canned-listbox-aria = Saved replies
ticket-picker-canned-loading = Loading…
ticket-picker-canned-empty-title = No saved replies yet.
ticket-picker-canned-empty-hint = Admins can add templates in the admin area.
ticket-picker-canned-empty-browse = Browse starter replies
ticket-picker-canned-load-error = Failed to load templates
ticket-picker-canned-search-placeholder = Search saved replies…
ticket-picker-canned-search-aria = Search saved replies
ticket-picker-canned-no-matches = No matches for "{ $query }"
ticket-picker-canned-missing-vars = This template uses {"{{"}{ $names }{"}}"} which the current ticket has no value for. Those slots will be empty.

# Ticket picker: device modal (DeviceModal)
ticket-picker-device-title = Add asset
ticket-picker-device-name-label = Name
ticket-picker-device-name-placeholder = Enter asset name
ticket-picker-device-hostname-label = Hostname
ticket-picker-device-hostname-placeholder = Enter hostname
ticket-picker-device-serial-label = Serial Number
ticket-picker-device-serial-placeholder = Enter serial number
ticket-picker-device-model-label = Model
ticket-picker-device-model-placeholder = Enter model
ticket-picker-device-warranty-label = Warranty Status
ticket-picker-device-warranty-active = Active
ticket-picker-device-warranty-warning = Warning
ticket-picker-device-warranty-expired = Expired
ticket-picker-device-warranty-unknown = Unknown
ticket-picker-device-cancel = Cancel
ticket-picker-device-add = Add asset

# Document icon selector (DocumentIconSelector)
doc-icon-selector-trigger-aria = Select document icon
doc-icon-selector-search-placeholder = Search icons...
doc-icon-selector-empty = No icons found
doc-icon-selector-footer-hint = Click an icon to select
doc-icon-selector-random = Random
doc-icon-selector-scroll-dot-aria = Scroll to section { $index }
doc-icon-selector-category-suggested = Suggested
doc-icon-selector-category-documents = Documents
doc-icon-selector-category-objects = Objects
doc-icon-selector-category-symbols = Symbols
doc-icon-selector-category-nature = Nature
doc-icon-selector-category-animals = Animals
doc-icon-selector-category-people = People
doc-icon-selector-category-travel = Travel
doc-icon-selector-category-food = Food
doc-icon-selector-category-activities = Activities
# Settings: profile (UserProfileCard)
settings-profile-banner-alt = Profile banner
settings-profile-banner-change = Change banner image
settings-profile-avatar-change = Change profile photo
settings-profile-change-photo = Change photo
settings-profile-name-placeholder = Enter name...
settings-profile-pronouns-label = Pronouns
settings-profile-pronouns-placeholder = Add pronouns (e.g., he/him, she/her, they/them)
settings-profile-save = Save
settings-profile-signature-label = Email signature
settings-profile-signature-hint = Appended to your outbound email replies, beneath the standard signature separator:
settings-profile-signature-variables-hint = Variables (filled in per reply):
settings-profile-signature-placeholder = Agent Name
    IT Support
settings-profile-unknown-user = Unknown user
settings-profile-role-developer = Developer
settings-profile-role-owner = Owner
settings-profile-role-admin = Administrator
settings-profile-role-technician = Agent
settings-profile-role-user = User
settings-profile-error-invalid-file = Invalid file
settings-profile-error-process-image = Failed to process image
settings-profile-error-user-uuid-missing = User UUID not found
settings-profile-error-not-authenticated = User not authenticated
settings-profile-avatar-upload-success = Profile picture updated successfully
settings-profile-banner-upload-success = Cover image updated successfully
settings-profile-avatar-upload-error = Failed to upload avatar
settings-profile-banner-upload-error = Failed to upload banner
settings-profile-avatar-update-error = Failed to update avatar
settings-profile-banner-update-error = Failed to update banner
settings-profile-image-too-large = That image is over { $limit } MB. Choose a smaller one.
settings-profile-image-type-not-allowed = Use a JPEG, PNG, GIF or WebP image.
upload-file-too-large = That file is over { $limit } MB. Choose a smaller one.
upload-file-type-not-allowed = That file type is not accepted here.
settings-profile-name-update-success = Name updated successfully
settings-profile-name-update-error = Failed to update name
settings-profile-pronouns-update-success = Pronouns updated successfully
settings-profile-pronouns-update-error = Failed to update pronouns
settings-profile-signature-update-success = Signature updated
settings-profile-signature-update-error = Failed to update signature

# Settings: notifications (NotificationSettings)
settings-notifications-category-ticket-label = Tickets
settings-notifications-category-ticket-description = Notifications about ticket assignments and status changes
settings-notifications-category-comment-label = Comments
settings-notifications-category-comment-description = Notifications when someone comments on your tickets
settings-notifications-category-mention-label = Mentions
settings-notifications-category-mention-description = Notifications when someone mentions you
settings-notifications-category-documentation-label = Documentation
settings-notifications-category-documentation-description = Notifications about documentation page updates
settings-notifications-channel-in-app-name = In app
settings-notifications-channel-in-app-description = Toast notifications while using the app
settings-notifications-channel-email-name = Email
settings-notifications-channel-email-description = Email notifications (rate limited)
settings-notifications-type-ticket-assigned-name = Ticket assigned
settings-notifications-type-ticket-assigned-description = When you are assigned to a ticket
settings-notifications-type-ticket-status-changed-name = Status changed
settings-notifications-type-ticket-status-changed-description = When a ticket you're involved with changes status
settings-notifications-type-comment-added-name = New comment
settings-notifications-type-comment-added-description = When someone comments on your ticket
settings-notifications-type-mentioned-name = Mentioned
settings-notifications-type-mentioned-description = When someone mentions you in a comment
settings-notifications-type-ticket-referenced-name = Ticket mentioned
settings-notifications-type-ticket-referenced-description = When a ticket assigned to you is mentioned in a comment
settings-notifications-type-ticket-created-requester-name = Ticket created
settings-notifications-type-ticket-created-requester-description = When a ticket is created on your behalf
settings-notifications-type-doc-page-updated-name = Page updated
settings-notifications-type-doc-page-updated-description = When a documentation page you subscribe to is modified
settings-notifications-type-asset-low-stock-name = Low stock alert
settings-notifications-type-asset-low-stock-description = When a stock-tracked asset drops to or below its configured low-stock threshold
settings-notifications-browser-banner-title = Enable browser notifications
settings-notifications-browser-banner-description = Allow browser notifications to receive alerts even when the app isn't in focus.
settings-notifications-browser-banner-enable = Enable notifications
settings-notifications-browser-enabled-success = Browser notifications enabled
settings-notifications-browser-denied-error = Browser notification permission denied
settings-notifications-push-banner-title = Push notifications
settings-notifications-push-prompt-description = Get alerts on this device when something needs you, even when the app is closed.
settings-notifications-push-prompt-enable = Turn on notifications
settings-notifications-push-granted-description = This device is set up for notifications. Choose what it alerts you about below.
settings-notifications-push-register-error = Notifications are allowed, but this device could not be registered. Check your connection and try again.
settings-notifications-push-denied-description = Notifications are turned off for Nosdesk in your device settings. Turn them back on there to get alerts on this device.
settings-notifications-push-denied-open-settings = Open device settings
settings-notifications-push-enabled-success = Notifications enabled on this device
settings-notifications-push-denied-error = Notification permission was declined
settings-notifications-interrupt-origin-description-native = Alert me only for actions by people. Automated notifications (SLA breaches, overdue loans, auto-assignment) still appear in the bell.
settings-notifications-quick-settings-title = Quick settings
settings-notifications-interrupt-origin-title = Interruptions
settings-notifications-interrupt-origin-label = Only interrupt me for people
settings-notifications-interrupt-origin-description = Show a toast and desktop alert only for actions by people. Automated notifications (SLA breaches, overdue loans, auto-assignment) still appear in the bell.
settings-notifications-channel-toggle-all-label = All { $channel } Notifications
settings-notifications-column-header = Notification
settings-notifications-load-error = Failed to load notification preferences
settings-notifications-preference-update-success = Preference updated
settings-notifications-preference-update-error = Failed to update preference
settings-notifications-channel-bulk-success = All { $channel } notifications { $state ->
    [enabled] enabled
   *[disabled] disabled
}
settings-notifications-info-footer = Email notifications are rate limited to prevent inbox flooding. You'll receive at most one email per ticket every 5 minutes.

# Notification frequency, push channel + admin defaults (2026-07-16)
settings-notifications-frequency-instant = Instant
settings-notifications-frequency-quiet = Quiet (no popup)
settings-notifications-frequency-digest = Daily digest
settings-notifications-frequency-off = Off
settings-notifications-frequency-mixed = Mixed
settings-notifications-channel-push-name = Push
settings-notifications-channel-push-description = Mobile push notifications
settings-notifications-channel-bulk-applied = All { $channel } notifications updated
settings-notifications-locked-hint = Set by your workspace admin
settings-notifications-push-footer = Push notifications are delivered to the Nosdesk mobile app once you've signed in on a device. Set your preference now and it applies automatically.
settings-notifications-category-asset-label = Assets
settings-notifications-category-asset-description = Notifications about assets, stock levels, and device loans
settings-notifications-type-sla-breached-name = SLA breached
settings-notifications-type-sla-breached-description = When a ticket's response or resolution SLA target is missed
settings-notifications-type-loan-due-soon-name = Loan due soon
settings-notifications-type-loan-due-soon-description = When a device you have on loan is due back soon
settings-notifications-type-loan-overdue-name = Loan overdue
settings-notifications-type-loan-overdue-description = When a device you have on loan is overdue
settings-notifications-type-approval-requested-name = Approval requested
settings-notifications-type-approval-requested-description = When a request waits for your approval
settings-notifications-type-approval-decided-name = Approval decided
settings-notifications-type-approval-decided-description = When your request is approved or declined
settings-notifications-type-ticket-awaiting-triage-name = New request
settings-notifications-type-ticket-awaiting-triage-description = When a new request comes in and nobody is assigned yet. Owners and admins get it.
admin-notification-defaults-title = Notification defaults
admin-notification-defaults-description = Set how members of this workspace are notified by default.
admin-notification-defaults-back-label = Back to admin
admin-notification-defaults-lock-explainer-title = Locking a default
admin-notification-defaults-lock-explainer-body = Members can change any default you leave unlocked. A locked default applies to everyone, even members who changed it, and shows as read-only in their notification settings.
admin-notification-defaults-locked-title = Locked. Members can't change this. Click to unlock.
admin-notification-defaults-unlocked-title = Unlocked. Members can change this. Click to lock.
admin-notification-defaults-saved = Default updated
admin-notification-defaults-error-save = Couldn't update default
admin-notification-defaults-error-load = Couldn't load notification defaults
admin-nav-notification-defaults-title = Notification defaults
admin-nav-notification-defaults-description = Set workspace-wide notification defaults members inherit
route-title-admin-notification-defaults = Notification defaults
admin-notification-content-title = Push notification detail
admin-notification-content-description = Detailed shows the ticket subject and who acted. Private shows only what kind of notification it is, and members tap to see more. Neither includes the message text.
admin-notification-content-detailed = Detailed
admin-notification-content-private = Private
admin-notification-content-saved = Notification detail updated
admin-notification-content-error = Couldn't update notification detail

# Settings: passkeys (PasskeySettings)
settings-passkey-section-title = Passkeys
settings-passkey-empty-title = No passkeys registered
settings-passkey-empty-admin-description = This user has not registered any passkeys.
settings-passkey-empty-self-description = Sign in with biometrics or a security key instead of a password
settings-passkey-add-button = Add passkey
settings-passkey-add-another-button = Add another passkey
settings-passkey-synced-badge = Synced
settings-passkey-last-used = Last used { $date }
settings-passkey-never-used = Never used
settings-passkey-rename-tooltip = Rename passkey
settings-passkey-delete-tooltip = Delete passkey
settings-passkey-admin-info = Passkey registration requires the account owner's biometrics or security key.
settings-passkey-unsupported-title = Browser not supported
settings-passkey-unsupported-description = Your browser does not support passkeys (WebAuthn). Please use a modern browser like Chrome, Safari, Firefox, or Edge.
settings-passkey-admin-load-error = Failed to load passkeys for this user
settings-passkey-admin-delete-success = Passkey has been deleted
settings-passkey-admin-delete-error = Failed to delete passkey
settings-passkey-add-modal-title = Add passkey
settings-passkey-add-modal-description = Give your passkey a name to help you identify it later. Your device will prompt you to create the passkey.
settings-passkey-add-modal-name-label = Passkey name (optional)
settings-passkey-add-modal-name-placeholder = e.g., MacBook Pro, iPhone
settings-passkey-modal-cancel = Cancel
settings-passkey-add-modal-create = Create passkey
settings-passkey-add-modal-creating = Creating...
settings-passkey-rename-modal-title = Rename passkey
settings-passkey-rename-modal-name-label = Passkey name
settings-passkey-rename-modal-placeholder = Enter new name
settings-passkey-rename-modal-save = Save
settings-passkey-delete-modal-title = Delete passkey
settings-passkey-delete-modal-confirm-prefix = Are you sure you want to delete
settings-passkey-delete-modal-confirm-suffix = ? You will no longer be able to use this passkey to sign in.
settings-passkey-delete-modal-password-label = Enter your password to confirm
settings-passkey-delete-modal-password-placeholder = Your password
settings-passkey-delete-modal-confirm = Delete passkey
settings-passkey-admin-delete-modal-confirm-prefix = Are you sure you want to delete
settings-passkey-admin-delete-modal-confirm-suffix = ? This user will no longer be able to sign in with this passkey.
settings-passkey-admin-delete-modal-deleting = Deleting...

# Settings: active sessions (SessionsSettings)
settings-sessions-section-title = Active sessions
settings-sessions-empty = No active sessions found.
settings-sessions-unknown-device = Unknown device
settings-sessions-device-label = { $browser } on { $os }
settings-sessions-current-badge = This session
settings-sessions-native-app-badge = App
settings-sessions-last-active = Active { $time }
settings-sessions-signed-in = Signed in { $date }
settings-sessions-expires-soon = Expires { $time }
settings-sessions-revoke = Sign out
settings-sessions-revoke-aria = Sign out { $device }
settings-sessions-revoke-success = Session signed out.
settings-sessions-revoke-error = Couldn't sign out that session. Try again.
settings-sessions-revoke-others-button = Sign out all other sessions
settings-sessions-revoke-others-modal-title = Sign out all other sessions?
settings-sessions-revoke-others-modal-description = This signs out every device except this one.
settings-sessions-modal-cancel = Cancel
settings-sessions-revoke-others-confirm = Sign out others
settings-sessions-revoke-others-success = Signed out all other sessions.
settings-sessions-revoke-others-success-remembered-kept = Signed out all other sessions. Browsers signed in to your Nosdesk account may still sign in again for up to 8 hours. To stop them now, sign out other sessions in your Nosdesk account.
settings-sessions-revoke-others-error = Couldn't sign out the other sessions. Try again.

# Confirm it's you before a high-risk action (ConfirmIdentity, /auth/confirmed)
step-up-lead = Confirm it's you to continue.
step-up-confirmed = You confirmed it's you a few minutes ago.
step-up-password-label = Password
step-up-code-label = Authenticator or backup code
step-up-passkey-button = Use a passkey
step-up-provider-button = Continue with { $name }
step-up-provider-help = A window opens so you can sign in again. Come back here when you're done.
step-up-waiting = Waiting for you to sign in…
step-up-try-again = Try again
step-up-use-another-way = Use another way
step-up-choice-password = Use your password
step-up-choice-code = Use an authenticator or backup code
step-up-result-cancelled = Sign-in was cancelled.
step-up-result-wrong-account = That was a different account. Sign in as { $email } to continue.
step-up-result-wrong-account-no-email = That was a different account. Sign in with the account you use here to continue.
step-up-result-not-fresh = Your sign-in provider didn't confirm a fresh sign-in. Try again.
step-up-result-signed-out = This browser is signed out. Sign in again, then try once more.
step-up-result-failed = Couldn't confirm it's you. Try again.
step-up-no-methods = Sign out, sign back in, then try again within { $minutes ->
    [one] { $minutes } minute
   *[other] { $minutes } minutes
}.
step-up-popup-confirmed = Confirmed. You can close this window.
step-up-popup-close = You can close this window.

# Settings: unsaved-changes navigate-away guard (shared)
settings-unsaved-leave-title = Discard unsaved changes?
settings-unsaved-leave-message = You have unsaved changes on this page. Leave without saving?
settings-unsaved-leave-confirm = Discard
settings-unsaved-leave-cancel = Keep editing

# Auth: passkey setup (PasskeySetup)
auth-passkey-setup-unsupported-title = Passkeys Not Available
auth-passkey-setup-unsupported-insecure = Passkeys require a secure connection (HTTPS). You're currently on an insecure connection.
auth-passkey-setup-unsupported-browser = Your browser does not support passkeys. Please use a modern browser like Chrome, Safari, Firefox, or Edge, or choose the authenticator app option instead.
auth-passkey-setup-heading = Set Up Passkey
auth-passkey-setup-description = Sign in securely using Face ID, Touch ID, Windows Hello, or a security key.
auth-passkey-setup-name-label = Passkey Name
auth-passkey-setup-name-placeholder = e.g., MacBook Pro, iPhone
auth-passkey-setup-name-hint = A name to identify this passkey later
auth-passkey-setup-create-button = Create Passkey
auth-passkey-setup-creating-button = Creating Passkey...
auth-passkey-setup-device-iphone = iPhone
auth-passkey-setup-device-ipad = iPad
auth-passkey-setup-device-mac = Mac
auth-passkey-setup-device-windows = Windows PC
auth-passkey-setup-device-android = Android Device
auth-passkey-setup-device-linux = Linux PC
auth-passkey-setup-device-generic = This Device
auth-passkey-setup-error-session-expired = Session expired. Please log in again.
auth-passkey-setup-error-cancelled = Registration was cancelled or not allowed
auth-passkey-setup-error-already-registered = This passkey is already registered
auth-passkey-setup-error-cancelled-generic = Registration was cancelled
auth-passkey-setup-error-generic = Failed to register passkey
auth-passkey-setup-success-message = Passkey created successfully
auth-passkey-setup-backup-codes-title = Save Your Recovery Codes
auth-passkey-setup-backup-codes-description = If you lose access to your passkey, you can use one of these codes to sign in. Each code can only be used once.
auth-passkey-setup-backup-codes-copy = Copy
auth-passkey-setup-backup-codes-copied = Copied!
auth-passkey-setup-backup-codes-download = Download
auth-passkey-setup-backup-codes-acknowledge = I've saved my recovery codes
auth-passkey-setup-success-heading = Passkey Created!
auth-passkey-setup-success-description = Your passkey "{ $name }" is ready to use.
auth-passkey-setup-success-protected-title = Your account is protected
auth-passkey-setup-success-protected-description = Next time you sign in, just use your fingerprint, face, or security key instead of a password.
auth-passkey-setup-success-cta = Start Using Nosdesk!

# Settings: emails (UserEmailsCard)
settings-emails-section-title = Email addresses
settings-emails-add-button = Add email
settings-emails-add-form-title = Add an email address
settings-emails-add-placeholder = email@example.com
settings-emails-add-submit = Add
settings-emails-add-submitting = Adding...
settings-emails-add-cancel = Cancel
settings-emails-empty = No email addresses found
settings-emails-primary-badge = Primary
settings-emails-verified-badge = Verified
settings-emails-unverified-badge = Unverified
settings-emails-type-personal = personal
settings-emails-source-manual = Added manually
settings-emails-source-microsoft = Microsoft
settings-emails-source-ldap = LDAP
settings-emails-source-sso = Single sign-on
settings-emails-set-primary = Set as primary
settings-emails-remove = Remove
settings-emails-confirm-title = Remove email address?
settings-emails-confirm-message = { $email } will no longer be associated with this account.
settings-emails-confirm-label = Remove
settings-emails-error-required = Email address is required
settings-emails-error-invalid-format = Invalid email format
settings-emails-add-success = Email address added successfully
settings-emails-add-error = Failed to add email address
settings-emails-set-primary-success = Set { $email } as primary email
settings-emails-set-primary-error = Failed to set email as primary
settings-emails-delete-success = Email address removed successfully
settings-emails-delete-error = Failed to delete email address
# Docs: article card (ArticleCard)
docs-article-card-updated = Updated { $date }
docs-article-card-edit = Edit Article

# Docs: collection manager modal (CollectionManager)
docs-collection-manager-title = Manage Collections
docs-collection-manager-empty = No collections available.
docs-collection-manager-pages = { $count ->
    [one] { $count } page
   *[other] { $count } pages
}
docs-collection-manager-system-badge = System
docs-collection-manager-cancel = Cancel
docs-collection-manager-save = Save
docs-collection-manager-saving = Saving...

# Docs: collection browser (CollectionBrowser)
docs-collection-browser-heading = Collections
docs-collection-browser-name-placeholder = Collection name...
docs-collection-browser-cancel = Cancel
docs-collection-browser-create = Create
docs-collection-browser-pages = { $count ->
    [one] { $count } page
   *[other] { $count } pages
}
docs-collection-browser-groups-count = { $count ->
    [one] { $count } group
   *[other] { $count } groups
}
docs-collection-browser-members-count = { $count ->
    [one] { $count } member
   *[other] { $count } members
}
docs-collection-browser-audience-mixed = { $groups } groups · { $users } members
docs-collection-browser-system-badge = System
docs-collection-browser-restricted-badge = Restricted
docs-collection-browser-empty = No collections yet.

# Docs: collection tree item (CollectionTreeItem)
docs-collection-tree-item-untitled = Untitled
docs-collection-tree-item-draft = Draft
docs-collection-tree-item-override-title = Custom permissions

# Docs: collection tree list (CollectionTreeList)
docs-collection-tree-list-empty = No pages in this collection yet.

# Docs: collection visibility modal (CollectionVisibilityModal)
docs-collection-visibility-title = Collection Access
docs-collection-visibility-description = Choose who can open this collection.
docs-collection-visibility-public = Public, visible to all users
docs-collection-visibility-picker-placeholder = Search users and groups...
docs-collection-visibility-cancel = Cancel
docs-collection-visibility-save = Save
docs-collection-visibility-saving = Saving...
docs-access-label = Who can open it
docs-access-everyone = Everyone in the workspace
docs-access-chosen = Only people and groups you choose
docs-access-admins-only = Only admins can open it until you add people or groups.

# Shared assignment picker (AssignmentPicker)
assignment-picker-loading = Searching…
assignment-picker-no-results = No results found
assignment-picker-all-selected = Everyone available is already selected. Remove someone to add another.
assignment-picker-empty-none = No users or groups available
assignment-picker-section-groups = Groups
assignment-picker-section-users = Users

# Docs: document actions menu (DocumentActionsMenu)
docs-actions-menu-subscribe = Subscribe
docs-actions-menu-unsubscribe = Unsubscribe
docs-actions-menu-insights = Insights
docs-actions-menu-history = Revision history
docs-actions-menu-verify = Verification…
docs-actions-menu-print = Print
docs-actions-menu-duplicate = Duplicate
docs-actions-menu-export = Download Markdown
docs-actions-menu-move = Move to...
docs-actions-menu-collections = Collections
docs-actions-menu-archive = Archive
docs-actions-menu-unarchive = Unarchive
docs-actions-menu-permissions = Permissions
docs-actions-menu-publish = Publish
docs-actions-menu-unpublish = Unpublish
docs-actions-menu-trash = Move to Trash
docs-actions-menu-trash-confirm = Confirm trash?
docs-actions-menu-trigger = Page actions

# Docs: breadcrumb (DocumentationBreadcrumb)
docs-breadcrumb-root = Documentation
docs-breadcrumb-aria = Breadcrumb

# Docs: card (DocumentationCard)
docs-card-children-more = +{ $count } more
docs-card-relative-unknown = Unknown
docs-card-relative-today = Today
docs-card-relative-yesterday = Yesterday
docs-card-relative-days = { $count }d ago
docs-card-relative-weeks = { $count }w ago
docs-card-freshness-fresh = Updated recently
docs-card-freshness-recent = Updated this week
docs-card-freshness-stale = Not updated recently

# Docs: card skeleton (DocumentationCardSkeleton)
docs-card-skeleton-label = Loading pages

# Docs: row skeleton (DocumentationRowSkeleton)
docs-row-skeleton-label = Loading pages

# Docs: nav (DocumentationNav)
docs-nav-starred = Starred
docs-nav-drafts = Drafts
docs-nav-empty = No documents yet
docs-nav-sort-manual = Manual
docs-nav-sort-alpha = Alphabetical
docs-nav-sort-recent = Recently updated
docs-nav-untitled = Untitled
docs-nav-duplicate-suffix = { $title } (copy)
docs-nav-confirm-delete-collection-title = Delete { $name }?
docs-nav-confirm-delete-collection-fallback = Delete collection?
docs-nav-confirm-delete-collection-message = Pages in this collection will be moved to the trash. You can restore them from there.
docs-nav-confirm-delete = Delete
docs-nav-menu-open-new-tab = Open in new tab
docs-nav-menu-copy-link = Copy link
docs-nav-menu-copy-md = Copy as Markdown
docs-nav-menu-copy-text = Copy as plain text
docs-nav-menu-add-child = Add child page
docs-nav-menu-star = Star
docs-nav-menu-unstar = Remove star
docs-nav-menu-subscribe = Subscribe
docs-nav-menu-duplicate = Duplicate
docs-nav-menu-move = Move to...
docs-nav-menu-history = Revision history
docs-nav-menu-insights = Insights
docs-nav-menu-export-md = Download Markdown
docs-nav-menu-print = Print
docs-nav-menu-permissions = Permissions
docs-nav-menu-archive = Archive
docs-nav-menu-restore = Restore
docs-nav-menu-trash = Move to Trash
docs-nav-col-edit = Edit collection
docs-nav-col-sort-heading = Sort by
docs-nav-col-permissions = Permissions
docs-nav-col-delete = Delete

# Docs: nav row actions (NavRowActions)
docs-nav-row-more = More actions for { $label }
docs-nav-row-add = Add a new page to { $label }

# Docs: nav item (DocumentationNavItem)
docs-nav-item-draft = Draft

# Docs: tree item (DocumentationTreeItem)
docs-tree-item-expand = Expand
docs-tree-item-collapse = Collapse

# Docs: toc item (DocumentationTocItem)
docs-toc-item-untitled = Untitled Page

# Docs: insights panel (DocumentInsightsPanel)
docs-insights-title = Insights
docs-insights-source-heading = Source
docs-insights-stats-heading = Stats
docs-insights-contributors-heading = Contributors
docs-insights-created = Created { $relative }
docs-insights-updated = Last updated { $relative }
docs-insights-reading-time = { $minutes ->
    [one] { $minutes } minute read
   *[other] { $minutes } minute read
}
docs-insights-word-count = { $count } words
docs-insights-char-count = { $count } characters
docs-insights-emoji-count = { $count } emoji
docs-insights-contributors-loading = Loading contributors...
docs-insights-contributors-empty = No contributors yet.
docs-insights-contributor-role = Contributor
docs-insights-unknown-user = Unknown user
docs-insights-relative-unknown = unknown
docs-insights-relative-just-now = just now
docs-insights-relative-minutes = { $count } min ago
docs-insights-relative-hours = { $count } hr ago
docs-insights-relative-days = { $count ->
    [one] { $count } day ago
   *[other] { $count } days ago
}
docs-insights-relative-months = { $count ->
    [one] { $count } month ago
   *[other] { $count } months ago
}
docs-insights-relative-years = { $count ->
    [one] { $count } year ago
   *[other] { $count } years ago
}

# Docs: create collection modal (CreateCollectionModal)
docs-create-collection-title = New collection
docs-create-collection-access-heading = Access
docs-create-collection-submit = Create collection
docs-create-collection-creating = Creating...
docs-create-collection-error = Failed to create collection. Try again.
docs-create-collection-slug-auto-help = Generated from the name. Edit to customize.
docs-create-collection-slug-required = Required.
docs-create-collection-slug-taken = This URL slug is already in use. Choose another.

# Docs: edit collection modal (EditCollectionModal)
docs-edit-collection-title = Edit collection
docs-edit-collection-name = Name
docs-edit-collection-slug = Slug
docs-edit-collection-slug-help = URL fragment for this collection. Lowercase letters, numbers, and dashes only.
docs-edit-collection-icon = Icon
docs-edit-collection-color = Color
docs-collection-appearance-title = Collection appearance
docs-collection-appearance-preview = Preview
docs-collection-appearance-open-aria = Change collection icon and color
docs-edit-collection-description = Short description
docs-edit-collection-description-placeholder = Optional tagline shown above the collection's overview
docs-edit-collection-description-help = The full overview is edited in-place on the collection landing page.
docs-edit-collection-require-verification-aria = Require verification for pages in this collection
docs-edit-collection-require-verification-label = Require verification
docs-edit-collection-require-verification-help = Unverified pages show a "needs verification" prompt. Use for compliance content like policies and SOPs. Off by default, an unverified page reads as neutral.
docs-edit-collection-name-required = Name is required.
docs-edit-collection-save-error = Failed to save. Try again.
docs-edit-collection-cancel = Cancel
docs-edit-collection-save = Save changes
docs-edit-collection-saving = Saving...

# Docs: move document modal (MoveDocumentModal)
docs-move-title = Move Document
docs-move-search-placeholder = Search pages...
docs-move-root-label = Root level (no parent)
docs-move-current-badge = Current
docs-move-empty-search = No matching pages found.
docs-move-empty = No pages available.
docs-move-cancel = Cancel
docs-move-action = Move
docs-move-moving = Moving...

# Docs: page permissions modal (PagePermissionsModal)
docs-page-permissions-title = Page Permissions
docs-page-permissions-mode-inherit = Inherit from collections
docs-page-permissions-mode-custom = Custom access
docs-page-permissions-inherit-description = This page inherits visibility from its collections. Users who can access any of the page's collections can see this page.
docs-page-permissions-no-collections = Not in any collection, visible to everyone.
docs-page-permissions-custom-description = Select which groups and users can access this page. This overrides collection-level permissions.
docs-page-permissions-picker-placeholder = Search users and groups...
docs-page-permissions-no-selection-warning = No groups or users selected, no one except admins will be able to see this page.
docs-page-permissions-public-label = Show to guests
docs-page-permissions-public-description = When Public documentation is on, anyone can read this page under Help in the portal, as long as it's published and open to everyone.
docs-page-permissions-cancel = Cancel
docs-page-permissions-save = Save
docs-page-permissions-saving = Saving...

# Docs: page ticket links panel (PageTicketLinksPanel)
docs-page-tickets-heading = Linked tickets
docs-page-tickets-add = Link ticket
docs-page-tickets-loading = Loading...
docs-page-tickets-empty = No tickets linked to this page yet.
docs-page-tickets-resolved-heading = Resolved
docs-page-tickets-referenced-heading = Referenced
docs-page-tickets-fallback-title = Ticket #{ $id }
docs-page-tickets-unlink = Unlink ticket #{ $id }

# Docs: author badge (DocumentAuthorBadge)
docs-author-badge-fallback-name = Unknown
docs-author-badge-verifier-fallback = Someone
docs-author-badge-title-verified = Authored by { $author } · verified { $relative }
docs-author-badge-title-basic = Authored by { $author }
docs-author-badge-popover-aria = Document author and verification
docs-author-badge-created = Created
docs-author-badge-author = Author
docs-author-badge-last-edited-by = Last edited by
docs-author-badge-verification = Verification
docs-author-badge-state-verified = Verified
docs-author-badge-state-stale = Stale
docs-author-badge-state-never = Not verified
docs-author-badge-last-verified = Last verified
docs-author-badge-verify-prompt-never = Mark as verified, re-verify every:
docs-author-badge-verify-prompt-again = Re-verify, every:
docs-author-badge-interval-30d = 30d
docs-author-badge-interval-90d = 90d
docs-author-badge-interval-180d = 180d
docs-author-badge-interval-1y = 1y
docs-author-badge-interval-never = Never
docs-author-badge-clear = Clear verification
# Ticket: detail sidebar fields & print header (TicketDetails).
ticket-detail-title-label = Title
ticket-detail-source-label = Source
ticket-detail-source-tooltip = Opened via { $provider }. Replies are relayed back through the thread.
ticket-detail-source-email = Email
ticket-detail-source-email-forward = Email (forwarded)
ticket-detail-source-email-managed = Email (support address)
ticket-detail-source-slack = Slack
ticket-detail-source-teams = Microsoft Teams
ticket-detail-clear-requester = Clear requester
ticket-detail-add-requester = Add requester
ticket-detail-find-user-placeholder = Find a user...
ticket-detail-assign-to-placeholder = Assign to...
ticket-detail-clear-assignee = Clear assignee
ticket-detail-add-assignee = Add assignee
ticket-detail-claim = Claim
ticket-detail-claim-title = Assign this ticket to yourself
ticket-detail-sla-label = SLA
ticket-detail-sla-remove = Remove
ticket-detail-sla-remove-title = Remove the SLA for this ticket
ticket-detail-sla-removed = No SLA (removed)
ticket-detail-sla-restore = Restore
ticket-detail-sla-untimed = Not timed
ticket-detail-sla-turn-on = Turn on
ticket-detail-sla-paused-target = target { $target }
ticket-detail-scheduling-label = Scheduling
ticket-detail-scheduling-none = None
ticket-detail-scheduling-due-date = Due date
ticket-detail-scheduling-due-prefix = Due { $date }
ticket-detail-scheduling-clear-due = Clear due date
ticket-detail-scheduling-start-date = Start date
ticket-detail-scheduling-start-prefix = Starts { $date }
ticket-detail-scheduling-clear-start = Clear start date
ticket-detail-scheduling-recurrence = Recurrence
ticket-detail-recurrence-none = Not recurring
ticket-detail-recurrence-daily = Daily
ticket-detail-recurrence-weekly = Weekly
ticket-detail-recurrence-weekdays = Weekdays
ticket-detail-recurrence-monthly = Monthly
ticket-detail-recurrence-yearly = Yearly
ticket-detail-recurrence-recurring = Recurring
ticket-detail-recurrence-custom-note = Custom RRULE in use ({ $rule }). Edit via API.
ticket-detail-recurrence-respawn-note = Closing this ticket spawns the next occurrence.
ticket-detail-category-placeholder = Select category...
ticket-detail-cycle-label = Cycle
ticket-detail-cycle-tooltip = Cycle { $name } ({ $state })
ticket-detail-resolution-label = Resolution
ticket-detail-resolution-closed = Closed
ticket-detail-resolution-draft-from-notes = Draft from notes
ticket-detail-resolution-draft-from-notes-title = { $count ->
    [one] Append { $count } internal note to the resolution draft
   *[other] Append { $count } internal notes to the resolution draft
  }
ticket-detail-resolution-placeholder = What fixed this?
ticket-detail-audit-created = Created
ticket-detail-audit-created-by = Created by { $name }
ticket-detail-audit-modified = Updated
ticket-detail-audit-closed = Closed
ticket-detail-audit-closed-by = Closed by { $name }
ticket-detail-print-status = Status
ticket-detail-print-priority = Priority
ticket-detail-print-category = Category
ticket-detail-print-requester = Requester
ticket-detail-print-assignee = Assignee
ticket-detail-print-created = Created
ticket-detail-print-modified = Modified
ticket-detail-print-unassigned = Unassigned
ticket-detail-print-unknown = Unknown
ticket-detail-print-logo-alt = Logo
ticket-detail-print-qr-alt = Ticket QR Code
ticket-detail-print-qr-label = Scan to open
ticket-detail-print-due = Due
ticket-detail-print-closed = Closed
ticket-detail-print-sla = SLA
ticket-detail-print-cycle = Cycle
ticket-detail-print-source = Source
ticket-detail-print-tags = Tags
ticket-detail-print-watchers = Watchers
ticket-detail-print-resolution = Resolution
ticket-detail-print-projects = Projects
ticket-detail-print-assets = Assets
ticket-detail-print-linked = Linked tickets
ticket-detail-print-docs = Documentation
ticket-detail-print-asset-fallback = Unnamed asset

# Ticket: comments & attachments composer (CommentsAndAttachments).
ticket-comments-section-title = Comments and Attachments
ticket-comments-drop-files = Drop files here
ticket-comments-unknown-author = Unknown
ticket-comments-internal-banner = Visible to staff only. Not sent through the ticket's channel.
ticket-comments-placeholder-public = Reply to the requester... (@ to mention, # for a ticket)
ticket-comments-placeholder-internal = Add an internal note... (@ to mention, # for a ticket)
# The reply field's placeholder on a phone, where the long ones above do
# not fit at larger text sizes.
ticket-comments-placeholder-short-public = Reply
ticket-comments-placeholder-short-internal = Internal note
# How a comment arrived, on its head line on a phone.
ticket-comments-via-email = by email
# The phone composer's switch: on, the reply is an internal note.
ticket-comments-internal-toggle = Internal note
ticket-comments-record-voice = Record voice note
ticket-comments-upload-file = Upload file
ticket-comments-visibility-group = Reply visibility
ticket-comments-public-reply = Public
ticket-comments-public-reply-title = Sent to the requester through the ticket's channel
ticket-comments-internal-note = Internal
ticket-comments-internal-note-title = Visible only to agents; not relayed back through the ticket's channel
ticket-comments-submit-reply = Add reply
ticket-comments-link-suggestion = Link { $ticket } as related?
ticket-comments-link-suggestion-accept = Link
ticket-comments-link-suggestion-dismiss = Dismiss
ticket-comments-submit-note = Add note
ticket-comments-voice-note-filename = Voice Note { $date }
ticket-comments-filter-group = Comment visibility filter
ticket-comments-filter-all = All ({ $count })
ticket-comments-filter-public = Public ({ $count })
ticket-comments-filter-internal = Internal ({ $count })
ticket-comments-badge-internal = Internal
ticket-comments-sending = Sending…
ticket-comments-send-failed =
    { $kind ->
        [note] Your note wasn't sent. Try again.
       *[reply] Your reply wasn't sent. Try again.
    }
ticket-comments-attachments-missing =
    { $kind ->
        [note] Your note was sent, but some of its files weren't attached.
       *[reply] Your reply was sent, but some of its files weren't attached.
    }
ticket-comments-send-failed-too-large =
    { $kind ->
        [note] Your note wasn't sent: its attachments are too large. Remove some and try again.
       *[reply] Your reply wasn't sent: its attachments are too large. Remove some and try again.
    }
ticket-comments-attachment-too-large = { $name } is too large to attach. Files can be up to { $limit } MB.
ticket-comments-attachment-type-not-allowed = { $name } can't be attached: files of this type aren't allowed.
ticket-comments-upload-waiting = Waiting to upload
ticket-comments-upload-uploading = Uploading
ticket-comments-upload-percent = Uploading { $percent }%
ticket-comments-upload-progress-label = Uploading { $name }
ticket-comments-upload-cancel-label = Cancel uploading { $name }
ticket-comments-upload-retry = Retry
ticket-comments-upload-too-large = { $name } is too large to attach.
ticket-comments-upload-invalid-name = { $name } has a name that can't be used. Rename it and try again.
ticket-comments-upload-busy = The server is busy with other uploads. Try again shortly.
ticket-comments-upload-offline = { $name } wasn't uploaded: the server couldn't be reached. Check your connection and try again.
ticket-comments-upload-failed = { $name } wasn't uploaded. Try again.
ticket-comments-submit-waiting-uploads = Waiting for files to finish uploading
ticket-comments-submit-failed-uploads = Retry or remove the files that didn't upload
ticket-comments-send-failed-file-type =
    { $kind ->
        [note] Your note wasn't sent: { $name } can't be attached, as files of this type aren't allowed. Remove it and try again.
       *[reply] Your reply wasn't sent: { $name } can't be attached, as files of this type aren't allowed. Remove it and try again.
    }
ticket-comments-send-failed-file-name =
    { $kind ->
        [note] Your note wasn't sent: { $name } has a name that can't be used. Rename it and try again.
       *[reply] Your reply wasn't sent: { $name } has a name that can't be used. Rename it and try again.
    }
ticket-comments-send-failed-offline =
    { $kind ->
        [note] Your note wasn't sent: the server couldn't be reached. Check your connection and try again.
       *[reply] Your reply wasn't sent: the server couldn't be reached. Check your connection and try again.
    }
ticket-comments-send-failed-not-kept =
    { $kind ->
        [note] Your note wasn't sent. It couldn't be kept because you switched workspace.
       *[reply] Your reply wasn't sent. It couldn't be kept because you switched workspace.
    }
ticket-comments-badge-forwarded = Forwarded
ticket-comments-badge-forwarded-title = An agent forwarded this email into the helpdesk
ticket-comments-imported-as = as { $name } at { $source }
ticket-comments-action-download = Download
ticket-comments-action-delete-comment = Delete comment
ticket-comments-action-delete-voice = Delete voice message
ticket-comments-audio-default = Audio
ticket-comments-audio-voice-message = Voice Message
ticket-comments-show-quoted-thread = Show quoted thread
ticket-comments-show-quoted-reply = { $lines ->
    [one] Show quoted reply ({ $lines } line)
   *[other] Show quoted reply ({ $lines } lines)
  }
ticket-comments-show-original = Show original message
ticket-comments-show-original-title = Open the raw RFC-822 source in a new tab

# Ticket: activity timeline (TicketActivity).
ticket-activity-section-title = Activity
ticket-activity-load-error = Failed to load activity
ticket-activity-load-more-error = Failed to load more activity
ticket-activity-empty = No activity yet.
ticket-activity-load-more = Load older activity
ticket-activity-loading = Loading…
ticket-activity-show-more = Show { $count } more
ticket-activity-show-less = Show less
ticket-activity-actor-someone = Someone
ticket-activity-actor-system = System
actor-via-mcp = via MCP
actor-via-mcp-title = Made by an AI agent connected to Nosdesk with this person's access
ticket-activity-actor-support = Nosdesk support
ticket-activity-actor-sender = Sender
ticket-activity-actor-email-aria = Email sender
ticket-activity-actor-portal-aria = Public portal submission
ticket-activity-actor-portal-label = the public portal
ticket-activity-channel-email = email
ticket-activity-channel-slack = Slack
ticket-activity-channel-teams = Microsoft Teams
ticket-activity-channel-discord = Discord
ticket-activity-actor-title-subject = { $name } — Subject: { $subject }
ticket-activity-to-assignee = to { $name }
ticket-activity-made-changes = made { $count } { $count ->
    [one] change
   *[other] changes
}
ticket-activity-phrase-created = created this ticket
ticket-activity-phrase-opened-via = opened this ticket via { $channel }
ticket-activity-phrase-submitted-via = submitted this ticket via { $channel }
ticket-activity-phrase-deleted = deleted this ticket
ticket-activity-phrase-status-set = set status to { $name }
ticket-activity-phrase-status-changed = changed status
ticket-activity-phrase-reassigned = reassigned this ticket
ticket-activity-phrase-unassigned = unassigned this ticket
ticket-activity-phrase-priority-set = set priority to { $priority }
ticket-activity-phrase-priority-changed = changed priority
ticket-activity-phrase-renamed = renamed the ticket to "{ $title }"
ticket-activity-phrase-renamed-plain = renamed the ticket
ticket-activity-phrase-category-changed = changed the category
ticket-activity-phrase-verification-changed = updated verification state
ticket-activity-phrase-tags-added = { $count ->
    [one] added a tag
   *[other] added { $count } tags
  }
ticket-activity-phrase-tags-removed = { $count ->
    [one] removed a tag
   *[other] removed { $count } tags
  }
ticket-activity-phrase-tags-updated = updated the tags
ticket-activity-phrase-resolution-changed = updated the resolution notes
ticket-activity-phrase-rated-fixed = said it's fixed
ticket-activity-phrase-rated-not-fixed = said they still need help
ticket-activity-phrase-watcher-self-start = started watching this ticket
ticket-activity-phrase-watcher-self-auto = started watching (auto-subscribed on first reply)
ticket-activity-phrase-watcher-self-stop = stopped watching this ticket
ticket-activity-phrase-watcher-added-named = added { $name } as a watcher
ticket-activity-phrase-watcher-added = added a watcher
ticket-activity-phrase-watcher-removed-named = removed { $name } as a watcher
ticket-activity-phrase-watcher-removed = removed a watcher
ticket-activity-phrase-updated = updated the ticket
ticket-activity-phrase-internal-note = added an internal note
ticket-activity-phrase-replied-via = replied via { $channel }
ticket-activity-phrase-comment-via = added a comment via { $channel }
ticket-activity-phrase-commented = commented on this ticket
ticket-activity-phrase-comment-deleted = deleted a comment
ticket-activity-phrase-loan-issued = issued a loaner to { $borrower }
ticket-activity-phrase-loan-issued-plain = issued a loaner
ticket-activity-phrase-loan-returned = returned a loaner
ticket-activity-phrase-referenced = mentioned this ticket in
ticket-activity-phrase-referenced-internal = mentioned this ticket in an internal note on
ticket-activity-phrase-merged = merged { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } into this one
ticket-activity-phrase-merged-into = merged this ticket into #{ $target_id }
ticket-activity-phrase-merge-notice-sent = sent a merge notice
# A ticket's place: what a person chose, never the address.
ticket-activity-phrase-place-set = set the place
ticket-activity-phrase-place-changed = changed the place
ticket-activity-phrase-place-removed = removed the place
ticket-activity-phrase-generic = made a change

# Ticket: tag picker sidebar surface (TicketTagsField).
ticket-field-tags-label = Tags
ticket-field-tags-add = Add tag
ticket-field-tags-remove = Remove { $name }
ticket-field-tags-picker-placeholder = Find or create a tag…
ticket-field-tags-loading = Loading…
ticket-field-tags-no-match = No matching tags.
ticket-field-tags-create = Create "{ $name }"
ticket-field-tags-creating = Creating…
ticket-field-tags-done = Done

# Ticket: watchers sidebar surface (TicketWatchersField).
ticket-field-watchers-label = Watchers
ticket-field-watchers-watching = Watching
ticket-field-watchers-watch = Watch
ticket-field-watchers-watch-title = Watch this ticket for updates
ticket-field-watchers-unwatch-title = Stop watching this ticket
ticket-field-watchers-notify-internal = Notify on internal notes
ticket-field-watchers-notify-internal-hint = Get pinged on private staff replies
ticket-field-watchers-public-only = Public replies only
ticket-field-watchers-prefs-title = Notification preferences
ticket-field-watchers-toggle-on = ON
ticket-field-watchers-toggle-off = OFF
ticket-field-watchers-pref-load-error = Failed to load preference
ticket-field-watchers-pref-save-error = Failed to save preference
ticket-field-watchers-overflow-title = { $count ->
    [one] { $count } more
   *[other] { $count } more
  }
ticket-field-watchers-manage = Add or remove watchers
ticket-field-watchers-add-placeholder = Add a watcher…
ticket-field-watchers-remove = Remove watcher
ticket-field-watchers-empty = No one is watching this ticket.
ticket-field-watchers-done = Done
ticket-field-watchers-add-failed = The watcher wasn't added.
ticket-field-watchers-remove-failed = The watcher wasn't removed.

# Ticket: device chip row (TicketDevicesField).
ticket-field-devices-label = Assets
ticket-field-devices-add = Add asset
ticket-field-devices-detach = Detach asset
ticket-field-devices-fallback-name = Asset #{ $id }
ticket-field-devices-title-with-model = { $hostname } · { $model }

# Ticket: asset usage panel (TicketAssetUsage). Surfaces the
# per-ticket asset_usage_log ledger plus inline forms for
# recording new consumption against stock-tracked linked assets.
ticket-asset-usage-heading = Asset usage
ticket-asset-usage-empty-no-stock = No stock-tracked assets linked to this ticket.
ticket-asset-usage-empty-no-history = No usage recorded yet.
ticket-asset-usage-quantity-placeholder = Used (in { $unit })
ticket-asset-usage-notes-placeholder = Notes (optional)
ticket-asset-usage-load-failed = Failed to load usage history
ticket-asset-usage-record-failed = Failed to record usage
ticket-asset-usage-record = Record usage

# Asset detail: usage history panel (AssetUsageHistory).
asset-usage-history-heading = Usage history
asset-usage-history-empty = No usage recorded yet.
asset-usage-history-load-failed = Failed to load usage history
asset-usage-history-load-more = Load more
asset-usage-history-loading = Loading…
asset-usage-history-ticket-link = Ticket #{ $id }
asset-usage-history-ad-hoc = Ad-hoc consumption

# Asset detail: ad-hoc consumption recording (AssetUsageHistory record form).
asset-usage-record-heading = Record consumption
asset-usage-record-on-hand = on hand
asset-usage-record-quantity-placeholder = Quantity ({ $unit })
asset-usage-record-notes-placeholder = Notes (optional)
asset-usage-record-submit = Record

# Phase H — restock affordance on the asset usage panel.
asset-usage-record-submit-usage-title = Record consumption (decrement stock)
asset-usage-record-submit-restock = + Restock

# Stock audit (physical count) on the asset history panel.
asset-audit-record-heading = Audit count
asset-audit-record-hint = enter the physical count, system corrects to match
asset-audit-record-placeholder = Counted ({ $unit })
asset-audit-record-notes-placeholder = Notes (optional)
asset-audit-record-submit = Save audit
asset-audit-record-failed = Failed to record audit
asset-audit-history-label = Audit
asset-audit-history-previous = was { $previous }
asset-usage-record-submit-restock-title = Record restock (increment stock)
asset-usage-record-failed = Failed to record usage

# Asset detail: stock tracking section + low-stock indicator (Phase G).
asset-detail-section-stock = Stock tracking
asset-detail-stock-not-tracked = Not tracked
asset-detail-section-physical-context = Physical context
asset-detail-physical-context-help = Use location, stock fields, and kind-specific attributes to describe where this asset lives and how it is managed.
asset-detail-photo-placeholder-title = Add photos after creation
asset-detail-photo-placeholder-description = Save the asset first, then attach photos from the asset detail page.
asset-detail-field-quantity = On-hand quantity
asset-detail-field-quantity-placeholder = e.g. 25
asset-detail-field-unit = Unit
asset-detail-field-unit-placeholder = e.g. m, L, pcs
asset-detail-field-low-stock-threshold = Low-stock threshold
asset-detail-field-low-stock-threshold-placeholder = e.g. 5
asset-detail-field-low-stock-threshold-help = Show a warning and broadcast an event when stock falls to or below this value.

# Editable kind / attributes affordance on existing assets.
asset-detail-attributes-save = Save attributes
asset-detail-attributes-discard = Discard
asset-detail-attributes-save-failed = Failed to save attributes
asset-detail-kind-change-confirm = Change kind to { $newKind }? Current attributes will be cleared, you can re-enter them against the new kind schema.
asset-detail-kind-change-title = Change asset kind?
asset-detail-kind-change-confirm-label = Change kind
asset-detail-kind-change-failed = Failed to change kind
asset-detail-low-stock-warning = Low stock: { $quantity } { $unit } remaining (threshold { $threshold }).
asset-low-stock-toast-title = Low stock: { $name }
asset-low-stock-toast-body = { $quantity } { $unit } remaining (threshold { $threshold }).

# Asset media panel.
asset-media-heading = Photos and files
asset-media-description = Photos are stored against this asset and visible to workspace members.
asset-media-add = Add photos or files
asset-media-loading = Loading photos…
asset-media-empty-title = No photos or files attached
asset-media-empty-description = Add reference photos, or documents such as service reports, invoices, and manuals (PDF, Office, text).
asset-media-load-failed = Failed to load asset photos
asset-media-upload-failed = Failed to upload asset files
asset-media-delete-failed = Failed to delete asset file
asset-media-delete-aria = Delete { $name }
asset-media-download-aria = Download { $name }
asset-media-files-heading = Files
asset-media-lightbox-previous = Previous photo
asset-media-lightbox-next = Next photo
asset-media-caption-edit-aria = Edit caption for { $name }
asset-media-caption-placeholder = Caption (optional)
asset-media-caption-save = Save
asset-media-caption-cancel = Cancel
asset-media-caption-failed = Failed to save caption
asset-media-reorder-failed = Failed to reorder photos

# Asset lifecycle status labels.
asset-status-in-service = In service
asset-status-in-stock = In stock
asset-status-on-order = On order
asset-status-in-transit = In transit
asset-status-in-repair = In repair
asset-status-on-loan = On loan
asset-status-retired = Retired
asset-status-lost = Lost
asset-status-disposed = Disposed
asset-status-unknown = Unknown
# Why a status change is refused. $status is a status name.
asset-move-refused-same-status = Asset is already in the requested status
asset-move-refused-terminal = Disposed assets can't change status; disposal is final
asset-move-refused-loan-owned = Asset is out on loan; return the loan to change its status
asset-move-refused-needs-active-loan = On-loan status is set by issuing a loan; there is no active loan to restore
asset-move-refused-not-loanable = An asset that is { $status } can't be lent
asset-move-refused-not-on-loan = Asset isn't on loan, so the loan can't be returned
asset-move-refused-needs-disposal = Disposing an asset requires a disposal record
asset-move-refused-disposal-not-allowed = A disposal record is only accepted when disposing an asset
asset-move-refused-start-only = { $status } is only set when an asset is created; an asset can't move back to it
asset-move-refused-start-on-loan = An asset can't be created on loan; lend it after creating it
asset-move-refused-wrong-category = That named status isn't one of { $status }
asset-move-refused-status-archived = That named status is archived; restore it to move assets to it
asset-move-refused-status-not-for-kind = That named status isn't offered for this kind of asset

# Asset lifecycle panel.
asset-lifecycle-heading = Status history
asset-lifecycle-description = Track operational status changes such as repairs, loans, and retirement.
asset-lifecycle-current-label = Current status
asset-lifecycle-change-status = Change status
asset-lifecycle-disposed-final = Disposal is final
asset-state-label = Current state
asset-state-since = Since { $date }

# Asset loans
asset-loan-heading = Loans
asset-loan-loan-out = Loan out
asset-loan-return = Return
asset-loan-borrower = Borrower
asset-loan-select-borrower = Select a borrower
asset-loan-due-back-optional = Due back (optional)
asset-loan-period-label = Loan period
asset-loan-period-hint = When the device was handed over, and when it's due back. Leave the return date blank for an open-ended loan.
asset-loan-ticket-field = Ticket
asset-loan-ticket-field-placeholder = e.g. 1234
asset-loan-ticket-link = Link a ticket
asset-loan-ticket-clear = Remove ticket
# Ticket picker (search + select, used by the loan flow).
ticket-picker-title = Select a ticket
ticket-picker-search-placeholder = Search tickets…
ticket-picker-create-new = Create new ticket
ticket-picker-empty = No tickets yet
ticket-picker-empty-search = No tickets match your search
ticket-picker-error = Failed to load tickets
ticket-picker-create-failed = Failed to create ticket
ticket-picker-untitled = Untitled ticket
asset-loan-notes = Notes
asset-loan-issue-title = Loan out device
asset-loan-return-title = Return device
asset-loan-return-body = Return this device from { $name }?
asset-loan-return-notes = Return notes (optional)
asset-loan-cancel = Cancel
asset-loan-loaned-relative = Loaned { $when }
asset-loan-ticket = Ticket #{ $id }
asset-loan-unknown-borrower = Unknown borrower
asset-loan-deleted-borrower = Deleted user
asset-loan-due-overdue = { $days ->
    [one] 1 day overdue
   *[other] { $days } days overdue
}
asset-loan-due-today = Due today
asset-loan-due-soon = Due in { $days } { $days ->
    [one] day
   *[other] days
}
asset-loan-due-on = Due { $date }
asset-loan-range = { $from } to { $to }
asset-loan-fact-loaned = Loaned
asset-loan-failed = Something went wrong. Please try again.
asset-loan-ticket-heading = Loaners
asset-loan-device-fallback = Device #{ $id }
asset-loan-returned-on = returned { $date }
asset-loan-device = Device
asset-loan-device-search = Search devices…
asset-loan-change = Change
asset-loan-loading = Loading…
asset-loan-no-loanable = No available devices
asset-loan-load-error = Couldn't load loans.
asset-lifecycle-empty-title = No transitions yet
asset-lifecycle-empty-description = Status changes will appear here once recorded.
asset-lifecycle-transition-failed = Failed to change asset status

asset-lifecycle-modal-title = Change asset status
asset-lifecycle-modal-to-status = New status
asset-lifecycle-modal-reason = Reason
asset-lifecycle-modal-reason-placeholder = Optional note about this change
asset-lifecycle-modal-ticket = Linked ticket
asset-lifecycle-modal-ticket-placeholder = Ticket # (optional)
asset-lifecycle-modal-submit = Save transition
asset-lifecycle-modal-cancel = Cancel

asset-lifecycle-meta-vendor = Repair vendor
asset-lifecycle-meta-rma = RMA number
asset-lifecycle-meta-offsite = Sent offsite
asset-lifecycle-meta-expected-return = Expected return

# Asset disposal (transition to disposed) fields.
asset-disposal-method = Sanitization method
asset-disposal-method-clear = Clear
asset-disposal-method-purge = Purge
asset-disposal-method-destroy = Destroy
asset-disposal-method-none = None
asset-disposal-data-bearing = Data-bearing
asset-disposal-itad-vendor = ITAD vendor
asset-disposal-notes = Notes
asset-disposal-record-heading = Disposal record
asset-disposal-data-bearing-yes = Yes
asset-disposal-data-bearing-no = No
asset-lifecycle-meta-loaned-to = Loaned to
asset-lifecycle-meta-due-back = Due back

asset-lifecycle-timeline-transition = { $from } to { $to }
asset-lifecycle-timeline-initial = Set to { $to }
asset-lifecycle-timeline-imported = Imported as { $to }
asset-lifecycle-timeline-actor = by { $name }
asset-lifecycle-timeline-unknown-actor = Unknown
asset-lifecycle-timeline-ticket = Ticket #{ $id }
asset-lifecycle-timeline-vendor = Vendor: { $vendor }
asset-lifecycle-timeline-rma = RMA: { $rma }
asset-lifecycle-timeline-offsite = Sent offsite
asset-lifecycle-timeline-expected-return = Expected return: { $date }
asset-lifecycle-timeline-loaned-to = Loaned to: { $name }
asset-lifecycle-timeline-due-back = Due back: { $date }

# Asset list: low-stock badge surfaced on each row.
assets-list-low-stock-badge = Low stock
assets-list-low-stock-tooltip = { $quantity } { $unit } remaining (threshold { $threshold }).

# Ticket: linked tickets chip row (TicketLinkedTicketsField).
ticket-field-linked-tickets-label = Linked Tickets
ticket-field-linked-tickets-add = Link ticket
ticket-field-linked-tickets-drop = Drop to link

# Ticket: projects chip row (TicketProjectsField).
ticket-field-projects-label = Projects
ticket-field-projects-add = Add to project
ticket-field-projects-remove = Remove from project
ticket-field-projects-fallback = Project #{ $id }

# Ticket: linked documentation chip row (TicketLinkedDocs).
ticket-field-docs-label = Documentation
ticket-field-docs-add = Save as doc
ticket-field-docs-resolves-title = { $title } · resolves this ticket

# Ticket: chips/badges (PropertyChip, LinkedTicketChip, ProjectChip,
# SidebarCard, TicketGapFlag, LinkedTicketPreview, DeviceDetails).
ticket-chip-remove = Remove { $label }
ticket-chip-sidebar-remove = Remove
ticket-chip-linked-ticket-fallback = Ticket #{ $id }
ticket-chip-linked-ticket-title = #{ $id } · { $title }
ticket-chip-unlink-ticket = Unlink ticket
ticket-chip-gap-flagged = Flagged for documentation
ticket-chip-gap-view-queue = View in queue →
ticket-chip-gap-remove-flag = Remove flag
ticket-chip-preview-priority = Priority
ticket-chip-preview-created = Created
ticket-chip-preview-requester = Requester
ticket-chip-preview-assignee = Assignee
ticket-chip-preview-unassigned = Unassigned
ticket-chip-preview-unlink = Unlink ticket
ticket-chip-device-warranty-active = Active
ticket-chip-device-warranty-warning = Warning
ticket-chip-device-warranty-expired = Expired
ticket-chip-device-remove = Remove asset
ticket-chip-device-view-title = View asset
ticket-chip-device-unnamed = Unnamed asset
ticket-chip-device-field-serial = Serial
ticket-chip-device-field-model = Model
ticket-chip-device-field-manufacturer = Manufacturer
ticket-chip-device-field-hostname = Hostname
ticket-chip-device-value-na = N/A
ticket-chip-device-value-unknown = Unknown
ticket-chip-device-copy-tooltip = Click to copy
ticket-chip-device-copied = Copied!

# Ticket: status/priority/category picker (CustomDropdown).
ticket-chip-dropdown-select = Select...
ticket-chip-dropdown-status = Select status
ticket-chip-dropdown-priority = Select priority
ticket-chip-dropdown-category = Select category
ticket-chip-dropdown-option = Select option
# Admin: env-config notice (EnvConfigNotice) - shown above admin
# panels that are configured by environment variables.
admin-env-notice-title = Configuration via environment variables
admin-env-notice-prefix = Settings are configured through environment variables in your
admin-env-notice-suffix = file or Docker environment.

# Admin: system info card (SystemInfoCard) - version, environment,
# uptime, and update-available banner.
admin-system-info-title = System information
admin-system-info-version = Version
admin-system-info-environment = Environment
admin-system-info-uptime = Uptime
admin-system-info-update-to = Update to { $version }
admin-system-info-uptime-days = { $count }d
admin-system-info-uptime-hours = { $count }h
admin-system-info-uptime-minutes = { $count }m
admin-system-info-uptime-seconds = { $count }s

# Admin: category editor (CategoryEditPanel) - create / edit
# categories with name, description, icon, color, visibility.
admin-categories-edit-title-edit = Edit category
admin-categories-edit-title-create = Create category
admin-categories-edit-delete-tooltip = Delete category
admin-categories-edit-close-tooltip = Close panel
admin-categories-edit-name-label = Name
admin-categories-edit-name-placeholder = Enter category name
admin-categories-edit-description-label = Description
admin-categories-edit-description-placeholder = Optional description
admin-categories-edit-icon-label = Icon
admin-categories-edit-icon-folder = Folder
admin-categories-edit-icon-tag = Tag
admin-categories-edit-icon-bug = Bug
admin-categories-edit-icon-settings = Settings
admin-categories-edit-icon-idea = Idea
admin-categories-edit-icon-question = Question
admin-categories-edit-icon-alert = Alert
admin-categories-edit-icon-star = Star
admin-categories-edit-color-label = Color
admin-categories-edit-active-label = Active
admin-categories-requester-visible-label = Offer as a request type
admin-categories-requester-visible-hint = Requesters can pick it when they open a request. The description helps them choose.
admin-categories-edit-visibility-label = Visible to groups
admin-categories-edit-visibility-hint = (leave empty for public)
admin-categories-edit-visibility-toggle-aria = Toggle visibility for { $name }
admin-categories-edit-member-count = { $count ->
    [one] { $count } member
   *[other] { $count } members
    }
admin-categories-edit-no-groups = No groups available. Create groups first.
admin-categories-edit-cancel = Cancel
admin-categories-edit-save = Save changes
admin-categories-edit-create = Create category

# Admin: group configuration panel (GroupConfigurationPanel) -
# edit a group's name / color / members / devices / included
# groups. Read-only when the group is managed by Microsoft Entra.
admin-groups-config-subtitle = Group configuration
admin-groups-config-delete-tooltip = Delete group
admin-groups-config-close-tooltip = Close panel
admin-groups-config-source-microsoft = Microsoft Entra ID
admin-groups-config-managed-by = Managed by { $source }
admin-groups-config-last-synced = Last synced { $date }
admin-groups-config-unmanage = Unmanage
admin-groups-config-unmanage-processing = Processing...
admin-groups-config-sync-settings = Sync settings
admin-groups-config-general = General information
admin-groups-config-name-label = Name
admin-groups-config-name-placeholder = Enter group name
admin-groups-config-description-label = Description
admin-groups-config-description-placeholder = Optional description
admin-groups-config-color-label = Color
admin-groups-config-save-changes = Save changes
admin-groups-config-members = Members
admin-groups-config-no-members = No members
admin-groups-config-devices = Assets
admin-groups-config-device-sn = SN: { $sn }
admin-groups-config-no-devices = No assets
admin-groups-config-included-in = Included in
admin-groups-config-included-groups = Included groups
admin-groups-config-includes-hint = Members of included groups are treated as members of this group for visibility, access, and assignment.
admin-groups-config-source-direct = Direct
admin-groups-config-source-via = via
admin-groups-config-source-also-via = also via
admin-groups-config-section-assigned = Assigned
admin-groups-config-section-included-via = Included via groups
admin-groups-config-section-not-assigned = Not assigned
admin-groups-config-search-users = Search users...
admin-groups-config-search-devices = Search assets by name, hostname, serial...
admin-groups-config-search-groups = Search groups...
admin-groups-config-no-users-found = No users found
admin-groups-config-no-devices-found = No assets found
admin-groups-config-no-groups-found = No groups found
admin-groups-config-synced-badge = Synced
admin-groups-config-synced-intune-tooltip = Synced from Microsoft Entra ID
admin-groups-config-selected-count = { $count } selected
admin-groups-config-member-count = { $count ->
    [one] { $count } member
   *[other] { $count } members
    }
admin-groups-config-save-members = Save members
admin-groups-config-save-devices = Save assets
admin-groups-config-save-includes = Save included groups
admin-groups-config-not-found = Group not found
admin-groups-config-cancel = Cancel
admin-groups-config-delete-title = Delete group
admin-groups-config-delete-confirm = Delete group
admin-groups-config-delete-prompt-prefix = Are you sure you want to delete the group
admin-groups-config-delete-prompt-suffix = ? This will remove all member associations but will not delete the users.
admin-groups-config-unmanage-title = Unmanage group?
admin-groups-config-unmanage-title-named = Unmanage { $name }?
admin-groups-config-unmanage-message = The group will no longer sync with Microsoft Entra ID. Manual edits become allowed, but existing sync history is preserved.
admin-groups-config-error-invalid-id = Invalid group ID
admin-groups-config-error-load = Failed to load group details
admin-groups-config-error-name-required = Group name is required
admin-groups-config-error-save = Failed to save group
admin-groups-config-error-members = Failed to update members
admin-groups-config-error-devices = Failed to update assets
admin-groups-config-error-includes = Failed to update included groups
admin-groups-config-error-delete = Failed to delete group
admin-groups-config-error-unmanage = Failed to unmanage group
admin-groups-config-success-updated = Group updated successfully
admin-groups-config-success-members = Members updated successfully
admin-groups-config-success-devices = Assets updated successfully
admin-groups-config-success-includes = Included groups updated successfully
admin-groups-config-success-unmanage = Group is now locally managed

# Tickets table chrome (TicketsTable, TicketRow, TicketPreviewPane)
views-tickets-table-select-all-aria = Select all visible tickets
views-tickets-table-resize-handle-tooltip = Drag to resize · double-click to fit
views-ticket-row-select-aria = Select ticket #{ $id }
views-ticket-row-recurring-tooltip = Recurring ticket
views-ticket-row-sla-badge = SLA
views-ticket-row-sla-breached-tooltip = SLA breached
views-ticket-row-spam-badge = Spam
views-ticket-row-spam-tooltip = Flagged as possible spam by the mail filter
ticket-spam-banner-text = This ticket was flagged as possible spam by the mail filter.
ticket-spam-not-spam = Not spam
ticket-spam-delete = Delete
ticket-triage-banner-text = This request is waiting for triage. Assigning it or setting its status takes it out of triage.
ticket-triage-mark-triaged = Mark as triaged
views-ticket-row-sla-breached = Breached
views-ticket-row-sla-paused = Paused
views-ticket-row-sla-on-track = On track
views-ticket-row-cycle-tooltip = Belongs to a cycle
views-ticket-row-cycle-label = cycle #{ $id }
views-ticket-row-no-due-date = No due date
views-ticket-row-kb-badge = KB
views-ticket-row-kb-gap-tooltip = { $signal } knowledge gap signal
views-ticket-row-devices-count = { $count ->
    [one] { $count } device
   *[other] { $count } devices
    }

# Ticket preview pane (TicketPreviewPane)
views-ticket-preview-aria = Ticket preview
views-ticket-preview-empty-title = No ticket selected
views-ticket-preview-empty-prefix = Click any row, or scrub with
views-ticket-preview-empty-suffix = to preview.
views-ticket-preview-open = Open
views-ticket-preview-triage = Triage
views-ticket-preview-status = Status
views-ticket-preview-priority = Priority
views-ticket-preview-title-placeholder = Add a title…
views-ticket-preview-assignee-placeholder = Assign to…
views-ticket-preview-close-tooltip = Close preview (Esc)
views-ticket-preview-close-aria = Close preview
views-ticket-preview-kb-gap = KB gap
views-ticket-preview-recurring = Recurring
views-ticket-preview-properties = Properties
views-ticket-preview-assignee = Assignee
views-ticket-preview-requester = Requester
views-ticket-preview-due-date = Due date
views-ticket-preview-not-set = Not set
views-ticket-preview-cycle = Cycle
views-ticket-preview-cycle-label = Cycle #{ $id }
views-ticket-preview-category = Category
views-ticket-preview-sla = SLA
views-ticket-preview-sla-response = Response
views-ticket-preview-sla-resolution = Resolution
views-ticket-preview-activity = Activity
views-ticket-preview-last-activity = Last activity
views-ticket-preview-created = Created
views-ticket-preview-affected-devices = Affected assets
views-ticket-preview-more-devices = { $count ->
    [one] +{ $count } more
   *[other] +{ $count } more
    }
views-ticket-preview-view-full = View description, comments, and assets

# Ticket heatmap (TicketHeatmap) - 365-day activity grid on the
# dashboard. Day labels are abbreviated.
ticket-heatmap-scope-label = Whose work
ticket-heatmap-scope-mine = Mine
ticket-heatmap-scope-everyone = Everyone
# $date is a short weekday, day and month in the locale's order; $count
# is the Done tickets closed that day.
ticket-heatmap-day-done = { $count ->
    [0] { $date }: no jobs done
    [one] { $date }: 1 job done
   *[other] { $date }: { $count } jobs done
    }
ticket-heatmap-day-sun = Sun
ticket-heatmap-day-mon = Mon
ticket-heatmap-day-tue = Tue
ticket-heatmap-day-wed = Wed
ticket-heatmap-day-thu = Thu
ticket-heatmap-day-fri = Fri
ticket-heatmap-day-sat = Sat
ticket-heatmap-days-with-activity = { $count ->
    [one] { $count } day with work done
   *[other] { $count } days with work done
    }
ticket-heatmap-legend-less = Less
ticket-heatmap-legend-more = More

# Views: add-filter menu (AddFilterMenu) - facet picker + value
# picker. Facet labels override the FACET_META English fallback.
views-add-filter-trigger = Add filter
views-add-filter-back-tooltip = Back (Backspace)
views-add-filter-search-title-placeholder = Search title, number or requester…
views-add-filter-no-matches = No values match
views-add-filter-facet-title = Title
views-add-filter-facet-status = Status
views-add-filter-facet-priority = Priority
views-add-filter-facet-assignee = Assignee
views-add-filter-facet-requester = Requester
views-add-filter-facet-sla = SLA
views-add-filter-facet-cycle = Cycle

# Views: filter value list (FilterValueList) - searchable multi-
# select inside filter popovers.
views-filter-value-search-placeholder = Search…
views-filter-value-no-matches = No matches
views-filter-value-no-options = No options
views-filter-value-clear = Clear

# Views: display menu (DisplayMenu) - density, grouping, column
# visibility. Value keys ('compact', 'status', etc.) are stable;
# only the labels localise.
views-display-menu-trigger = Display
views-display-menu-trigger-tooltip = Display options
views-display-menu-grouping = Grouping
views-display-menu-density = Density
views-display-menu-density-aria = Row density
views-display-menu-density-compact = Compact
views-display-menu-density-cosy = Cosy
views-display-menu-density-comfortable = Comfortable
views-display-menu-group-none = None
views-display-menu-group-status = Status
views-display-menu-group-priority = Priority
views-display-menu-group-assignee = Assignee
views-display-menu-group-sla = SLA
views-display-menu-group-cycle = Cycle
views-display-menu-properties = Properties
views-display-menu-column-ticket-id = Ticket #
views-display-menu-reset = Reset columns
views-display-menu-reset-tooltip = Restore the view's default column order, widths, and visibility
views-display-menu-save-to-view = Save to view

# Views: tab strips (TicketsViewTabs, ProjectTabBar) - aria-label
# only; tab text comes from props.
views-tab-bar-aria = View
views-project-tab-aria = Project view
views-project-tab-board = Board
views-project-tab-gantt = Gantt
views-project-tab-cycles = Cycles

# Views: saved-view editor modal (SavedViewEditorModal)
views-saved-editor-title = Edit view
views-save-as-title = Save view as
views-save-as-name-label = Name
views-save-as-save = Save
views-save-as-saving = Saving
views-save-as-cancel = Cancel
views-save-trigger = Save view as
views-save-default-suffix = (copy)
views-save-as-success = Saved view "{ $name }"
views-save-as-error = Could not save view
views-saved-editor-rename-error = Could not rename view
views-saved-editor-delete-error = Could not delete view
views-asset-switcher-placeholder = Asset views
views-user-switcher-placeholder = User views
views-saved-editor-name-label = Name
views-saved-editor-delete = Delete view
views-saved-editor-cancel = Cancel
views-saved-editor-save = Save
views-saved-editor-saving = Saving
views-saved-editor-confirm-title = Delete view?
views-saved-editor-confirm-message = Delete "{ $name }"? This can't be undone, recreate the view if you need it back.

# Views: filter pill (FilterPill)
views-filter-pill-remove-tooltip = Remove { $label } filter
views-filter-pill-search-title-placeholder = Search title…

# Views: view switcher (ViewSwitcher)
views-view-switcher-placeholder = View
views-view-switcher-edit-view = Edit view…

# Dashboard: user-assigned tickets widget (UserAssignedTickets) -
# Status filter, sort dropdown, high-priority / new-activity
# toggles. Value strings stay as canonical filter / sort keys.
user-assigned-tickets-title-assigned = Assigned Tickets
user-assigned-tickets-title-requested = Requested Tickets
user-assigned-tickets-empty-title-assigned = No assigned tickets
user-assigned-tickets-empty-title-requested = No requested tickets
user-assigned-tickets-empty-current = You're all caught up!
user-assigned-tickets-error-assigned = Failed to load assigned tickets
user-assigned-tickets-error-requested = Failed to load requested tickets
user-assigned-tickets-status-active = Active
user-assigned-tickets-status-active-desc = Open + In Progress
user-assigned-tickets-status-open = Open
user-assigned-tickets-status-in-progress = In Progress
user-assigned-tickets-status-closed = Closed
user-assigned-tickets-status-all = All
user-assigned-tickets-status-all-desc = Every status
user-assigned-tickets-status-filter-aria = { $title } status filter
user-assigned-tickets-sort-priority = Priority
user-assigned-tickets-sort-priority-desc = Priority, then recent
user-assigned-tickets-sort-recent = Recent
user-assigned-tickets-sort-recent-desc = Most recently modified
user-assigned-tickets-sort-oldest = Oldest
user-assigned-tickets-sort-oldest-desc = Oldest first, for triage
user-assigned-tickets-filter-high-priority = High priority only
user-assigned-tickets-filter-new-activity = New activity only

# Dashboard: recent tickets widget (RecentTickets) - right-rail
# list of recently-viewed tickets with a context menu.
recent-tickets-empty = No recent tickets
recent-tickets-context-open-new-tab = Open in new tab
recent-tickets-context-copy-link = Copy link
recent-tickets-context-remove = Remove from recent
recent-tickets-context-clear-done = Clear done & cancelled ({ $count })

# Plugin admin: lifecycle state pills (PluginStateBadge)
plugin-state-active = Active
plugin-state-disabled = Disabled
plugin-state-quarantined = Quarantined
plugin-state-uninstalled = Uninstalled
plugin-state-awaiting-consent = Awaiting consent

# Plugin admin: trust tier pills (PluginTrustBadge)
plugin-trust-official = Official
plugin-trust-verified = Verified
plugin-trust-community = Community
plugin-trust-local = Local

# Plugin admin: row card (PluginCard)
plugin-card-installed-on = Installed { $date }
plugin-card-permissions = { $count ->
    [one] { $count } permission
   *[other] { $count } permissions
  }
plugin-card-sr-plugin-name = Plugin name
plugin-card-sr-installed = Installed
plugin-card-sr-permission-count = Permission count

# Plugin admin: detail view (PluginDetailView)
plugin-detail-back = Back to plugins
plugin-detail-loading = Loading plugin...
plugin-detail-loading-settings = Loading settings...
plugin-detail-lifecycle-heading = Lifecycle
plugin-detail-settings-heading = Settings
plugin-detail-integration-page-heading = Configuration
plugin-modal-title = Plugin
# Host-drawn plugin dialogs (PluginDialogHost). { $plugin } is the plugin's name.
plugin-dialog-attribution = From the { $plugin } plugin
plugin-dialog-pick-user-title = { $plugin } asks you to choose a user
plugin-dialog-pick-asset-title = { $plugin } asks you to choose an asset
plugin-dialog-pick-ticket-title = { $plugin } asks you to choose a ticket
plugin-dialog-pick-date-title = { $plugin } asks you to choose a date
plugin-dialog-date-label = Date
plugin-dialog-choose = Choose
plugin-dialog-open-link-title = { $plugin } wants to open a link
plugin-dialog-open-link-message = It opens a page on { $host } in a new tab.
plugin-dialog-open-link-open = Open
plugin-detail-metadata-heading = Metadata
plugin-detail-metadata-source = Source
plugin-detail-metadata-permissions = Permissions
plugin-detail-metadata-permissions-count = { $count ->
    [one] { $count } declared
   *[other] { $count } declared
  }
plugin-detail-metadata-repository = Repository
plugin-detail-required-aria = required
plugin-detail-secret-configured = Configured
plugin-detail-secret-update = Update
plugin-detail-secret-cancel = Cancel
plugin-detail-secret-placeholder = Enter value
plugin-detail-secret-placeholder-new = Enter new value
plugin-detail-boolean-enabled = Enabled
plugin-detail-action-enable = Enable
plugin-detail-action-disable = Disable
plugin-detail-action-uninstall = Uninstall
plugin-detail-action-discard = Discard
plugin-detail-action-save = Save changes
plugin-detail-action-saving = Saving...
plugin-detail-status-missing-required = { $count ->
    [one] { $count } required field missing
   *[other] { $count } required fields missing
  }
plugin-detail-status-unsaved = { $count ->
    [one] { $count } unsaved change
   *[other] { $count } unsaved changes
  }
plugin-detail-status-all-saved = All changes saved
plugin-detail-toast-saved = { $count ->
    [one] Setting saved
   *[other] Settings saved
  }
plugin-detail-toast-enabled = Plugin enabled
plugin-detail-toast-disabled = Plugin disabled
plugin-detail-error-load = Failed to load plugin
plugin-detail-error-save = Failed to save settings. Try again.
plugin-detail-error-toggle = Failed to toggle plugin
plugin-detail-error-uninstall = Failed to uninstall plugin
plugin-detail-uninstall-title = Uninstall plugin
plugin-detail-uninstall-prompt-prefix = Uninstall
plugin-detail-uninstall-prompt-mid = ? The plugin's
plugin-detail-uninstall-prompt-suffix = policy decides whether its data is preserved or removed.
plugin-detail-uninstall-cancel = Cancel
plugin-detail-uninstall-confirm = Uninstall

# Plugin admin: sideload view (PluginSideloadView)
plugin-sideload-back = Back to plugins
plugin-sideload-title = Sideload signed zip
plugin-sideload-intro-prefix = For plugins that aren't in the registry yet. The bundle must be signed by a registered publisher or this instance's local signing key; unsigned uploads are refused. Looking for an official plugin? Browse the
plugin-sideload-intro-link = registry
plugin-sideload-intro-suffix = first.
plugin-sideload-dropzone-aria = Choose plugin zip file
plugin-sideload-choose-different = Choose a different file
plugin-sideload-drop-here = Drop your plugin zip here
plugin-sideload-or-browse = or click to browse
plugin-sideload-warning-title = Only sideload plugins from sources you trust.
plugin-sideload-warning-prefix = A signature confirms the bundle hasn't been tampered with after signing, but it doesn't vouch for the publisher's intent. An installed plugin runs in the admin UI with access to your session. Prefer the
plugin-sideload-warning-link = registry
plugin-sideload-warning-suffix = for vetted publishers, and review the source of anything you sideload.
plugin-sideload-cancel = Cancel
plugin-sideload-install = Install plugin
plugin-sideload-installing = Installing...
plugin-sideload-error-not-zip = Please select a .zip file
plugin-sideload-error-too-large = File must be less than 2 MB
plugin-sideload-error-install-failed = Failed to install plugin
# Guest + Public views (GuestTicketSubmitView,
# PublicDocsView, PublicDocView, HelpView, PublicLayout,
# FeatureDisabledNotice). User-facing copy for unauthenticated visitors.

# Shared: feature-disabled notice + public layout
feature-disabled-sign-in = Sign in
public-layout-home-aria = { $appName } home
public-layout-logo-aria = { $appName } Logo
public-layout-nav-aria = Public navigation
public-layout-docs-link = Documentation
public-layout-help-link = Help

# Guest ticket submit
guest-submit-disabled-title = Ticket submission is not available
guest-submit-disabled-message = Guest ticket submission is currently disabled. Please sign in if you have an account.
guest-submit-verify-title = Check your inbox
guest-submit-verify-next-prefix = Check your email at
guest-submit-verify-next-suffix = for what to do next.
guest-submit-verify-spam-hint = Didn't get it? Check spam, then try again in a few minutes.
guest-submit-another = Submit another ticket
guest-submit-received-title = Thanks for your request
guest-submit-received-message = We'll be in touch by email.
guest-submit-have-account-hint = If you already have an account with us, sign in and send your request from there.
guest-submit-answer-verify = Check your email for what to do next.
guest-submit-another-short = Submit another
guest-submit-heading = Submit a ticket
guest-submit-tagline = We'll follow up by email.
guest-submit-honeypot-label = Website
guest-submit-field-name = Your name
guest-submit-field-name-placeholder = Jane Doe
guest-submit-field-email = Email address
guest-submit-field-email-placeholder = you@example.com
guest-submit-field-title = Subject
guest-submit-field-title-placeholder = A short summary of what you need
guest-submit-field-description = Description
guest-submit-field-description-placeholder = Tell us what's going on and how we can help.
guest-submit-description-counter = { $count } / 10000
guest-submit-privacy-note = We only use your email to reply about this request. Nothing you send here is made public.
guest-submit-title-counter = { $count } / { $max }
guest-submit-attachments-label = Attachments
guest-submit-attachments-optional = (optional)
guest-submit-attachments-counter = { $count } / { $max }
guest-submit-attachments-uploading = Uploading...
guest-submit-attachments-pick = Click to attach a file
guest-submit-attachments-hint = Images, PDF, or text. Up to { $size }MB each.
guest-submit-attachments-remove-aria = Remove { $name }
guest-submit-submitting = Submitting...
guest-submit-submit = Submit ticket
guest-submit-have-account = Already have an account?
guest-submit-sign-in = Sign in
guest-submit-error-name = Please enter your name.
guest-submit-error-email = Please enter a valid email address.
guest-submit-error-title = Please enter a subject.
guest-submit-error-title-short = Add a few more words so we know what this is about.
guest-submit-error-description = Please describe the issue.
guest-submit-error-uploads-pending = Please wait for file uploads to finish.
guest-submit-error-rate-limited = Too many submissions from your network. Please try again later.
guest-submit-error-disabled = Ticket submission has been disabled.
guest-submit-error-generic = Failed to submit ticket. Please try again.
guest-submit-error-network = Network error. Please try again.
guest-submit-attach-error-max = Up to { $max } attachments.
guest-submit-attach-error-too-large = { $name } is over { $size }MB.
guest-submit-attach-error-rate-limited = Too many uploads from your network. Try again later.
guest-submit-attach-error-too-large-server = { $name } is too large.
guest-submit-attach-error-disabled = Attachments are not accepted right now.
guest-submit-attach-error-generic = Upload failed. Try again.
guest-submit-attach-error-network = Network error uploading file.
guest-submit-size-bytes = { $bytes } B
guest-submit-size-kb = { $value } KB
guest-submit-size-mb = { $value } MB

# Public docs list
public-docs-loading-aria = Loading documentation
public-docs-disabled-title = Documentation is not available
public-docs-disabled-message = Public documentation is currently disabled.
public-docs-heading = Documentation
public-docs-tagline = Browse help articles and how-tos.
public-docs-search-placeholder = Search documentation...
public-docs-search-aria = Search documentation
public-docs-no-results = No articles matched your search.
public-docs-empty = No documentation available yet.
public-docs-updated = Updated { $date }

# Public doc detail
public-doc-loading-aria = Loading article
public-doc-back = All docs
public-doc-last-updated = Last updated { $date }
public-doc-rich-text-prefix = This page can't be shown here. Please
public-doc-rich-text-link = sign in
public-doc-rich-text-suffix = .
public-doc-empty = This page has no content yet.
public-doc-not-found-title = Document not found
public-doc-not-found-message = It may have been moved or set to private.
public-doc-back-to-docs = Back to docs

# Help page
help-disabled-title = Help page is not available
help-disabled-message = The self-service help page is currently disabled.
help-heading = How can we help?
help-tagline = Here are a few things you can do without an account.
help-card-submit-title = Submit a ticket
help-card-submit-desc = Report an issue and we'll get back to you by email.
help-card-docs-title = Browse documentation
help-card-docs-desc = Public articles, guides, and how-tos.
help-card-reset-title = Reset your password
help-card-reset-desc = Lost access to your account? Start here.
help-card-signin-title = Sign in
help-card-signin-desc = Already have an account?
help-card-signin-desc-portal = See your requests. We'll email you a sign-in link.

# Settings: appearance pane (AppearanceSettings) — theme picker,
# device-only sync toggle and accessibility (colorblind-safe shapes).
# Strings are flat status text;
# any pluralisation in this block is handled by Fluent selectors.
settings-appearance-title = Appearance
settings-appearance-theme-heading = Theme
settings-appearance-theme-description = Choose your preferred color scheme
settings-appearance-device-local-label = Device-only theme
settings-appearance-device-local-description = Don't sync theme across devices (e.g., use E-Paper theme on your tablet while keeping dark mode on your laptop)
settings-appearance-section-automatic = Automatic
settings-appearance-section-light = Light themes
settings-appearance-section-dark = Dark themes
settings-appearance-red-horizon-easter-egg = Why would you do this to them 😭
## Settings > Appearance > Text size, kept on this device. $platform is
## ios, ipad, android or web; a browser has no device switch. The -bold forms are
## used while the phone's Bold Text is on, which the app always follows.
settings-text-size-heading = Text size
settings-text-size-value = { $percent }%
settings-text-size-device-label = Use device text size
settings-text-size-device-default = { $platform ->
    [ios] Nosdesk follows the text size set on this iPhone.
    [ipad] Nosdesk follows the text size set on this iPad.
    [android] Nosdesk follows the font size set on this phone.
   *[web] Nosdesk follows the text size set in this browser.
}
settings-text-size-device-larger = { $platform ->
    [ios] This iPhone is set to larger text, and Nosdesk follows it.
    [ipad] This iPad is set to larger text, and Nosdesk follows it.
    [android] This phone is set to a larger font, and Nosdesk follows it.
   *[web] This browser is set to larger text, and Nosdesk follows it.
}
settings-text-size-device-capped = { $platform ->
    [ios] This iPhone is set to its largest text. Nosdesk follows it up to 200%. Pinch to zoom for more.
    [ipad] This iPad is set to its largest text. Nosdesk follows it up to 200%. Pinch to zoom for more.
    [android] This phone is set to its largest font. Nosdesk follows it up to 200%. Pinch to zoom for more.
   *[web] This browser is set to very large text. Nosdesk follows it up to 200%. Zoom the page for more.
}
settings-text-size-own = Your own size, kept on this device.
settings-text-size-device-default-bold = { $platform ->
    [ios] Nosdesk follows the text size and Bold Text set on this iPhone.
    [ipad] Nosdesk follows the text size and Bold Text set on this iPad.
   *[android] Nosdesk follows the font size and bold text set on this phone.
}
settings-text-size-device-larger-bold = { $platform ->
    [ios] This iPhone is set to larger, bold text, and Nosdesk follows it.
    [ipad] This iPad is set to larger, bold text, and Nosdesk follows it.
   *[android] This phone is set to a larger, bold font, and Nosdesk follows it.
}
settings-text-size-device-capped-bold = { $platform ->
    [ios] This iPhone is set to its largest text, in bold. Nosdesk follows it up to 200%. Pinch to zoom for more.
    [ipad] This iPad is set to its largest text, in bold. Nosdesk follows it up to 200%. Pinch to zoom for more.
   *[android] This phone is set to its largest font, in bold. Nosdesk follows it up to 200%. Pinch to zoom for more.
}
settings-text-size-own-bold = { $platform ->
    [ios] Your own size, kept on this device. Bold Text still follows this iPhone.
    [ipad] Your own size, kept on this device. Bold Text still follows this iPad.
   *[android] Your own size, kept on this device. Bold text still follows this phone.
}
# The sample above the slider: a ticket row and the start of a reply.
settings-text-size-sample-title = Level 2 printer offline after the power cut
settings-text-size-sample-state = In progress
settings-text-size-sample-reply = Thanks Priya. SC 542 is a fuser fault, so this one needs the supplier. I have logged a call and pointed Accounts at the Level 3 printer for today.
settings-appearance-accessibility-heading = Accessibility
settings-appearance-accessibility-description = Improve readability and visual distinction
settings-appearance-colorblind-label = Color blind friendly mode
settings-appearance-colorblind-description-monochrome = Always enabled for monochromatic themes like E-Paper and Red Horizon
settings-appearance-colorblind-description-default = Use distinct shapes for status indicators instead of relying only on colors
settings-appearance-theme-changed = Theme changed to { $name }
settings-appearance-theme-changed-device-only = Theme changed to { $name } (device only)
settings-appearance-theme-save-failed = Failed to save theme preference
settings-appearance-colorblind-toggled = Color blind friendly mode { $state ->
    [enabled] enabled
   *[disabled] disabled
}
settings-appearance-device-local-toggled = Device-only theme { $state ->
    [enabled] enabled
   *[disabled] disabled
}
settings-appearance-system-theme-name = System

# Settings: ThemeCard — individual theme preview tile rendered
# inside the appearance grid. Only the visible label and the
# "system" fallback name are localised; the inline preview is
# pure CSS.
settings-appearance-card-system-name = System

# Settings: security pane (SecuritySettings) — password change
# for self and admin reset for another user. Form fields,
# validation hints, and the two server-status messages.
settings-security-title = Password
settings-security-label-current = Current password
settings-security-label-new = New password
settings-security-label-confirm = Confirm new password
settings-security-placeholder-current = Enter your current password
settings-security-placeholder-new = Enter your new password
settings-security-placeholder-confirm = Confirm your new password
settings-security-placeholder-admin-new = Enter new password
settings-security-placeholder-admin-confirm = Confirm new password
settings-security-hint-length = Password must be at least 8 characters long
settings-security-error-mismatch = Passwords do not match
settings-security-submit-change = Change password
settings-security-submit-reset = Reset password
settings-security-error-form-invalid = Please fill in all fields correctly
settings-security-success-changed = Password changed successfully
settings-security-error-change-failed = Failed to change password. Please check your current password.
settings-security-success-reset = Password has been reset for this user
settings-security-error-reset-failed = Failed to reset password

# OAuth callback view + card (AuthCallbackCard). Renders the
# in-flight spinner, three error variants (already-connected,
# invalid-request, generic), and a transient success state.
# $provider is the human-readable IdP label (Microsoft / SSO).
auth-callback-loading-default = Completing sign-in...
auth-callback-loading-subtitle = Please wait while we complete authentication

# Dashboard widgets
dashboard-widget-shell-action-view-all = View all
dashboard-widget-shell-empty-title-default = Nothing here yet.

# Three-taxonomy empty-state defaults. Per-widget overrides land
# via the shell's `emptyTitle` / `emptyDescription` props; these
# strings are the fallback when a widget passes only `emptyTaxonomy`.
dashboard-widget-shell-empty-never-had-data-title = Nothing here yet.
dashboard-widget-shell-empty-never-had-data-description = New activity will show up automatically.
dashboard-widget-shell-empty-filtered-title = Nothing matches.
dashboard-widget-shell-empty-filtered-description = Loosen the filter to see more.
dashboard-widget-shell-empty-unconfigured-title = Not configured yet.
dashboard-widget-shell-empty-unconfigured-description = An admin sets this up once and the widget fills in.
dashboard-widget-shell-empty-cta-default = Set it up
dashboard-widget-shell-drag-label = Drag { $title }
dashboard-widget-shell-size-group-label = { $title } size
dashboard-widget-shell-size-option-title = Size { $size } of 3
dashboard-widget-shell-hide-label = Hide { $title }
dashboard-widget-shell-loading-label = Loading { $title }

dashboard-edit-bar-editing = Editing dashboard
dashboard-edit-bar-unsaved = Unsaved changes
dashboard-edit-bar-add-widget = Add widget
dashboard-edit-bar-reset = Reset
dashboard-edit-bar-done = Done
dashboard-edit-bar-close = Close
dashboard-edit-bar-discard = Discard
dashboard-edit-bar-undo = Undo
dashboard-edit-bar-redo = Redo
dashboard-edit-bar-undo-tooltip = Undo last change (Cmd-Z)
dashboard-edit-bar-redo-tooltip = Redo (Cmd-Shift-Z)
dashboard-edit-bar-reset-confirm-title = Reset dashboard layout?
dashboard-edit-bar-reset-confirm-message = Your customised layout will be replaced with the default for your role.
dashboard-edit-bar-reset-confirm-label = Reset
dashboard-leave-confirm-title = Discard dashboard changes?
dashboard-leave-confirm-message = You have unsaved changes to your dashboard layout. Leave anyway?
dashboard-leave-confirm-label = Discard
dashboard-edit-bar-save-error-title = Couldn't save dashboard
dashboard-edit-bar-save-error-message = Your changes are still here. Try again, or check your connection.
dashboard-widget-context-menu-width-heading = Width
dashboard-widget-context-menu-width-1 = 1 column
dashboard-widget-context-menu-width-2 = 2 columns
dashboard-widget-context-menu-width-3 = 3 columns
dashboard-widget-context-menu-height-heading = Height
dashboard-widget-context-menu-height-1 = Short
dashboard-widget-context-menu-height-2 = Medium
dashboard-widget-context-menu-height-3 = Tall
dashboard-widget-context-menu-hide = Hide widget
dashboard-widget-resize-badge = { $cols } × { $rows }
dashboard-widget-resize-width-label = Resize width
dashboard-widget-resize-height-label = Resize height
dashboard-widget-resize-corner-label = Resize widget
dashboard-widget-a11y-moved = Moved to position { $position } of { $total }
dashboard-widget-a11y-moved-cell = Moved to column { $col } of { $cols }, row { $row }
dashboard-widget-a11y-resized = Resized to { $cols } by { $rows }

dashboard-add-widget-title = Add widget
dashboard-add-widget-all-added = All available widgets are already on your dashboard.
dashboard-add-widget-tab-system = System widgets
dashboard-add-widget-tab-saved-views = Your saved views
dashboard-add-widget-tab-plugins = Plugins
dashboard-add-widget-saved-views-loading = Loading saved views...
dashboard-add-widget-saved-views-empty = No chart-backed saved views yet. Build one from the ticket list to pin it here.
dashboard-widget-saved-view-title = Saved view
dashboard-widget-saved-view-description = A chart-backed saved view pinned to your dashboard.
dashboard-widget-plugin-title = Plugin widget
dashboard-widget-plugin-description = A widget provided by an installed plugin.
dashboard-widget-plugin-unavailable = This plugin is no longer available.
dashboard-saved-view-loading-title = Saved view
dashboard-saved-view-error = Failed to load saved view.
dashboard-saved-view-placeholder = Chart renderer ships in a later wave.
dashboard-saved-view-misconfigured = This view's chart config is missing required fields.
dashboard-kpi-metric-tickets_created = Tickets created
dashboard-kpi-metric-tickets_resolved = Tickets resolved
dashboard-kpi-metric-tickets_open = Tickets open
dashboard-kpi-error = KPI unavailable
dashboard-line-chart-loading = Loading...
dashboard-line-chart-error = Chart unavailable
dashboard-line-chart-empty = No data in this range
dashboard-line-chart-aria-label = Daily time-series
dashboard-bar-uncategorised = Uncategorised
dashboard-bar-unassigned = Unassigned
dashboard-saved-view-viz-label-list = List
dashboard-saved-view-viz-label-kpi_tile = KPI tile
dashboard-saved-view-viz-label-line = Line chart
dashboard-saved-view-viz-label-horizontal_bar = Horizontal bar
dashboard-saved-view-viz-label-heatmap = Heatmap
dashboard-saved-view-viz-label-leaderboard = Leaderboard
dashboard-saved-view-viz-label-table = Table

dashboard-staff-queue-title = Queue
dashboard-staff-queue-configure-aria = Configure queue metrics
dashboard-staff-queue-configure-title = Configure metrics
dashboard-staff-queue-error = Failed to load queue metrics
dashboard-staff-queue-metric-unassigned-label = Unassigned
dashboard-staff-queue-metric-unassigned-desc = Open, no assignee
dashboard-staff-queue-metric-all-label = All Tickets
dashboard-staff-queue-metric-all-desc = Every status
dashboard-staff-queue-metric-open-label = Open
dashboard-staff-queue-metric-open-desc = Status: open
dashboard-staff-queue-metric-in-progress-label = In Progress
dashboard-staff-queue-metric-in-progress-desc = Currently being worked
dashboard-staff-queue-metric-high-priority-label = High Priority
dashboard-staff-queue-metric-high-priority-desc = High priority, still open
dashboard-staff-queue-metric-closed-today-label = Closed Today
dashboard-staff-queue-metric-closed-today-desc = Closed in the last 24h

dashboard-staff-yours-title = Yours
dashboard-staff-yours-error = Failed to load counts
dashboard-staff-yours-assigned = Assigned
dashboard-staff-yours-open = Open
dashboard-staff-yours-in-progress = In Progress
dashboard-staff-yours-closed = Closed

dashboard-user-summary-title = Summary
dashboard-user-summary-error = Failed to load summary
dashboard-user-summary-requests = Requests
dashboard-user-summary-open = Open
dashboard-user-summary-in-progress = In Progress
dashboard-user-summary-resolved = Resolved

dashboard-queue-metrics-picker-title = Configure queue metrics
dashboard-queue-metrics-picker-hint = Pick up to { $max } metrics to show on the Queue card.
dashboard-queue-metrics-picker-count = ({ $count } / { $max } selected)
dashboard-queue-metrics-picker-toggle-aria = Toggle { $label }
dashboard-queue-metrics-picker-cancel = Cancel
dashboard-queue-metrics-picker-save = Save

dashboard-knowledge-gaps-title = Knowledge gaps
dashboard-knowledge-gaps-title-with-count = Knowledge gaps ({ $count })
dashboard-knowledge-gaps-action = View queue
dashboard-knowledge-gaps-error = Failed to load gaps
dashboard-knowledge-gaps-empty-title = No open gaps
dashboard-knowledge-gaps-empty-description = Tickets flagged for documentation will appear here.
dashboard-knowledge-gaps-impact-tickets = { $count } tickets
dashboard-knowledge-gaps-impact-searches = { $count } searches
dashboard-knowledge-gaps-impact-tooltip-tickets = { $count } tickets representing demand for this doc
dashboard-knowledge-gaps-impact-tooltip-searches = { $count } searches representing demand for this doc

dashboard-channel-health-title = Channel Health
dashboard-channel-health-action = Manage
dashboard-channel-health-error = Failed to load channels
dashboard-channel-health-empty-title = No channels configured
dashboard-channel-health-empty-description = Add an email channel to ingest tickets.
dashboard-channel-health-status-disabled = Disabled
dashboard-channel-health-status-error = Error
dashboard-channel-health-status-healthy = Healthy
dashboard-channel-health-polled = polled { $time }
dashboard-channel-health-never-polled = never polled

dashboard-my-assets-title = My assets
dashboard-my-assets-error = Failed to load assets
dashboard-my-assets-empty-title = No assets assigned
dashboard-my-assets-empty-description = Assets linked to your account will show here.
dashboard-my-assets-unknown-model = Unknown model

dashboard-recently-viewed-title = Recently Viewed
dashboard-recently-viewed-error = Failed to load recently viewed
dashboard-recently-viewed-empty-title = Nothing here yet
dashboard-recently-viewed-empty-description = Tickets you open will show up here.

dashboard-starred-docs-title = Starred Docs
dashboard-starred-docs-error = Failed to load starred docs
dashboard-starred-docs-empty-title = No starred pages
dashboard-starred-docs-empty-description = Star a doc to keep it handy.

dashboard-unassigned-queue-title = Unassigned Queue
dashboard-unassigned-queue-error = Failed to load queue
dashboard-unassigned-queue-empty-title = Inbox zero
dashboard-unassigned-queue-empty-description = Nothing waiting in the queue.

# Core UI layer
ui-site-header-untitled-ticket = Untitled Ticket
ui-site-header-untitled = Untitled
ui-site-header-unknown-device = Unknown Device
ui-site-header-ticket-title-placeholder = Enter ticket title...
ui-site-header-untitled-asset = Untitled asset
ui-site-header-asset-title-placeholder = Enter asset name...
ui-site-header-document-title-placeholder = Enter document title...
ui-site-header-create-aria = Create { $action }
ui-site-header-inbox-tooltip = Inbox
ui-site-header-inbox-aria = Open inbox
ui-user-selection-modal-title = Assign User
ui-user-selection-modal-search-placeholder = Search users by name or email...
ui-user-selection-modal-unassign = Unassign User
ui-user-selection-modal-error = Failed to load users
ui-user-selection-modal-empty-no-match = No users found
ui-user-selection-modal-empty-no-users = No users available
ui-user-selection-modal-role-admin = Admin
ui-user-selection-modal-role-technician = Agent
ui-user-selection-modal-role-user = User
ui-user-card-role-admin = Admin
ui-user-card-role-technician = Agent
ui-user-card-role-user = User
ui-quick-tooltip-unassigned = Unassigned
ui-quick-tooltip-status-label = Status:
ui-quick-tooltip-requester-label = Requester:
ui-quick-tooltip-assignee-label = Assignee:
ui-presence-stack-fallback-name = Someone
ui-presence-stack-aria =
    { $count ->
        [one] { $count } person viewing
       *[other] { $count } people viewing
    }
ui-presence-stack-overflow-title =
    { $count ->
        [one] { $count } more viewing
       *[other] { $count } more viewing
    }
ui-status-badge-status-open = open
ui-status-badge-status-in-progress = in-progress
ui-status-badge-status-closed = closed
ui-status-badge-priority-low = low
ui-status-badge-priority-medium = medium
ui-status-badge-priority-high = high
ui-status-badge-priority-low-full = low priority
ui-status-badge-priority-medium-full = medium priority
ui-status-badge-priority-high-full = high priority
ui-heatmap-tooltip-more = ...and { $count ->
        [one] { $count } more
       *[other] { $count } more
    }
ui-device-groups-title = Directory groups
ui-header-title-placeholder = Enter title...

# Search + ticket remnants
search-global-filter-documentation = Documentation
search-global-filter-tickets = Tickets
search-global-filter-devices = Assets
search-global-filter-users = Users
search-global-filter-projects = Projects
search-global-scope-heading = Search in
search-global-scope-row = Search { $type }
search-global-hint-scope = Filter
search-global-group-scope-title = Search only { $type }
search-global-group-scope-hint = see all
search-global-placeholder = Search tickets, docs, assets, users
search-global-placeholder-filtered = Search { $filter }
search-global-aria-label = Search
search-global-prompt-title = Search your helpdesk
search-global-prompt-subtitle = Find tickets, documentation, assets, and more
search-global-empty-prefix = No results for
search-global-empty-hint = Try different keywords or check your spelling
search-global-hint-navigate = Navigate
search-global-hint-open = Open
search-global-hint-close = Close
search-global-results-count =
    { $count ->
        [one] { $count } result
       *[other] { $count } results
    }
search-global-results-took = { $ms }ms
search-global-sort-label = Sort results
search-global-sort-relevance = Best match
search-global-sort-updated = Newest
search-global-from-heading = People
search-global-from-hint = Type a name to filter by author
search-global-from-chip = From { $name }
search-result-item-today = Today
search-result-item-yesterday = Yesterday
search-result-item-days-ago = { $count }d ago
search-result-item-weeks-ago = { $count }w ago
search-result-item-months-ago = { $count }mo ago
search-result-item-years-ago = { $count }y ago
search-result-item-internal-title = Internal note, visible to staff only
search-result-item-internal-badge = Internal
search-result-group-ticket = Tickets
search-result-group-comment = Comments
search-result-group-documentation = Documentation
search-result-group-attachment = Attachments
search-result-group-device = Assets
search-result-group-user = Users
search-result-group-project = Projects
tickets-cycle-burndown-load-error = Failed to load stats
tickets-cycle-burndown-cat-triage = Triage
tickets-cycle-burndown-cat-backlog = Backlog
tickets-cycle-burndown-cat-active = Active
tickets-cycle-burndown-cat-in-review = In review
tickets-cycle-burndown-cat-done = Done
tickets-cycle-burndown-cat-cancelled = Cancelled
tickets-cycle-burndown-frozen = Frozen
tickets-cycle-burndown-live = Live
tickets-cycle-burndown-loading = Loading...
tickets-cycle-burndown-tickets-done = Tickets done
tickets-cycle-burndown-complete = Complete
tickets-cycle-burndown-days-remaining =
    { $count ->
        [one] Day remaining
       *[other] Days remaining
    }
tickets-cycle-burndown-snapshot-frozen = Snapshot frozen { $date }
tickets-cycle-burndown-carried-over =
    { $count ->
        [one] { $count } ticket carried over
       *[other] { $count } tickets carried over
    }
cycle-burnup-title = Burnup
cycle-burnup-legend-scope = Scope
cycle-burnup-legend-completed = Completed
cycle-burnup-legend-ideal = Ideal
cycle-burnup-legend-start-scope = Start scope
cycle-burnup-needs-dates = Add start and end dates to see the burnup.
cycle-burnup-view = View burnup
cycle-burnup-today = Today
cycle-burnup-label-pace = Pace
cycle-burnup-label-forecast = Forecast
cycle-burnup-summary = Cycle burnup: { $completed } of { $scope } items completed.
cycle-burnup-table-caption = Cycle burnup data by day
cycle-burnup-col-day = Day
tickets-cycle-scope-added = { $count } added after start
tickets-collaborative-article-title = Ticket Notes
tickets-collaborative-article-doc-title = Documentation: Ticket #{ $id }
tickets-collaborative-article-revision-history = Revision history
tickets-collaborative-article-convert-doc = Convert to documentation page
tickets-collaborative-article-open-doc = Open linked document
tickets-collaborative-article-promote-confirm-title = Promote note to a document?
tickets-collaborative-article-promote-confirm-message = This moves the note's content into a new document and replaces the note with an embed of it. The document opens in full-page view, and the ticket keeps showing it inline.
tickets-collaborative-article-promote-confirm-label = Promote
tickets-collaborative-article-promote-note-kept = Your note stayed on the ticket because the document was missing its latest edits.
tickets-project-info-remove = Remove from project
tickets-project-info-description = Description
tickets-project-info-project-id = Project ID
tickets-project-info-status = Status
tickets-project-info-tickets = Tickets
tickets-project-info-print-tickets =
    { $count ->
        [one] { $count } ticket
       *[other] { $count } tickets
    }
tickets-project-info-status-active = active
tickets-project-info-status-completed = completed
tickets-project-info-status-archived = archived
tickets-email-html-iframe-title = Email body
tickets-email-html-show-less = Show less
tickets-email-html-show-full = Show full email
# An email that could not fit the frame at the reader's text size was shrunk
# to fit; these switch between their size (scrolling sideways) and fitted.
tickets-email-html-full-size = Show at my text size
tickets-email-html-fit-width = Fit to width

# Header + nav polish
nav-logo-alt = Nosdesk logo
nav-logo-alt-collapsed = Nosdesk
nav-section-recent-tickets = Recent tickets
nav-section-documentation = Documentation
nav-more-heading = More navigation
common-search-placeholder = Search...
header-create-ticket = New ticket
header-create-project = Create project
header-add-ticket = Add ticket
header-create-user = Create user
header-create-asset = Create asset
header-create-document = Create document
nav-route-announcement = Navigated to { $title }
common-dropdown-select-placeholder = Select an option
common-dropdown-empty-message = No matches

# Inbox + notifications polish
inbox-group-today = Today
inbox-group-yesterday = Yesterday
inbox-group-this-week = This week
inbox-group-earlier = Earlier
inbox-mark-mentions-read = Mark mentions as read
inbox-mark-all-read = Mark all as read
inbox-empty-caught-up-title = You're all caught up
inbox-empty-caught-up-subtitle = Nothing unread right now. New notifications will appear here as they arrive.
inbox-empty-mentions-title = No mentions yet
inbox-empty-mentions-subtitle = When someone @mentions you in a comment, you'll see it here.
inbox-empty-default-title = No notifications yet
inbox-empty-default-subtitle = Updates from tickets, comments, mentions, and docs you follow will land here.
inbox-footer-loading-more = Loading more...
inbox-footer-end-of-feed = End of feed
notifications-bell-header = Notifications
notifications-bell-open-inbox = Open inbox
notifications-bell-loading = Loading...
notifications-bell-load-more = Load more
notifications-bell-mark-mentions-read = Mark mentions as read
notifications-bell-mark-all-read = Mark all as read
notifications-bell-settings = Settings
notifications-filter-tabs-all = All
notifications-filter-tabs-unread = Unread
notifications-filter-tabs-mentions = Mentions
notifications-toast-new-with-title = New notification: { $title } ({ $seq })
notifications-toast-new = New notification ({ $seq })
# Route meta titles
route-title-login = Sign in
route-title-reset-password = Reset password
route-title-mfa-setup = MFA setup required
route-title-accept-invitation = Accept invitation
route-title-onboarding = Setup
route-title-guest-submit-ticket = Submit a ticket
route-title-documentation = Documentation
route-title-help = Help
route-title-dashboard = Dashboard
route-title-inbox = Inbox
route-title-tickets = Tickets
route-title-plugin-page = Plugin
plugin-page-unavailable = This plugin page is not available.
route-title-ticket-view = View ticket
route-title-user-profile = User profile
route-title-user-settings = User settings
route-title-user-settings-profile = User profile settings
route-title-user-settings-appearance = User appearance settings
route-title-user-settings-language = User language settings
route-title-user-settings-notifications = User notification settings
route-title-user-settings-security = User security settings
route-title-projects = Projects
route-title-cycles = Cycles
route-title-cycle-detail = Cycle
route-title-project-gantt = Gantt
route-title-assets = Assets
route-title-asset-create = Create asset
route-title-asset-view = Asset details
route-title-project-detail = Project details
route-title-error = Error
route-title-users = People
route-title-documentation-drafts = Not in a collection
route-title-collection = Collection
route-title-documentation-archived = Archived
route-title-documentation-trash = Trash
route-title-knowledge-gaps = Knowledge gaps
route-title-profile = Profile
route-title-profile-settings = Settings
route-title-profile-settings-profile = Profile settings
route-title-profile-settings-appearance = Appearance settings
route-title-profile-settings-language = Language settings
route-title-profile-settings-notifications = Notification settings
route-title-profile-settings-security = Security settings
route-title-administration = Administration
route-title-admin-groups = Groups
route-title-group-configuration = Group configuration
route-title-admin-categories = Categories
route-title-admin-workflow = Workflow
route-title-admin-asset-kinds = Asset kinds
route-title-asset-groups = Asset groups
route-title-asset-catalog = Asset catalog
common-edit = Edit
common-delete = Delete
common-save = Save
common-cancel = Cancel
common-remove = Remove
common-clear-search = Clear search
common-remove-item-aria = Remove { $name }
common-expand-section = Expand section
common-collapse-section = Collapse section
asset-catalog-title = Asset catalog
asset-catalog-description = Manufacturers and the models assets are stamped from.
asset-catalog-manufacturers-heading = Manufacturers
asset-catalog-add-manufacturer = Add manufacturer
asset-catalog-edit-manufacturer = Edit manufacturer
asset-catalog-manufacturers-empty = No manufacturers yet
asset-catalog-models-heading = Models
asset-catalog-add-model = Add model
asset-catalog-edit-model = Edit model
asset-catalog-models-empty = No models yet
asset-catalog-need-manufacturer = Add a manufacturer first
asset-catalog-manufacturer-name = Name
asset-catalog-manufacturer-name-placeholder = e.g. Apple
asset-catalog-part-number = Part number
asset-catalog-part-number-placeholder = Optional
asset-catalog-default-specs = Default specs
asset-catalog-default-specs-hint = Pre-filled onto every asset stamped from this model. Leave blank to skip.
asset-catalog-notes = Notes
asset-catalog-delete-title = Delete
asset-catalog-manufacturer-delete-confirm = Delete manufacturer "{ $name }"?
asset-catalog-model-delete-confirm = Delete model "{ $name }"? Assets stamped from it keep their details.
asset-catalog-manufacturer-save-failed = Could not save the manufacturer. Please try again.
asset-catalog-model-save-failed = Could not save the model. Please try again.
asset-catalog-delete-failed = Could not delete. It may still be in use.
asset-catalog-model-count = { $count ->
    [0] No models
    [one] 1 model
   *[other] { $count } models
}
route-title-admin-asset-kinds-new = New asset kind
route-title-admin-asset-kinds-edit = Edit asset kind
route-title-admin-api-tokens = API tokens
route-title-admin-workspaces = Workspaces
route-title-admin-workspace-members = Workspace members
route-title-admin-canned-responses = Saved replies
route-title-admin-canned-responses-new = New saved reply
route-title-admin-canned-responses-edit = Edit saved reply
route-title-admin-webhooks = Webhooks
route-title-admin-sla = SLA
route-title-admin-plugins = Plugins
route-title-admin-plugin-registry = Plugin registry
route-title-admin-plugin-sideload = Sideload plugin
route-title-admin-plugin-detail = Plugin detail
route-title-admin-auth-providers = Authentication providers
route-title-admin-search = Search index management
route-title-admin-system-settings = System settings
route-title-admin-branding = Branding
route-title-admin-audit-log = Audit log
route-title-admin-email-queue = Email queue
route-title-admin-email-suppressions = Email suppressions
route-title-admin-guest-access = Guest access
route-title-admin-email-settings = Email configuration
route-title-admin-channels-email = Email ingestion
route-title-admin-channels-forwarding = Email forwarding
route-title-admin-unrouted-inbound = Unrouted inbound
route-title-admin-data-import = Data import
route-title-admin-microsoft-graph = Microsoft Graph connection
route-title-admin-ldap = LDAP / Active Directory

# LDAP / Active Directory integration (admin)
admin-ldap-title = LDAP / Active Directory
admin-ldap-subtitle = Connect a directory to sync users and groups into this workspace.
admin-ldap-status-enabled = Enabled
admin-ldap-status-disabled = Disabled
admin-ldap-section-general = Integration
admin-ldap-section-connection = Connection
admin-ldap-section-auth = Authentication
admin-ldap-section-users = User mapping
admin-ldap-enabled-label = Enable directory sync
admin-ldap-enabled-desc = When on, users can sign in with their directory credentials and scheduled syncs run.
admin-ldap-preset-label = Provider preset
admin-ldap-preset-desc = Prefill sensible defaults for a known directory type.
admin-ldap-preset-placeholder = Choose a provider…
admin-ldap-host-label = Host
admin-ldap-host-placeholder = dc01.corp.example.com
admin-ldap-host-desc = The directory server hostname. On-prem hosts must be allowlisted via NOSDESK_OUTBOUND_ALLOWED_HOSTS.
admin-ldap-port-label = Port
admin-ldap-tls-label = Encryption
admin-ldap-tls-desc = LDAPS wraps TLS from the start; StartTLS upgrades a plain connection before binding.
admin-ldap-tls-ldaps = LDAPS
admin-ldap-tls-starttls = StartTLS
admin-ldap-timeout-label = Connect timeout (seconds)
admin-ldap-timeout-desc = How long to wait for the connection and each operation.
admin-ldap-verify-label = Verify TLS certificate
admin-ldap-verify-desc = Required in production. Turn off only for a self-signed dev directory.
admin-ldap-cacert-label = CA certificate (optional)
admin-ldap-cacert-desc = Paste a PEM certificate to trust a private CA.
admin-ldap-binddn-label = Bind DN
admin-ldap-binddn-placeholder = CN=svc-nosdesk,OU=Service Accounts,DC=corp,DC=example,DC=com
admin-ldap-binddn-desc = The service account used to search the directory. Leave blank for an anonymous bind.
admin-ldap-bindpw-label = Bind password
admin-ldap-bindpw-placeholder = Service account password
admin-ldap-bindpw-keep = Leave blank to keep the stored password
admin-ldap-bindpw-stored = A password is stored. Enter a new one to rotate it.
admin-ldap-bindpw-desc = Required when a Bind DN is set.
admin-ldap-bindpw-clear = Remove stored password
admin-ldap-bindpw-clear-undo = Keep stored password
admin-ldap-userbase-label = User base DN
admin-ldap-userbase-placeholder = OU=People,DC=corp,DC=example,DC=com
admin-ldap-userbase-desc = The subtree to search for users.
admin-ldap-userattr-label = Username attribute
admin-ldap-userattr-desc = The attribute users sign in with (sAMAccountName, uid…).
admin-ldap-pagesize-label = Page size
admin-ldap-pagesize-desc = Results per page for large directories.
admin-ldap-filter-label = User filter
admin-ldap-filter-desc = An LDAP filter containing the { "{" }username{ "}" } placeholder.
admin-ldap-filter-error = The filter must contain the { "{" }username{ "}" } placeholder.
admin-ldap-test = Test connection
admin-ldap-testing = Testing…
admin-ldap-test-ok = Connected
admin-ldap-test-failed = Connection failed
admin-ldap-test-save-first = Save your changes to test them
admin-ldap-sync = Sync now
admin-ldap-syncing = Syncing…
admin-ldap-sync-done = Synced { $synced } of { $seen } users ({ $errors } errors)
admin-ldap-sync-save-first = Save your changes before syncing
admin-ldap-sync-enable-first = Enable the integration to sync
admin-ldap-save = Save changes
admin-ldap-saving = Saving…
admin-ldap-saved = LDAP settings saved
admin-ldap-error-load = Failed to load LDAP settings
admin-ldap-error-save = Failed to save LDAP settings
admin-ldap-save-needs-numbers = Fill in the port, timeout and page size to save.
admin-ldap-save-needs-host = Add a host to save while the integration is on.
admin-ldap-save-needs-base-dn = Add a user base DN to save while the integration is on.
admin-ldap-error-sync = Sync failed; see server logs
admin-ldap-section-status = Sync & status
admin-ldap-mode-incremental = Incremental sync active
admin-ldap-mode-full = Full sync
admin-ldap-last-reconcile = Last full reconcile { $when }
admin-ldap-last-run = Last run
admin-ldap-run-started = Started
admin-ldap-run-duration = Duration
admin-ldap-run-synced = Synced
admin-ldap-run-errors = Errors
admin-ldap-no-runs = No syncs yet. Enable the integration and run Sync now.
admin-ldap-history = History
admin-ldap-run-sync = Manual sync
admin-ldap-run-reconcile = Nightly reconcile
admin-ldap-run-counts = { $synced } synced · { $errors } errors
admin-ldap-run-status-completed = Completed
admin-ldap-run-status-completed_with_errors = Completed with errors
admin-ldap-run-status-failed = Failed
admin-ldap-run-status-running = Running
admin-ldap-run-status-error = Failed
admin-ldap-run-status-cancelled = Cancelled
admin-ldap-section-groups = Groups & roles
admin-ldap-groupbase-label = Group base DN
admin-ldap-groupbase-placeholder = OU=Groups,DC=corp,DC=example,DC=com
admin-ldap-groupbase-desc = The subtree to search for groups. Leave blank to skip group sync.
admin-ldap-group-objectclass-label = Group object class
admin-ldap-group-member-label = Member attribute
admin-ldap-group-name-label = Name attribute
admin-ldap-roles-heading = Map groups to roles
admin-ldap-roles-help = Members of a mapped group get that role. A user in several mapped groups gets the highest.
admin-ldap-discover = Discover groups
admin-ldap-discovering = Discovering…
admin-ldap-discover-found = { $count } groups found
admin-ldap-discover-failed = Could not browse groups
admin-ldap-discover-save-first = Save your changes to browse groups
admin-ldap-discover-hint = Discover groups to pick from your directory
admin-ldap-role-group-label = Directory group
admin-ldap-role-group-placeholder = Select a group…
admin-ldap-role-role-label = Workspace role
admin-ldap-role-member = Member
admin-ldap-role-agent = Agent
admin-ldap-role-admin = Admin
admin-ldap-role-add = Add mapping
admin-ldap-role-remove = Remove mapping
admin-ldap-role-default-note = Everyone else → Member
admin-ldap-role-admin-warning = Members of an Admin-mapped group can manage workspace settings and members. Map carefully.
admin-ldap-section-attrs = Attribute mapping
admin-ldap-attrs-help = Map workspace fields to directory attributes. Leave a field blank to use the default shown.
admin-ldap-attrs-more = Show more fields
admin-ldap-attrs-less = Show fewer fields
admin-ldap-attr-external_id = Stable ID
admin-ldap-attr-email = Email
admin-ldap-attr-display_name = Display name
admin-ldap-attr-first_name = First name
admin-ldap-attr-last_name = Last name
admin-ldap-attr-title = Job title
admin-ldap-attr-department = Department
admin-ldap-attr-organization = Organization
admin-ldap-attr-office_location = Office
admin-ldap-attr-phone = Phone
admin-ldap-attr-mobile = Mobile
admin-ldap-attr-street = Street
admin-ldap-attr-city = City
admin-ldap-attr-region = State / region
admin-ldap-attr-postal_code = Postal code
admin-ldap-attr-country = Country
admin-ldap-preview = Preview impact
admin-ldap-previewing = Previewing…
admin-ldap-preview-failed = Preview failed
admin-ldap-preview-save-first = Save your changes to preview
admin-ldap-preview-users = { $count } users would sync
admin-ldap-preview-members = { $count } members
admin-ldap-preview-not-found = group not found in directory
admin-ldap-preview-default = Everyone else → Member
route-title-admin-csv-import = CSV import
route-title-admin-docs-import = Import documentation
route-title-admin-import-saved-matches = Saved matches
route-title-admin-import-detail = Import
route-title-admin-backup-restore = Backup and restore
route-title-group-detail = Group details
route-title-authenticating = Authenticating...
route-title-auth-confirmed = Confirm it's you

# Loading modals + scattered polish
common-loading-projects = Loading projects...
common-loading-devices = Loading assets...
common-loading-generic = Loading...
common-loading-groups = Loading groups...
common-delete-item-aria = Delete { $name }
admin-branding-aria-logo = Logo
admin-branding-aria-logo-light = Light theme logo
admin-branding-aria-favicon = Favicon

# Store error messages
# Shown to the user via toast or inline error banners when a Pinia
# store action fails. Keep these short; they appear alongside the
# raw error.message when one is available.
error-store-workflow-states-load = Failed to load workflow states.
error-store-asset-groups-load = Failed to load asset groups.
error-store-public-settings-load = Failed to load public settings.
error-store-feature-flags-load = Failed to load feature flags.
error-store-recent-tickets-load = Failed to fetch recent tickets.
error-store-saved-views-load = Failed to load saved views.
error-store-saved-view-save = Failed to save view.
error-store-saved-view-update = Failed to update view.
error-store-saved-view-delete = Failed to delete view.
error-store-cycles-load = Failed to load cycles.
error-store-cycle-create = Failed to create cycle.
error-store-cycle-update = Failed to update cycle.
error-store-cycle-complete = Failed to complete cycle.
error-store-cycle-archive = Failed to archive cycle.
error-store-auth-profile-load = Failed to load profile data. Please try again.
error-store-auth-mfa-setup-start = Failed to start MFA setup. Please try again.
error-store-auth-mfa-setup-complete = Failed to complete MFA setup. Please try again.

# Q2 polish: helpers + registries + errors
priority-urgent = Urgent
priority-high = High
priority-medium = Medium
priority-low = Low
priority-none = No priority
sla-breached = Breached
sla-at-risk = At risk
sla-on-track = On track
sla-paused = Paused
sla-none = No SLA
status-open = Open
status-in-progress = In Progress
status-closed = Closed
status-cancelled = Cancelled
status-unknown = Unknown
color-red = Red
color-orange = Orange
color-yellow = Yellow
color-green = Green
color-cyan = Cyan
color-blue = Blue
color-purple = Purple
color-pink = Pink
# ColorHueSlider: slider names, spoken values and the disclosure.
color-slider-hue = Hue
color-slider-saturation = Saturation
color-slider-lightness = Lightness
color-slider-hue-value = { $name }, { $degrees } degrees
color-slider-percent-value = { $value }%
color-hex-label = Hex value
color-picker-expand = More color options
color-picker-collapse = Fewer color options
color-picker-reset = Reset to defaults
color-presets-label = Preset colors
priority-indicator-low-aria = Low Priority
priority-indicator-medium-aria = Medium Priority
priority-indicator-high-aria = High Priority
priority-indicator-unknown-aria = Unknown Priority
search-entity-type-tickets = Tickets
search-entity-type-comments = Comments
search-entity-type-documentation = Documentation
search-entity-type-attachments = Attachments
search-entity-type-devices = Assets
search-entity-type-users = Users
search-entity-type-projects = Projects
plugin-permission-ticket-read-label = Read Tickets
plugin-permission-ticket-read-description = Read ticket data
plugin-permission-ticket-write-label = Write Tickets
plugin-permission-ticket-write-description = Create and update tickets
plugin-permission-ticket-comment-label = Comment on Tickets
plugin-permission-ticket-comment-description = Add comments to tickets
plugin-permission-ticket-delete-label = Delete Tickets
plugin-permission-ticket-delete-description = Delete tickets
plugin-permission-asset-read-label = Read assets
plugin-permission-asset-read-description = Read asset data
plugin-permission-asset-write-label = Write assets
plugin-permission-asset-write-description = Create and update assets
plugin-permission-user-read-label = Read Users
plugin-permission-user-read-description = Read user profile data
plugin-permission-storage-plugin-label = Plugin Storage
plugin-permission-storage-plugin-description = Store plugin-scoped key-value data
plugin-permission-collection-read-label = Read Collections
plugin-permission-collection-read-description = Read typed collection rows
plugin-permission-collection-write-label = Write Collections
plugin-permission-collection-write-description = Create and update typed collection rows
plugin-permission-network-label = Network access
plugin-permission-network-description = Make network requests to { $host }
plugin-permission-resource-label = Load { $kind } resources
plugin-permission-resource-description = Load { $kind } from { $host } in the plugin's own view. An approved origin can receive data through the resource URL, so only allow hosts you trust.
plugin-permission-link-label = Open links
plugin-permission-link-description = Open pages on { $host } in a new tab
plugin-permission-reason-prefix = Author's reason:
plugin-permission-unknown-label = { $permission }
plugin-permission-unknown-description = An unrecognized permission
plugin-permission-destructive-badge = Can change data
plugin-detail-consent-heading = Permissions requested
plugin-detail-consent-pending-title = Awaiting your approval
plugin-detail-consent-pending-body = This plugin won't run until you review and approve the permissions it requests.
plugin-detail-consent-approve = Approve & enable
plugin-detail-consent-approving = Approving…
error-resource-not-found = The requested resource was not found.
error-network = Couldn't reach the server. It may be offline or unreachable.
error-timeout = The request timed out. The server may still be processing it.
error-session-expired = Your session has expired. Please log in again.
error-forbidden = You do not have permission to perform this action.
plugin-error-load-failed = Failed to load plugin
plugin-error-pending-review = This plugin is pending review
plugin-error-not-installed = Plugin component not installed
plugin-error-component-not-found = Component not found in plugin
plugin-error-timeout = Plugin took too long to load
plugin-error-failed = Plugin failed to load
bulk-action-undo = Undo
bulk-action-undone = Undone
bulk-action-undo-failed = Undo failed
passkey-last-used-never = Never

# Dashboard widget registry
dashboard-widget-assigned-tickets-title = Assigned tickets
dashboard-widget-assigned-tickets-description = Your current work queue with status and priority.
# Replaced by the system-* keys below; kept temporarily in case any
# user has the legacy widget id pinned to a custom layout. v1.1
# removes these after the layout migrator drops the stale ids.
dashboard-widget-stats-yours-title = Your counts
dashboard-widget-stats-yours-description = Quick counts of tickets assigned to you by status.
dashboard-widget-stats-queue-title = Queue counts
dashboard-widget-stats-queue-description = Unassigned and total ticket counts across the queue.

# System dashboard widgets (the chart-backed defaults). Titles are
# shown both in the widget header on the canvas and in the Add
# Widget picker; descriptions only appear in the picker.
dashboard-widget-ticket-volume-title = Ticket volume
dashboard-widget-ticket-volume-description = Created, resolved, and open tickets in one view with trends and compare deltas.
dashboard-ticket-volume-created = Created
dashboard-ticket-volume-resolved = Resolved
dashboard-ticket-volume-open = Open
dashboard-ticket-volume-created-hint = Tickets created in the selected time range
dashboard-ticket-volume-resolved-hint = Tickets resolved in the selected time range
dashboard-ticket-volume-open-hint = Tickets not yet closed
dashboard-ticket-volume-view-all = View tickets
dashboard-system-tickets-created-title = Created
dashboard-system-tickets-created-description = Tickets created in the current time range.
dashboard-system-tickets-resolved-title = Resolved
dashboard-system-tickets-resolved-description = Tickets resolved in the current time range.
dashboard-system-tickets-open-title = Open
dashboard-system-tickets-open-description = Tickets currently in an open state.
dashboard-system-tickets-over-time-title = Net ticket flow
dashboard-system-tickets-over-time-description = Created minus resolved per period. Above the axis the backlog grew; below it shrank.
dashboard-flow-chart-aria-label = Net ticket flow, created minus resolved per period
dashboard-flow-net-grew = Backlog grew
dashboard-flow-net-shrank = Backlog shrank
dashboard-flow-net-balanced = Balanced
dashboard-system-volume-by-category-title = Volume by category
dashboard-system-volume-by-category-description = Top categories by ticket count for the active window.
dashboard-system-volume-by-priority-title = Volume by priority
dashboard-system-volume-by-priority-description = Ticket counts broken down by priority bucket.
dashboard-widget-unassigned-queue-title = Unassigned queue
dashboard-widget-unassigned-queue-description = Oldest open tickets with no assignee. Grab the next one.
dashboard-widget-recently-viewed-title = Recently viewed
dashboard-widget-recently-viewed-description = Tickets you looked at most recently.
dashboard-widget-starred-docs-title = Starred docs
dashboard-widget-starred-docs-description = Documentation pages you have starred for quick access.
dashboard-widget-my-devices-title = My assets
dashboard-widget-my-devices-description = Assets assigned to you as their primary user.
dashboard-widget-channel-health-title = Channel health
dashboard-widget-channel-health-description = Status of inbound email channels, last poll, enabled state, errors.
dashboard-widget-activity-heatmap-title = Completed work
dashboard-widget-activity-heatmap-description = A year of finished jobs, each on the day it was done.
dashboard-widget-activity-heatmap-prop-title = Completed work
dashboard-widget-requested-tickets-title = Your requests
dashboard-widget-requested-tickets-description = Tickets you have opened with current status.
dashboard-widget-requested-tickets-prop-title = Your requests
dashboard-widget-stats-summary-title = Request summary
dashboard-widget-stats-summary-description = Count of your requests by status.
dashboard-widget-knowledge-gaps-title = Knowledge gaps
dashboard-widget-knowledge-gaps-description = Top docs to write, ranked by ticket evidence.

# SLA workspace health: at-a-glance breakdown of currently tracked
# tickets across all policies. Refreshes every 30s.
dashboard-widget-sla-health-title = SLA health
dashboard-widget-sla-health-description = Workspace-wide breakdown of tickets covered by an SLA policy.
dashboard-sla-health-title = SLA health
dashboard-sla-health-action = SLA admin
dashboard-sla-health-tracked = Tracked
dashboard-sla-health-breached = Breached
dashboard-sla-health-at-risk = At risk
dashboard-sla-health-paused = Paused
dashboard-sla-health-error = Couldn't load SLA health
dashboard-sla-health-empty-title = No tickets tracked
dashboard-sla-health-empty-description = No open tickets currently match any SLA policy.
# Q1 polish: template attributes + static text
tickets-row-new-activity-tooltip = New activity since you last viewed this
tickets-row-new-activity-aria = New activity
common-confirm-delete-title = Confirm Delete
common-toast-dismiss = Dismiss
# Saving a file: the browser's download, or the app's share sheet
common-file-save-failed = Couldn't save the file
common-error-banner-dismiss = Dismiss error
common-route-progress-aria = Loading
common-bulk-actions-aria = Bulk actions
common-loading-more-aria = Loading more
ptr-refreshing = Refreshing…
ptr-updated = Updated
pagination-controls-per-page = per page
pagination-controls-of-total = of { $total }
pagination-controls-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
pagination-controls-page = Page
pagination-controls-show = Show
pagination-controls-previous = Previous page
pagination-controls-next = Next page
asset-modal-title = Select an asset
asset-modal-search-placeholder = Search assets by name, hostname, serial number, manufacturer, or user...
asset-modal-owner = Owner
asset-modal-unassigned = Unassigned
asset-modal-col-device = Asset
asset-modal-col-status = Status
asset-modal-col-serial = Serial
asset-modal-col-user = User
project-modal-title = Add to Project
project-modal-search-placeholder = Search projects by name or description...
project-modal-col-name = Project Name
project-modal-col-description = Description
project-modal-col-status = Status
project-modal-col-tickets = Tickets
project-modal-col-action = Action
project-modal-already-added = Already added
project-modal-select = Select
project-modal-added = Added
project-modal-no-description = No description
project-modal-cancel = Cancel
project-modal-count = { $count } available
project-ticket-picker-title = Add tickets
project-ticket-picker-search-placeholder = Search tickets by title or #id...
project-ticket-picker-empty = No tickets to add
project-ticket-picker-empty-search = No tickets match your search
project-ticket-picker-add = Add
project-ticket-picker-count = { $count } shown
project-ticket-picker-done = Done
kanban-recurring-tooltip = Recurring ticket
kanban-recurring-aria = Recurring
kanban-sla-aria = SLA status
kanban-quick-add-placeholder = New ticket title...
kanban-quick-add-aria = Add ticket to { $column }
kanban-composer-placeholder = Create or add a ticket...
kanban-composer-create = Create "{ $title }"
kanban-composer-existing = Add existing
kanban-composer-recent = Recent tickets
kanban-add-ticket = Add ticket
kanban-drop-here = Drop here
calendar-today = Today
calendar-previous-month = Previous month
calendar-next-month = Next month
calendar-range-label = Range
calendar-range-month = Month
calendar-range-agenda = Agenda
calendar-month-empty = Nothing planned this month
calendar-agenda-load =
    { $count ->
        [one] 1 job from today
       *[other] { $count } jobs from today
    }
calendar-agenda-empty = Nothing planned from today
calendar-agenda-start = Nothing planned before { $day }.
calendar-agenda-end = Nothing planned after { $day }.
calendar-overdue-count = { $count } overdue
calendar-overdue-jump = { $count } overdue, go to the earliest
calendar-more = { $count } more
calendar-job-overdue = overdue
calendar-undated-button = No date, { $count }
calendar-undated-title = No date
calendar-overlay-count =
    { $count ->
        [one] 1 other date
       *[other] { $count } other dates
    }
calendar-sla-breached = SLA breached: { $title }
calendar-sla-target = SLA target: { $title }
calendar-warranty-ends = Warranty ends: { $device }
calendar-show-more = Show { $count } more
gantt-today = Today
gantt-title = Gantt
gantt-zoom-week = Week
gantt-zoom-month = Month
gantt-zoom-quarter = Quarter
gantt-fit = Fit
gantt-pan-previous = Pan earlier
gantt-pan-next = Pan later
gantt-more-controls = More controls
gantt-unscheduled = Unscheduled ({ $count })
gantt-unscheduled-drag-hint = Drag onto the timeline to schedule.
gantt-nothing-scheduled = Nothing is scheduled yet. Open a ticket to give it a due date.
gantt-nothing-scheduled-desktop = Nothing is scheduled yet. Drag a ticket from Unscheduled onto the timeline, or give it a due date.
# Date line on a vertical-timeline block that has only a deadline, no planned span.
gantt-due-short = Due { $date }
gantt-empty-title = No tickets on the timeline yet
gantt-empty-description = Tickets with a due date show up here, laid out across time. Add one from the board to get started.
gantt-hover-dates = Dates
gantt-hover-assignee = Assignee
gantt-hover-cycle = Cycle
gantt-hover-dependencies = Dependencies
gantt-hover-blocks = Blocks { $count }
gantt-hover-blocked-by = Blocked by { $count }
gantt-hover-reschedule-hint = Drag the right edge to change the due date
gantt-group-by = Group by
gantt-sort-by = Sort rows by
gantt-sort-start = Start date
gantt-sort-due = Due date
gantt-sort-priority = Priority
gantt-group-cycle = Cycle
gantt-group-state = State
gantt-group-assignee = Assignee
gantt-group-no-cycle = No cycle
gantt-group-unassigned = Unassigned
gantt-group-span-label = Toggle group
gantt-board-label = Timeline. Keyboard: T today, F fit, bracket keys pan, minus and equals zoom.
gantt-nudge-announce = { $title } due { $date }
gantt-dependencies-failed = Dependencies failed to load; arrows are hidden.
gantt-retry = Retry
user-cell-missing-tooltip = This user no longer exists
user-cell-unknown = Unknown
# $name and $email are placed by the page, which styles them.
user-settings-managing = Managing settings for { $name } ({ $email })
user-settings-managing-no-email = Managing settings for { $name }
user-settings-groups-title = Groups
user-settings-role-management-title = Role Management
user-settings-account-setup-title = Account Setup
user-settings-account-setup-pending = Pending
user-settings-invitation-pending = Invitation pending
user-settings-resend-invitation-title = Resend Invitation Email
user-settings-danger-zone-title = Danger Zone
user-settings-danger-zone-subtitle = Actions that remove access or data
user-settings-delete-modal-title = Confirm Account Deletion
user-settings-delete-item-profile = Profile information and settings
user-settings-delete-item-tickets = All tickets created or assigned to this user
user-settings-delete-item-comments = Comments and activity history
user-settings-delete-item-access = Access to all systems and resources
user-settings-delete-user-title = Delete User Account
user-settings-delete-user-description = Signs { $name } out and blocks access now. The account is permanently deleted after 30 days unless an administrator restores it.
user-settings-delete-button = Delete Account
user-settings-delete-self-hint = To delete your account, ask your workspace administrator.
user-settings-delete-modal-warning = { $name } loses access now. The account is permanently deleted after 30 days, and an administrator can restore it until then.
user-settings-delete-modal-removes = After 30 days, this permanently removes:
user-settings-delete-cancel = Cancel
user-settings-delete-confirm = Delete Account
user-settings-delete-error = Couldn't delete the account. Try again.
user-settings-delete-member-elsewhere = This person also belongs to other workspaces, so their account can't be deleted from here. Remove them from this workspace instead.
user-settings-delete-admin-hint = Administrators can't be deleted. To delete this account, change their role first.
user-settings-account-member-elsewhere = { $name } also belongs to other workspaces, so only they can change their name, photo, email addresses and language. Their groups here are yours to manage.
user-settings-account-administrator = { $name } is an administrator, so only they or an owner can change their name, photo, email addresses, language and sign-in. Their groups here are yours to manage.
admin-plugins-list-title = Plugins
admin-plugins-list-aria-filter = Filter plugins
admin-plugins-list-search-placeholder = Search plugins
admin-plugins-list-uninstall-title = Uninstall plugin
inbox-title = Inbox
inbox-aria-filter = Filter notifications
inbox-aria-bulk-actions = Bulk actions
inbox-aria-clear-selection = Clear selection
inbox-aria-select-all = Select all notifications
inbox-aria-select-item = Select: { $title }
inbox-selected-count = { $count ->
    [one] { $count } selected
   *[other] { $count } selected
}
inbox-action-mark-read = Mark read
inbox-action-delete = Delete
inbox-aria-mark-read = Mark as read: { $title }
inbox-aria-mark-unread = Mark as unread: { $title }
inbox-aria-archive = Archive: { $title }
inbox-snooze-trigger = Snooze: { $title }
inbox-snooze-heading = Snooze until…
inbox-snooze-later-today = Later today
inbox-snooze-tomorrow = Tomorrow
inbox-snooze-next-week = Next week
notifications-bell-aria-trigger = Notifications
notifications-bell-aria-filter = Filter notifications
editor-mentions-hint-select = Select
editor-mentions-hint-close = Close
editor-mentions-helper-type = Type
editor-mentions-helper-suffix = to mention someone
editor-ticket-picker-prompt = Type a ticket number or title
editor-ticket-picker-empty = No tickets found

# R1 auth UX errors
auth-mfa-check-failed = Failed to check MFA status
auth-mfa-setup-failed = Failed to setup MFA
auth-mfa-setup-failed-retry = MFA setup failed. Please try again.
auth-mfa-code-invalid = Please enter a valid 6-digit code
auth-mfa-secret-missing = MFA secret is missing. Please restart the setup process.
auth-mfa-verify-failed = Invalid verification code. Please try again.
auth-mfa-enable-failed = Failed to enable MFA
auth-mfa-disable-failed = Failed to disable MFA
auth-mfa-backup-codes-failed = Failed to regenerate backup codes
auth-passkey-load-failed = Failed to load passkeys
auth-passkey-not-supported-browser = Passkeys are not supported in this browser
auth-passkey-not-supported-device = Passkeys are not supported on this device
auth-passkey-max-reached = Maximum number of passkeys reached (10)
auth-passkey-registered = Passkey "{ $name }" registered successfully
auth-passkey-registration-not-allowed = Registration was cancelled or not allowed
auth-passkey-already-registered = This passkey is already registered
auth-passkey-registration-cancelled = Registration was cancelled
auth-passkey-register-failed = Failed to register passkey
auth-passkey-login-success = Logged in successfully with passkey
auth-passkey-auth-not-allowed = Authentication was cancelled or not allowed
auth-passkey-none-registered = No passkeys registered for this account
auth-passkey-auth-cancelled = Authentication was cancelled
auth-passkey-login-failed = Failed to login with passkey
auth-passkey-name-required = Passkey name is required
auth-passkey-name-too-long = Passkey name must be 100 characters or less
auth-passkey-renamed = Passkey renamed successfully
auth-passkey-rename-failed = Failed to rename passkey
auth-passkey-delete-password-required = Password is required to delete a passkey
auth-passkey-deleted = Passkey deleted successfully
auth-passkey-incorrect-password = Incorrect password
auth-passkey-delete-failed = Failed to delete passkey
ticket-data-load-failed = Failed to load ticket. Please try again later.
plugins-load-failed = Failed to load plugins
search-failed = Search failed. Please try again.
auth-autologin-prompt = Please log in with your credentials.
auth-login-rate-limited = Too many requests. Please wait a moment.
auth-mfa-rate-limited = Too many MFA attempts. Please try again later.
auth-mfa-rate-limited-retry = Too many MFA attempts. Please try again in { $seconds } seconds.
auth-mfa-failed = MFA verification failed. Please try again.
auth-login-network-error = Network error. Please check your connection.
auth-login-backup-codes-low = Login successful! Please regenerate your backup codes soon, you have 2 or fewer remaining.
ticket-audio-play-failed = Failed to play audio
asset-modal-load-failed = Failed to load assets. Please try again.
project-modal-load-failed = Failed to load projects. Please try again later.
user-profile-load-failed = Failed to load user information
# R2 filter facets + ticket columns
filter-facet-title = Title
filter-facet-status = Status
filter-facet-priority = Priority
filter-facet-assignee = Assignee
filter-facet-requester = Requester
filter-facet-sla = SLA
filter-facet-cycle = Cycle
filter-assignee-unassigned = Unassigned
filter-assignee-loading = Loading…
filter-cycle-option = Cycle #{ $id }
filter-summary-n-selected = { $count } selected
tickets-column-id = #
tickets-column-id-description = Ticket number
tickets-column-title = Title
tickets-column-title-description = Ticket subject
tickets-column-status = Status
tickets-column-status-description = Workflow state
tickets-column-priority = Priority
tickets-column-priority-description = Priority
tickets-column-assignee = Assignee
tickets-column-assignee-description = Who owns the ticket
tickets-column-requester = Requester
tickets-column-requester-description = Who reported the ticket
tickets-column-category = Category
tickets-column-category-description = Ticket category tag
tickets-column-cycle = Cycle
tickets-column-cycle-description = Cycle membership
tickets-column-due-date = Due
tickets-column-due-date-description = Calendar deadline
tickets-column-last-activity = Updated
tickets-column-last-activity-description = When the ticket last changed
tickets-column-created-at = Created
tickets-column-created-at-description = When the ticket was opened
tickets-column-sla = SLA
tickets-column-sla-description = SLA pill (green / amber / red)
tickets-column-kb-gap = KB
tickets-column-kb-gap-description = Knowledge-gap signal
tickets-column-devices = Assets
tickets-column-devices-description = Affected asset count
tickets-column-recurrence = Recur
tickets-column-recurrence-description = Recurring ticket marker

# Backend HTTP error responses (R3)
backend-error-auth-required = Authentication required.
backend-error-user-not-found = User account not found.
backend-error-comment-fetch-failed = Couldn't load comments.
backend-error-comment-create-failed = Couldn't create the comment.
backend-error-comment-not-found = Comment not found.
backend-error-internal-note-forbidden = Only staff can add internal notes.
backend-error-attachment-not-found = Attachment not found.
backend-error-attachment-delete-failed = Couldn't delete the attachment.

# S2 backend handler error sweep
backend-error-validation = Validation error.
backend-error-passkey-max-reached = Maximum number of passkeys reached.
backend-error-bad-request = Bad request.
backend-error-search-failed = Search failed.
backend-error-search-rebuild-failed = Index rebuild failed.

# S1 frontend registries + defaults
builtin-view-my-open-name = My Open
builtin-view-my-open-description = Open tickets assigned to you
builtin-view-all-active-name = All Active
builtin-view-all-active-description = Every ticket that hasn't been resolved or cancelled
builtin-view-all-tickets-name = All Tickets
builtin-view-all-tickets-description = Every ticket but merged ones, resolved and cancelled included
builtin-view-unassigned-name = Unassigned
builtin-view-unassigned-description = Active tickets with no assignee
builtin-view-overdue-name = Overdue
builtin-view-overdue-description = Active tickets past their due date
builtin-view-my-day-name = My day
builtin-view-my-day-description = Your open tickets planned for the day
views-display-menu-sort = Sort
views-display-menu-sort-due = Due
views-display-menu-sort-priority = Priority
views-display-menu-sort-updated = Updated
views-display-menu-sort-created = Created
views-display-menu-sort-asc = Ascending
views-display-menu-sort-desc = Descending
views-display-menu-sort-direction-aria = Sort direction
views-display-menu-group-due = Due
tickets-due-overdue = Overdue
tickets-due-today = Today
tickets-due-tomorrow = Tomorrow
tickets-due-this-week = This week
tickets-due-later = Later
tickets-due-none = No date
ticket-list-my-day-nothing-today = Nothing planned for today. Give a ticket a due date to plan your day.
builtin-view-triage-name = Triage
builtin-view-triage-description = New requests nobody has picked up yet
builtin-view-calendar-name = Calendar
builtin-view-calendar-description = Tickets placed on the day they are planned for
builtin-view-dashboard-created-name = Created
builtin-view-dashboard-created-description = Tickets created in the dashboard time range
builtin-view-dashboard-resolved-name = Resolved
builtin-view-dashboard-resolved-description = Tickets resolved in the dashboard time range
builtin-view-dashboard-open-name = Open
builtin-view-dashboard-open-description = Tickets that are not yet closed
workflow-category-triage = Triage
workflow-category-backlog = Backlog
workflow-category-active = Active
workflow-category-in-review = In Review
workflow-category-done = Done
workflow-category-cancelled = Cancelled
tickets-category-none = No category
tickets-menu-flag-for-docs = Flag for documentation
tickets-menu-delete = Delete ticket
docs-author-system = System
docs-untitled-page = Untitled
profile-role-user-label = User
profile-role-user-description = Can create tickets and view assigned resources
profile-role-technician-label = Agent
profile-role-technician-description = Can manage tickets, assets, and assist other users
profile-role-admin-label = Administrator
profile-role-admin-description = Full access to all system features and user management
tickets-grouping-no-cycle = No cycle
list-grouping-none = No grouping
list-grouping-trigger = Group by
views-column-picker-trigger = Columns
views-column-picker-reset = Reset columns
views-column-resize-handle-tooltip = Drag to resize
assets-list-grouping-status = Status
assets-list-grouping-warranty = Warranty
assets-list-grouping-kind = Type
assets-list-grouping-manufacturer = Manufacturer
assets-list-grouping-manufacturer-none = No manufacturer
assets-list-grouping-location = Location
assets-list-grouping-location-none = No location
assets-list-grouping-primary-user = Primary user
# Fleet-planning lenses (group over the complete filtered set).
assets-list-grouping-os = OS family
assets-list-grouping-warranty-window = Warranty window
assets-list-grouping-compliance = Compliance
assets-list-os-windows = Windows
assets-list-os-macos = macOS
assets-list-os-linux = Linux
assets-list-os-ios = iOS / iPadOS
assets-list-os-android = Android
assets-list-os-other = Other
assets-list-warranty-window-expired = Expired
assets-list-warranty-window-expiring-30d = Expiring within 30 days
assets-list-warranty-window-expiring-90d = Expiring within 90 days
assets-list-warranty-window-active = In warranty
assets-list-warranty-window-unknown = No warranty date
assets-list-compliance-unknown = Unknown
# Create-rollout handoff (selected devices -> project + one ticket each).
asset-rollout-bulk-action = {$count ->
    [one] Create rollout (1)
   *[other] Create rollout ({$count})
  }
asset-rollout-title = Create rollout
asset-rollout-summary = {$count ->
    [one] 1 device will get a ticket in a new project.
   *[other] {$count} devices will each get a ticket in a new project.
  }
asset-rollout-name-label = Rollout name
asset-rollout-name-placeholder = e.g. Windows 10 refresh
asset-rollout-state-label = Initial status
asset-rollout-priority-label = Priority
asset-rollout-create-action = {$count ->
    [one] Create rollout (1 ticket)
   *[other] Create rollout ({$count} tickets)
  }
asset-rollout-created = {$count ->
    [one] Rollout created with 1 ticket
   *[other] Rollout created with {$count} tickets
  }
asset-rollout-create-failed = Failed to create rollout
asset-planning-mobile-hint = Tap a { $axis } group to view its devices and roll them out.
asset-planning-mobile-back = Back
# Mobile list filter/group sheet (shared across list views).
list-mobile-filter-group-title = Filter & group
list-mobile-group-by = Group by
list-mobile-filters = Filters
list-mobile-filter-done = Done
tickets-grouping-all = All

# T batch: final sweep
error-api-server = A server error occurred. Please try again later.
error-api-validation = The provided data is invalid.
error-api-generic = An error occurred while processing your request.
plugin-loader-error = Couldn't load plugins.
seed-welcome-page-title = Welcome to Nosdesk
email-notice-security = Security Notice
email-notice-security-critical = Critical Security Notice
email-notice-getting-started = Getting Started
email-notice-success = Success
email-link-fallback-prompt = Or copy and paste this link into your browser:
email-footer-rights = All rights reserved.
email-footer-automated = This is an automated message. Please do not reply directly to this email.
email-footer-help = Help
# Test email: sent by "Send test email", and shown as the Branding page's
# preview. $app is the workspace name; $server is host:port, $from the
# sender. The HTML variants receive HTML-escaped values.
email-test-message-subject = [{ $app }] Test email
email-test-message-headline = A test email from { $app }
email-test-message-body = This is how email from { $app } looks, with your branding at the top and your color on buttons.
email-test-message-delivered = It reached you, so sending works.
email-test-message-server = Sent through { $server } as { $from }.
email-test-message-cta = Open { $app }
# Built-in default for the opt-in anti-phishing footer note. Rendered
# as plain text (escaped), so no markup. { $brand_name } is the workspace
# name and { $domain } is the address it sends mail from. Admins can
# override this wording per workspace.
email-security-note-default = { $brand_name } will only ever email you from { $domain }. We will never ask for your password or a login code by email. If a message looks suspicious, do not click any links and report it to your IT team.
markdown-embed-depth-limit = [Embed depth limit reached]
markdown-embed-circular = [Circular embed detected]
markdown-embed-reference = Embedded: { $title }
markdown-embed-reference-fallback = [Embedded: { $title }]

# V batch: editor plugins + SSE
editor-embed-empty-document = Empty document
editor-embed-load-failed = Couldn't load document
editor-embed-render-failed = Couldn't display this page
editor-embed-open-document = Open document
editor-loading = Loading...
sse-connection-failed = Connection failed.
sse-no-auth-token = Not signed in.
auth-microsoft-logout-failed = Couldn't sign out of Microsoft.
editor-ticket-link-not-found = Ticket #{ $id } not found
editor-ticket-link-unavailable = Ticket not found

# W batch: pluralization fixes
notifications-inbox-unread-count =
    { $count ->
        [one] { $count } unread notification
       *[other] { $count } unread notifications
    }
gantt-tickets-in-view =
    { $count ->
        [one] { $count } ticket in view
       *[other] { $count } tickets in view
    }
bulk-bar-select-all-matching = Select all { $count }
bulk-bar-clear = Clear
bulk-bar-selected-generic =
    { $count ->
        [one] { $count } selected
       *[other] { $count } selected
    }
bulk-bar-all-selected-generic = All { $count } selected
bulk-bar-tickets-selected =
    { $count ->
        [one] { $count } ticket selected
       *[other] { $count } tickets selected
    }
bulk-bar-tickets-all-selected = All { $count } tickets selected
bulk-bar-users-selected =
    { $count ->
        [one] { $count } user selected
       *[other] { $count } users selected
    }
bulk-bar-users-all-selected = All { $count } users selected
bulk-bar-devices-selected =
    { $count ->
        [one] { $count } device selected
       *[other] { $count } devices selected
    }
bulk-bar-devices-all-selected = All { $count } assets selected
inbox-no-unread = You have no unread notifications.
gantt-tickets-of-total-in-view =
    { $count ->
        [one] { $visible } of { $count } ticket in view
       *[other] { $visible } of { $count } tickets in view
    }
# Vertical timeline (mobile) has no scroll window, so it reports a plain total.
gantt-tickets-total =
    { $count ->
        [one] { $count } ticket
       *[other] { $count } tickets
    }
saved-view-name-this = Name this view
saved-view-copy-suffix = { $name } copy

# Rules engine (docs/rules-and-actions-plan.md). Admin Settings →
# Rules surfaces every rule kind; the agent toolbar surfaces only
# the manual subset under the label "Actions". Activity log /
# inspector wording stays consistent with the audit framing
# established by canned-responses and ticket-merge.

route-title-admin-rules = Rules
route-title-admin-rules-activity = Rule activity
route-title-admin-rules-new = New rule
route-title-admin-rules-edit = Edit rule

admin-rules-title = Rules
admin-rules-help-intro = A rule is a set of steps, such as a reply and a priority change. It can run on its own when something happens to a ticket, or an agent can apply it by hand.
admin-rules-new-cta = New rule
admin-rules-activity-cta = Recent activity
admin-rules-search-placeholder = Search rules by name
admin-rules-filter-trigger-all = All triggers
admin-rules-filter-state-all = All states
admin-rules-trigger-manual = Manual
admin-rules-trigger-ticket-created = On ticket created
admin-rules-trigger-ticket-updated = On ticket updated
admin-rules-trigger-ticket-replied = On reply
admin-rules-trigger-time-elapsed = Time elapsed
admin-rules-state-draft = Draft
admin-rules-state-dry-run = Dry run
admin-rules-state-live = Live
admin-rules-state-archived = Archived
admin-rules-col-name = Name
admin-rules-col-trigger = Trigger
admin-rules-col-state = State
admin-rules-col-last-fired = Last run
admin-rules-col-fire-count = Runs
admin-rules-last-fired-never = Never
admin-rules-empty-title = No rules yet
admin-rules-empty-archived = No archived rules.
admin-rules-empty-hint = Rules can answer, tag and route requests as they arrive, or be applied by hand from a ticket's Actions button. Start from a ready-made rule or build your own, then choose when it runs.
admin-rules-error-load = Couldn't load the rules list.
admin-rules-error-archive = Couldn't archive that rule.
admin-rules-error-restore = Couldn't restore that rule.
admin-rules-error-transition = Couldn't update the rule.
admin-rules-toast-archived = Archived { $name }.
admin-rules-toast-restored = { $name } is back as a draft.
admin-rules-action-archive-tooltip = Archive
admin-rules-archive-confirm-title = Archive rule?
admin-rules-archive-confirm-body = { $name } will no longer appear under Actions on tickets. Its activity stays in the log.
admin-rules-archive-confirm-button = Archive

admin-rules-activity-title = Rule activity
admin-rules-activity-help = Each time a rule runs, it adds a row here. Open a row to see what the rule did.
admin-rules-activity-back = Back to rules
admin-rules-activity-error-load = Couldn't load the activity log.
admin-rules-activity-empty-title = No activity yet
admin-rules-activity-empty-hint = Runs show up here once a rule has run.
admin-rules-activity-filter-all = All statuses
admin-rules-activity-limit = Last { $n }
admin-rules-activity-inspector-empty = Nothing was recorded for this run.
admin-rules-activity-status-succeeded = Succeeded
admin-rules-activity-status-dry-run = Dry run
admin-rules-activity-status-skipped-preflight = Skipped before it ran
admin-rules-activity-status-skipped-condition-unmet = Skipped: conditions not met
admin-rules-activity-status-suppressed-recursion-budget = Stopped: too many rules ran in a row
admin-rules-activity-status-suppressed-loop-guard = Stopped: it would have run in a loop
admin-rules-activity-status-failed = Failed
admin-rules-toast-created = Created { $name }.
admin-rules-toast-saved = Saved { $name }.
admin-rules-toast-live = { $name } is live.
admin-rules-toast-paused = { $name } is paused.
admin-rules-go-live = Go live
admin-rules-pause = Pause
admin-rules-restore = Restore
admin-rules-activity-row-by-agent = Applied to ticket #{ $ticket_id } by an agent
admin-rules-activity-row-automatic = Ran on ticket #{ $ticket_id } automatically
admin-rules-starters-cta = Browse starter rules
admin-rules-starters-title = Starter rules
admin-rules-starters-description = Ready-made rules you can add as drafts and adjust before they go live.
admin-rules-starters-add = Add
admin-rules-starters-added = Added
admin-rules-starters-toast = Added { $name } as a draft.
admin-rules-starters-error = Couldn't add that rule.
admin-rules-starters-error-load = Couldn't load the starter rules.
backend-error-starter-status-missing = This starter moves tickets to a status in the { $category } category, and your workspace doesn't have one. Add one in Workflow, then try again.
admin-rules-activity-rule-unknown = Deleted rule
admin-rules-activity-row-by-person = Applied to ticket #{ $ticket_id } by { $name }
admin-rules-activity-what-it-did = What it did
admin-rules-activity-open-ticket = Open the ticket
admin-rules-activity-open-rule = Open the rule
admin-rules-activity-skipped = Skipped by the agent: { $step }
admin-rules-activity-did-status = Set the status to { $status }
admin-rules-activity-did-status-unknown = Changed the status
admin-rules-activity-did-assign = Assigned to { $name }
admin-rules-activity-did-assign-unknown = Assigned the ticket
admin-rules-activity-did-unassign = Removed the assignee
admin-rules-activity-did-add-tags =
    { $count ->
        [one] Added the tag { $tags }
       *[other] Added the tags { $tags }
    }
admin-rules-activity-did-add-tags-unknown =
    { $count ->
        [one] Added a tag
       *[other] Added { $count } tags
    }
admin-rules-activity-did-remove-tags =
    { $count ->
        [one] Removed the tag { $tags }
       *[other] Removed the tags { $tags }
    }
admin-rules-activity-did-remove-tags-unknown =
    { $count ->
        [one] Removed a tag
       *[other] Removed { $count } tags
    }
admin-rules-activity-did-priority = Set the priority to { $priority }
admin-rules-activity-did-reply = Replied to the requester
admin-rules-activity-did-note = Added an internal note
admin-rules-activity-did-message = Posted a reply or note

# Activity-feed phrases for the rule fire event. Wave 7 wires
# ticket.rule_applied into TicketActivity.vue; the dry-run variant
# distinguishes shadow fires (state = dry_run) from live ones.
ticket-activity-phrase-rule-applied = applied rule "{ $rule }"
ticket-activity-phrase-rule-applied-dry-run = previewed rule "{ $rule }" in dry-run

# Actions toolbar (agent surface, decision 26: button label is
# "Actions" even though the backend entity is Rule).
ticket-actions-button = Actions
ticket-actions-dialog-title = Apply an action
ticket-actions-dialog-empty = No actions are available yet.
ticket-actions-dialog-cancel = Cancel
ticket-actions-dialog-apply = Apply
ticket-actions-success-toast = Applied "{ $rule }".
ticket-actions-dialog-description = See what an action does to this ticket before you apply it.
ticket-actions-dialog-list-label = Actions you can apply
ticket-actions-dialog-search-placeholder = Find an action
ticket-actions-dialog-no-match = No actions match your search.
ticket-actions-dialog-steps-label = This action will:
ticket-actions-error = Couldn't apply this action.
ticket-actions-step-reply = Reply to the requester
ticket-actions-step-note = Add an internal note
ticket-actions-step-status = Set the status to { $status }
ticket-actions-step-status-unknown = Change the status
ticket-actions-step-assign = Assign to { $name }
ticket-actions-step-assign-unknown = Assign to a specific person
ticket-actions-step-unassign = Remove the assignee
# A name inside a sentence, such as a tag a rule step adds.
rule-step-quoted-name = “{ $name }”
ticket-actions-step-add-tags =
    { $count ->
        [one] Add the tag { $tags }
       *[other] Add the tags { $tags }
    }
ticket-actions-step-add-tags-unknown =
    { $count ->
        [one] Add a tag
       *[other] Add { $count } tags
    }
ticket-actions-step-remove-tags =
    { $count ->
        [one] Remove the tag { $tags }
       *[other] Remove the tags { $tags }
    }
ticket-actions-step-remove-tags-unknown =
    { $count ->
        [one] Remove a tag
       *[other] Remove { $count } tags
    }
ticket-actions-step-priority = Set the priority to { $priority }
ticket-actions-reply-edit = Edit reply
ticket-actions-reply-edit-label = Reply
ticket-actions-reply-edit-hint = Variables such as {"{{"}customer_name{"}}"} are filled in when it's sent.
ticket-actions-reply-empty = Write a reply, or untick this step.
ticket-actions-step-assign-team = Assign to whoever on { $team } has the fewest open tickets
ticket-actions-step-assign-team-unknown = Assign to someone on a team
ticket-actions-note-edit = Edit note
ticket-actions-note-edit-label = Note
ticket-actions-note-empty = Write a note, or untick this step.

# Action summary chips (admin list + agent dialog preview).

# Rule editor (Wave 7).
admin-rule-editor-title-new = New rule
admin-rule-editor-title-edit = Edit "{ $name }"
admin-rule-editor-back = Back to rules
admin-rule-editor-save = Save
admin-rule-editor-section-name = What
admin-rule-editor-section-trigger = When
admin-rule-editor-section-actions = Then do
admin-rule-editor-section-state = State
admin-rule-editor-name-label = Name
admin-rule-editor-name-placeholder = Acknowledge and escalate to network team
admin-rule-editor-description-label = Description (optional)
admin-rule-editor-description-placeholder = A short note on when to use this rule.
admin-rule-editor-trigger-label = Trigger
admin-rule-editor-actions-add = Add a step
admin-rule-editor-actions-empty = This rule needs at least one step.
admin-rule-editor-action-remove = Remove step
admin-rule-editor-error-save = Couldn't save the rule.
admin-rule-editor-override-self-ref = Save even though this rule changes a field it also checks
admin-rule-editor-priority-label = Run order (lower runs first)
admin-rule-editor-trigger-manual-summary = When an agent applies it from a ticket's Actions button.
admin-rule-editor-state-new = New rules start as drafts. Save this one, then press Go live.
admin-rule-editor-state-draft = Draft. Agents can't see it yet.
admin-rule-editor-state-paused = Paused. Agents can't see it.
admin-rule-editor-state-live = Live. Agents can apply it from the Actions button on any ticket.
admin-rule-editor-state-archived = Archived. Agents can't see it, and it can't be edited until you restore it.
admin-rule-editor-action-reply = Reply
admin-rule-editor-action-set-status = Set status
admin-rule-editor-action-assign = Assign
admin-rule-editor-action-unassign = Remove assignee
admin-rule-editor-action-add-tags = Add tags
admin-rule-editor-action-remove-tags = Remove tags
admin-rule-editor-action-set-priority = Set priority
admin-rule-editor-action-stop-processing = Stop here
admin-rule-editor-reply-public = Public reply to the requester
admin-rule-editor-reply-internal = Internal note
admin-rule-editor-reply-placeholder = Hi {"{{"}customer_name{"}}"}, ...
admin-rule-editor-status-placeholder = Pick a status
admin-rule-editor-assign-to = Assign to
admin-rule-editor-assign-person = A person
admin-rule-editor-assign-team = A team: whoever has the fewest open tickets
admin-rule-editor-person-placeholder = Pick a person
admin-rule-editor-team-placeholder = Pick a team
admin-rule-editor-team-hint = The ticket goes to whoever on the team has the fewest open tickets.
admin-rule-editor-tags-placeholder = Pick tags
admin-rule-editor-steps-incomplete = Finish the steps marked below, then save again.
admin-rule-editor-step-needs-reply = Write the reply.
admin-rule-editor-step-needs-status = Pick a status.
admin-rule-editor-step-needs-person = Pick who to assign.
admin-rule-editor-step-needs-team = Pick a team.
admin-rule-editor-step-needs-tags = Pick at least one tag.

# Dashboard chrome row (docs/dashboard-and-analytics-plan.md Wave 1).
# Time-range chip cluster, compare-to-prior toggle, audit-log
# annotation overlay toggle, R-refresh button with "Updated X ago"
# indicator. Seven section anchor labels live alongside; the
# AnchorRail component reads them when Wave 8 wires it in.

dashboard-time-range-today = Today
dashboard-time-range-7d = 7d
dashboard-time-range-30d = 30d
dashboard-time-range-90d = 90d
dashboard-time-range-1y = 1y
dashboard-time-range-3y = 3y
dashboard-time-range-custom = Custom
dashboard-time-range-custom-apply = Apply
dashboard-time-range-custom-cancel = Cancel

dashboard-compare-toggle-label = Compare
dashboard-compare-toggle-tooltip = Overlay the same range from the prior period

dashboard-annotations-toggle-label = Annotations
dashboard-annotations-toggle-tooltip = Mark rule, SLA, and business-hours edits on time-series charts

dashboard-refresh-tooltip = Refresh non-live data (R)
dashboard-refresh-updated-prefix = Updated
dashboard-refresh-just-loaded = just now
dashboard-refresh-unknown = recently

dashboard-anchor-rail-aria-label = Dashboard sections
dashboard-section-today = Today
dashboard-section-volume-sla = Volume & SLA
dashboard-section-queue-health = Queue Health
dashboard-section-agents = Agents
dashboard-section-categories = Categories
dashboard-section-backlog-ageing = Backlog & Ageing
dashboard-section-audit-activity = Audit Activity
asset-catalog-col-model = Model
asset-catalog-col-type = Type
asset-catalog-col-part-number = Part number
asset-catalog-filter-all = All
asset-catalog-manage-manufacturers = Manufacturers

# Editor: image upload (imageUploadPlugin / CollaborativeEditor)
editor-image-uploading = Uploading { $name }
editor-image-align-left = Align left
editor-image-align-center = Align center
editor-image-align-right = Align right
editor-image-size-half = Half width
editor-image-size-full = Full width
editor-image-size-reset = Reset size
editor-image-upload-failed = Image upload failed
editor-image-upload-failed-detail = { $name } could not be uploaded. Please try again.
editor-image-upload-no-target = Save this page before adding images
editor-image-upload-no-target-detail = Images attach to a saved page. Save this page, then paste the image again.
editor-image-upload-invalid = Image cannot be added
editor-image-upload-invalid-detail = { $name } is not a supported image, or is larger than 10MB.
editor-image-upload-anchor-lost = Image could not be placed
editor-image-upload-anchor-lost-detail = { $name } uploaded, but the spot you pasted it into was edited away. Paste it again.
editor-revision-view-aria = Viewing revision { $revision }, read only
editor-revision-viewing-label = Viewing revision { $revision }
editor-revision-back-to-current = Back to current version

# Settings: workspace data export (WorkspaceDataExportCard).
settings-export-title = Export workspace data
settings-export-description = Download a complete archive of this workspace's data: tickets, comments, attachments, contacts, and more. Useful before closing the account, or for your own records.
settings-export-action = Request export
settings-export-action-new = Request new export
settings-export-preparing = Preparing…
settings-export-password-label = Password (optional)
settings-export-password-hint = Encrypt the archive with a password. You will need it to open the file.
settings-export-status-processing = Preparing your export. This can take a few minutes for a large workspace.
settings-export-status-ready = Your export is ready.
settings-export-status-ready-until = Available until { $date }.
settings-export-download = Download
settings-export-status-expired = Your last export has expired. Request a new one.
settings-export-status-failed = The export could not be completed. Please try again.
settings-export-rate-limited = You can request one export per day. Please try again later.
settings-export-in-progress = An export is already in progress.
settings-export-success = Your export is ready to download.
settings-export-error = Could not start the export. Please try again.

filter-toggle-clear-hint = { $label }. Click to clear.
inline-edit-hint = Click to edit
form-number-increment = Increase
form-number-decrement = Decrease
otp-digit-aria = Digit { $index } of { $count }
pagination-controls-nav-aria = Pages
pagination-controls-page-n = Page { $page }
toast-region-label = Notifications ({ $hotkey })
toast-label = Notification
toast-action-alt = { $label }. Press { $hotkey } to reach the notifications area.
toast-notification-view = Click to view
common-confirm = Confirm
common-n-selected = { $count } selected
common-actions-menu-aria = Actions
common-sheet-aria = Sheet
common-panel-close = Close { $title }
pagination-controls-page-size-all = All
pagination-controls-page-input-aria = Page number
inline-edit-placeholder = Enter text
assignment-picker-search-placeholder = Search users and groups
docs-collection-tree-aria = Pages
date-picker-calendar-aria = Calendar

# Admin: License (LicenseCloudView). Self-hosted licence, Nosdesk Cloud push
# relay, offline instance id.
admin-nav-license-title = License
admin-nav-license-description = License status, the Nosdesk Cloud push relay, and plans.
admin-nav-plan-billing-title = Plan and billing
admin-nav-plan-billing-description = Trial, payment method and invoices. Opens your Nosdesk account.
admin-nav-staff-seats-title = Staff seats
admin-nav-staff-seats-description = Add staff and manage their seats. Opens your Nosdesk account.
route-title-admin-license = License
admin-license-title = License
admin-license-description = What this server is licensed for, and how push notifications reach the mobile app.
admin-license-error-load = Failed to load license status
admin-license-community-title = Community edition
admin-license-community-body = Everything on this server works without a license: email in and out, push with your own credentials, and one workspace.
admin-license-licensed-subtitle = Self-hosted license
admin-license-pill-none = No license
admin-license-pill-active = Active
admin-license-pill-expired = Expired
admin-license-pill-invalid = Not valid
admin-license-pill-expiring = { $days ->
    [0] Expires today
    [one] Expires in 1 day
   *[other] Expires in { $days } days
}
admin-license-fact-workspaces = Workspaces
admin-license-fact-workspaces-value = { $used } of { $max }
admin-license-fact-expires = Expires
admin-license-fact-expired = Expired
admin-license-fact-source = Installed
admin-license-source-env = From NOSDESK_LICENSE_KEY
admin-license-source-pasted = Pasted by an admin
admin-license-source-linked = Connected to Nosdesk Cloud
admin-license-expired-body = This license has expired. Existing workspaces keep running, new ones are capped at one, and push through Nosdesk Cloud stops. Renewing issues a new key to paste here.
admin-license-expiring-body = Renewals install themselves while this server can reach Nosdesk Cloud. If it cannot, paste the new key from your account before this one expires.
admin-license-open-account = Open your Nosdesk account
admin-license-env-managed = Set by NOSDESK_LICENSE_KEY. Change it in the environment and restart.
admin-license-replace = Replace key
admin-license-remove = Remove license
admin-license-remove-confirm-title = Remove the license?
admin-license-remove-confirm-body = This server returns to the Community edition. Existing workspaces keep running, but no new ones can be created past the first, and push through Nosdesk Cloud stops. You can paste the key again at any time.
admin-license-installed = License installed.
admin-license-removed = License removed.
admin-license-error-install = The license could not be installed. Try again.
admin-license-error-remove = The license could not be removed. Try again.
admin-license-reason-malformed = That is not a license key. Keys start with nsk_lic_ and are one long line.
admin-license-reason-unknown-key = This key was signed by a key this version of Nosdesk does not know. Update Nosdesk, then try again.
admin-license-reason-bad-signature = The signature on this key does not match. Copy it again from your Nosdesk account; a single changed character breaks it.
admin-license-reason-wrong-issuer = This key was not issued by Nosdesk.
admin-license-reason-invalid-claims = This key is missing details a license needs. Issue a new one from your Nosdesk account.
admin-license-reason-expired = This key has expired. Your Nosdesk account has the current one.
admin-license-reason-unreadable = A license key is stored but this server can no longer decrypt it, usually because the encryption key changed. Paste the key again.
admin-license-compare-title = What a license adds
admin-license-compare-feature = Feature
admin-license-compare-now = This server now
admin-license-compare-licensed = With a license
admin-license-compare-email = Email in and out
admin-license-compare-email-both = Your SMTP and IMAP
admin-license-compare-workspaces = Workspaces
admin-license-compare-workspaces-licensed = As many as your plan includes
admin-license-compare-push = Push to the mobile app
admin-license-compare-push-now = Your own app build and credentials
admin-license-compare-push-licensed = The Nosdesk app, through Nosdesk Cloud
admin-license-compare-support = Support
admin-license-compare-support-now = Community
admin-license-compare-support-licensed = Email support
admin-license-pricing = Plans and pricing
admin-license-paste-title = Install a license key
admin-license-paste-title-replace = Replace the license key
admin-license-paste-label = License key
admin-license-paste-help = Keys start with nsk_lic_. This server checks the signature itself before saving it.
admin-license-paste-submit = Install
admin-license-paste-where = Where do I find my key?
admin-license-cancel = Cancel
admin-license-push-title = Mobile push
admin-license-push-body = How notifications reach the Nosdesk mobile app. Your own credentials only reach your own build of the app; the app from the App Store and Google Play is reached through Nosdesk Cloud.
admin-license-push-mode-default = Automatic
admin-license-push-mode-native = Your credentials
admin-license-push-mode-relay = Nosdesk Cloud
admin-license-push-mode-off = Off
admin-license-push-env-managed = Set by NOSDESK_PUSH_MODE ({ $mode }). Change it in the environment and restart.
admin-license-push-error-unavailable = Push could not switch to that mode. The server log says why.
admin-license-push-error-save = The push mode could not be saved. Try again.
admin-license-push-native-ok = Sending with this server's credentials
admin-license-push-native-missing = No APNs or FCM credentials are set on this server, so nothing is sent in this mode.
admin-license-push-off = Push is off
admin-license-push-none = No push credentials on this server
admin-license-push-none-hint = Choose Nosdesk Cloud (needs a license), or set APNs and FCM credentials for your own build of the app.
admin-license-push-relay-disclosure = In this mode the server sends its license, its instance ID, device tokens and each notification as it appears on the phone to Nosdesk Cloud, which passes them to Apple and Google without keeping the device tokens.
admin-license-relay-ok = Connected to Nosdesk Cloud
admin-license-relay-idle = Not used yet
admin-license-relay-no-license = Needs a license
admin-license-relay-no-license-hint = Install a license above to send push through Nosdesk Cloud.
admin-license-relay-dpa = Data processing agreement not accepted
admin-license-relay-dpa-hint = Accept it on your Nosdesk account, then check again.
admin-license-relay-rejected = Nosdesk Cloud did not accept this license
admin-license-relay-rejected-hint = It may have been replaced or cancelled. Paste the current key from your account.
admin-license-relay-cap = Over this period's usage
admin-license-relay-cap-hint = Push resumes when the next period starts.
admin-license-relay-throttled = Briefly rate limited
admin-license-relay-unreachable = Cannot reach Nosdesk Cloud
admin-license-relay-unreachable-hint = Check that this server can make outbound HTTPS requests to api.nosdesk.com.
admin-license-relay-unexpected = Unexpected answer from Nosdesk Cloud
admin-license-relay-last-success = Last worked { $when }
admin-license-relay-retry = Check again
admin-license-docs = Read the setup guide
admin-license-offline-title = Server without internet access
admin-license-offline-body = A license is checked on this server and never needs to reach Nosdesk, so buy one from your Nosdesk account on any machine and paste the key above. Quote this instance ID if you contact support.
admin-license-connect = Connect to Nosdesk Cloud
admin-license-paste-instead = Have a key? Paste it instead
admin-license-connect-code-label = Your code
admin-license-connect-open = Open Nosdesk to approve
admin-license-connect-help = Or go to { $url } on any device and enter the code. Sign in, choose a plan if you have none, and approve this server.
admin-license-connect-waiting = Waiting for approval. The code expires in { $time }.
admin-license-connect-denied = The code was refused on your Nosdesk account. Nothing was installed.
admin-license-connect-expired = The code expired before it was approved.
admin-license-connect-failed = Nosdesk Cloud sent a license this server could not install. Try again, or paste the key.
admin-license-connect-again = Try again
admin-license-connect-done = Connected. The license is installed.
admin-license-connect-error-unreachable = This server could not reach Nosdesk Cloud. Check outbound HTTPS to api.nosdesk.com, or paste a key instead.
admin-license-connect-error-unavailable = Nosdesk Cloud is busy. Try again in a minute.
admin-license-connect-error-unexpected = Connecting failed. Try again, or paste a key instead.
admin-license-connect-not-available = Connecting to Nosdesk Cloud isn't available yet. Paste a license key instead.
admin-license-sync-now = Sync now
admin-license-sync-last = Checked for renewals { $when }
admin-license-sync-rejected = Nosdesk Cloud did not renew this license. It keeps working until it expires.
admin-license-sync-unreachable = Could not check for renewals. This license keeps working until it expires.
admin-license-sync-updated = A renewed license is installed.
admin-license-sync-current = This license is current.
admin-workspaces-community-cap-link = Manage license

# Customer portal
portal-sign-in-title = Sign in to { $app }
portal-sign-in-intro = Enter your email and we'll send you a sign-in link.
portal-sign-in-intro-sso = Use your { $provider } account, or get a sign-in link by email.
portal-sign-in-email-label = Email
portal-sign-in-submit = Send sign-in link
portal-sign-in-sent = If we have your email on file, a sign-in link is on its way. Check your inbox.
portal-sign-in-use-another = Use a different email
portal-sign-in-password = Sign in with a password
portal-sign-in-error = That sign-in link didn't work. It may have expired or already been used. Enter your email for a new one.
portal-sign-in-link-title = Sign in to { $app }
portal-sign-in-link-intro = Press Continue to finish signing in. The link works once.
portal-sign-in-link-continue = Continue
portal-sso-button = Sign in with { $provider }
portal-sso-or = or
portal-sso-error = Sign-in didn't finish. Try again, or enter your email below.
portal-sso-error-domain = That account can't sign in here. Enter your email below instead.
portal-nav-requests = My requests
portal-nav-help = Help
portal-nav-new = New request
portal-link-session-notice = You opened this request from an email link.
portal-link-session-sign-in = Sign in to see all your requests
portal-sign-out = Sign out
portal-filter-open = Open
portal-filter-closed = Closed
portal-requests-empty-title = No requests yet
portal-requests-empty-closed = No closed requests
portal-requests-empty-description = When you ask the team for help, your requests show up here.
portal-requests-load-failed = We couldn't load your requests. Try again in a moment.
portal-updated = Updated { $when }
portal-request-number = Request #{ $id }
portal-opened = Opened { $when }
portal-thread-staff = Support team
portal-thread-you = You
portal-reply-label = Reply
portal-reply-placeholder = Add a reply for the team
portal-reply-send = Send reply
portal-reply-failed = Your reply didn't send. Try again.
portal-reply-reopens = Replying reopens this request.
portal-merged-into = This request was merged into request #{ $number }, where the conversation continues.
portal-merged-open = Go to request #{ $number }
portal-merged-hidden = This request was merged into another one, so it can't take replies here. If you still need help, start a new request.
portal-new-reply = New reply
portal-resolve-hint-open = If it's fixed, let the team know and they'll close it.
portal-resolve-question = Is it fixed?
portal-resolve-yes = Yes, it's fixed
portal-resolve-no = No, I still need help
portal-resolve-thanks = Thanks for letting us know. This request is closed.
portal-resolve-note-label = Anything to add? (optional)
portal-resolve-note-send = Send
portal-resolve-noted = Thanks, the team will see your note.
portal-resolve-rated-good = You said this is fixed.
portal-resolve-failed = That didn't go through. Try again.
portal-still-label = What's still wrong?
portal-still-placeholder = Tell the team what's still happening
requester-type-label = What do you need help with?
requester-type-other = Something else
requester-articles-heading = These articles might help
portal-people-title = People on this request
portal-people-requester = requester
portal-people-remove = Remove
portal-people-leave = Leave
portal-people-add-label = Add someone
portal-people-add-placeholder = colleague@example.com
portal-people-add = Add
portal-people-hint = They'll see this request and get the team's replies by email.
portal-people-add-failed = Couldn't add them. Check the address and try again.
portal-people-remove-failed = That didn't go through. Try again.
portal-requested-by = Requested by { $name }
portal-shared-read-only = Shared with your organisation. Only { $name } and the people they add can reply.
portal-request-load-failed = We couldn't load this request.
portal-back-to-requests = All requests
portal-new-subject-label = Subject
portal-new-subject-placeholder = A short summary of what you need
portal-new-description-label = Description
portal-new-description-placeholder = Tell us what's going on and how we can help.
portal-new-submit = Send request
portal-new-failed = Your request didn't send. Try again.
portal-new-place-gone = That place can't be chosen any more. Pick another, or choose None of these.
# Where on a new request (location 1.2). A name path reads "Head office › Boardroom".
portal-where-label = Where
portal-where-at = At { $place }
portal-where-change = Change
portal-where-none = None of these
portal-where-find = Find a place
portal-where-no-match = No place matches that
portal-attachments = Attachments
portal-attach-files = Attach files
portal-attach-hint = Images, PDF or text, up to 10 MB each, 5 files at most.
portal-attach-remove = Remove { $name }
portal-attach-failed = { $name } couldn't be attached.
portal-attach-too-large = { $name } is over the { $limit } MB limit.

# Identity owned by the Nosdesk account (hosted staff)
nosdesk-account-title = Nosdesk account
nosdesk-account-profile-self = Your name, photo and email address are managed in your Nosdesk account.
nosdesk-account-profile-other = Their name, photo and email address are managed in their Nosdesk account.
nosdesk-account-security-self = Your password, two-step verification and passkeys are managed in your Nosdesk account.
nosdesk-account-security-other = Their sign-in is managed in their Nosdesk account.
nosdesk-account-name = Name
nosdesk-account-email = Email
nosdesk-account-open-self = Edit in your Nosdesk account
nosdesk-account-open-other = Manage in Nosdesk account
nosdesk-account-chip = Nosdesk account
nosdesk-account-chip-tooltip = Name, photo, email and sign-in are managed in the Nosdesk account.
workspace-name-title = Name in this workspace
workspace-name-description = Shown to people in this workspace instead of your account name. Leave it empty to use your account name.
workspace-name-label = Name
workspace-name-save = Save
workspace-name-saved = Name in this workspace saved.
workspace-name-error = Your name in this workspace couldn't be saved.
portal-code-label = Or enter the 6-digit code from the email
portal-code-submit = Sign in
portal-code-invalid = That code didn't work. Check it, or send a new one.

# Known-issue notices
tickets-menu-known-issue = Known-issue notice…
notice-dialog-title = Post a known-issue notice
notice-dialog-edit-title = Known-issue notice
notice-dialog-description = Shown at the top of the portal and the request form, so people know you're on it.
notice-title-label = Headline
notice-body-label = Details (optional)
notice-body-placeholder = What's affected and what people can do meanwhile
notice-severity-label = Severity
notice-severity-info = Info
notice-severity-degraded = Degraded
notice-severity-outage = Outage
notice-duration-label = Show for
notice-duration = { $hours ->
    [1] 1 hour
   *[other] { $hours } hours
}
notice-follow-hint = Requesters can follow this ticket from the notice instead of opening their own.
notice-link-existing = A notice is already live: { $title }. Link this ticket so requesters can follow it.
notice-link-existing-action = Link this ticket
notice-incident-label = Incident ticket
notice-incident-hint = Optional. Requesters can follow this ticket from the notice.
notice-incident-not-found = No ticket has that number.
notice-end-now = End now
notice-cancel = Cancel
notice-post = Post notice
notice-update = Update notice
notice-save-failed = That didn't save. Try again.
notice-saved-live = Notice is live
notice-saved-ended = Notice ended
notice-follow = Follow this issue
notice-following = You're following this issue. Updates will appear in your requests.
notice-dismiss = Dismiss
notices-title = Known issues
notices-description = Notices on the portal and request form during an outage or planned work. Post one from the incident ticket so requesters can follow it.
notices-new = New notice
notices-load-failed = Notices didn't load.
notices-empty = No notices yet.
notices-status-live = Live
notices-status-scheduled = Scheduled
notices-status-ended = Ended
notices-ends = ends { $when }
notices-ended = ended { $when }
notices-edit = Edit
admin-nav-notices-title = Known issues
admin-nav-notices-description = Tell requesters about outages and planned work
route-title-admin-notices = Known issues

# Requester sign-in (SSO)
admin-nav-requester-sso-title = Requester sign-in
admin-nav-requester-sso-description = Let requesters sign in to the portal with their work account
route-title-admin-requester-sign-in = Requester sign-in
requester-sso-title = Requester sign-in
requester-sso-description = Let people sign in to the portal with their work account. Emailed sign-in links keep working for everyone else.
requester-sso-kind-label = Provider
requester-sso-kind-entra = Microsoft Entra ID
requester-sso-kind-google = Google Workspace
requester-sso-kind-oidc = Other (OpenID Connect)
requester-sso-tenant-label = Tenant ID
requester-sso-tenant-hint = Your directory (tenant) ID or a verified domain. Register an app in your own tenant, single-tenant.
requester-sso-issuer-label = Issuer URL
requester-sso-client-id-label = Client ID
requester-sso-client-secret-label = Client secret
requester-sso-client-secret-kept = Saved. Enter a new one to replace it.
requester-sso-domains-label = Email domains
requester-sso-domains-hint = Only people with an address at these domains can sign in this way. Personal providers like gmail.com aren't allowed.
requester-sso-button-label = Button label
requester-sso-redirect-label = Redirect URI
requester-sso-redirect-hint = Add this as a redirect (reply) URI on the provider.
requester-sso-copy = Copy
requester-sso-copied = Copied
requester-sso-enabled-label = Show on the portal sign-in
requester-sso-enabled-hint = Adds a sign-in button above the email option.
requester-sso-save = Save
requester-sso-remove = Remove
requester-sso-saved = Sign-in provider saved
requester-sso-removed = Sign-in provider removed
requester-sso-save-failed = That didn't save. Try again.

## Approvals

admin-categories-approval-label = Needs approval
admin-categories-approval-hint = Requests of this type wait for approval before the team fulfils them. The conversation carries on meanwhile.
admin-categories-approval-manager-label = The requester's manager approves
admin-categories-approval-manager-hint = Set managers on people's profiles.
admin-categories-approval-approvers-label = Approvers
admin-categories-approval-remove = Remove { $name }
admin-categories-approval-add-placeholder = Add an approver
admin-categories-approval-rule-label = Approvals needed
admin-categories-approval-rule-any = Any one approver
admin-categories-approval-rule-all = Every approver
admin-categories-approval-no-fallback = Add a named approver too, so people without a manager aren't left waiting.
admin-categories-approval-none = Add an approver, or ask the requester's manager.
admin-nav-approvals-title = Approvals
admin-nav-approvals-description = How requests that need approval behave
route-title-admin-approvals = Approvals
approval-settings-title = Approvals
approval-settings-description = How requests that need approval behave in this workspace.
approval-settings-types-link = Choose which request types need approval.
approval-settings-display-label = While waiting
approval-settings-display-badge = Show with a badge
approval-settings-display-held = Hold back
approval-settings-display-badge-hint = Waiting requests stay in the queues, marked "Awaiting approval". The team can talk to the requester but can't resolve the request until it's approved.
approval-settings-display-held-hint = Waiting requests stay out of the working queues and aren't assigned until they're approved. An "Awaiting approval" view lists them.
approval-settings-skip-label = Who can skip an approval
approval-settings-skip-nobody = Nobody
approval-settings-skip-admins = Admins
approval-settings-skip-agents = Any agent
approval-settings-skip-hint = Every skip is recorded in the audit log. Admins can always skip when no approver could be found.
approval-settings-auto-label = Approve automatically when nobody answers
approval-settings-auto-hint = Off by default. The approval is recorded as automatic.
approval-settings-auto-days-label = After (days)
approval-settings-save = Save
approval-settings-saved = Approval settings saved
approval-settings-save-failed = Couldn't save the approval settings
user-contact-field-manager = Manager
user-contact-manager-placeholder = Choose a manager
user-contact-manager-saved = Manager saved

approval-banner-title = Waiting for approval
approval-banner-no-approver = Nobody could be found to approve this request. Skip the approval to let it go ahead.
approval-banner-status-waiting = waiting
approval-banner-status-approved = approved
approval-banner-status-declined = declined
approval-banner-status-skipped = skipped
approval-banner-approve = Approve
approval-banner-decline = Decline
approval-banner-skip = Skip approval
approval-banner-decline-reason = Why are you declining? The requester sees this.
approval-banner-skip-reason = Why skip it? (optional, recorded in the audit log)
approval-banner-confirm-decline = Decline request
approval-banner-confirm-skip = Skip approval
approval-banner-cancel = Cancel
approval-banner-failed = Couldn't record that
approval-banner-done-approved = Approved
approval-banner-done-declined = Declined
approval-banner-done-skipped = Approval skipped
approval-banner-approved = Approved
approval-banner-approved-by = Approved by { $names }
approval-banner-declined-by = Declined by { $names }: { $reason }
approval-banner-skipped = Approval skipped
approval-banner-skipped-reason = Approval skipped: { $reason }
ticket-activity-phrase-approval-requested = asked for approval
ticket-activity-phrase-approval-requested-none = asked for approval, but nobody could be found to give it
ticket-activity-phrase-approval-self = approved their own request
ticket-activity-phrase-approval-approved = approved the request
ticket-activity-phrase-approval-declined = declined the request
ticket-activity-phrase-approval-skipped = skipped the approval
notif-approval-requested = [{ $app }] Approval needed: { $title }
notif-approval-decided = [{ $app }] { $title }
notif-ticket-awaiting-triage = [{ $app }] New request: { $title }
notif-approval-review = Review request
portal-approval-waiting = This request is waiting for approval. The team will start once it's approved.
portal-approvals-title = Waiting for your approval
portal-approvals-load-failed = Couldn't load your approvals.
portal-approvals-empty = Nothing is waiting for your approval.
portal-approvals-from = From { $name }
portal-approval-back = All approvals
portal-approval-not-found = This approval isn't available.
portal-approval-status-waiting = waiting
portal-approval-status-approved = approved
portal-approval-status-declined = declined
portal-approval-status-skipped = no longer needed
portal-approval-approve = Approve
portal-approval-decline = Decline
portal-approval-decline-reason = Why are you declining?
portal-approval-decline-hint = The person who asked will see this.
portal-approval-confirm-decline = Decline request
portal-approval-cancel = Cancel
portal-approval-failed = Couldn't record your decision.
portal-approval-you-approved = You approved this request.
portal-approval-you-declined = You declined this request.
portal-approval-already-approved = This request has already been approved.
portal-approval-already-declined = This request has already been declined.
portal-approval-no-longer-needed = This request no longer needs your approval.
builtin-view-awaiting-approval-name = Awaiting approval
builtin-view-awaiting-approval-description = Requests waiting for an approver
views-ticket-row-approval-badge = Awaiting approval
views-ticket-row-approval-tooltip = Waiting for approval before it can be resolved

## Widget

widget-back = Back
widget-close = Close
widget-title = How can we help?
widget-sign-in-needed = Sign in to the help portal to ask for help.
widget-help-articles = Help articles
widget-help-articles-hint = Answers to common questions
widget-new-request = Ask for help
widget-new-request-hint = Send a request to the team
widget-your-requests = Your requests
widget-your-requests-hint = Replies and updates on what you've asked
widget-open-portal = Open the full help portal
admin-nav-widget-title = Help widget
admin-nav-widget-description = A help button for your website or intranet
route-title-admin-widget = Help widget
widget-admin-title = Help widget
widget-admin-description = Put a help button on your website or intranet. Visitors browse help articles and send requests without leaving the page.
widget-admin-enabled-label = Show the widget
widget-admin-origins-label = Sites that show it
widget-admin-origins-hint = One address per line, like https://www.acme.com or https://*.acme.com. Other sites can't embed it.
widget-admin-anonymous-hint = Visitors who aren't signed in get the help articles and request form you offer under Guest access.
widget-admin-save = Save
widget-admin-saved = Widget settings saved
widget-admin-save-failed = Couldn't save the widget settings
widget-admin-install-title = Add it to your site
widget-admin-install-hint = Paste this before the closing body tag on each page that should show the help button.
widget-admin-copy = Copy
widget-admin-copied = Copied
widget-admin-signing-title = Sign visitors in
widget-admin-signing-page = On pages where people are signed in, give the widget a way to ask your server for a token:
widget-admin-signing-rules = sub is your own id for the person and is required. An address that already has an account here is only joined when you set email_verified to true, and staff accounts can't be signed in this way.
widget-admin-signing-server = Your server signs a short-lived token (HS256, 10 minutes at most) with the secret, naming the secret in the kid header and this help portal as the audience. Each token works once, so give each a random jti.
widget-admin-secret-title = Signing secret
widget-admin-secret-hint = Your site's server uses this to sign visitors in, so they see their own requests. Anyone who has it can sign in as any requester in this help portal: keep it on your server, and rotate it if it leaks. After a rotation the old secret keeps working for a day.
widget-admin-secret-once = Copy it now. It won't be shown again.
widget-admin-secret-set = A secret is set.
widget-admin-secret-none = No secret yet.
widget-admin-secret-generate = Generate secret
widget-admin-secret-rotate = Rotate secret

## Microsoft Teams app (admin page and the tab)
admin-nav-teams-title = Microsoft Teams
admin-nav-teams-description = The help portal as an app in Teams
route-title-admin-teams = Microsoft Teams
teams-admin-title = Microsoft Teams
teams-admin-description = Put the help portal in Microsoft Teams, where people raise and follow requests without signing in again. It also shows in Outlook and the Microsoft 365 app.
teams-admin-needs-entra = The Teams app signs people in with your Microsoft Entra ID. Set up requester sign-in with Microsoft Entra ID first.
teams-admin-needs-entra-other = The Teams app signs people in with Microsoft Entra ID, and your requester sign-in uses another provider. Switch it to Microsoft Entra ID to use Teams.
teams-admin-needs-entra-link = Go to requester sign-in
teams-admin-entra-title = 1. Prepare your Entra app
teams-admin-entra-hint = In the Microsoft Entra admin center, open the app registration you use for requester sign-in ({ $clientId }).
teams-admin-entra-redirect = Under Authentication, add a Single-page application platform with this redirect URI:
teams-admin-entra-expose = Under Expose an API, set the Application ID URI to the first value, then add a scope named with the second (who can consent: admins and users):
teams-admin-entra-consent = Under API permissions, add that scope (My APIs), then grant admin consent, so nobody is asked to agree when they open the app.
teams-admin-enable-title = 2. Turn it on
teams-admin-enable-label = Sign people in to the Teams app
teams-admin-domains = People join with a Microsoft account at { $domains }, as with requester sign-in.
teams-admin-no-domains = Requester sign-in lists no email domains, so only people who have already signed in to the portal with Microsoft can use the Teams app.
teams-admin-turned-on = The Teams app is on
teams-admin-turned-off = The Teams app is off
teams-admin-save-failed = Couldn't save the Teams settings
teams-admin-package-title = 3. Add it to Teams
teams-admin-package-hint = Download the app package and give it to your Teams admin.
teams-admin-package-upload = In the Teams admin center, open Teams apps, then Manage apps, and choose Upload new app. It reaches everyone within a few hours.
teams-admin-package-pin = To pin it for everyone, add it to an app setup policy.
teams-admin-package-updates = This is version { $version }. When a newer version shows here, download it again and upload it over the old one.
teams-admin-package-download = Download app package
teams-admin-download-failed = Couldn't build the app package
teams-tab-not-in-teams-title = Open this in Microsoft Teams
teams-tab-not-in-teams-body = This page is the help portal's Teams app. In a browser, use the help portal itself.
teams-tab-off-title = The Teams app is off
teams-tab-off-body = Ask your IT team to turn it on.
teams-tab-unsupported-title = Teams can't sign you in here
teams-tab-unsupported-body = Update Teams, or use the help portal in your browser.
teams-tab-consent-title = Sign in to continue
teams-tab-consent-body = Microsoft asks you to agree once before the help portal can sign you in.
teams-tab-consent-action = Sign in
teams-tab-not-set-up-title = Your account isn't set up here
teams-tab-not-set-up-body = Your Microsoft account can't sign in to this help portal. Ask your IT team.
portal-sso-error-staff-elsewhere = That account is on a support team elsewhere in Nosdesk, so it can't sign in here this way. Enter your email below instead.
teams-tab-staff-elsewhere-title = Sign in another way
teams-tab-staff-elsewhere-body = Your account is on a support team elsewhere in Nosdesk, so it can't sign in to this help portal from Teams. Open the portal in your browser instead.
portal-sso-error-platform-role = This account can't sign in to the help portal this way. Use your usual sign-in instead.
teams-tab-platform-role-title = Sign in another way
teams-tab-platform-role-body = This account can't sign in to the help portal from Teams. Use your usual sign-in instead.
teams-tab-failed-title = We couldn't sign you in
teams-tab-failed-body = Try again in a moment.
teams-tab-retry = Try again
teams-tab-open-in-browser = Open the help portal in your browser
requester-sso-client-secret-hint = Needed to show the sign-in button on the portal. The Microsoft Teams app doesn't use it.

## Requester portal layout
portal-nav-label = Help portal
portal-nav-approvals-short = Approvals
portal-account-menu = Account
# The portal's own account page.
portal-account-settings = Your account
portal-account-title = Your account
portal-account-intro = Your profile, how you sign in, and the devices you're signed in on.
portal-account-profile-title = Profile
portal-account-name-label = Name
portal-account-email = You sign in with { $email }.
portal-account-saved = Your account is saved.
portal-account-save-failed = Your changes couldn't be saved. Please try again.
portal-account-load-failed = Your account couldn't be loaded. Please try again.
portal-account-elsewhere = You signed in through this workspace, so your account can't be changed from here. Sign in with your own password or passkey to manage it.
portal-account-authenticator-set-up = Set up
portal-account-authenticator-on = Two-factor authentication is on.
portal-account-authenticator-off = Two-factor authentication is off.
portal-account-authenticator-failed = That didn't work. Check your password and try again.
portal-account-authenticator-new-codes = New recovery codes
portal-account-authenticator-turn-off = Turn off
portal-track-sent = Sent
portal-track-approval = Waiting for approval
portal-track-approved = Approved
portal-track-declined = Declined
portal-track-working = Being worked on
portal-track-resolved = Resolved
portal-track-closed = Closed
portal-track-merged = Merged
portal-track-label = Progress: { $step }
portal-requests-search = Search your requests
portal-requests-filter = Show
portal-filter-open-count = Open ({ $count })
portal-requests-new-reply = New reply
portal-requests-awaiting-approval = Waiting for approval
portal-requests-no-match = No requests match that search
portal-thread-title = Conversation
portal-details-title = Details
portal-details-number = Request
portal-details-opened = Opened
portal-details-updated = Updated
portal-details-requester = Requested by
portal-details-where = Where
portal-resolve-open-title = Sorted already?
portal-people-cancel = Cancel
portal-new-intro = Tell the team what you need. You'll hear back here and by email.
portal-new-cancel = Cancel
portal-new-next-title = What happens next
portal-new-next-1 = The team gets your request straight away.
portal-new-next-2 = They reply here, and each reply reaches you by email too.
portal-new-next-3 = When it's sorted, you confirm it's fixed.
portal-approvals-intro = Requests that need your OK before the team starts on them.
portal-approval-ask = Do you approve this request?

# Documentation import (Data import > Documentation)
docs-import-title = Import documentation
docs-import-subtitle = Bring pages in from Markdown files or an export from another tool.
docs-import-step-pages = Pages
docs-import-nothing-changes = Nothing in your workspace changes until you press Import on the Review step.
docs-import-error-generic = The import failed. Try again, or start a new one.
docs-import-check-failed = The check stopped before it finished. Nothing was imported. Check the pages again.
docs-import-commit-failed = Nothing was imported. Try Import again.
docs-import-report-failed = The conversion report couldn't be downloaded. Try again.
docs-import-untitled = Untitled

# Start
docs-import-start-heading = Import documentation
docs-import-drop-idle = Drop a .zip or .md files here, or click to choose
docs-import-drop-release = Release to upload
docs-import-drop-hint = .zip or .md, up to 200 MB and 2,000 pages
docs-import-files-count = { $count ->
    [one] 1 file
   *[other] { $count } files
}
docs-import-uploading = Uploading { $name }
docs-import-uploading-progress = { $loaded } of { $total } · you can keep this tab in the background
docs-import-reading = Reading the pages
docs-import-start-sources = Markdown files, a BookStack Portable ZIP, a Confluence HTML space export, or an export from Notion, Obsidian, GitBook, MkDocs, Docusaurus, Outline or Nosdesk. The source is detected; you can change it on the next step.
docs-import-start-images = Images in the archive come across. Images linked from the web are downloaded unless you say otherwise.
docs-import-start-attachments = PDF and Office attachments stay out for now; each page that links one is listed, with the file name.
docs-import-comes-across-heading = What comes across
docs-import-comes-across-1 = Headings, text formatting, links, lists, quotes, code, tables and images, as the editor supports them. Pages keep their tree and order. Links between pages are rewritten to the new pages.
docs-import-comes-across-2 = Callouts become quotes with a bold label, checklists become bullet lists with ☐ and ☑, and anything that changes is listed at Review, page by page, before you import.

# Refusals
docs-import-refused-not-a-zip = This file isn't a zip we can read.
docs-import-refused-inner-zip = The zip inside it, { $part }, isn't a zip we can read.
docs-import-refused-encrypted = This zip is password-protected. Export it again without a password.
docs-import-refused-too-many-pages = The import has { $count } pages. The limit is { $max }. Export one part at a time.
docs-import-refused-too-many-files = The zip holds more than { $max } files. Export one part at a time.
docs-import-refused-no-markdown = There are no Markdown files in this zip.
docs-import-refused-mixed-files = Choose one .zip, or only .md files.
docs-import-html-bookstack = This is one BookStack page saved as HTML. Export the book or the page as a Portable ZIP instead.
docs-import-html-other = One HTML file can't be imported. To import from BookStack, export the book as a Portable ZIP. To import from Confluence, export the space as HTML.
docs-import-refused-too-large = { $name } is { $size }. The limit is { $max }. Export one part at a time.
docs-import-refused-unsafe-path = The zip has a file name we can't accept: { $name }
docs-import-refused-duplicate-entry = The zip holds { $name } more than once.
docs-import-refused-compression-ratio = { $name } unpacks to far more than its packed size, so the zip isn't read.
docs-import-refused-entry-too-large = { $name } is larger than { $max }.
docs-import-refused-unpacked-too-large = The zip unpacks to more than { $max }. Export one part at a time.
docs-import-refused-entry-damaged = { $name } is damaged in the zip. Export it again.
docs-import-refused-unreadable-upload = The upload couldn't be read. Try again.
docs-import-refused-no-file = Choose a file to import.
docs-import-refused-unreadable = This file couldn't be read as documentation.
docs-import-refused-timed-out = Reading the pages took too long. Import a smaller part at a time.
docs-import-refused-collection-missing = The collection to import into no longer exists. Choose another.
docs-import-refused-bookstack-unreadable = This BookStack export's data.json can't be read.
docs-import-refused-bookstack-too-large = This BookStack export is larger than we can read at once. Export one chapter at a time.
docs-import-refused-bookstack-unsupported = This BookStack export holds more than this version can read. Export one book at a time.
docs-import-refused-confluence-xml = This is a Confluence XML export. Export the space as HTML instead.
docs-import-refused-confluence-no-index = This looks like a Confluence export, but its index.html is missing. Export the space again with the HTML option.
docs-import-refused-busy = This import is being checked or committed. Try again in a moment.
docs-import-refused-check-running = This import is being checked.
docs-import-refused-commit-running = This import is being committed.
docs-import-refused-type-busy = Another documentation import is being committed. Try again when it finishes.
docs-import-refused-committed = This import has been committed; its options can't change.
docs-import-refused-not-checked = This import hasn't been checked yet. Check the pages first.
docs-import-refused-expired = This import can't be resumed. Start a new one.

# Pages: the source line
docs-import-source-looks-like = Looks like { $profile } · { $pages ->
    [one] 1 page
   *[other] { $pages } pages
}, { $images ->
    [one] 1 image
   *[other] { $images } images
}
docs-import-source-read-as = Read as { $profile } · { $pages ->
    [one] 1 page
   *[other] { $pages } pages
}, { $images ->
    [one] 1 image
   *[other] { $images } images
}
docs-import-source-rereading = Reading the pages again
docs-import-source-change = Change
docs-import-source-change-label = Read this archive as
docs-import-profile-detected = { $profile } (detected)
docs-import-profile-notion = a Notion export
docs-import-profile-nosdesk-v2 = a Nosdesk export
docs-import-profile-nosdesk-v1 = an older Nosdesk export
docs-import-profile-obsidian = an Obsidian vault
docs-import-profile-gitbook = a GitBook export
docs-import-profile-mkdocs = an MkDocs site
docs-import-profile-docusaurus = a Docusaurus site
docs-import-profile-outline = an Outline export
docs-import-profile-plain = a plain folder
docs-import-profile-bookstack = a BookStack export
docs-import-profile-confluence = a Confluence export
docs-import-profile-option-notion = Notion export
docs-import-profile-option-nosdesk-v2 = Nosdesk export
docs-import-profile-option-nosdesk-v1 = Older Nosdesk export
docs-import-profile-option-obsidian = Obsidian vault
docs-import-profile-option-gitbook = GitBook
docs-import-profile-option-mkdocs = MkDocs
docs-import-profile-option-docusaurus = Docusaurus
docs-import-profile-option-outline = Outline export
docs-import-profile-option-plain = Plain folder
docs-import-profile-option-bookstack = BookStack Portable ZIP
docs-import-profile-option-confluence = Confluence HTML export

# Pages: the tree
docs-import-tree-title = Pages as they'll appear in Nosdesk
docs-import-tree-expand-all = Expand all
docs-import-tree-collapse-all = Collapse all
docs-import-tree-expand = Expand { $title }
docs-import-tree-collapse = Collapse { $title }
docs-import-tree-tick = Import { $title }
docs-import-tree-tick-with-children = { $count ->
    [one] Import { $title } and its page
   *[other] Import { $title } and its { $count } pages
}
docs-import-tree-left-out = Left out
docs-import-tree-no-content = No content
docs-import-tree-database = Database
docs-import-tree-chapter = Chapter
docs-import-tree-image-count = { $count ->
    [one] 1 image
   *[other] { $count } images
}
docs-import-tree-page-count = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
docs-import-tree-note-count = { $count ->
    [one] 1 note
   *[other] { $count } notes
}
docs-import-tree-head-new = new collection
docs-import-tree-head-existing = existing collection
docs-import-tree-head-none = no collection
docs-import-tree-no-collection = Drafts
docs-import-tree-count = { $ticked } of { $total } pages will be imported
docs-import-tree-count-unticked = { $count } unticked
docs-import-tree-count-left-out = { $count } left out by a pattern
docs-import-tree-follow = Untick a section and its pages follow

# Pages: where it goes
docs-import-where-title = Where it goes
docs-import-where-collection = Collection
docs-import-where-suggested = { $name } already exists in Documentation with { $count ->
    [one] 1 page
   *[other] { $count } pages
}, so it's selected. Choose New collection to keep this import apart.
docs-import-where-existing = Existing collection
docs-import-where-existing-desc = New pages go after its existing pages.
docs-import-where-existing-none = There are no collections yet.
docs-import-where-collection-option = { $name } ({ $count ->
    [one] 1 page
   *[other] { $count } pages
})
docs-import-where-under = Under page
docs-import-where-top-level = Top level of the collection
docs-import-where-under-option = Under { $title }
docs-import-where-new = New collection
docs-import-where-name = Collection name
docs-import-where-new-clash = A collection called { $name } already exists. Both will show in Documentation.
docs-import-where-per-folder = One collection per top-level folder
docs-import-where-per-folder-desc = { $count ->
    [one] 1 collection: { $names }.
   *[other] { $count } collections: { $names }.
} A folder's own page becomes the first page of its collection.
docs-import-where-as-source = As the export says
docs-import-where-as-source-desc = { $count ->
    [one] 1 collection, as it was in Nosdesk.
   *[other] { $count } collections, as they were in Nosdesk.
}
docs-import-where-as-source-bookstack-desc = { $count ->
    [one] 1 collection, named after the book, chapter or page.
   *[other] { $count } collections, one for each export.
}
docs-import-where-as-source-confluence-desc = { $count ->
    [one] 1 collection, named after the space.
   *[other] { $count } collections, one for each space.
}
docs-import-status-label = Status
docs-import-status-drafts = Drafts
docs-import-status-published = Published
docs-import-status-as-files = As the files say
docs-import-status-drafts-help = Only staff can see them until you publish them.
docs-import-status-published-help = Everyone who can see the collection sees them at once, conversion notes and all.
docs-import-status-as-files-help = Pages the files mark as drafts stay drafts; the rest are published.
docs-import-status-as-files-notion = Notion exports carry no status, so every page would be a draft.
docs-import-web-label = Images linked from the web
docs-import-web-download = Download them
docs-import-web-links = Keep them as links
docs-import-web-download-help = { $count ->
    [0] No page links an image from the web.
    [one] 1 image links to the web. It's downloaded into Nosdesk at the check, so Review shows whether it came through.
   *[other] { $count } images link to the web. They're downloaded into Nosdesk at the check, so Review shows which ones came through.
}
docs-import-web-links-help = { $count ->
    [0] No page links an image from the web.
   *[other] Kept links won't show in Nosdesk: pages can only show images stored here. Linked images would appear as their alt text.
}
docs-import-leave-out-label = Leave out files matching
docs-import-leave-out-placeholder = e.g. **/archive/**
docs-import-leave-out-add = Add
docs-import-leave-out-remove = Remove { $pattern }
docs-import-leave-out-help = Archive paths, matched against the file names. Press Enter to add.
docs-import-leave-out-matches = { $count ->
    [one] 1 page matches.
   *[other] { $count } pages match.
}
docs-import-too-many-typed-patterns = Leave out takes at most 100 patterns. Remove some.
docs-import-pattern-too-long = A pattern is longer than 500 characters. Shorten it.
docs-import-choose-collection = Choose the collection to import into.

# Pages: the action bar
docs-import-change-file = Change file
docs-import-change-file-title = Discard this file?
docs-import-change-file-message = Nothing has been imported. Your choices under Where it goes are kept for the next file.
docs-import-change-file-confirm = Discard file
docs-import-tick-one = Tick at least one page
docs-import-check = { $count ->
    [one] Check 1 page
   *[other] Check { $count } pages
}
docs-import-checking = Checking pages
docs-import-checking-line = Checking { $count ->
    [one] 1 page
   *[other] { $count } pages
}: converting, reading { $images ->
    [one] 1 image
   *[other] { $images } images
}, looking for pages already in Nosdesk. Nothing is written.
docs-import-checking-line-web = Checking { $count ->
    [one] 1 page
   *[other] { $count } pages
}: converting, reading { $images ->
    [one] 1 image
   *[other] { $images } images
}, downloading { $web } from the web, looking for pages already in Nosdesk. Nothing is written.

# Review
docs-import-dest-new = into a new collection, { $name }
docs-import-dest-existing = into { $name }
docs-import-dest-existing-under = into { $name } under { $under }
docs-import-dest-many = { $count ->
    [one] into 1 new collection
   *[other] into { $count } new collections
}
docs-import-headline-checked = { $count ->
    [one] 1 page checked.
   *[other] { $count } pages checked.
}
docs-import-headline-imported = { $count ->
    [one] 1 will be imported
   *[other] { $count } will be imported
} { $dest }, { $status ->
    [published] published
    [as_files] as the files say
   *[drafts] as drafts
}{ $copies ->
    [0] {""}
   *[other] {" "}({ $copies } as copies)
}.
docs-import-headline-nothing = Nothing would be imported.
docs-import-headline-skipped = { $count } skipped: already in Nosdesk.
docs-import-headline-errors = { $count ->
    [one] 1 couldn't be converted and is imported empty.
   *[other] { $count } couldn't be converted and are imported empty.
}
docs-import-tile-new = New pages
docs-import-tile-new-copies = { $count } as copies
docs-import-tile-new-errors = { $count } imported empty
docs-import-tile-new-sections = { $count ->
    [one] 1 section page with no content
   *[other] { $count } section pages with no content
}
docs-import-tile-images = Images
docs-import-tile-images-problems = { $count } with problems
docs-import-tile-images-web = { $count } from the web
docs-import-tile-images-left-out = { $count } left out
docs-import-tile-links = Links rewritten
docs-import-tile-links-kept = { $count } kept as text
docs-import-tile-links-all = All links resolve
docs-import-tile-skipped = Skipped
docs-import-tile-skipped-already = { $count } already in Nosdesk
docs-import-already-title = { $count ->
    [one] 1 page was imported before
   *[other] { $count } pages were imported before
}
docs-import-already-names-more = { $names } and { $count } more
docs-import-already-by-source = matched by their path in an earlier import into the same collection.
docs-import-already-by-uuid = they come from this workspace's export.
docs-import-already-by-both = matched by an earlier import, or they come from this workspace's export.
docs-import-already-label = Pages already in Nosdesk
docs-import-already-skip = Skip them
docs-import-already-copy = Import as copies
docs-import-already-skip-help = The pages in Nosdesk keep their content. Nothing is updated in place.
docs-import-already-copy-help = A second page with the same title is created next to the existing one. Nothing is updated in place.
docs-import-conversion-title = What changes in conversion
docs-import-conversion-clean = Every page converts as it is.
docs-import-conversion-footer = Nothing changes silently. Every line here is in the conversion report, page by page.
docs-import-show-pages = Show pages
docs-import-line-pages = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
docs-import-line-errors = { $count ->
    [one] 1 page couldn't be converted. It's imported with an empty body.
   *[other] { $count } pages couldn't be converted. They're imported with an empty body.
}
docs-import-line-sections = { $count ->
    [one] 1 section page has no content: { $names }. It gets an empty body you can fill in.
   *[other] { $count } section pages have no content: { $names }. They get an empty body you can fill in.
}
docs-import-line-front-matter = Front matter fields that aren't imported: { $fields }.
docs-import-line-tags = { $count ->
    [one] 1 page has tags, which aren't imported.
   *[other] { $count } pages have tags, which aren't imported.
}

# Conversion notes, one per kind of change
docs-import-note-tables-hoisted = { $count ->
    [one] 1 table inside a list or quote moved after it
   *[other] { $count } tables inside a list or quote moved after it
}
docs-import-note-table-rows-padded = { $count ->
    [one] 1 table had its rows evened out
   *[other] { $count } tables had their rows evened out
}
docs-import-note-table-cells-flattened = { $count ->
    [one] 1 table cell held content a cell can't, now kept as text
   *[other] { $count } table cells held content a cell can't, now kept as text
}
docs-import-note-checklists-as-bullets = { $count ->
    [one] 1 checklist became a bullet list
   *[other] { $count } checklists became bullet lists
}
docs-import-note-strikethrough-removed = { $count ->
    [one] Strikethrough or highlight removed in 1 place; the text is kept
   *[other] Strikethrough or highlight removed in { $count } places; the text is kept
}
docs-import-note-callouts-as-quotes = { $count ->
    [one] 1 callout became a quote
   *[other] { $count } callouts became quotes
}
docs-import-note-formulas-as-code = { $count ->
    [one] 1 formula became code
   *[other] { $count } formulas became code
}
docs-import-note-links-dropped = { $count ->
    [one] 1 link goes somewhere a page can't link to. The text is kept.
   *[other] { $count } links go somewhere a page can't link to. The text is kept.
}
docs-import-note-images-dropped = { $count ->
    [one] 1 image has a source a page can't show. The alt text is kept.
   *[other] { $count } images have a source a page can't show. The alt text is kept.
}
docs-import-note-html-removed = { $count ->
    [one] Embedded HTML removed in 1 place (scripts, styles, frames)
   *[other] Embedded HTML removed in { $count } places (scripts, styles, frames)
}
docs-import-note-html-as-text = { $count ->
    [one] HTML kept as its text in 1 place
   *[other] HTML kept as its text in { $count } places
}
docs-import-note-nesting-flattened = { $count ->
    [one] Nesting deeper than the editor allows flattened in 1 place
   *[other] Nesting deeper than the editor allows flattened in { $count } places
}
docs-import-note-table-cells-dropped = { $count ->
    [one] 1 table row had more cells than its header; the extra cells were dropped
   *[other] { $count } table rows had more cells than their header; the extra cells were dropped
}
docs-import-note-mentions-as-text = { $count ->
    [one] 1 mention became text: the person isn't in this workspace
   *[other] { $count } mentions became text: the people aren't in this workspace
}
docs-import-note-ticket-links-as-text = { $count ->
    [one] 1 ticket link became text: the ticket isn't in this workspace
   *[other] { $count } ticket links became text: the tickets aren't in this workspace
}
docs-import-note-embeds-as-text = { $count ->
    [one] 1 embedded page became its title: the page isn't in the import
   *[other] { $count } embedded pages became their titles: the pages aren't in the import
}
docs-import-note-links-unresolved = { $count ->
    [one] 1 link points to a page that isn't in the import. The text is kept.
   *[other] { $count } links point to pages that aren't in the import. The text is kept.
}
docs-import-note-links-ambiguous = { $count ->
    [one] 1 link by name matched more than one page; it goes to the nearest
   *[other] { $count } links by name matched more than one page; each goes to the nearest
}
docs-import-note-attachments-left-out = { $count ->
    [one] 1 attachment left out: PDF and Office files aren't imported yet. The link keeps its text.
   *[other] { $count } attachments left out: PDF and Office files aren't imported yet. The links keep their text.
}
docs-import-note-front-matter-ignored = { $count ->
    [one] 1 front matter block couldn't be read and was left out
   *[other] { $count } front matter blocks couldn't be read and were left out
}
docs-import-note-title-shortened = { $count ->
    [one] 1 title was longer than 255 characters and was shortened
   *[other] { $count } titles were longer than 255 characters and were shortened
}
docs-import-note-not-utf8 = { $count ->
    [one] 1 file wasn't UTF-8; some characters may be wrong
   *[other] { $count } files weren't UTF-8; some characters may be wrong
}
docs-import-note-source-syntax-removed = { $count ->
    [one] Syntax only the source tool understands removed in 1 place
   *[other] Syntax only the source tool understands removed in { $count } places
}
docs-import-note-database-rows-cut = { $count ->
    [one] 1 Notion database had more rows than a page shows; the first 200 are kept
   *[other] { $count } Notion databases had more rows than a page shows; the first 200 are kept
}
docs-import-note-images-unreadable = { $count ->
    [one] 1 image couldn't be read. The alt text is kept.
   *[other] { $count } images couldn't be read. The alt text is kept.
}
docs-import-note-svg-images-refused = { $count ->
    [one] 1 SVG image left out: SVG can carry scripts. The alt text is kept.
   *[other] { $count } SVG images left out: SVG can carry scripts. The alt text is kept.
}
docs-import-note-web-images-not-fetched = { $count ->
    [one] 1 image from the web couldn't be downloaded. The alt text is kept.
   *[other] { $count } images from the web couldn't be downloaded. The alt text is kept.
}
docs-import-note-expands-shown-open = { $count ->
    [one] 1 collapsible section is shown open
   *[other] { $count } collapsible sections are shown open
}
docs-import-note-status-as-text = { $count ->
    [one] 1 status label became bold text
   *[other] { $count } status labels became bold text
}
docs-import-note-jira-as-links = { $count ->
    [one] 1 Jira issue became a link
   *[other] { $count } Jira issues became links
}
docs-import-note-macros-removed = { $count ->
    [one] 1 macro with no equivalent was removed
   *[other] { $count } macros with no equivalent were removed
}
docs-import-note-layout-flattened = { $count ->
    [one] 1 page layout became its content in reading order
   *[other] { $count } page layouts became their content in reading order
}
docs-import-note-includes-as-links = { $count ->
    [one] 1 included page became a link to that page
   *[other] { $count } included pages became links to those pages
}
docs-import-note-diagrams-as-images = { $count ->
    [one] 1 diagram became its preview image
   *[other] { $count } diagrams became their preview images
}
docs-import-note-diagrams-left-out = { $count ->
    [one] 1 diagram had no preview image and became its name
   *[other] { $count } diagrams had no preview image and became their names
}
docs-import-note-emoji-as-text = { $count ->
    [one] 1 emoticon became an emoji or its name
   *[other] { $count } emoticons became emoji or their names
}

# Why one image won't come across
docs-import-image-unreadable = couldn't be read
docs-import-image-too-large = is larger than 10 MB
docs-import-image-not-an-image = isn't an image
docs-import-image-svg = is an SVG, which can't be imported
docs-import-image-refused-address = has an address that can't be downloaded from
docs-import-image-timed-out = took too long to download
docs-import-image-fetch-failed = couldn't be downloaded
docs-import-image-over-limit = is past the 500 web images one import downloads

# Review: the page list
docs-import-list-title = Pages
docs-import-filter-label = Show
docs-import-filter-all = All { $count }
docs-import-filter-notes = With notes { $count }
docs-import-filter-skipped = Skipped { $count }
docs-import-filter-errors = Errors { $count }
docs-import-chip-sections = Section pages with no content
docs-import-chip-images = Image problems
docs-import-chip-links = Links kept as text
docs-import-chip-changed = Changed since check
docs-import-chip-errors = Pages that couldn't be converted
docs-import-chip-clear = Show every page
docs-import-list-keys = ↑ ↓ move · Enter previews
docs-import-list-loading = Reading the pages
docs-import-list-failed = The pages couldn't be loaded. Reload to try again.
docs-import-list-empty = No pages match.
docs-import-list-empty-notes = No notes. Every page converts cleanly.
docs-import-list-empty-skipped = Nothing skipped.
docs-import-list-empty-errors = No errors. Every page converts.
docs-import-col-page = Page
docs-import-col-outcome = Outcome
docs-import-col-notes = Notes
docs-import-top-level = Top level
docs-import-no-notes = No notes
docs-import-pager = { $from } to { $to } of { $total }
docs-import-pager-prev = Previous
docs-import-pager-next = Next
docs-import-outcome-new = New
docs-import-outcome-copy = Copy
docs-import-outcome-skipped = Skipped
docs-import-outcome-error = Error
docs-import-outcome-left = Not imported
docs-import-outcome-trash = In Trash
docs-import-outcome-kept = Kept
docs-import-row-already-skip = Already in Nosdesk, so it's skipped
docs-import-row-already-copy = Already in Nosdesk, so a copy is made
docs-import-row-changed = Changed since check: this page is in Nosdesk now
docs-import-row-image-problem = { $name } { $problem }
docs-import-row-attachment = Attachment left out: { $name }
docs-import-row-unresolved = Link kept as text: { $name } isn't in the import
docs-import-row-section = Section page with no content

# Review: the preview
docs-import-preview-title = Preview
docs-import-preview-select = Select a page to see how it will look
docs-import-preview-empty = The converted page, read only, in the editor's own view.
docs-import-preview-read-only = Read only · the page as it will be written · images show as their file
docs-import-preview-loading = Converting the page
docs-import-preview-failed = The preview couldn't be loaded. Select the page again.
docs-import-preview-schema-failed = The preview failed the editor's schema check. This is a bug in the converter, not in your page: { $reason }
docs-import-preview-error-line = { $count ->
    [one] This page is imported with an empty body. The other page imports as planned.
   *[other] This page is imported with an empty body. The other { $count } pages import as planned.
}
docs-import-preview-aria = Preview of { $title }
docs-import-preview-prev = Previous
docs-import-preview-next = Next
docs-import-preview-was-callout = Was a callout
docs-import-preview-was-checklist = Was a checklist
docs-import-preview-table-moved = Moved out of the list
docs-import-preview-image-web = from the web
docs-import-preview-image-problem = { $problem } · alt text kept: { $alt }
docs-import-preview-image-aria = Image: { $name }
docs-import-preview-image-aria-problem = Image not imported: { $name }

# Review: the action bar and confirmation
docs-import-review-back = Back to Pages
docs-import-report = Download conversion report (.csv)
docs-import-review-skip-reason = { $count ->
    [one] 1 page won't be imported
   *[other] { $count } pages won't be imported
}
docs-import-review-import = { $count ->
    [one] Import 1 page
   *[other] Import { $count } pages
}
docs-import-review-importing = Importing
docs-import-review-nothing = Nothing to import
docs-import-confirm-title = { $count ->
    [one] Import 1 page?
   *[other] Import { $count } pages?
}
docs-import-confirm-message = { $count ->
    [one] 1 page
   *[other] { $count } pages
} and { $images ->
    [one] 1 image
   *[other] { $images } images
} will be added { $dest }, { $status ->
    [published] published
    [as_files] as the files say
   *[drafts] as drafts
}.
docs-import-confirm-skipped = { $count ->
    [one] 1 page already in Nosdesk will be skipped.
   *[other] { $count } pages already in Nosdesk will be skipped.
}
docs-import-confirm-copies = { $count ->
    [one] 1 page already in Nosdesk will be imported as a copy.
   *[other] { $count } pages already in Nosdesk will be imported as copies.
}
docs-import-confirm-errors = { $count ->
    [one] 1 page that couldn't be converted will be imported empty.
   *[other] { $count } pages that couldn't be converted will be imported empty.
}
docs-import-confirm-published = Everyone who can see the collection will see them at once.
docs-import-plan-changed = Something changed since you checked. Review the new plan below; the numbers and the Import button are updated.
docs-import-plan-changed-more = { $count ->
    [one] Something changed since you checked: 1 more page is already in Nosdesk. Review the new plan below; the numbers and the Import button are updated.
   *[other] Something changed since you checked: { $count } more pages are already in Nosdesk. Review the new plan below; the numbers and the Import button are updated.
}

# Done
docs-import-importing-title = { $count ->
    [one] Importing 1 page
   *[other] Importing { $count } pages
}
docs-import-importing-progress = { $written } of { $total } pages written
docs-import-importing-finishing = Finishing: links, embeds and the search index
docs-import-importing-leave = You can leave this page. The import keeps running and shows here, and in Recent imports, when it's done.
docs-import-done-heading = Import complete
docs-import-done-summary = { $count ->
    [one] 1 page imported into { $where }
   *[other] { $count } pages imported into { $where }
}, { $status ->
    [published] published
    [as_files] as the files say
   *[drafts] as drafts
}.
docs-import-done-many = { $count ->
    [one] 1 new collection
   *[other] { $count } new collections
}
docs-import-done-images = { $count ->
    [one] 1 image stored.
   *[other] { $count } images stored.
}
docs-import-done-skipped = { $count ->
    [one] 1 page already in Nosdesk was skipped.
   *[other] { $count } pages already in Nosdesk were skipped.
}
docs-import-done-errors = { $count ->
    [one] 1 page couldn't be converted and was imported empty.
   *[other] { $count } pages couldn't be converted and were imported empty.
}
docs-import-done-drafts = The pages are drafts: only staff can see them. Read a few, then publish them all here or one at a time.
docs-import-done-revision = Each page's first revision says "Imported from { $file }".
docs-import-done-open = Open { $name }
docs-import-done-open-docs = Open Documentation
docs-import-done-another = Import another file
docs-import-conversion-done-title = What changed in conversion
docs-import-conversion-done-footer = The conversion report lists every page with its notes.

# Import detail
docs-import-detail-state = { $count ->
    [one] Imported: 1 page
   *[other] Imported: { $count } pages
} { $status ->
    [published] published
    [as_files] as the files say
   *[drafts] as drafts
}
docs-import-detail-source = Source
docs-import-detail-files = { $count ->
    [one] 1 file
   *[other] { $count } files
}
docs-import-detail-into-existing = Into { $name } (existing)
docs-import-detail-into-new = Into { $name } (new)
docs-import-detail-into-many = { $count ->
    [one] Into 1 new collection
   *[other] Into { $count } new collections
}
docs-import-detail-web-download = Web images downloaded
docs-import-detail-web-links = Web images kept as links
docs-import-detail-dup-skip = Pages already in Nosdesk skipped
docs-import-detail-dup-copy = Pages already in Nosdesk imported as copies
docs-import-detail-left-out = Left out: { $patterns }
docs-import-detail-tree-title = Pages this import wrote
docs-import-detail-tree-footer = Titles open the page. Skipped and not imported rows are what the check found; they wrote nothing.
docs-import-detail-kept = Details are kept for 30 days. The counts and options stay after that.
docs-import-detail-state-removed = { $count ->
    [one] Removed: 1 page moved to Trash on { $date }
   *[other] Removed: { $count } pages moved to Trash on { $date }
}, { $kept } kept

# Publish all
docs-import-publish-button = { $count ->
    [one] Publish 1 page
   *[other] Publish all { $count } pages
}
docs-import-publish-title = { $count ->
    [one] Publish 1 page?
   *[other] Publish { $count } pages?
}
docs-import-publish-message = Everyone in the workspace who can see { $collection } will see them. Pages someone has already changed or published since the import are left as they are.
docs-import-publish-these-collections = these collections
docs-import-publish-confirm = { $count ->
    [one] Publish 1 page
   *[other] Publish { $count } pages
}
docs-import-published = { $count ->
    [one] 1 page published
   *[other] { $count } pages published
}
docs-import-published-left = { $count ->
    [one] 1 left as it was (changed since the import)
   *[other] { $count } left as they were (changed since the import)
}
docs-import-publish-failed = Publishing the pages failed and nothing was published.

# Remove imported pages
docs-import-remove-button = Remove imported pages
docs-import-remove-window = Moves them to Trash. Only pages nobody has changed since. Until { $date }.
docs-import-remove-running = Still removing. This page updates when it finishes.
docs-import-remove-still-running-later = Removing is taking longer than usual. Come back to this page later to see what it did.
docs-import-remove-load-failed = Couldn't check the imported pages. Try again.
docs-import-remove-failed = Removing the imported pages failed and nothing was moved to Trash.
docs-import-remove-not-committed = This import wasn't committed, so it created no pages.
docs-import-remove-already-removed = The pages this import created were already moved to Trash.
docs-import-action-busy = This import is being changed. Try again in a moment.
docs-import-remove-nothing-none-created = This import created no pages, so there is nothing to remove.
docs-import-remove-nothing-all-gone = The pages this import created were already deleted or moved to Trash.
docs-import-remove-nothing-all-changed = Every page this import created has been changed since, so none can be moved to Trash.
docs-import-remove-title = { $count ->
    [one] Move 1 page to Trash?
   *[other] Move { $count } pages to Trash?
}
docs-import-remove-title-none = Nothing to move to Trash
docs-import-remove-confirm = { $count ->
    [one] Move 1 page to Trash
   *[other] Move { $count } pages to Trash
}
docs-import-remove-untouched = { $created ->
    [one] Of the 1 page this import created,
   *[other] Of the { $created } pages this import created,
} { $count ->
    [one] 1 is untouched and goes to Trash, where it can be restored.
   *[other] { $count } are untouched and go to Trash, where they can be restored.
}
docs-import-remove-changed = { $count ->
    [one] 1 has changed since and is kept.
   *[other] { $count } have changed since and are kept.
}
docs-import-remove-gone = { $count ->
    [one] 1 was already deleted or moved to Trash.
   *[other] { $count } were already deleted or moved to Trash.
}
docs-import-remove-existing-keeps = { $name } keeps its other pages.
docs-import-remove-collection-if-empty = The collection is deleted if it ends up empty.
docs-import-remove-collections-if-empty = Collections that end up empty are deleted.
docs-import-remove-once = This can be done once, until { $date }.
docs-import-remove-which-kept = { $count ->
    [one] Which page is kept?
   *[other] Which { $count } are kept?
}
docs-import-remove-reason-edited = Edited on { $date }
docs-import-remove-reason-edited-by = Edited on { $date } by { $name }
docs-import-remove-reason-pages-added = { $count ->
    [one] Has 1 page added since
   *[other] Has { $count } pages added since
}
docs-import-remove-reason-moved = Moved to another collection
docs-import-remove-reason-kept-under = { $count ->
    [one] Kept because 1 page under it changed
   *[other] Kept because { $count } pages under it changed
}
docs-import-remove-result = { $count ->
    [one] 1 page moved to Trash.
   *[other] { $count } pages moved to Trash.
} { $kept } kept.
docs-import-remove-result-restore = Restore any of them from Trash as usual.
docs-import-remove-result-existing = { $name } was kept: it still has its other pages.
docs-import-remove-result-collection-deleted = { $name } was deleted because it ended up empty.
docs-import-remove-result-collection-kept = { $count ->
    [one] { $name } was kept: 1 page remains in it.
   *[other] { $name } was kept: { $count } pages remain in it.
}
docs-import-remove-result-collections-deleted = { $count ->
    [one] 1 collection that ended up empty was deleted.
   *[other] { $count } collections that ended up empty were deleted.
}
docs-import-remove-result-collections-kept = The collections were kept: they still have pages.

## Workspace import: a Nosdesk export moved into this workspace

route-title-admin-workspace-import = Import a Nosdesk export
route-title-admin-workspace-import-detail = Workspace import
admin-data-import-nosdesk-title = Nosdesk export
admin-data-import-nosdesk-description = Move a whole workspace from Nosdesk Cloud or another self-hosted Nosdesk. Fills this workspace while it has nothing in it.
admin-data-import-nosdesk-description-cloud = Move a whole workspace from a self-hosted Nosdesk. Nosdesk support runs moves into Cloud; contact them to arrange one.
admin-data-import-status-support = Nosdesk support
admin-data-import-nosdesk-owner-only = Move a whole workspace from another Nosdesk. The workspace owner runs it.
admin-data-import-status-owner-only = Owner only
workspace-import-title = Import a Nosdesk export
workspace-import-subtitle = Fill { $workspace } with a workspace exported from Nosdesk Cloud or another Nosdesk.
workspace-import-cloud-elsewhere = Moving a workspace into Nosdesk Cloud is done by Nosdesk support. Contact them to arrange it, and keep your export file.
workspace-import-owner-only = Only the workspace owner can import a Nosdesk export.
workspace-import-step-archive = Archive
workspace-import-step-preview = Preview
workspace-import-step-import = Import
workspace-import-nothing-changes = Nothing in this workspace changes until you press Import on the Preview step.
workspace-import-resume-failed = This import couldn't be opened. Start again from the export file.
workspace-import-upload-failed = The upload didn't finish. Check the connection and choose the file again.
workspace-import-check-request-failed = The check couldn't start. Try again.
workspace-import-confirm-failed = The import couldn't start. Try again.
workspace-import-retry-failed = The files couldn't be retried. Try again.

workspace-import-archive-heading = Archive
workspace-import-archive-unnamed = Unnamed export
workspace-import-archive-sealed = password
workspace-import-uploading = { $size } · uploading, { $pct }%
workspace-import-choose-another = Choose another
workspace-import-drop-idle = Choose the export file
workspace-import-drop-hint = A .nosdesk archive from Export workspace data. Up to { $max }.
workspace-import-password-label = Archive password
workspace-import-password-placeholder = Only if one was set at export
workspace-import-password-hint = Leave it empty for an archive exported without one.
workspace-import-checks-heading = Checks
workspace-import-checks-before = before anything is written
workspace-import-checks-again = The same checks run again inside the import, so a change in between is caught.
workspace-import-found-files =
    { $count ->
        [one] 1 file
       *[other] { $count } files
    }
workspace-import-found-rows = { $what }: { $count }
workspace-import-check-not-empty-settings = Settings you have changed, like workflow states, don't count; the import replaces them.
workspace-import-fix-check = Check
workspace-import-fix-check-again = Check again
workspace-import-fix-new-ids = Check again with new ids
workspace-import-fix-follow = Follow it
workspace-import-fix-not-empty = Remove these items and come back, or run the import on a fresh install.
workspace-import-archive-next-note = Preview shows everything the archive would add before anything is written.
workspace-import-archive-wait-note = The preview is ready once the archive is checked.
workspace-import-continue-to-preview = Continue to preview

workspace-import-check-untouched = { $workspace } has nothing in it yet
workspace-import-check-untouched-detail = Only its starting configuration, which the import replaces.
workspace-import-check-untouched-pending = { $workspace } has nothing in it yet
workspace-import-check-untouched-pending-detail = Checked once the file is here.
workspace-import-check-size-ok = { $size }, under the { $max } limit
workspace-import-check-size-pending = Under { $max }
workspace-import-check-version-ok = Made by Nosdesk { $export }; this server runs { $server }
workspace-import-check-version-ok-detail = { $slug }, exported { $date } from { $origin }.
workspace-import-check-reading = Reading the archive
workspace-import-check-reading-detail = Checking its version and contents.
workspace-import-check-version-pending = Same release as this server ({ $server })
workspace-import-check-version-pending-detail = Checked once the file is here.
workspace-import-check-not-empty = { $workspace } already has content
workspace-import-check-not-empty-detail = An import fills a workspace that has nothing in it yet. This one has:
workspace-import-check-in-progress = An import is already under way
workspace-import-check-in-progress-detail = One import runs at a time. Follow it to finish or reset it.
workspace-import-check-no-workspace = This workspace isn't available
workspace-import-check-no-workspace-detail = It may have been archived. Reload the page.
workspace-import-check-too-large = This file is { $size }; this server accepts up to { $max }
workspace-import-check-too-large-detail = Export again with fewer attachments, or ask whoever runs this server to raise NOSDESK_MAX_IMPORT_BYTES or to import the file on the server with nosdesk-cli workspace import FILE --into WORKSPACE, which has no size limit.
workspace-import-check-format-too-old = Made by Nosdesk { $export } in an older format
workspace-import-check-format-too-old-detail = This archive carries no email addresses, so nobody could sign in. Update that Nosdesk to { $server } and export again.
workspace-import-check-version = Made by Nosdesk { $export }; this server runs { $server }
workspace-import-check-earlier-detail = An archive imports only into the same release. Update the Nosdesk it came from to { $server } and export again, or import it on a server running { $export }.
workspace-import-check-newer-detail = Update this server to Nosdesk { $export }, then import. The archive stays valid.
workspace-import-check-unknown-version = Made by a Nosdesk this server doesn't recognise
workspace-import-check-unknown-version-detail = The archive (Nosdesk { $export }) has a database layout this server doesn't know, as a development build's does. Export again from a server running Nosdesk { $server }.
workspace-import-check-sealed = This archive has a password
workspace-import-check-sealed-detail = Enter the password it was exported with to check it.
workspace-import-check-password-wrong = The password doesn't open this archive
workspace-import-check-password-wrong-detail = It is the password entered when the export was made. Try again.
workspace-import-check-unreadable = This file isn't a Nosdesk workspace export
workspace-import-check-unreadable-detail = Or it is damaged. Choose the .nosdesk file from Export workspace data.
workspace-import-check-archive-missing = The uploaded archive is no longer here
workspace-import-check-archive-missing-detail = Choose the export file again.
workspace-import-check-stopped = The check stopped before it finished
workspace-import-check-stopped-detail = Nothing was written. Check the archive again.
workspace-import-check-import-stopped = The import stopped before it finished
workspace-import-check-import-stopped-detail = Nothing was imported.
workspace-import-check-failed = The archive couldn't be checked against this workspace
workspace-import-check-failed-detail = Nothing was written. Check again; if it fails again, the server log says why.
workspace-import-check-collision = This archive overlaps with data already on this server
workspace-import-check-collision-ids-detail = { $rows } { $table } rows have ids this server already holds, as a copy of a workspace still on this server does. Check again with new ids to import it as a copy.
workspace-import-check-collision-detail = { $rows } { $table } rows have values this server already holds. Import it into a fresh install.
workspace-import-check-plan = This archive can't be imported as it is
workspace-import-check-plan-detail = The export doesn't hold together. Export the workspace again; if this comes back, send the message below to support.
workspace-import-check-refused = This archive can't be imported
workspace-import-check-refused-detail = The server gave this reason:

workspace-import-preview-source = { $name }, exported { $date } from { $origin }
workspace-import-preview-source-no-origin = { $name }, exported { $date }
workspace-import-preview-lead =
    Importing it fills { $workspace } with everything below, replaces this workspace's starting configuration, and brings { $people ->
        [one] 1 person
       *[other] { $people } people
    } across by email. Credentials never move; you re-enter them from a checklist afterwards.
workspace-import-preview-made-by = Made by Nosdesk { $version } · { $size }
workspace-import-tile-tickets = Tickets
workspace-import-tile-pages = Pages
workspace-import-tile-assets = Assets
workspace-import-tile-people = People
workspace-import-tile-files = Files
workspace-import-tile-people-sub = { $staff } staff · { $requesters } requesters
workspace-import-tile-files-all = all restored
workspace-import-tile-files-missing = { $count } to retry
workspace-import-tile-people-merged = includes you
workspace-import-tile-files-skipped = { $count } left out
workspace-import-files-skipped =
    { $count ->
        [one] 1 file was left out: the archive didn't carry it, or this server doesn't accept its type. The report lists it.
       *[other] { $count } files were left out: the archive didn't carry them, or this server doesn't accept their type. The report lists them.
    }
workspace-import-done-unsent-mail =
    { $count ->
        [one] 1 email that hadn't been sent yet stayed behind, so nothing goes out twice.
       *[other] { $count } emails that hadn't been sent yet stayed behind, so nothing goes out twice.
    }
workspace-import-jump-label = Sections
workspace-import-jump-across = What comes across
workspace-import-jump-people = People
workspace-import-jump-signin = Sign-in
workspace-import-jump-replaces = Replaced here
workspace-import-jump-off = Arrives off
workspace-import-jump-not = Doesn't move
workspace-import-jump-attention = Needs attention

workspace-import-across-heading = What comes across
workspace-import-area-tickets = Tickets
workspace-import-area-tickets-note = Ticket numbers stay the same, so #1042 is still #1042.
workspace-import-area-docs = Documentation
workspace-import-area-docs-note = Links and mentions inside pages point at the imported pages. The welcome collection here is replaced.
workspace-import-area-assets = Assets
workspace-import-area-projects = Projects
workspace-import-area-people = People
workspace-import-area-people-note = How each person comes across is under People, below.
workspace-import-area-config = Configuration
workspace-import-area-integrations = Integrations
workspace-import-area-integrations-note = Their settings come across; credentials don't. See Arrives switched off.
workspace-import-integration-smtp = outgoing mail settings
workspace-import-integration-sso = a sign-in provider
workspace-import-integration-ldap = directory sync settings
workspace-import-integration-widget = the help widget
workspace-import-n-areas =
    { $count ->
        [one] 1 area
       *[other] { $count } areas
    }
workspace-import-n-items =
    { $count ->
        [one] 1 item
       *[other] { $count } items
    }
workspace-import-n-integrations =
    { $count ->
        [one] 1 integration
       *[other] { $count } integrations
    }
workspace-import-n-tickets =
    { $count ->
        [one] 1 ticket
       *[other] { $count } tickets
    }
workspace-import-n-comments =
    { $count ->
        [one] 1 comment
       *[other] { $count } comments
    }
workspace-import-n-attachments =
    { $count ->
        [one] 1 attachment
       *[other] { $count } attachments
    }
workspace-import-n-merges =
    { $count ->
        [one] 1 merge
       *[other] { $count } merges
    }
workspace-import-n-pages =
    { $count ->
        [one] 1 page
       *[other] { $count } pages
    }
workspace-import-n-collections =
    { $count ->
        [one] 1 collection
       *[other] { $count } collections
    }
workspace-import-n-revisions =
    { $count ->
        [one] 1 revision
       *[other] { $count } revisions
    }
workspace-import-n-assets =
    { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
workspace-import-n-loans =
    { $count ->
        [one] 1 loan
       *[other] { $count } loans
    }
workspace-import-n-disposals =
    { $count ->
        [one] 1 disposal
       *[other] { $count } disposals
    }
workspace-import-n-asset-kinds =
    { $count ->
        [one] 1 asset kind
       *[other] { $count } asset kinds
    }
workspace-import-n-asset-photos =
    { $count ->
        [one] 1 asset photo or file
       *[other] { $count } asset photos and files
    }
workspace-import-n-projects =
    { $count ->
        [one] 1 project
       *[other] { $count } projects
    }
workspace-import-n-cycles =
    { $count ->
        [one] 1 cycle
       *[other] { $count } cycles
    }
workspace-import-n-groups =
    { $count ->
        [one] 1 group
       *[other] { $count } groups
    }
workspace-import-n-staff = { $count } staff
workspace-import-n-requesters =
    { $count ->
        [one] 1 requester
       *[other] { $count } requesters
    }
workspace-import-n-workflow-states =
    { $count ->
        [one] 1 workflow state
       *[other] { $count } workflow states
    }
workspace-import-n-categories =
    { $count ->
        [one] 1 category
       *[other] { $count } categories
    }
workspace-import-n-sla =
    { $count ->
        [one] 1 SLA policy
       *[other] { $count } SLA policies
    }
workspace-import-n-calendars =
    { $count ->
        [one] 1 working calendar
       *[other] { $count } working calendars
    }
workspace-import-n-views =
    { $count ->
        [one] 1 saved view
       *[other] { $count } saved views
    }
workspace-import-n-rules =
    { $count ->
        [one] 1 rule
       *[other] { $count } rules
    }
workspace-import-n-replies =
    { $count ->
        [one] 1 saved reply
       *[other] { $count } saved replies
    }
workspace-import-n-webhooks =
    { $count ->
        [one] 1 webhook
       *[other] { $count } webhooks
    }
workspace-import-n-channels =
    { $count ->
        [one] 1 email channel
       *[other] { $count } email channels
    }
workspace-import-n-plugins =
    { $count ->
        [one] 1 plugin
       *[other] { $count } plugins
    }

workspace-import-people-heading = People
workspace-import-people-by-email = { $count } by email
workspace-import-group-merged =
    { $count ->
        [one] merges into you
       *[other] merge into you
    }
workspace-import-group-staff-created =
    { $count ->
        [one] staff member gets a new account
       *[other] staff get new accounts
    }
workspace-import-group-staff-mapped =
    { $count ->
        [one] staff member maps to an existing account
       *[other] staff map to existing accounts
    }
workspace-import-group-staff-no-email =
    { $count ->
        [one] staff member without an email
       *[other] staff without an email
    }
workspace-import-group-requesters-created =
    { $count ->
        [one] requester gets a new account
       *[other] requesters get new accounts
    }
workspace-import-group-requesters-mapped =
    { $count ->
        [one] requester maps to an existing account
       *[other] requesters map to existing accounts
    }
workspace-import-group-placeholders = by name only
workspace-import-people-note = Everyone is matched by email. No account that already exists here is changed; archive history simply points at it. Archive owners other than you come in as admins; make someone an owner afterwards if you want to.
workspace-import-filter-staff = Staff { $count }
workspace-import-filter-attention = Worth a look { $count }
workspace-import-filter-requesters = Requesters { $count }
workspace-import-person-you = you
workspace-import-person-no-email = no email
workspace-import-person-removed = removed
workspace-import-person-unnamed = No name
workspace-import-people-none = Nobody here.
workspace-import-outcome-merged = Merges into your account
workspace-import-outcome-mapped = Maps to the account that holds this email
workspace-import-outcome-created = New account as { $role }
workspace-import-outcome-created-was-owner = New account as { $role } (was owner)
workspace-import-outcome-created-no-email = New account as { $role }, no email
workspace-import-outcome-created-removed = New account, not a member (was removed)
workspace-import-outcome-created-no-member = New account, not a member
workspace-import-outcome-placeholder = By name only
workspace-import-requesters-line = Requesters: { $created } new accounts, { $mapped } map to accounts already here.

workspace-import-signin-heading = How people sign in afterwards
workspace-import-signin-you = You
workspace-import-signin-you-detail = Keep signing in as you do now. If the archive holds your email, its history under that email becomes yours straight away.
workspace-import-signin-staff = Staff
workspace-import-signin-staff-detail = Get accounts here with no password. Send them invitations from the last step; each sets a password from the invitation. Invitations go through this server's outgoing mail, not the archive's mail settings, which arrive switched off. "Forgot password" works too, and nosdesk-cli admin reset-password is the fallback when mail isn't set up.
workspace-import-signin-requesters = Requesters
workspace-import-signin-requesters-detail = Sign in to the portal with an email link or a password reset, as this server allows. Their email addresses arrive unverified.
workspace-import-signin-secrets = Passwords, passkeys and two-step
workspace-import-signin-secrets-detail = Don't move. Everyone sets up two-step again.
workspace-import-signin-sso-off = The sign-in provider arrives switched off until you re-enter its secret and point it at this server.

workspace-import-replaces-heading = What this workspace gives up
workspace-import-replaces-config = Configuration
workspace-import-replaces-config-detail = The archive's workflow states, categories, SLA policies, working calendar, branding, notification defaults, people fields and documentation replace this workspace's starting ones.
workspace-import-replaces-config-note = Anything you changed during setup is replaced too.
workspace-import-replaces-name = Name
workspace-import-replaces-name-detail = This workspace stays { $workspace }. The archive came from { $archive }; you can rename afterwards.
workspace-import-replaces-members = Members
workspace-import-replaces-members-detail = Your membership and role stay as they are.

workspace-import-off-heading = Arrives switched off
workspace-import-off-smtp = Outgoing mail
workspace-import-off-smtp-detail = Mail settings arrive without their credentials.
workspace-import-off-smtp-hint = Re-enter them, then turn mail on.
workspace-import-off-sso = Sign-in provider
workspace-import-off-sso-detail = Arrives without its client secret.
workspace-import-off-sso-hint = Re-enter it, point the provider's redirect address at this server, then turn it on.
workspace-import-off-ldap = Directory sync
workspace-import-off-ldap-detail = Arrives without its bind password.
workspace-import-off-ldap-hint = Re-enter it, then turn sync on.
workspace-import-off-webhooks =
    { $count ->
        [one] 1 webhook
       *[other] { $count } webhooks
    }
workspace-import-off-webhooks-detail = Each gets a new signing secret.
workspace-import-off-webhooks-hint = Give the receivers the new secret, then turn them on.
workspace-import-off-channels =
    { $count ->
        [one] 1 email channel
       *[other] { $count } email channels
    }
workspace-import-off-channels-detail = Arrive without their passwords.
workspace-import-off-channels-hint = Re-enter them, then turn the channels on.
workspace-import-off-plugins =
    { $count ->
        [one] 1 plugin
       *[other] { $count } plugins
    }
workspace-import-off-plugins-detail = Their settings come across; their secret values don't.
workspace-import-off-plugins-hint = Re-enter the secrets, then turn each plugin on.
workspace-import-off-widget = Help widget
workspace-import-off-widget-detail = Arrives switched off.
workspace-import-off-widget-hint = Turn it on again from its settings.
workspace-import-off-none = Nothing arrives switched off.
workspace-import-off-rule = The rule: anything that talks to the outside world arrives switched off, so an import never sends mail, fires a webhook or accepts a request before you have looked at it.

workspace-import-not-heading = Doesn't move
workspace-import-not-tokens = API tokens
workspace-import-not-tokens-detail = Create new ones here. Anything that called the API with the old ones needs a new one.
workspace-import-not-devices = Mobile apps
workspace-import-not-devices-detail = Phones registered for notifications sign in again at this server's address.
workspace-import-not-activity = Activity feeds
workspace-import-not-activity-detail = The activity feed stays behind. Comments, assignments and status are in each ticket.
workspace-import-not-passwords = Passwords and two-step
workspace-import-not-passwords-detail = Never exported. See How people sign in.
workspace-import-not-history = Import history
workspace-import-not-history-detail = Earlier spreadsheet and documentation imports stay with the other Nosdesk.
workspace-import-not-mail = Unsent email
workspace-import-not-mail-detail =
    { $count ->
        [one] 1 email that hadn't been sent yet stays behind, so nothing goes out twice.
       *[other] { $count } emails that hadn't been sent yet stay behind, so nothing goes out twice.
    }

workspace-import-attention-heading = Needs attention
workspace-import-attention-none = Nothing needs attention.
workspace-import-attention-rules =
    { $count ->
        [one] 1 rule names something the archive doesn't carry. It arrives as a draft and doesn't run until you fix it.
       *[other] { $count } rules name something the archive doesn't carry. They arrive as drafts and don't run until you fix them.
    }
workspace-import-attention-views =
    { $count ->
        [one] 1 saved view filters on something the archive doesn't carry. That filter is dropped; the rest of the view stays.
       *[other] { $count } saved views filter on something the archive doesn't carry. Those filters are dropped; the rest of each view stays.
    }
workspace-import-attention-cleared =
    { $count ->
        [one] 1 value in { $table } named something the archive doesn't carry and is cleared.
       *[other] { $count } values in { $table } named something the archive doesn't carry and are cleared.
    }
workspace-import-attention-rows =
    { $count ->
        [one] 1 { $table } row depends on something the archive doesn't carry and is left out.
       *[other] { $count } { $table } rows depend on something the archive doesn't carry and are left out.
    }
workspace-import-attention-mentions =
    { $count ->
        [one] 1 mention of someone the archive doesn't carry becomes plain text.
       *[other] { $count } mentions of people the archive doesn't carry become plain text.
    }
workspace-import-attention-ticket-links =
    { $count ->
        [one] 1 link to a ticket the archive doesn't carry becomes plain text.
       *[other] { $count } links to tickets the archive doesn't carry become plain text.
    }
workspace-import-attention-images =
    { $count ->
        [one] 1 image the archive doesn't carry becomes its description.
       *[other] { $count } images the archive doesn't carry become their descriptions.
    }
workspace-import-attention-embeds =
    { $count ->
        [one] 1 embedded page the archive doesn't carry becomes its title.
       *[other] { $count } embedded pages the archive doesn't carry become their titles.
    }
workspace-import-attention-documents =
    { $count ->
        [one] 1 document couldn't be read and loads as it is.
       *[other] { $count } documents couldn't be read and load as they are.
    }
workspace-import-attention-usernames =
    { $count ->
        [one] 1 person's username is already taken here. They arrive without one.
       *[other] { $count } people's usernames are already taken here. They arrive without one.
    }

workspace-import-back-to-archive = Back to Archive
workspace-import-preview-reload-note = Everyone's open window and app reloads its data when the import finishes.
workspace-import-import-button = Import { $name }
workspace-import-confirm-title = Import { $name } into { $workspace }?
workspace-import-confirm-subtitle = The import runs in the background; you can leave the page while it does.
workspace-import-confirm-fills = Fills this workspace with { $tickets } tickets, { $pages } pages, { $assets } assets and { $people } people, matched by email.
workspace-import-confirm-replaces = Replaces its workflow, categories, SLA, calendar and branding with the archive's.
workspace-import-confirm-off = Integrations arrive switched off. You re-enter their credentials from a checklist afterwards.
workspace-import-confirm-reload = Every open window and app reloads its data when it finishes.
workspace-import-confirm-reset = Reset returns the workspace to untouched afterwards, but removes everything, including anything added later. There is no partial undo.
workspace-import-confirm-password-hint = The import reads the archive again, so it needs the password once more.
workspace-import-type-to-confirm = Type { $workspace } to confirm

workspace-import-progress-heading = Importing { $name }
workspace-import-progress-started = started { $time }
workspace-import-stage-check = Checking the archive and this workspace
workspace-import-stage-check-detail = The same checks as before, under a lock.
workspace-import-stage-rows = Loading the archive into the database
workspace-import-stage-rows-detail = Tickets, pages, assets, people and settings go in as one transaction, so a failure here leaves the workspace as it was.
workspace-import-stage-files = Restoring files
workspace-import-stage-files-detail =
    { $count ->
        [one] 1 file, after the database. If it doesn't restore, Retry files picks up from there.
       *[other] { $count } files, after the database. If some don't restore, Retry files picks up where it stopped.
    }
workspace-import-stage-finish = Finishing
workspace-import-stage-finish-detail = Search rebuilds in the background, and every open window and app reloads its data.
workspace-import-progress-leave = You can leave this page; the import carries on and Recent imports shows it.
workspace-import-importing = Importing

workspace-import-seconds = { $s } s
workspace-import-minutes = { $m } min { $s } s
workspace-import-done-title = Import complete
workspace-import-done-detail = { $name } is in { $workspace }: { $tickets } tickets, { $pages } pages, { $assets } assets and { $people } people.
workspace-import-done-took = Finished { $time }, in { $duration }.
workspace-import-done-reloaded = Every open window and app has reloaded its data. Search rebuilds in the background.
workspace-import-partial-title =
    { $count ->
        [one] Imported, with 1 file still to restore
       *[other] Imported, with { $count } files still to restore
    }
workspace-import-partial-detail = { $name } is in { $workspace }. { $restored } of { $total } files were restored. Until a retry restores the rest, their tickets and pages show them as missing.
workspace-import-retry-files = Retry files
workspace-import-retry-unavailable = The archive is no longer stored, so the files can't be retried.
workspace-import-failed-title = The import failed
workspace-import-failed-detail = Nothing was imported; the workspace is as it was. Discard this import and start again from the export file.
workspace-import-open-workspace = Open { $workspace }
workspace-import-report = Report
workspace-import-report-title = Import report
workspace-import-report-subtitle = Everything the import did and couldn't do, as JSON.
workspace-import-report-download = Download JSON
workspace-import-report-close = Close
workspace-import-invites-cli = Without mail, nosdesk-cli admin reset-password sets a password for each person.
workspace-import-todo-heading = Next steps
workspace-import-todo-count = { $done } of { $total } done
workspace-import-todo-foot = Credentials never travel in an archive. Each step is a setting that came across without its secret, or something that only exists on the old side. Ticks are kept in this browser.
workspace-import-todo-smtp = Re-enter the mail credentials, then turn outgoing mail on
workspace-import-todo-smtp-detail = Outgoing mail arrived switched off.
workspace-import-todo-go-email = Email settings
workspace-import-todo-channels =
    { $count ->
        [one] Re-enter the email channel's password and turn it on
       *[other] Re-enter the passwords of { $count } email channels and turn them on
    }
workspace-import-todo-channels-detail = They arrived without their passwords.
workspace-import-todo-go-channels = Channels
workspace-import-todo-sso = Re-enter the sign-in provider's client secret and update its redirect address
workspace-import-todo-sso-detail = Point the provider at this server's address, then turn it on.
workspace-import-todo-go-sso = Sign-in providers
workspace-import-todo-ldap = Re-enter the directory bind password
workspace-import-todo-ldap-detail = Directory sync arrived switched off.
workspace-import-todo-go-ldap = Directory sync
workspace-import-todo-webhooks =
    { $count ->
        [one] Turn the webhook on and give its receiver the new signing secret
       *[other] Turn the { $count } webhooks on and give their receivers the new signing secrets
    }
workspace-import-todo-webhooks-detail = Each webhook has a new secret. Nothing was sent for imported tickets.
workspace-import-todo-go-webhooks = Webhooks
workspace-import-todo-plugins =
    { $count ->
        [one] Re-enter the plugin's secrets and turn it on
       *[other] Re-enter the secrets of { $count } plugins and turn them on
    }
workspace-import-todo-plugins-detail = Their settings came across; their secret values didn't.
workspace-import-todo-go-plugins = Plugins
workspace-import-todo-widget = Turn the help widget on
workspace-import-todo-widget-detail = It arrived switched off.
workspace-import-todo-go-widget = Help widget
workspace-import-todo-rules =
    { $count ->
        [one] Review the rule that arrived as a draft
       *[other] Review { $count } rules that arrived as drafts
    }
workspace-import-todo-rules-detail = Each names something the archive didn't carry. Drafts don't run.
workspace-import-todo-go-rules = Rules
workspace-import-todo-tokens = Create new API tokens
workspace-import-todo-tokens-detail = Tokens never move. Anything that called the API needs a new one.
workspace-import-todo-go-tokens = API tokens

workspace-import-reset-button = Reset to untouched
workspace-import-reset-rule = Removes everything this import brought and anything added since, including the accounts it created. Available until about { $date }.
workspace-import-reset-closed = An import can be reset for 30 days. That window has closed.
workspace-import-reset-failed = The reset didn't run. Try again.
workspace-import-reset-title = Reset { $workspace } to untouched?
workspace-import-reset-subtitle = Returns it to how it was before the import on { $date }.
workspace-import-reset-confirm = Reset workspace
workspace-import-reset-removes = Removes everything the import brought: { $tickets } tickets, { $pages } pages, { $assets } assets, all files, and the { $people } accounts it created.
workspace-import-reset-since = Also removes anything added since, and clears settings entered afterwards.
workspace-import-reset-keeps = Your account and membership stay, and so do accounts that existed before the import.
workspace-import-reset-archive = Keep your export file; importing again starts from it.
workspace-import-reset-final = This can't be undone.
workspace-import-reset-done-title = Reset to untouched
workspace-import-reset-done-detail = { $workspace } has nothing in it again, as it was before the import on { $date }. Reset { $reset }.
workspace-import-reset-discarded = This import was discarded { $date }, before anything was imported.
workspace-import-reset-done-again = The archive was removed, so importing again starts from your export file.
workspace-import-again = Import again
workspace-import-discard-button = Discard this import
workspace-import-discard-rule = Nothing was imported. Discarding removes the stored archive.
workspace-import-discard-title = Discard this import?
workspace-import-discard-detail = Nothing was imported. The stored archive is removed; keep your export file to try again.
workspace-import-discard-confirm = Discard

workspace-import-detail-title = Workspace import
workspace-import-detail-source = { $name } from Nosdesk { $version } at { $origin }
workspace-import-detail-source-no-origin = { $name } from Nosdesk { $version }
workspace-import-detail-pruned = Thirty days have passed: the report keeps its counts; the people in it and the reset are gone.
workspace-import-detail-load-failed = This import couldn't be loaded.
workspace-import-type = Workspace
workspace-import-state-checking = Checking
workspace-import-state-importing = Importing
workspace-import-state-files = Files to retry
workspace-import-state-failed = Failed
workspace-import-state-reset = Reset
workspace-import-recent-reset = Reset to untouched
workspace-import-recent-on-archive = Draft on Archive
workspace-import-recent-on-preview = Draft on Preview
workspace-import-recent-importing = Importing now
workspace-import-recent-failed = Nothing imported
workspace-import-recent-counts = { $tickets } tickets · { $pages } pages · { $people } people

settings-export-moves-toggle = What moves and what doesn't
settings-export-moves-heading = Moves
settings-export-stays-heading = Doesn't move
settings-export-moves-tickets = Tickets, comments, attachments, merges, ticket numbers
settings-export-moves-docs = Documentation pages and their history
settings-export-moves-assets = Assets, loans, disposals, projects, cycles
settings-export-moves-people = People with their primary email and role
settings-export-moves-config = Workflow, categories, SLA, calendar, branding, rules, saved views and replies
settings-export-moves-integrations = Integration settings, without credentials
settings-export-stays-passwords = Passwords, passkeys, two-step, sessions
settings-export-stays-secrets = Mail, sign-in provider, webhook and plugin secrets
settings-export-stays-tokens = API tokens and mobile push registrations
settings-export-stays-activity = The activity feed and the audit log
settings-export-stays-history = Earlier exports and import uploads
settings-export-version = Made by Nosdesk { $version }. The other Nosdesk needs to run { $version } too; the import says so if not.
settings-export-password-self = A self-hosted Nosdesk accepts it.
onboarding-complete-open = Go to your workspace
onboarding-complete-import = Bring a workspace from another Nosdesk
onboarding-complete-import-note = Moves the tickets, people and settings from an export into this workspace. It only works while the workspace is still empty.

# Rules: paused is its own state; dry run now means a shadow run.
admin-rules-state-paused = Paused

# Rules: the conflicts inspector.
route-title-admin-rules-conflicts = Rule conflicts
admin-rules-conflicts-cta = Conflicts
admin-rules-conflicts-title = Rule conflicts
admin-rules-conflicts-help = Rules that run on their own can set each other off when one changes a field another checks. Only live and dry run rules are checked here. Manual, draft and paused rules are left out.
admin-rules-conflicts-back = Back to rules
admin-rules-conflicts-error-load = Couldn't load rule conflicts.
admin-rules-conflicts-none-checked-title = No automated rules are running
admin-rules-conflicts-none-checked-hint = Rules that run on their own show up here once they're live or in a dry run.
admin-rules-conflicts-overlaps-title = Rules that can set off other rules
admin-rules-conflicts-overlaps-empty = No running rule changes a field that another one checks.
admin-rules-conflicts-overlap-detail = { $writer } changes the { $fields }, which { $reader } checks.
admin-rules-conflicts-co-fires-title = Rules that ran on the same tickets
admin-rules-conflicts-co-fires-empty = No two running rules ran on the same ticket in this period.
admin-rules-conflicts-co-fire-detail =
    { $count ->
        [one] Both ran on one ticket, most recently { $when }.
       *[other] Both ran on { $count } tickets, most recently { $when }.
    }
admin-rules-conflicts-and = and
admin-rules-conflicts-window = Last { $days } days
admin-rules-conflicts-field-status = status
admin-rules-conflicts-field-priority = priority
admin-rules-conflicts-field-assignee = assignee
admin-rules-conflicts-field-tags = tags
admin-rules-conflicts-field-updated = last updated time
admin-rules-conflicts-field-resolved = resolved time
admin-rules-conflicts-field-first-response = first response time
admin-rules-conflicts-field-replies = replies

# Rules: event triggers, conditions, the live preview and dry runs.
admin-rule-editor-trigger-ticket-created-summary = When a ticket is created.
admin-rule-editor-trigger-ticket-updated-summary = When a ticket changes, such as its status, priority or assignee.
admin-rule-editor-trigger-ticket-replied-summary = When someone posts a public reply on a ticket.
admin-rule-editor-trigger-time-elapsed-summary = When a set time has passed on a ticket, counted on the clock you pick.
admin-rule-editor-trigger-locked = Pause the rule to change its trigger.
admin-rule-editor-changed-fields-label = Run when these change
admin-rule-editor-changed-fields-any = None picked, so the rule runs when a field its conditions check changes, or on any change if it has no conditions.
admin-rule-editor-changed-fields-some = The rule runs only when an update changes one of these.
admin-rule-editor-reply-kind-label = Run on replies from
admin-rule-editor-reply-kind-customer = A requester
admin-rule-editor-reply-kind-agent = An agent
admin-rule-editor-reply-kind-any = Anyone
admin-rule-editor-section-conditions = Only if
admin-rule-editor-conditions-incomplete = Finish the conditions marked below, then save again.
admin-rule-editor-state-new-event = New rules start as drafts.
admin-rule-editor-state-draft-event = Draft. It doesn't run yet.
admin-rule-editor-state-paused-event = Paused. It doesn't run.
admin-rule-editor-state-live-event = Live. It runs on every ticket that matches.
admin-rule-editor-state-dry-run = Dry run. It checks each ticket that matches and logs what it would do, without changing anything.
admin-rule-editor-dry-run-results = See what it would have done
admin-rule-editor-verified-manually = I checked this rule by hand, so it can go live without a dry run
admin-rules-dry-run = Start dry run
admin-rules-toast-dry-run = { $name } is in a dry run.
admin-rule-preview-incomplete = Finish the conditions to see which recent tickets match.
admin-rule-preview-loading = Checking recent tickets
admin-rule-preview-error = Couldn't check the conditions.
admin-rule-preview-no-tickets = There are no tickets yet to check the conditions against.
admin-rule-preview-none = None of the last { $scanned } tickets match. Check the conditions, or the rule may never run.
admin-rule-preview-count = Matches { $matched } of the last { $scanned } tickets.
admin-rule-preview-broad = Matches { $matched } of the last { $scanned } tickets. That's more than half, so check the conditions are as narrow as you mean.
admin-rule-preview-samples = For example
admin-rule-preview-event-note = Conditions on the update or the reply count as met here, since past tickets have no event to check.
admin-rule-conditions-empty = No conditions, so the rule runs on every ticket its trigger fires for.
admin-rule-conditions-match = Match
admin-rule-conditions-mode-all = All of these
admin-rule-conditions-mode-any = Any of these
admin-rule-conditions-mode-none = None of these
admin-rule-conditions-mode-not-all = Not all of these
admin-rule-conditions-add = Add a condition
admin-rule-conditions-add-group = Add a group
admin-rule-conditions-remove = Remove condition
admin-rule-conditions-remove-group = Remove group
admin-rule-conditions-field-label = Field
admin-rule-conditions-op-label = Comparison
admin-rule-conditions-value-label = Value
admin-rule-conditions-minutes-label = Minutes
admin-rule-conditions-value-placeholder = Pick a value
admin-rule-conditions-text-placeholder = Text
admin-rule-conditions-list-placeholder = Values, separated by commas
admin-rule-conditions-pattern-placeholder = A regular expression
admin-rule-conditions-person-placeholder = Pick a person
admin-rule-conditions-people-placeholder = Add a person
admin-rule-conditions-person-unknown = Unknown person
admin-rule-conditions-person-remove = Remove person
admin-rule-conditions-category-merged = Merged
admin-rule-conditions-problem-field = This field can't be checked. Pick another one.
admin-rule-conditions-problem-trigger = This field only applies to another trigger. Pick another field or remove the condition.
admin-rule-conditions-problem-op = Pick how to compare.
admin-rule-conditions-problem-value = Pick or type a value.
admin-rule-conditions-problem-group-empty = Add a condition to this group, or remove it.
admin-rule-conditions-field-ticket-title = Title
admin-rule-conditions-field-ticket-workflow-state-id = Status
admin-rule-conditions-field-ticket-workflow-state-category = Status group
admin-rule-conditions-field-ticket-priority = Priority
admin-rule-conditions-field-ticket-category-id = Category
admin-rule-conditions-field-ticket-tag-ids = Tags
admin-rule-conditions-field-ticket-assignee-uuid = Assignee
admin-rule-conditions-field-ticket-requester-uuid = Requester
admin-rule-conditions-field-ticket-requester-email = Requester email
admin-rule-conditions-field-ticket-requester-organization = Requester organization
admin-rule-conditions-field-ticket-created-at = Created
admin-rule-conditions-field-ticket-updated-at = Last updated
admin-rule-conditions-field-ticket-first-response-at = First response
admin-rule-conditions-field-ticket-resolved-at = Resolved
admin-rule-conditions-field-ticket-due-date = Due date
admin-rule-conditions-field-event-changed-fields = Fields the update changed
admin-rule-conditions-field-reply-kind = Who replied
admin-rule-conditions-field-reply-author-role = Reply author's role
admin-rule-conditions-field-clock-minutes-since = Minutes waited
admin-rule-conditions-op-eq = is
admin-rule-conditions-op-neq = is not
admin-rule-conditions-op-in = is any of
admin-rule-conditions-op-not-in = is none of
admin-rule-conditions-op-contains = contains
admin-rule-conditions-op-not-contains = doesn't contain
admin-rule-conditions-op-starts-with = starts with
admin-rule-conditions-op-ends-with = ends with
admin-rule-conditions-op-matches-regex = matches the pattern
admin-rule-conditions-op-is-null = is empty
admin-rule-conditions-op-is-not-null = isn't empty
admin-rule-conditions-op-has-any = has any of
admin-rule-conditions-op-has-all = has all of
admin-rule-conditions-op-timestamp-gt = is after
admin-rule-conditions-op-timestamp-lt = is before
admin-rule-conditions-op-timestamp-gte = is on or after
admin-rule-conditions-op-timestamp-lte = is on or before
admin-rule-conditions-op-number-gt = is more than
admin-rule-conditions-op-number-lt = is less than
admin-rule-conditions-op-number-gte = is at least
admin-rule-conditions-op-number-lte = is at most
admin-rules-activity-row-dry-run = Dry run on ticket #{ $ticket_id }
admin-rules-activity-what-it-would-do = What it would have done
admin-rules-activity-filter-all-rules = All rules
admin-rules-activity-filter-rule = Rule

# Rules: steps on a ticket's linked assets and the requester's.
admin-rule-editor-action-assign-assets-to-requester = Assign linked assets to the requester
admin-rule-editor-action-lend-assets = Lend linked assets to the requester
admin-rule-editor-action-return-requester-assets = Take back the requester's assets
admin-rule-editor-assets-assign-hint = Each asset linked to the ticket gets the requester as its user, and one not in service yet goes in service. Assets synced from another system are left as they are.
admin-rule-editor-assets-lend-hint = Each asset linked to the ticket goes on loan to the requester, and the loan links to the ticket. An asset already on loan to them stays as it is.
admin-rule-editor-assets-return-hint = For offboarding. Every loan the requester has out comes back, and every asset they use goes back in stock without them as its user. Assets synced from another system keep the user that system gives them.
admin-rule-editor-assets-due-label = Due back after (days)
admin-rule-editor-assets-due-hint = Leave it empty for a loan with no due date.
ticket-actions-step-assign-assets = Assign the linked assets to the requester
ticket-actions-step-lend-assets = Lend the linked assets to the requester
ticket-actions-step-lend-assets-days =
    { $days ->
        [one] Lend the linked assets to the requester for one day
       *[other] Lend the linked assets to the requester for { $days } days
    }
ticket-actions-step-return-assets = Take back the requester's loans and assets
admin-rules-activity-did-assets-none = Found no linked assets
admin-rules-activity-did-assign-assets =
    { $count ->
        [0] Left the linked assets as they were
        [one] Assigned one asset to the requester
       *[other] Assigned { $count } assets to the requester
    }
admin-rules-activity-did-lend-assets =
    { $count ->
        [0] Lent nothing new, as the linked assets were already on loan to the requester
        [one] Lent one asset to the requester
       *[other] Lent { $count } assets to the requester
    }
admin-rules-activity-did-return-assets-none = The requester had no loans or assets to take back
admin-rules-activity-did-return-assets =
    Took back { $loans ->
        [one] one loan
       *[other] { $loans } loans
    } and { $cleared ->
        [one] one asset
       *[other] { $cleared } assets
    } from the requester
admin-rules-conflicts-field-asset-custody = asset users
admin-rules-conflicts-field-asset-loan = asset loans

# Rules: automated replies send as a chosen agent, and the notify step emails people.
admin-rule-editor-action-notify = Email someone
admin-rule-editor-reply-send-as-label = Send as
admin-rule-editor-reply-send-as-placeholder = Pick an agent
admin-rule-editor-reply-send-as-hint = The rule posts its reply as this agent, who must be able to work tickets here. Unless you pick someone, it's the rule's author.
admin-rule-editor-notify-to = Email to
admin-rule-editor-notify-to-requester = The requester
admin-rule-editor-notify-to-person = A person
admin-rule-editor-notify-person-placeholder = Pick a person
admin-rule-editor-notify-subject-label = Subject
admin-rule-editor-notify-body-label = Message
admin-rule-editor-notify-hint = Sent by email only, with the ticket's number in the subject; nothing is posted on the ticket. The subject and message take the same variables as a reply.
admin-rule-editor-step-needs-notify-person = Pick a person to email.
admin-rule-editor-step-needs-notify-subject = Write the email's subject.
admin-rule-editor-step-needs-notify-body = Write the email.
ticket-actions-step-notify-requester = Email the requester
ticket-actions-step-notify-person = Email { $name }
ticket-actions-step-notify-person-unknown = Email a specific person
admin-rules-activity-did-notify-requester = Emailed the requester
admin-rules-activity-did-notify-person = Emailed { $name }
admin-rules-activity-did-notify-person-unknown = Emailed a specific person
admin-rules-activity-did-notify-no-requester = Sent no email, as the ticket has no requester
admin-rules-activity-did-notify-no-email = Sent no email, as the requester has no email address
admin-rules-activity-did-notify-no-channel = Sent no email, as the ticket's mailbox is turned off and no other mailbox can take the answer
admin-rules-activity-did-notify-suppressed = Sent no email, as the address is on the suppression list
admin-rules-activity-held-spam = Held, as the ticket may be spam: { $step }
admin-rules-activity-held-warning-unsent = Not done, as the email wasn't sent: { $step }

# Rules: plugin event triggers.
admin-rules-trigger-plugin-event = On a plugin event
admin-rule-editor-trigger-plugin-event-summary = When an installed plugin reports an event about a ticket.
admin-rule-editor-plugin-label = Plugin
admin-rule-editor-plugin-placeholder = Pick a plugin
admin-rule-editor-plugin-event-label = Event
admin-rule-editor-plugin-event-placeholder = Pick an event
admin-rule-editor-plugin-none = No installed plugin reports events yet.
admin-rule-editor-plugin-not-running = { $name } (not running)
admin-rule-editor-plugin-missing = A plugin that is no longer installed
admin-rule-editor-plugin-incomplete = Pick a plugin and one of its events.
admin-rule-editor-plugin-hint = The rule runs on the ticket the event names, when an agent or admin was using the plugin and the plugin has access to read tickets. Events from requesters' use of the plugin run no rules.

# Email channel: older mail comes in only when asked for, and quietly.
admin-channels-email-field-backlog-since-label = Also bring in mail since
admin-channels-email-field-backlog-since-hint = Leave this empty to take only mail that arrives from now on. Mail from before the channel connects comes in quietly, with no acknowledgement and no rules.

# Importing service history: past work on assets from a spreadsheet.
csv-import-type-asset-records = Service history
import-field-asset_records-asset-tag = Asset tag
import-field-asset_records-serial-number = Serial number
import-field-asset_records-record-type = Record type
import-field-asset_records-occurred-on = Date of work
import-field-asset_records-completed-on = Completed on
import-field-asset_records-outcome = Outcome
import-field-asset_records-summary = Summary
import-field-asset_records-notes = Notes
import-field-asset_records-vendor = Vendor
import-field-asset_records-reference = Reference
import-field-asset_records-cost = Cost
import-field-asset_records-currency = Currency
import-field-asset_records-location = Location then
import-field-asset_records-source-ref = Source reference
import-field-asset_records-performed-by = Performed by
import-field-asset_records-holder = Held by then
import-field-asset_records-ticket = Ticket
import-field-asset_records-replacement-asset-tag = Replacement asset tag
import-options-match-tag-then-serial = Tag, then serial
import-options-match-records-asset-tag-help = Each row finds its asset by tag. A row whose tag isn't here is skipped and listed.
import-options-match-records-serial-number-help = Each row finds its asset by serial number. A row whose serial isn't here is skipped and listed.
import-options-match-records-tag-then-serial-help = Each row finds its asset by tag, or by serial number when the tag is blank or finds nothing.
import-options-mode-create-update-help-records = Rows whose source reference a record has update that record. The others create one.
import-options-mode-create-only-help-records = Rows whose source reference a record already has are skipped. The others create one.
import-options-mode-update-only-help-records = Rows whose source reference a record has update it. The others are skipped as not found.
import-options-blank-completion = A blank completion date means the work was finished that day
import-options-blank-completion-same-day-help = Old history is finished work. Untick this to import rows without a completion date as still open.
import-options-blank-completion-open-help = Rows without a completion date are imported as open work.
import-history-options-blank-open = Blank completion means open
import-map-summary-match-asset_records = { $key ->
    [serial_number] Finding assets by serial number
    [tag_then_serial] Finding assets by tag, then serial
   *[other] Finding assets by asset tag
   }
import-map-create-heading-asset_records = New records need { $fields }
import-map-create-asset_records = Nothing gives { $count ->
    [one] it
   *[other] them
   }, so rows that update a record by its source reference go ahead, and rows for new records will be reported on Review.
import-map-detect-asset_records = This file has { $headers } columns. Importing service history?
import-map-switch-asset_records = Switch to service history
import-map-switch-asset_records-help = Columns are matched again for service history.
import-template-record-type-label = Record type
import-template-record-type-none = Shared columns only
import-template-record-type-help = Pick a record type to add its own fields, with its outcomes in the Outcome dropdown.
import-review-notice-likely-duplicate = { $count ->
    [one] 1 row looks already recorded: a record of the same asset, type and day has the same reference, cost or summary. It's skipped.
   *[other] { $count } rows look already recorded: a record of the same asset, type and day has the same reference, cost or summary. They're skipped.
   }
import-review-notice-unmatched-assets = { $count ->
    [one] 1 row is about an asset that isn't in Nosdesk yet.
   *[other] { $count } rows are about assets that aren't in Nosdesk yet.
   } Service history never creates assets: import them first, then this file again.
import-review-import-assets-first = Import the assets first
import-review-notice-before-purchase = { $count ->
    [one] 1 record is dated before its asset's purchase date.
   *[other] { $count } records are dated before their asset's purchase date.
   }
import-review-notice-completed-long-after = { $count ->
    [one] 1 record was completed more than five years after the work started.
   *[other] { $count } records were completed more than five years after the work started.
   }
import-review-duplicates-include = Import these anyway
import-review-duplicates-skip = Skip them again
import-review-duplicates-included = Rows that look already recorded will be imported too.
import-review-history-title = This file at a glance
import-review-history-assets = { $count ->
    [one] 1 asset
   *[other] { $count } assets
   }
import-review-history-span = { $from } to { $to }
import-review-history-costs = Cost
import-review-new-record-types = Record types added from the built-ins ({ $count })
import-review-count-record-types = { $count ->
    [one] 1 record type
   *[other] { $count } record types
   }
import-review-ni-ticket-reason = no ticket with this number, imported without it
import-review-ni-currency-reason = a currency without a cost, left off
import-review-ni-person-reason-blank = { $values ->
    [one] not a member, left blank
   *[other] not members, left blank
   }
import-review-ni-attribute-reason-records = { $kind } records have no { $header }, left out
import-remove-button-records = Remove imported records
import-remove-window-records = Only records nobody has changed since. Until { $date }.
import-remove-load-failed-records = Couldn't check the imported records. Try again.
import-remove-failed-records = Removing the imported records failed and nothing was deleted.
import-remove-already-removed-records = The records this import created were already removed.
import-remove-nothing-none-created-records = This import created no records, so there is nothing to remove.
import-remove-nothing-all-gone-records = The records this import created were already deleted.
import-remove-nothing-all-changed-records = Every record this import created has been changed since, so nothing was deleted.
import-remove-title-records = { $count ->
    [one] Delete 1 record?
   *[other] Delete { $count } records?
   }
import-remove-confirm-records = { $count ->
    [one] Delete 1 record
   *[other] Delete { $count } records
   }
import-remove-created-records = { $count ->
    [one] This import created 1 record.
   *[other] This import created { $count } records.
   }
import-remove-result-records = { $count ->
    [one] 1 record deleted on { $date } by { $name }.
   *[other] { $count } records deleted on { $date } by { $name }.
   }
import-remove-result-anonymous-records = { $count ->
    [one] 1 record deleted on { $date }.
   *[other] { $count } records deleted on { $date }.
   }
import-remove-group-schedule = { $count } completing a service schedule
import-remove-reason-schedule = Completes a service schedule
import-review-ni-performer-reason = { $values ->
    [one] can't work tickets here, left blank
   *[other] can't work tickets here, left blank
   }
import-review-ni-person-reason-blank-kept = { $values ->
    [one] not a member, kept as recorded
   *[other] not members, kept as recorded
   }
import-review-ni-performer-reason-kept = { $values ->
    [one] can't work tickets here, kept as recorded
   *[other] can't work tickets here, kept as recorded
   }

# Status change dialog: the record a move into a status opens, and the
# completion a move out writes.
asset-lifecycle-record-open = Open a repair record
asset-lifecycle-record-open-type = Open a record: { $type }
asset-lifecycle-record-complete = Complete repair record
asset-lifecycle-record-complete-type = Complete record: { $type }
asset-lifecycle-record-summary = Summary
asset-lifecycle-record-vendor = Vendor or technician
asset-lifecycle-record-reference = Reference
asset-lifecycle-record-reference-placeholder = RMA, work order or invoice number
asset-lifecycle-record-which = Record to complete
asset-lifecycle-record-which-placeholder = Pick a record
asset-lifecycle-record-choice = Opened { $date } ({ $detail })
asset-lifecycle-record-choice-plain = Opened { $date }
asset-lifecycle-record-outcome = Outcome
asset-lifecycle-record-outcome-none = Not recorded
asset-lifecycle-record-cost = Cost ({ $currency })
asset-lifecycle-record-completed-on = Completed on
asset-lifecycle-record-cost-invalid = Enter the cost as a number
asset-lifecycle-record-cost-ambiguous = This amount reads two ways; write it without a thousands separator
asset-lifecycle-record-cost-negative = A cost can't be below zero
asset-attribute-money-invalid = Enter the amount as a number
asset-attribute-money-ambiguous = This amount reads two ways; write it without a thousands separator
asset-attribute-money-negative = This amount can't be below zero
asset-attribute-money-too-many-decimals = { $digits ->
    [0] { $code } amounts have no decimal places
   *[other] { $code } amounts have at most { $digits } decimal places
}
asset-attribute-money-below-minimum = Enter at least { $min }
asset-attribute-money-above-maximum = Enter at most { $max }

# Asset Timeline card, record form and record view.
asset-record-ago-days = { $count } days ago
asset-record-ago-months = { $count ->
    [one] { $count } month ago
   *[other] { $count } months ago
}
asset-record-ago-today = Today
asset-record-ago-years = { $count ->
    [one] { $count } year ago
   *[other] { $count } years ago
}
asset-record-ago-yesterday = Yesterday
asset-record-delete = Delete
asset-record-delete-failed = The record could not be deleted
asset-record-delete-message = The record is removed from the timeline. This can't be undone.
asset-record-delete-message-files = { $count ->
    [one] The record is removed from the timeline. Its file stays on the asset.
   *[other] The record is removed from the timeline. Its { $count } files stay on the asset.
}
asset-record-delete-title = Delete this record?
asset-record-deleted = Record deleted
asset-record-detail-completed = Completed
asset-record-detail-edited-label = Edited
asset-record-detail-files-all = Show all { $count } files
asset-record-detail-files-fewer = Show fewer
asset-record-detail-holder = Who had it then
asset-record-detail-location = Where it was then
asset-record-detail-recorded-label = Recorded
asset-record-detail-recorded-value-by = { $date } by { $name }
asset-record-detail-snapshot-current = as it was when recorded
asset-record-detail-snapshot-loan = from the loan at the time
asset-record-detail-source-api = Added through the API
asset-record-detail-source-backfill = Carried over from an earlier status change
asset-record-detail-source-import = Imported from a spreadsheet
asset-record-detail-source-rule = Added by a rule
asset-record-detail-source-transition = Opened with a status change
asset-record-detail-span-days = { $count ->
    [one] { $count } day later
   *[other] { $count } days later
}
asset-record-detail-started = Started
asset-record-detail-title = { $type }, { $date }
asset-record-detail-type = Type
asset-record-detail-work-done = Work done
asset-record-edit = Edit
asset-record-files-failed = The record was saved, but its files could not be uploaded
asset-record-form-add = Add:
asset-record-form-add-another = Add another after this
asset-record-form-add-files = files
asset-record-form-add-holder = who had it then
asset-record-form-add-notes = notes
asset-record-form-add-technician = our technician
asset-record-form-add-ticket = a ticket
asset-record-form-add-time = time of day
asset-record-form-backdated = { $ago }. It will sit in the timeline at { $date } and show as recorded today by you.
asset-record-form-before-purchase = This is before the purchase date ({ $date }). You can still save it.
asset-record-form-cancel = Cancel
asset-record-form-completed = Completed
asset-record-form-conflict = Someone else changed this record while you had it open. Close it and open it again to see their change.
asset-record-form-currency-unset = No workspace currency is set, so this uses { $code }.
asset-record-form-error = The record could not be saved.
asset-record-form-files = Files
asset-record-form-files-remove = Remove { $name }
asset-record-form-finished = Finished
asset-record-form-in-progress = Still in progress
asset-record-form-list-hint = Separate items with commas.
asset-record-form-none = None
asset-record-form-notes = Notes
asset-record-form-outcome-none = No outcome
asset-record-form-remove = Remove
asset-record-form-replacement = Replaced by
asset-record-form-replacement-hint = Pick the asset that took over. Leave it if the vendor exchanged the unit under the same tag.
asset-record-form-replacement-none = Same asset tag, or not in Nosdesk
asset-record-form-required = Required for this record type.
asset-record-form-required-day = Enter the date the work was done.
asset-record-form-required-type = Choose the kind of work.
asset-record-form-save = Save
asset-record-form-save-new = Save record
asset-record-form-snapshot-current-both = With { $name } at { $location }, as it is now.
asset-record-form-snapshot-current-holder = With { $name }, as it is now.
asset-record-form-snapshot-current-location = At { $location }, as it is now.
asset-record-form-snapshot-loan = On loan to { $name } on { $date }.
asset-record-form-snapshot-none = Who had it on { $date }? Not known.
asset-record-form-status-unchanged = Adds to the history of { $asset }. Its status stays { $status }.
asset-record-form-summary-placeholder = For example, Lens mount replaced
asset-record-form-technician = Our technician
asset-record-form-time = Time of day
asset-record-form-title-complete = Complete { $type }
asset-record-form-title-edit = Edit record
asset-record-form-title-new = New record for { $asset }
asset-record-form-type = What kind of work?
asset-record-form-type-first-run = This workspace has no record types yet. Choose one to add it and carry on.
asset-record-form-type-first-run-hint = An admin can rename these, change their fields and add your own types in Settings.
asset-record-form-type-more-hint = Add from the catalogue:
asset-record-form-type-short = Type
asset-record-form-type-use = Use
asset-record-form-when-short = Work done
asset-record-saved-edit = { $type } record saved
asset-record-saved-new = { $type } recorded for { $date }
asset-record-saved-status = { $asset } is still { $status }.
asset-record-value-no = No
asset-record-value-yes = Yes
asset-record-warning-before-purchase = It is dated before the purchase date ({ $date }).
asset-record-warning-completed-long-after = It was completed more than five years after it started.
asset-timeline-add = Add record
asset-timeline-complete = Complete
asset-timeline-empty-description = Add repairs, inspections and servicing as you come across them, however long ago they were. Each one takes the date the work was done.
asset-timeline-empty-title = No work recorded yet
asset-timeline-expected-back = Expected back { $date }
asset-timeline-fact = { $label }: { $value }
asset-timeline-field-asset_tag = Asset tag
asset-timeline-field-change = { $label }: { $before } → { $after }
asset-timeline-field-changed = { $fields } changed
asset-timeline-field-changed-more = { $fields } and { $count } more changed
asset-timeline-field-external_sync_source = Synced from
asset-timeline-field-horizon = Field changes before { $date } aren't kept.
asset-timeline-field-kind = Kind
asset-timeline-field-location = Location
asset-timeline-field-low_stock_threshold = Low-stock threshold
asset-timeline-field-managed_by_user_uuid = Managed by
asset-timeline-field-manufacturer = Manufacturer
asset-timeline-field-model = Model
asset-timeline-field-name = Name
asset-timeline-field-none = none
asset-timeline-field-notes = Notes
asset-timeline-field-primary_user_uuid = Primary user
asset-timeline-field-purchase_cost = Purchase cost
asset-timeline-field-purchase_date = Purchase date
asset-timeline-field-removed = Removed
asset-timeline-field-serial_number = Serial number
asset-timeline-field-unit = Unit
asset-timeline-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
asset-timeline-filter-all = All
asset-timeline-filter-aria = Show: { $value }
asset-timeline-filter-changes = Field changes
asset-timeline-filter-label = Show
asset-timeline-filter-loans = Loans
asset-timeline-filter-records = Records
asset-timeline-filter-status = Status
asset-timeline-filter-tickets = Tickets
asset-timeline-heading = Timeline
asset-timeline-imported-fact = imported { $date }
asset-timeline-in-progress = In progress
asset-timeline-include-predecessor = Include { $name } history
asset-timeline-loan-lent = Lent to { $name }
asset-timeline-loan-lent-due = Lent to { $name }, due back { $date }
asset-timeline-loan-returned = Returned by { $name }
asset-timeline-marker-added = Added to Nosdesk
asset-timeline-marker-purchased = Purchased
asset-timeline-more = More
asset-timeline-move-from-fact = from { $place }
asset-timeline-move-nowhere = Place cleared
asset-timeline-move-to = Moved to { $place }
asset-timeline-move-usual-fact = now its usual place
asset-timeline-moved-to = moved to { $status }
asset-timeline-nothing-matches = Nothing here for this filter.
asset-timeline-record-fallback = Record
asset-timeline-recorded-fact = recorded { $date }
asset-timeline-records-count = { $count ->
    [one] { $count } record
   *[other] { $count } records
}
asset-timeline-replaced-by = Replaced by { $name }
asset-timeline-replaced-by-fact = replaced by { $name }
asset-timeline-replacement-gone = an asset that was deleted
asset-timeline-replaces = Replaces { $name }
asset-timeline-sentence = { $records }.
asset-timeline-sentence-cost = { $records }, { $costs } in all.
asset-timeline-sentence-cost-last = { $records }, { $costs } in all. Last work { $date }.
asset-timeline-sentence-last = { $records }. Last work { $date }.
asset-timeline-show-older-than = Show entries before { $date }
asset-timeline-someone = someone
asset-timeline-standin-days = { $count ->
    [one] { $count } day
   *[other] { $count } days
}
asset-timeline-standin-ended = Stand-in ended
asset-timeline-standin-for = Standing in for { $original }
asset-timeline-standin-started = { $standin } standing in
asset-timeline-status-moved = Moved to { $status }
asset-timeline-ticket-closed = Closed { $date }
asset-timeline-ticket-untitled = Ticket
asset-timeline-year-totals = { $records }, { $costs }
asset-record-carry-title = Carry over to { $asset }
asset-record-carry-description = The record is saved. Pick what moves from { $old } to { $asset }; nothing changes unless ticked.
asset-record-carry-tickets = Link open tickets
asset-record-carry-tickets-detail = { $count ->
    [0] { $old } has no open tickets
    [one] One open ticket also links to { $asset } and stays on { $old }
   *[other] { $count } open tickets also link to { $asset } and stay on { $old }
}
asset-record-carry-assignment = Copy holder, managed by, location and groups
asset-record-carry-assignment-none = { $old } has no holder, manager, location or groups
asset-record-carry-assignment-replaces = Replaces what { $asset } has now; its own groups stay
asset-record-carry-assignment-synced = { $asset } is synced, so its holder and location stay with the sync
asset-record-carry-managed-by = managed by { $name }
asset-record-carry-groups = { $count } groups
asset-record-carry-move = Change the status of { $old }
asset-record-carry-move-detail = Status now: { $status }
asset-record-carry-move-to = New status
asset-record-carry-move-disposed = { $old } is disposed, which is final
asset-record-carry-move-on-loan = { $old } is out on loan; returning the loan moves it
asset-record-carry-skip = Skip
asset-record-carry-apply = Carry over
asset-record-carry-done = Carried over to { $asset }
asset-record-carry-error = Couldn't carry over. The record is saved.
asset-record-serial-offer = Update this asset's serial to { $serial }
asset-record-serial-updated = Serial updated to { $serial }
asset-record-serial-failed = Couldn't update the serial

# Rules: the time-elapsed trigger in the rule editor.
admin-rule-editor-elapsed-clock-label = Clock
admin-rule-editor-elapsed-clock-placeholder = Pick a clock
admin-rule-editor-elapsed-clock-since-created = Since the ticket was created
admin-rule-editor-elapsed-clock-since-created-hint = Counts from when the ticket was opened.
admin-rule-editor-elapsed-clock-since-status-change = Since its status last changed
admin-rule-editor-elapsed-clock-since-status-change-hint = Counts from its last move to another status, or from when it was opened if it never moved.
admin-rule-editor-elapsed-clock-since-assigned = Since it was assigned
admin-rule-editor-elapsed-clock-since-assigned-hint = Counts from when it got its current assignee. Doesn't run while no one is assigned.
admin-rule-editor-elapsed-clock-since-last-agent-reply = Since the last staff reply
admin-rule-editor-elapsed-clock-since-last-agent-reply-hint = Counts from the last public reply from staff. Doesn't run until there is one.
admin-rule-editor-elapsed-clock-since-last-customer-reply = Since the last requester message
admin-rule-editor-elapsed-clock-since-last-customer-reply-hint = Counts from the last public message from anyone outside the team, the one that opened the ticket included.
admin-rule-editor-elapsed-clock-awaiting-requester = Waiting on the requester
admin-rule-editor-elapsed-clock-awaiting-requester-hint = Counts from a public staff reply that no one outside the team has answered since. A requester's reply stops it.
admin-rule-editor-elapsed-clock-until-due-at = Before the due date
admin-rule-editor-elapsed-clock-until-due-at-hint = Counts down to the end of the ticket's due day. Doesn't run while it has no due date.
admin-rule-editor-elapsed-after-label = Time after the clock starts
admin-rule-editor-elapsed-before-label = Time before the due day ends
admin-rule-editor-elapsed-unit-label = Unit
admin-rule-editor-elapsed-unit-minutes = Minutes
admin-rule-editor-elapsed-unit-hours = Hours
admin-rule-editor-elapsed-unit-days = Days
admin-rule-editor-elapsed-repeat-label = Repeat while the clock keeps running
admin-rule-editor-elapsed-every-label = Every
admin-rule-editor-elapsed-hint = The rule waits on open tickets only. When it goes live, tickets already past the time are acted on soon after.
admin-rule-editor-elapsed-clock-missing = Pick the clock the rule waits on.
admin-rule-editor-elapsed-after-missing = Set how long the rule waits.
admin-rule-editor-elapsed-after-range = Set a time from 1 minute to 365 days.
admin-rule-editor-elapsed-before-range = Set a time from 0 minutes to 365 days before the due date.
admin-rule-editor-elapsed-repeat-missing = Set how often the rule repeats.
admin-rule-editor-elapsed-repeat-range = Set a repeat from 1 hour to 365 days.
admin-rule-elapsed-duration-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
admin-rule-elapsed-duration-hours =
    { $count ->
        [one] { $count } hour
       *[other] { $count } hours
    }
admin-rule-elapsed-duration-days =
    { $count ->
        [one] { $count } day
       *[other] { $count } days
    }
admin-rule-elapsed-summary-since-created = When a ticket is { $duration } old.
admin-rule-elapsed-summary-since-status-change = When a ticket has kept its status for { $duration }.
admin-rule-elapsed-summary-since-assigned = When a ticket has had its assignee for { $duration }.
admin-rule-elapsed-summary-since-last-agent-reply = When staff last replied in public on a ticket { $duration } ago.
admin-rule-elapsed-summary-since-last-customer-reply = When the requester last wrote on a ticket { $duration } ago.
admin-rule-elapsed-summary-awaiting-requester = When a ticket has waited { $duration } on the requester.
admin-rule-elapsed-summary-until-due-at = When a ticket is due in { $duration }.
admin-rule-elapsed-summary-until-due-at-zero = When a ticket reaches the end of its due day.
admin-rule-elapsed-summary-repeat = It repeats { $duration } after each run while the clock keeps running.
admin-rule-preview-elapsed-note = This counts recent tickets the conditions match, open or closed. The clock isn't checked here, and a condition on minutes waited counts as met.
admin-rule-conditions-problem-countdown = The due date clock counts down, so minutes waited never reach this. Remove the condition and set the time on the trigger.
admin-rule-conditions-problem-zero-always = At least 0 always matches. Pick a number above 0, or remove the condition.
admin-rule-conditions-problem-zero-never = Less than 0 never matches. Pick a number above 0.
admin-rules-starters-when-automatic = Runs on its own once you turn it on.
admin-webhooks-event-asset-record-created = Asset record created
admin-webhooks-event-asset-record-updated = Asset record updated
admin-webhooks-event-asset-record-deleted = Asset record deleted
admin-webhooks-event-asset-moved = Asset moved
admin-webhooks-event-asset-standin-started = Stand-in started
admin-webhooks-event-asset-standin-ended = Stand-in ended
admin-webhooks-event-site-created = Site created
admin-webhooks-event-site-updated = Site updated
admin-webhooks-event-site-archived = Site archived
admin-webhooks-event-site-restored = Site restored
admin-webhooks-event-ticket-place-changed = Ticket place changed
admin-rule-editor-action-open-asset-record = Open a record on the linked assets
admin-rule-editor-action-complete-asset-records = Complete the ticket's asset records
admin-rule-editor-records-type-label = Record type
admin-rule-editor-records-type-placeholder = Pick a record type
admin-rule-editor-records-type-any = Any type
admin-rule-editor-records-summary-label = Summary
admin-rule-editor-records-summary-hint = Optional. Each record gets this one line.
admin-rule-editor-records-outcome-label = Outcome
admin-rule-editor-records-outcome-placeholder = Pick an outcome
admin-rule-editor-records-create-label = Write a completed record on a linked asset that has none
admin-rule-editor-records-open-hint = Each asset linked to the ticket gets an open record of this type, dated today and linked to the ticket. An asset that already has one open from this ticket gets no second. The asset's status stays as it is.
admin-rule-editor-records-complete-hint = The ticket's open records of this type, or of any type with this outcome, are completed today with it. A record written where there was none starts when the ticket was created, and needs a type.
admin-rule-editor-step-needs-record-type = Pick a record type.
admin-rule-editor-step-needs-outcome = Pick an outcome.
admin-rule-editor-step-needs-record-type-to-create = Pick a record type to write records where there are none.
ticket-actions-step-open-record = Open a record of type { $type } on each linked asset
ticket-actions-step-open-record-unknown = Open a record on each linked asset
ticket-actions-step-complete-records = Complete the ticket's open records of type { $type } as { $outcome }
ticket-actions-step-complete-records-create = Complete the ticket's records of type { $type } as { $outcome }, writing one on each linked asset that has none
ticket-actions-step-complete-records-any = Complete the ticket's open records as { $outcome }
ticket-actions-step-complete-records-unknown = Complete the ticket's open records
admin-rules-activity-did-open-records =
    { $count ->
        [0] Opened no new records
        [one] Opened one record
       *[other] Opened { $count } records
    }
admin-rules-activity-did-complete-records =
    { $count ->
        [0] Found no open records to complete
        [one] Completed one record
       *[other] Completed { $count } records
    }
admin-rules-activity-did-complete-records-wrote =
    { $created ->
        [one] Wrote one completed record where there was none
       *[other] Wrote { $created } completed records where there were none
    }
admin-rules-activity-did-complete-records-created =
    Completed { $count ->
        [one] one record
       *[other] { $count } records
    } and wrote { $created ->
        [one] one where there was none
       *[other] { $created } where there were none
    }
admin-rule-editor-records-no-types = This workspace has no record types yet.
admin-rule-editor-records-no-types-link = Add record types
admin-rules-conflicts-field-asset-record = asset records

## Work planning: My day as an agenda, a job's time and size, the Manual sort
plan-day-previous = Previous day
plan-day-next = Next day
plan-day-today = Today
plan-day-load =
    { $count ->
        [one] 1 job
       *[other] { $count } jobs
    }
plan-day-load-sized =
    { $count ->
        [one] 1 job, about { $hours } h
       *[other] { $count } jobs, about { $hours } h
    }
plan-section-booked = Booked
plan-section-any-time = Any time
plan-day-empty = Nothing planned for this day.
plan-row-due = due { $day }
plan-row-time-aria = Time for #{ $number }: { $time }
plan-row-move-aria = Move #{ $number }
plan-row-overlap = Starts before #{ $number } is due to finish at { $time }
plan-size-label = Size
plan-size-s = Small
plan-size-m = Medium
plan-size-l = Big
plan-size-none = No size
plan-size-letter-s = S
plan-size-letter-m = M
plan-size-letter-l = L
plan-size-length-s = 30 min
plan-size-length-m = 2 h
plan-size-length-l = 6 h
plan-size-aria = Size of #{ $number }: { $size }
plan-size-set-aria = Set a size for #{ $number }
plan-time-title = Time
plan-time-start-title = Start time
plan-time-due-title = Due time
plan-time-clear = Clear
plan-time-add = Add time
plan-menu-set-time = Set time
plan-menu-change-time = Change time
plan-menu-clear-time = Clear time
plan-menu-move-top = Move to top
plan-menu-aria = Plan #{ $number }
views-display-menu-sort-manual = Manual
tickets-column-size = Size
tickets-column-size-description = How big the job is: small, medium or big
plan-drop-too-many = That drop would place more than { $count } jobs by hand. Drop it nearer the jobs already placed.

## Asset Records tab: work done across every asset.

route-title-asset-records = Asset records
asset-tabs-records = Records

asset-records-search-placeholder = Summary, vendor or reference
asset-records-column-date = Date
asset-records-column-asset = Asset
asset-records-column-type = Type
asset-records-column-summary = Summary
asset-records-column-vendor = Vendor
asset-records-column-reference = Reference
asset-records-column-cost = Cost

asset-records-count = { $count ->
    [one] { $count } record
   *[other] { $count } records
}
asset-records-open-count = { $count } in progress
asset-records-total-label = Total
asset-records-show-more = Show { $count } more
asset-records-load-failed = Records couldn't be loaded. Try again.

asset-records-filter-type = Type
asset-records-filter-status = Status
asset-records-filter-status-completed = Completed
asset-records-filter-vendor = Vendor
asset-records-filter-asset = Asset
asset-records-filter-count = { $count ->
    [one] { $count } record
   *[other] { $count } records
}

asset-records-period-label = Date
asset-records-period-any = Any date
asset-records-period-last-30 = Last 30 days
asset-records-period-this-month = This month
asset-records-period-this-year = This year
asset-records-period-last-year = Last year
asset-records-period-custom = Custom range
asset-records-period-range = { $from } to { $to }
asset-records-period-from = From { $from }
asset-records-period-until = Until { $to }
asset-records-period-clear = Clear the date filter

asset-records-group-none = No grouping
asset-records-group-vendor = Vendor
asset-records-group-type = Type
asset-records-group-asset = Asset
asset-records-group-month = Month
asset-records-group-no-vendor = Done in house
asset-records-group-clear = Stop grouping

asset-records-more = More
asset-records-export-csv = Export CSV
asset-records-export-started = Exporting { $count ->
    [one] { $count } record
   *[other] { $count } records
}
asset-records-export-capped = Exported the first { $rows } of { $total } records. Narrow the filters to export the rest.
asset-records-export-failed = The records couldn't be exported. Try again.
asset-records-import = Import service history

asset-records-empty-title = No records yet
asset-records-empty-description = Records are the work done on your assets: repairs, inspections, upgrades. Add one from an asset's timeline, or import years of history from a spreadsheet.
asset-records-no-match-title = No records match
asset-records-no-match-description = Nothing fits this search and these filters.
asset-records-clear-filters = Clear filters

## Location map: the map under an address, on a ticket or on an asset.
location-map-label = Map
location-map-zoom-in = Zoom in
location-map-zoom-out = Zoom out
location-map-keyboard-hint = Use the arrow keys to move the map, and plus or minus to zoom.
location-map-center-pin-hint = The pin stays in the middle. Move the map under it to choose the spot.
location-map-wheel-hint = Hold { $key } and scroll to zoom the map
location-map-touch-hint = Use two fingers to move the map
location-map-approximate-street = Approximate: matched the street, not the house
location-map-approximate-locality = Approximate: somewhere in { $place }
location-map-approximate-town = Approximate: matched the town, not the address
location-map-approximate-place = Approximate: check the suburb
location-map-approximate-unknown = Approximate: the address wasn't matched exactly
location-map-pin-approximate = { $label }, approximate
location-map-pin-numbered = { $order }. { $name }
location-map-pin-move-hint = Drag the pin, or use the arrow keys, to move it.
location-map-cluster = { $count } places close together. Zoom in to see each one.
location-map-unavailable = The map background can't load right now.
location-map-open-in-maps = Open in Maps
location-map-credits = Map credits

## Location search: address packs on this server
location-search-text-required = Enter an address to search for.
location-search-text-too-long = An address can be at most { $max } characters.
location-search-postal-address = A PO box is where mail is collected, not a place on a map. Search for the street address instead.
location-search-not-found = No address matches. Check the street, town and postcode.
location-search-unreadable = That doesn't read as an address. Try a street, a town and a postcode.
location-search-country-not-covered = This server can't search addresses in that country.
location-search-country-needed = Choose which country to search.
location-search-unknown-country = That isn't a country this server recognises. Use a two-letter code, such as AU.
location-search-off = Address search isn't turned on here.

# Importing sites: sites and the locations inside them from a spreadsheet
# (location 1.2).
csv-import-type-sites = Sites and locations
import-field-sites-name = Name
import-field-sites-code = Code
import-field-sites-client = Client
import-field-sites-external-ref = External reference
import-field-sites-kind = Kind
import-field-sites-status = Status
import-field-sites-street = Street
import-field-sites-city = City
import-field-sites-region = State or region
import-field-sites-postal-code = Postal code
import-field-sites-country = Country
import-field-sites-latitude = Latitude
import-field-sites-longitude = Longitude
import-field-sites-time-zone = Time zone
import-field-sites-residential = Residential
import-field-sites-resident = Resident
import-field-sites-notes = Notes
import-field-sites-parent = Parent location
import-field-sites-location = Location
import-field-sites-location-kind = Location kind
import-sites-status-planned = Planned
import-sites-status-active = Active
import-sites-status-closed = Closed
import-options-match-sites = Each row finds its site by external reference, then code, then name. A row that finds none makes a new site.
import-map-summary-match-sites = Matching sites by external reference, code or name
import-map-create-heading-sites = New sites need { $fields }
import-map-create-sites = Nothing gives { $count ->
    [one] it
   *[other] them
   }, so rows that find a site update it, and rows for new sites will be reported on Review.
import-map-detect-sites = This file has { $headers } columns. Importing sites?
import-map-switch-sites = Switch to sites
import-map-switch-sites-help = Columns are matched again for sites.
import-template-sites-help = Put each location inside a site on its own row with the site's name, as a path from the top of the site, such as Level 2 > Comms room. Rows can repeat a site's details or leave them blank.

# Places: the tree of sites beside the map, a site's page and the locations inside it (location 1.2, P11).
nav-places = Places
nav-group-more = More
route-title-places = Places
route-title-place-view = Place
search-entity-type-sites = Sites
search-entity-type-site-locations = Locations
search-global-filter-places = Places
places-title = Places
places-add = Add
places-add-place = Add a place
places-find = Find a place
places-find-none = No place called “{ $query }”.
places-segment-label = Show
places-segment-sites = Sites
places-segment-jobs = Jobs
places-empty = Nothing here yet. Places appear as jobs and assets get an address.
places-choose = Choose a place to see where it is and what is there.
places-archived = Archived
places-archived-note = Archived. It stays in history and is left out of pickers.
places-show-archived = { $count ->
        [one] Show 1 archived site
       *[other] Show { $count } archived sites
    }
places-hide-archived = Hide archived sites
places-only-on-map = Show only what’s on the map
places-no-fixed-address = No fixed address
places-site-home = A home
places-job-address = An address
places-count-assets = { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
places-count-open-tickets = { $count ->
        [one] 1 open ticket
       *[other] { $count } open tickets
    }
places-count-other-jobs = { $count ->
        [one] 1 other job here
       *[other] { $count } other jobs here
    }
places-count-standins = { $count ->
        [one] 1 stand-in
       *[other] { $count } stand-ins
    }
places-count-sites = { $count ->
        [one] 1 site
       *[other] { $count } sites
    }
places-count-jobs = { $count ->
        [one] 1 job
       *[other] { $count } jobs
    }
places-count-jobs-today = { $count ->
        [one] 1 job today
       *[other] { $count } jobs today
    }
places-jobs-earlier = Earlier
places-jobs-today = Today
places-jobs-tomorrow = Tomorrow
places-jobs-later = Later
places-jobs-none = No day
places-jobs-here = Other jobs here
places-map-sites = Map of sites
places-map-jobs = Map of open jobs
places-map-of = Map of { $name }
places-tree-expand = Show what is inside { $name }
places-tree-collapse = Hide what is inside { $name }
places-sheet-resize = Resize the list
places-back-to-list = Back to the list
places-open-page = Open page
places-open-ticket = Open ticket
places-move-pin = Move pin
places-set-pin = Set pin
places-pin-title = Pin for { $name }
places-pin-use = Use this spot
places-pin-remove = Remove pin
places-here-now = Here now
places-inside = Inside
places-inside-empty = No locations inside yet.
places-inside-add-short = Add
places-save-failed = That couldn’t be saved. Try again.
places-off-title = Places is turned off
places-off-body = This workspace has Places turned off. Its sites and locations are kept, and show again when a workspace admin turns Places back on.
places-off-back = Back to the dashboard
places-missing-title = This place isn’t here
places-missing-body = It may have been deleted, or the link is wrong.
places-section-where = Where it is
places-section-getting-in = How to get in
places-notes-label = Getting in
places-notes-hint = Parking, reception, keys, who to ask. Staff only.
places-notes-add = Add notes about getting in
places-standins = Stand-ins here
places-standin-since = since { $date }
places-standin-for = for { $original }
places-open-tickets = Open tickets
places-assets = Assets
places-assets-all = All
places-assets-by-location = Assets by location
places-assets-empty = Nothing is recorded here.
places-assets-no-location = Not in a location
places-assets-show-all = Show all { $count }
places-fact-client = Client
places-fact-time-zone = Time zone
places-fact-contact = Contact
places-menu = Place actions
places-menu-edit-site = Edit site
places-menu-arrange = Arrange what is inside
places-menu-archive = Archive site
places-menu-restore = Restore site
places-menu-delete-location = Delete location
places-archive-title = Archive { $name }?
places-archive-body = It leaves the tree and the pickers. Its history stays, and it can be restored.
places-site-add-title = Add a place
places-site-edit-title = Edit site
places-site-name = Name
places-site-name-placeholder = Head office
places-site-name-required = Give the place a name.
places-site-address = Address
places-site-street = Street address
places-site-address-hint = Leave the address empty for a place that moves, like a van.
places-site-city = Town or suburb
places-site-region = State or region
places-site-postal-code = Postcode
places-site-country = Country
places-site-residential = This is someone’s home
places-site-residential-hint = A home’s address stays with staff, and is reduced to its suburb if that person’s data is erased.
places-site-resident = Who lives here
places-site-resident-placeholder = Search people
places-site-resident-hint = Erasing this person’s data then finds this home, whatever its address says.
places-homes-foot = { $count ->
        [one] { $count } home doesn’t say who lives there
       *[other] { $count } homes don’t say who lives there
    }
places-homes-all = Show all sites
places-inside-title = Inside { $name }
places-inside-tabs = What to do
places-inside-tab-arrange = Arrange
places-inside-tab-type = Type
places-inside-tab-catalogue = Catalogue
places-inside-tab-assets = From assets
places-inside-none = Nothing inside yet. Add locations by typing them, from the catalogue, or from what assets already say.
places-inside-type-label = Locations inside { $name }
places-inside-type-hint = One per line. Indent a line to put it inside the one above. A pasted list works too.
places-inside-type-placeholder = Level 1
      Reception
      Studio A
    Level 2
places-inside-add = Add locations
places-inside-add-count = { $count ->
        [one] Add 1 location
       *[other] Add { $count } locations
    }
places-inside-added = { $count ->
        [one] Added 1 location.
       *[other] Added { $count } locations.
    }
places-inside-added-reused = Added { $count }. { $reused } were already there.
places-inside-moved-assets = { $count ->
        [one] Moved 1 asset in.
       *[other] Moved { $count } assets in.
    }
places-inside-catalogue-hint = Pick a layout, tick what this place has, and rename anything. Only what you tick is added.
places-inside-catalogue-name = Name for { $name }
places-inside-assets-hint = Locations typed on assets that aren’t at a site yet. Tick the ones inside { $name }.
places-inside-assets-none = Every asset with a typed location is at a site already.
places-inside-assets-move = Move those assets here too
places-inside-assets-move-hint = Only assets that aren’t at a site yet. The text stays on each asset as a note.
places-inside-move-up = Move { $name } up
places-inside-move-down = Move { $name } down
places-inside-move-in = Put { $name } inside the one above
places-inside-move-out = Move { $name } out a level
places-inside-rename = Rename { $name }
places-inside-done = Done
places-inside-delete-title = Delete { $name }?
places-inside-delete-body = Assets and tickets placed here stay at the site. This can’t be undone.
places-inside-delete-body-inside = { $count ->
        [one] The 1 location inside it is deleted too. Assets and tickets placed there stay at the site. This can’t be undone.
       *[other] The { $count } locations inside it are deleted too. Assets and tickets placed there stay at the site. This can’t be undone.
    }
places-timeline = Timeline
places-timeline-filter = Show in the timeline
places-timeline-filter-all = All
places-timeline-filter-moves = Moves
places-timeline-filter-standins = Stand-ins
places-timeline-filter-tickets = Tickets
places-timeline-filter-work = Work
places-timeline-filter-changes = Changes
places-timeline-empty = Nothing has happened here yet.
places-timeline-older = Show older
places-timeline-an-asset = An asset
places-timeline-a-ticket = A ticket
places-timeline-arrived = { $asset } arrived
places-timeline-arrived-from = { $asset } arrived from { $from }
places-timeline-left = { $asset } left
places-timeline-left-for = { $asset } left for { $to }
places-timeline-moved = { $asset } moved
places-timeline-moved-to = { $asset } moved to { $to }
places-timeline-from = from { $from }
places-timeline-work = Work on { $asset }
places-timeline-added = Added to Nosdesk
places-timeline-location-added = { $name } added
places-timeline-archived = Archived
places-timeline-restored = Restored
places-timeline-standin-started = { $standin } standing in for { $original }
places-timeline-standin-ended = { $standin } no longer standing in for { $original }
places-timeline-standin-days = { $count ->
    [one] { $count } day
   *[other] { $count } days
}
places-timeline-edited = Details changed
places-timeline-changed = Changed: { $what }
places-change-name = name
places-change-address = address
places-change-pin = pin
places-change-notes = notes
places-change-code = code
places-change-kind = kind
places-change-status = status
places-change-time-zone = time zone
places-change-residential = home marker
places-change-external-ref = reference
places-change-parent = position
places-catalogue-office = Office
places-catalogue-office-reception = Reception
places-catalogue-office-meeting-room = Meeting room
places-catalogue-office-comms-room = Comms room
places-catalogue-office-store-room = Store room
places-catalogue-office-kitchen = Kitchen
places-catalogue-levels = Building levels
places-catalogue-levels-ground-floor = Ground floor
places-catalogue-levels-level-1 = Level 1
places-catalogue-levels-level-2 = Level 2
places-catalogue-levels-basement = Basement
places-catalogue-school = School
places-catalogue-school-front-office = Front office
places-catalogue-school-block-a = Block A
places-catalogue-school-room-1 = Room 1
places-catalogue-school-room-2 = Room 2
places-catalogue-school-library = Library
places-catalogue-school-hall = Hall
places-catalogue-broadcast = Broadcast
places-catalogue-broadcast-studio-a = Studio A
places-catalogue-broadcast-studio-b = Studio B
places-catalogue-broadcast-control-room = Control room
places-catalogue-broadcast-rack-room = Rack room
places-catalogue-broadcast-edit-suite = Edit suite
places-catalogue-workshop = Workshop
places-catalogue-workshop-bench = Bench
places-catalogue-workshop-loan-shelf = Loan shelf
places-catalogue-workshop-quarantine = Quarantine
places-catalogue-workshop-parts-store = Parts store

# Location 1.2, P10: the place picker, a ticket's place, an asset's place and moves, stand-ins, and the town on My day.
place-picker-aria = Choose a place
place-picker-title = Place
place-picker-back = Back
place-picker-find = Find a place or address
place-picker-find-names = Find a place
place-picker-for = For { $name }
place-picker-address-home = Home
place-picker-address-work = Work
place-picker-address-other = Other address
place-picker-works-at = Works at
place-picker-sites = Sites
place-picker-more-sites = { $count ->
    [one] 1 more site. Type to find it.
   *[other] { $count } more sites. Type to find one.
}
place-picker-more-matches = { $count ->
    [one] 1 more match. Keep typing to narrow it down.
   *[other] { $count } more matches. Keep typing to narrow them down.
}
place-picker-recent = Recent
place-picker-drop-pin = Drop a pin on the map
place-picker-name-this = Name this place
place-picker-search-addresses = Search addresses for “{ $query }”
place-picker-no-match-search = No place called “{ $query }”. Search addresses instead
place-picker-no-match = No place called “{ $query }”.
place-picker-use-typed = Use “{ $query }” as typed
place-picker-addresses = Addresses
place-picker-searching = Searching addresses
place-picker-search-failed = The address search didn’t answer. Try again.
place-picker-search-in = Search in { $country }
place-picker-precision-house = House
place-picker-precision-house-unconfirmed = House, approximate: check the suburb
place-picker-precision-street = Street only, approximate
place-picker-precision-town = Town only, approximate
place-picker-declined-po-box = PO boxes can’t be placed on a map.
place-picker-declined-not-found-pin = No address matches. Check the street, town and postcode, or drop a pin.
place-picker-declined-not-found-plain = No address matches. Check the street, town and postcode.
place-picker-declined-unreadable = That doesn’t read as an address. Try a street, a town and a postcode.
place-picker-declined-country-pin = Address search isn’t available for { $country } yet. Drop a pin instead.
place-picker-declined-country-plain = Address search isn’t available for { $country } yet.
place-picker-declined-country-unnamed-pin = Address search isn’t available for that country yet. Drop a pin instead.
place-picker-declined-country-unnamed-plain = Address search isn’t available for that country yet.
place-picker-declined-country-needed = Which country is it in?
place-picker-declined-off = Address search isn’t turned on here.
place-picker-empty = No places yet. Find a site by name, or add one in Places.
place-picker-empty-sites = No sites yet. Add one in Places, then choose it here.
place-picker-where-at = Where at { $site }?
place-picker-anywhere = Anywhere at { $site }
place-picker-use-place = Use this place
place-picker-pin-title = Drop a pin
place-picker-pin-hint = Move the map to set the spot
place-picker-pin-exact = A pin you set is exact.
place-picker-use-where-i-am = Use where I am
place-picker-locate-failed = Couldn’t find where you are. Move the map instead.
place-picker-dropped-pin = Dropped pin
place-picker-name-title = Name this place
place-picker-name-label = Name
place-picker-name-placeholder = Head office
place-picker-name-why = A name lets you pick it again.
place-picker-name-why-site = An asset’s place needs a name, so it can be found and picked again.
place-picker-name-save = Save
place-picker-name-failed = That place couldn’t be saved. Try again.
ticket-place-heading = Place
ticket-place-add = Add place
ticket-place-change = Change
ticket-place-remove = Remove the place
ticket-place-use = Use for this job
ticket-place-update = Update
ticket-place-keep = Keep
ticket-place-site-moved = { $site } moved on { $date }. Update this job?
ticket-place-the-site = The site
ticket-place-the-requester = the requester
ticket-place-suggested = Suggested: { $name }’s { $kind } address
ticket-place-suggested-plain = Suggested: the requester’s { $kind } address
ticket-place-pin-only = A pin on the map
ticket-place-open-place = Open this place
ticket-place-call = Call { $name }
ticket-place-call-plain = Call
ticket-place-earlier-jobs = { $count ->
    [one] 1 other job here
   *[other] { $count } other jobs here
}
ticket-place-save-failed = The place couldn’t be saved. Try again.
ticket-place-remove-failed = The place couldn’t be removed. Try again.
asset-place-heading = Place
asset-place-move = Move
asset-place-set = Set place
asset-place-none = No place yet
asset-place-away = Away from its usual place
asset-place-away-since = Away from its usual place since { $date }
asset-place-now-at = Now at
asset-place-usually = Usually
asset-place-note = Location as typed
asset-place-standing-in-for = Standing in for
asset-place-is-standing-in = is standing in
asset-move-title = Move { $name }
asset-move-title-many = { $count ->
    [one] Move { $count } asset
   *[other] Move { $count } assets
}
asset-move-bulk-action = { $count ->
    [one] Move { $count } asset
   *[other] Move { $count } assets
}
asset-move-back-many = Move
asset-move-to = To
asset-move-to-placeholder = Choose a place
asset-move-when = When
asset-move-note = Note
asset-move-note-placeholder = Optional
asset-move-usual = This is its usual place from now on
asset-move-usual-many = This is their usual place from now on
asset-move-usual-on = The place becomes where it lives.
asset-move-usual-off = A trip: its usual place stays as it is.
asset-move-usual-on-many = The place becomes where they live.
asset-move-usual-off-many = A trip: their usual places stay as they are.
asset-move-submit = Move
asset-move-failed = That move couldn’t be saved. Try again.
asset-move-already-there = { $name } is already at { $place }.
asset-move-done-many = { $count ->
    [one] { $count } asset moved
   *[other] { $count } assets moved
}
asset-move-done-many-some = { $moved } moved, { $there } already there
asset-standin-something = Something
asset-standin-this-asset = this asset
asset-standin-end = End stand-in
asset-standin-end-title = End the stand-in
asset-standin-end-return-original = Return { $asset } to its usual place
asset-standin-end-return-standin = Send { $standin } back to its usual place
asset-standin-end-hint = Untick a line to leave that one where it is.
asset-standin-end-nothing-to-return = Both stay where they are, as neither has a usual place to go back to.
asset-standin-end-failed = The stand-in couldn’t be ended. Try again.
asset-standin-where-going = Where is it going?
asset-standin-where-going-placeholder = Choose a place, or leave it where it is
asset-standin-where-going-clear = Clear the place
asset-standin-while-away = Stand-in while it’s away
asset-standin-find = Find an asset
asset-standin-none-found = No spare asset matches.
asset-standin-change = Change
asset-standin-describe-instead = Not in Nosdesk? Describe it instead
asset-standin-choose-instead = Choose an asset instead
asset-standin-describe-label = Describe the stand-in
asset-standin-describe-placeholder = Rental from Videocraft, serial 88214
asset-standin-described-hint = One line. It shows on { $asset } and on the place, and has no page of its own.
asset-standin-goes-to = Goes to { $place }, where { $asset } is now.
asset-standin-goes-nowhere = { $asset } has no place yet, so the stand-in stays where it is.
asset-standin-set-status = Mark { $standin } as In service
asset-standin-copy-assignment = Also give it { $asset }’s primary user and groups
asset-standin-return-usual = Return { $asset } to { $place }
asset-standin-return-end = End the stand-in: send { $standin } back to { $place }
asset-standin-return-end-came-from = End the stand-in: send { $standin } back to where it came from
asset-standin-return-end-described = End the stand-in: { $standin }
asset-standin-return-hint = Leave the stand-in unticked to keep { $standin } in place until someone collects it.
asset-standin-timeline-left-for-repair = Left for repair. { $standin } standing in
asset-standin-timeline-returned-ended = Returned to { $place }. Stand-in ended
asset-standin-timeline-ended-returned = Stand-in ended. Returned to { $place }
asset-standin-timeline-became-replacement = Became the replacement for { $original }
asset-standin-timeline-replaced-by-standin = Stand-in ended. { $standin } became the replacement
asset-standin-timeline-cancelled = Stand-in cancelled
asset-standin-timeline-route = { $from } → { $to }
places-timeline-standin-left-for-repair = { $original } left for repair. { $standin } standing in
places-timeline-standin-became-replacement = { $standin } became the replacement for { $original }
# P10, My day town line: no new keys. The Maps control and the row menu reuse location-map-open-in-maps.
# End of location 1.2, P10.

# Location 1.2: the ticket card's suggestions (where the requester works, their
# client's only site) and the home marker on an address or a pin.
ticket-place-suggested-work = Suggested: where { $name } works
ticket-place-suggested-work-plain = Suggested: where the requester works
ticket-place-suggested-client-site = Suggested: { $client }’s only site
ticket-place-suggested-client-site-plain = Suggested: their client’s only site
ticket-place-home = This is someone’s home
ticket-place-home-hint = Only staff see this address. If the requester’s data is erased, a home is reduced to its suburb. A business is kept, unless it is also their home address.
ticket-place-marker-failed = The place couldn’t be marked. Try again.
# End of location 1.2, card suggestions and home marker.

# Location 1.2: where someone works, on a person's page, in the people list
# and in the people import.
user-work-title = Work
user-work-site-title = Works at
user-work-site-placeholder = Choose a site
user-work-site-clear = Clear where they work
user-work-site-none = Not set
user-work-site-hint = Their tickets suggest this place first.
user-work-site-archived = This site is archived. It stays here, and their tickets no longer suggest it.
user-work-site-save-failed = Where they work couldn't be saved. Try again.
user-mgmt-column-works-at = Works at
import-field-users-works-at = Works at
# End of location 1.2, where someone works.

# Clients: the organisations a workspace serves, their page and their domains, and the client on a person, a site, an asset and a ticket (location 1.2, P15).
nav-clients = Clients
route-title-clients = Clients
route-title-client-view = Client
search-entity-type-clients = Clients
clients-title = Clients
clients-add = Add client
clients-find = Find a client
clients-find-none = No client called “{ $query }”.
clients-empty-title = No clients yet
clients-empty-body = A client is an organisation you do the work for. Its name goes on its sites, its people, its assets and its tickets, so you can see everything of theirs in one place and tell two clients’ “Head office” apart.
clients-first-note = Once you add a client, requesters see only their own client’s sites. Sites that belong to no client are then seen by staff only.
clients-col-name = Name
clients-col-sites = Sites
clients-col-people = People
clients-col-assets = Assets
clients-col-open-tickets = Open tickets
clients-count-sites = { $count ->
        [one] 1 site
       *[other] { $count } sites
    }
clients-count-people = { $count ->
        [one] 1 person
       *[other] { $count } people
    }
clients-holds-nothing = Nothing yet
clients-holds-nothing-long = Nothing carries this client’s name yet. Give it a site, people, assets or tickets.
clients-show-archived = { $count ->
        [one] Show 1 archived client
       *[other] Show { $count } archived clients
    }
clients-hide-archived = Hide archived clients
clients-show-all = Show all { $count }
clients-save-failed = That change couldn’t be saved. Try again.
clients-form-add-title = Add a client
clients-form-edit-title = Edit client
clients-form-name = Name
clients-form-name-placeholder = Acme Freight
clients-form-name-required = Give the client a name.
clients-form-name-taken = Another client already has that name.
clients-form-code = Code
clients-form-code-hint = A short name for lists, such as ACME. Optional.
clients-form-code-taken = Another client already has that code.
clients-form-notes = Notes
clients-form-notes-hint = For staff only: contracts, who to call, anything worth knowing.
clients-notes-add = Add notes about this client
clients-archived-note = Archived. Its sites, people, assets and tickets keep its name, but it’s left out of pickers and its domains bring no one new in.
clients-menu = Client actions
clients-menu-edit = Edit details
clients-menu-domains = Edit domains
clients-menu-archive = Archive
clients-menu-restore = Restore
clients-archive-title = Archive { $name }?
clients-archive-body = It leaves pickers and search. Everything that carries its name keeps it, and its domains bring no one new in. You can restore it later.
clients-missing-title = This client isn’t here
clients-missing-body = It may have been removed, or you may not have access to it.
clients-sites = Sites
clients-sites-empty = No sites yet.
clients-add-site = Add a site
clients-people = People
clients-people-source-domain = { $count ->
        [one] 1 joined by their email domain
       *[other] { $count } joined by their email domain
    }
clients-people-source-manual = { $count ->
        [one] 1 added by staff
       *[other] { $count } added by staff
    }
clients-people-source-import = { $count ->
        [one] 1 from an import
       *[other] { $count } from an import
    }
clients-people-source-directory = { $count ->
        [one] 1 from the directory
       *[other] { $count } from the directory
    }
clients-fact-code = Code
clients-fact-external-ref = External reference
clients-fact-source = Came from
clients-fact-source-import = An import
clients-fact-added = Added
clients-picker-none = No client
clients-picker-archived = { $name } (archived)
clients-picker-find = Find a client
clients-picker-no-match = No client matches.
clients-domains-heading = Domains
clients-domains-add-short = Add
clients-domains-rule = People with a verified address at these domains join automatically.
clients-domains-empty = Add the client’s email domains, and people with a verified address at them join the client automatically.
clients-domains-title = Domains for { $client }
clients-domains-explain = People whose email address is at one of these domains join { $client }, once that address is verified here: they signed in with it, answered an email sent to it, or your sign-in provider or directory vouches for it. Until then they wait, and join as soon as it is. Nobody already in another client is moved.
clients-domains-archived = { $client } is archived, so its domains bring no one in until it’s restored.
clients-domains-add-label = Add a domain
clients-domains-add-placeholder = example.com
clients-domains-add = Add
clients-domains-remove = Remove { $domain }
clients-domains-none = No domains. People join this client only when staff add them.
clients-domains-not-a-domain = “{ $domain }” isn’t a domain.
clients-domains-check-failed = Couldn’t check that change. Try again.
clients-domains-joining = { $count ->
        [one] 1 person joins { $client } now
       *[other] { $count } people join { $client } now
    }
clients-domains-waiting = { $count ->
        [one] 1 joins once their address is verified
       *[other] { $count } join once their address is verified
    }
clients-domains-elsewhere = { $count ->
        [one] 1 stays in another client
       *[other] { $count } stay in another client
    }
clients-domains-nobody-yet = Nobody here has an address at it yet.
clients-domains-leaving = { $count ->
        [one] 1 person who joined by { $domains } leaves { $client }.
       *[other] { $count } people who joined by { $domains } leave { $client }.
    }
clients-domains-removed-nobody = Nobody joined by { $domains }, so nobody leaves.
clients-domains-joined = { $count ->
        [one] 1 person joined { $client }.
       *[other] { $count } people joined { $client }.
    }
clients-domains-left = { $count ->
        [one] 1 person left { $client }.
       *[other] { $count } people left { $client }.
    }
places-our-places = Our places
places-client-label = Client
places-client-no-sites = No sites yet
places-add-client = Add a client
places-site-client = Client
places-site-client-hint = Whose site it is. A requester sees the sites of their own client.
user-client-title = Client
user-client-hint = Which client this person belongs to here. They can also join by their verified email domain.
user-client-set-by-hand = Set by hand: they stay in { $client } whatever their email domain.
asset-client-heading = Client
asset-client-none = Our own
asset-client-hint = Whose equipment it is, wherever it stands.
asset-client-save-failed = The client couldn’t be saved. Try again.
asset-move-client-hint = Filled in from the site the first time it gets a place. Later moves leave it alone.
ticket-detail-prop-client = Client
admin-rule-conditions-field-ticket-client = Client
admin-rule-conditions-field-ticket-requester-client = Requester’s client
admin-rule-conditions-field-ticket-client-id = Client
# End of location 1.2, P15.

# Location 1.2, P12: the map surfaces. The map under a person's address, and My day beside its map.
user-addresses-show-map = Show map
user-addresses-hide-map = Hide map
user-addresses-not-placed = Couldn’t place this address on the map.
user-addresses-drop-pin = Drop a pin
user-addresses-pin-failed = That pin couldn’t be saved. Try again.
plan-day-show-map = Show the day on a map
plan-day-show-list = Show the day as a list only
plan-day-map-label = The day’s jobs, numbered in the day’s order
plan-row-pin = Pin { $order } on the map
job-place-suggested = Suggested: { $place }
location-map-pin-suggested = { $name }, suggested
places-job-suggested = Suggested. Open the ticket to use it.
plan-day-map-unplaced =
    { $count ->
        [one] 1 job has no pin on the map.
       *[other] { $count } jobs have no pin on the map.
    }
# End of location 1.2, P12.
# Location 1.2, P21: the map credits page and Admin > Places. The credits
# themselves are legal wording and stay in English in the code (M8).
location-map-credits-link = Credits
route-title-place-credits = Map credits
route-title-admin-places = Places
admin-nav-places-title = Places
admin-nav-places-description = The map, address search and their credits
place-credits-map-heading = The map
place-credits-map-data = Map data
place-credits-basemap = Base map
place-credits-landcover = Land cover
place-credits-renderer = Drawn by
place-credits-tiles-from = Tiles from
place-credits-map-tiles = Map tiles
place-credits-maps-off = Maps are off on this server.
place-credits-tiles-off = Not set up on this server.
place-credits-archive = Archive { $version }
place-credits-packs-heading = Address search
place-credits-no-packs = This server has no address packs.
place-credits-pack-no-notice = No notice came with this pack.
place-credits-pack-sources = All sources
place-credits-privacy-heading = Privacy
place-credits-privacy-tiles = Each map loads its tiles from { $host }, which sees your IP address and the area on screen. No address, name or ticket is sent.
place-credits-privacy-tile-logs = Its logs keep no tile paths.
place-credits-privacy-policy = Nosdesk privacy policy
place-credits-privacy-search = Runs on this server. Addresses aren't sent anywhere.
place-credits-privacy-open-in-maps = Sends the address to Apple Maps or Google Maps only when you choose it.
admin-places-title = Places
admin-places-description = The map, address search and their credits.
admin-places-workspace-heading = This workspace
admin-places-map = Map
admin-places-map-on-desc = On. Maps load tiles from { $host }, and this server places addresses, sites and open jobs.
admin-places-map-on-no-tiles-desc = On. This server places addresses, sites and open jobs.
admin-places-map-off-desc = Off. No maps, no address search and no tile requests.
admin-places-map-not-offered = Not available: maps are off on this server.
admin-places-area = Places in the sidebar
admin-places-area-desc = Tucked away moves it under More. Places work either way.
admin-places-area-shown = Shown
admin-places-area-tucked = Tucked away
admin-places-country = Default country
admin-places-country-from-regional = From the workspace's regional settings
admin-places-country-change = Change in regional settings
admin-places-country-from-locale = From the workspace's language
admin-places-country-from-only = The only country with an address pack
admin-places-country-not-covered = This server has no address pack for it
admin-places-country-none = None
admin-places-country-none-desc = An address with no country asks which country to search.
admin-places-feature-error = That change couldn't be saved. Try again.
admin-places-server-heading = This server
admin-places-server-maps = Maps
admin-places-on = On
admin-places-off = Off
admin-places-not-read = Not read while maps are off
admin-places-server-tiles = Map tiles
admin-places-tiles-off = Not set up: no maps are drawn
admin-places-server-archive = Tile archive
admin-places-server-packs = Address packs
admin-places-packs-folder-unset = No packs folder set
admin-places-packs-folder-unreadable = The packs folder can't be read
admin-places-packs-none = No packs in the folder
admin-places-packs-count =
    { $packs ->
        [one] 1 pack
       *[other] { $packs } packs
    } for { $countries ->
        [one] 1 country
       *[other] { $countries } countries
    }
admin-places-hint-enabled = Set it to true to draw maps and search addresses.
admin-places-hint-tile-base = Unset means https://maps.nosdesk.com. Blank turns tiles off.
admin-places-hint-archive = Set it only to move to a newer archive on the tile host.
admin-places-hint-packs = A folder of .pack files, each with its .NOTICE.txt beside it.
admin-places-server-privacy = Privacy
admin-places-privacy-tiles = Tile requests go to { $host }, which sees each viewer's IP address and the area on screen.
admin-places-restart = These are set in the server's environment and read when it starts. Restart it after a change.
admin-places-packs-heading = Address packs
admin-places-credits-link = Credits and notices
admin-places-pack-licence-in-notice = Licence in its notice
admin-places-pack-no-notice = No notice. Add { $file } beside the pack.
admin-places-packs-empty = No packs, so addresses aren't searched.
admin-places-skipped-unreviewed = Not searched: its sources haven't been cleared for use.
admin-places-skipped-unreadable = Not searched: this version of Nosdesk can't read it.
admin-places-backfill-heading = Placed on the map
admin-places-backfill-addresses = People's addresses
admin-places-backfill-sites = Sites
admin-places-backfill-jobs = Open jobs
admin-places-backfill-status = Background search
admin-places-backfill-none = None to place
admin-places-backfill-placed = { $count } placed
admin-places-backfill-waiting = { $count } waiting
admin-places-backfill-not-found = { $count } not found
admin-places-backfill-walking = Searching now
admin-places-backfill-walked = Last searched { $at }
admin-places-backfill-not-walked = Not searched yet
admin-places-retry = Search again
admin-places-retry-desc =
    { $count ->
        [one] Searches the packs again for the 1 place not found, as after adding a pack.
       *[other] Searches the packs again for the { $count } places not found, as after adding a pack.
    }
admin-places-retried =
    { $count ->
        [one] 1 place will be searched again within a minute.
       *[other] { $count } places will be searched again within a minute.
    }
admin-places-retry-error = The search couldn't be started. Try again.
admin-places-map-on-title = Turn the map on?
admin-places-map-on-message = This server places the workspace's addresses, sites and open jobs on the map. Maps load tiles from { $host }, which sees each viewer's IP address and the area on screen.
admin-places-map-on-message-no-tiles = This server places the workspace's addresses, sites and open jobs on the map.
admin-places-map-on-confirm = Turn on
admin-places-map-off-title = Turn the map off?
admin-places-map-off-message = Maps and address search stop for this workspace. Pins already placed are kept, and hidden.
admin-places-map-off-confirm = Turn off
# End of location 1.2, P21.

# Location 1.2: the typed locations assets carried before places, sorted into
# sites and locations from Places, and the sites export beside the import.
places-empty-typed = Your assets already say where they are, in words: { $names ->
        [one] 1 location
       *[other] { $names } locations
    } across { $assets ->
        [one] 1 asset
       *[other] { $assets } assets
    }. Sort them into sites and locations, and they show here.
places-typed-sort = Sort typed locations
places-typed-foot = { $count ->
        [one] 1 typed location to sort
       *[other] { $count } typed locations to sort
    }
places-typed-title = Typed locations
places-typed-hint = Assets that aren’t at a site yet, by the location typed on them. Put names inside a site, or make one a site of its own. The assets move there, and the typed text stays on each asset as a note.
places-typed-none = Everything is sorted. Each asset with a typed location is at a site.
places-typed-put-inside = Put inside a site
places-typed-put-inside-count = { $count ->
        [one] Put 1 inside a site
       *[other] Put { $count } inside a site
    }
places-typed-make-site = Make it a site
places-typed-leave-hint = Tick one name to make it a site. Anything you leave keeps its typed text and stays on this list.
places-typed-site-title = Make “{ $text }” a site
places-typed-site-hint = { $count ->
        [one] 1 asset says “{ $text }”. It moves to the new site, which becomes its usual place.
       *[other] { $count } assets say “{ $text }”. They move to the new site, which becomes their usual place.
    }
places-typed-address-add = Add an address (optional)
places-typed-address-clear = Remove the address
places-typed-address-hint = Leave it empty for a place with no fixed address. You can add one later.
places-typed-name-taken = Another site already has that name. Give this one another, or go back and move its assets to that site.
places-typed-back = Back
places-typed-make-site-save = Make site
places-typed-done-inside = { $count ->
        [0] Added to { $place }. No asset needed moving.
        [one] Added to { $place }, and moved 1 asset there.
       *[other] Added to { $place }, and moved { $count } assets there.
    }
places-typed-done-site = { $count ->
        [0] Made { $site } a site. No asset needed moving.
        [one] Made { $site } a site, and moved 1 asset there.
       *[other] Made { $site } a site, and moved { $count } assets there.
    }
places-typed-move-to = Move to { $site }
places-typed-done-move = { $count ->
        [0] No asset needed moving to { $site }.
        [one] Moved 1 asset to { $site }.
       *[other] Moved { $count } assets to { $site }.
    }
place-picker-find-address = Search for an address
place-picker-type-address = Type the address
place-picker-empty-address = Type the address to keep it as written.
import-export-sites = Export sites
import-export-sites-help = Or start from the sites you have: Export sites saves them in these columns, to edit and import back.
import-export-sites-failed = The sites couldn’t be exported. Try again.
# End of location 1.2, typed locations and the sites export.

## Erasing a person: a workspace's contact, erased by its admins. Copy says
## "unlinked", never "anonymised": what they wrote stays, with no name on it.
person-erased = Erased person
# Someone a requester may not know of, named in a reply they can read.
person-unseen = Someone
person-erasure-action-title = Erase { $name }
person-erasure-action-description = Their name, addresses, photo, sign-ins and settings go now, with no grace period and no undo. Their comments and attachments stay, unlinked from them.
person-erasure-button = Erase
person-erasure-refused-held = This person is on hold. Release the hold to erase them.
person-erasure-refused-account = This person has a Nosdesk account beyond this workspace, so they can't be erased here yet.
person-erasure-refused-named-elsewhere = Another workspace's records name this person, so they can't be erased here yet.
person-erasure-refused-absorbed = This contact was merged into an account.
person-erasure-refused-already-erased = This person was erased already.
person-erasure-hold-off = No hold. A hold stops anyone erasing this person, for a dispute or a legal matter.
person-erasure-hold-on = On hold: { $reason }
person-erasure-hold-place = Place hold
person-erasure-hold-release = Release hold
person-erasure-hold-reason = Why they're held
person-erasure-hold-failed = The hold couldn't be changed
person-erasure-done = Person erased
person-erasure-failed = The person couldn't be erased
person-erasure-modal-title = Erase this person?
person-erasure-modal-warning = { $name } is erased as soon as you confirm. This can't be undone.
person-erasure-modal-removes = This removes:
person-erasure-modal-keeps = This keeps, unlinked from them and shown as "Erased person":
person-erasure-item-identity = Their name, photo, settings and { $addresses ->
    [one] { $addresses } address
   *[other] { $addresses } addresses
}
person-erasure-item-sessions = Their sign-ins ({ $sessions ->
    [one] { $sessions } session
   *[other] { $sessions } sessions
})
person-erasure-item-tickets-deleted = { $count ->
    [one] { $count } ticket they requested
   *[other] { $count } tickets they requested
} (this workspace deletes them)
person-erasure-item-comments = { $comments ->
    [one] { $comments } comment
   *[other] { $comments } comments
} and { $attachments ->
    [one] { $attachments } attachment
   *[other] { $attachments } attachments
}
person-erasure-item-tickets-kept = { $count ->
    [one] { $count } ticket they requested
   *[other] { $count } tickets they requested
}
person-erasure-open-tickets-kept = { $count ->
    [one] { $count } ticket they requested is still open. It stays open with "Erased person" as the requester, and can't be answered by email.
   *[other] { $count } tickets they requested are still open. They stay open with "Erased person" as the requester, and can't be answered by email.
}
person-erasure-open-tickets-deleted = { $count ->
    [one] { $count } ticket they requested is still open. It is deleted with the others.
   *[other] { $count } tickets they requested are still open. They are deleted with the others.
}
person-erasure-cancel = Cancel
person-erasure-confirm = Erase now

admin-nav-erasures-title = Erasures
admin-nav-erasures-description = People erased from this workspace, each with a certificate, and what an erasure does with their tickets
route-title-admin-erasures = Erasures
erasures-title = Erasures
erasures-description = Each erasure keeps a certificate of what was removed and what stays unlinked. Certificates hold counts, not names.
erasures-settings-tickets-label = Tickets the person requested
erasures-settings-tickets-keep = Keep, unlinked
erasures-settings-tickets-delete = Delete
erasures-settings-tickets-keep-hint = The tickets stay, with "Erased person" as their requester.
erasures-settings-tickets-delete-hint = The tickets are deleted with their comments and files, open ones included.
erasures-settings-save = Save
erasures-settings-saved = Erasure settings saved
erasures-settings-save-failed = Erasure settings couldn't be saved
erasures-list-title = Erased people
erasures-list-empty = Nobody has been erased from this workspace.
erasures-actor-retention = Retention purge
erasures-certificate = Certificate
erasures-certificate-erased = Erased
erasures-certificate-kept = Kept
erasures-certificate-not-yet = Not erased yet
erasures-certificate-not-yet-hint = A later update to erasure removes these.
erasures-certificate-not-reached = Out of reach
erasures-item-person-record = Person record
erasures-item-addresses = Addresses ({ $count })
erasures-item-identity-records = Identity records ({ $count })
erasures-item-activity-records = Activity records ({ $count })
erasures-item-sessions = Sessions ({ $count })
erasures-item-photos = Photos ({ $count })
erasures-item-requested-tickets = Requested tickets ({ $count })
erasures-item-comments = Comments ({ $count })
erasures-item-attachments = Attachments ({ $count })
erasures-item-change-history = Change history
erasures-item-mail-copies = Mail copies
erasures-item-mail-records = Mail records ({ $count })
erasures-item-original-messages = Original messages ({ $count })
erasures-item-notifications = Notifications ({ $count })
erasures-item-searches = Searches ({ $count })
erasures-item-homes = Homes, cut to their suburb ({ $count })
erasures-item-home-addresses-on-tickets = Home addresses on tickets, cut to their suburb ({ $count })
erasures-item-mail-suppressions = Mail suppressions ({ $count })
erasures-reason-content-unlinked = what they wrote stays, unlinked
erasures-reason-workspace-setting = kept, as the workspace's setting says
erasures-reason-suppression-hashed = the address stays blocked, kept only as a keyed hash
erasures-not-reached-mail-already-delivered = Mail already delivered to other people
erasures-not-reached-webhook-receivers = Copies a webhook already sent elsewhere
erasures-not-reached-downloaded-exports = Exports someone already downloaded
erasures-not-reached-backups = Backups, until they age out

## Settings: the registry's groups, and Regional settings.
settings-group-workspace = Workspace
settings-group-people = People
settings-group-tickets = Tickets
settings-group-email = Email and notifications
settings-group-portal = Portal
settings-group-assets = Assets
settings-group-data = Data and integrations
settings-group-server = Server
settings-group-account = Nosdesk account
admin-nav-regional-title = Regional settings
admin-nav-regional-description = Time zone, country, language and currency
admin-nav-team-title = Team
admin-nav-team-description = Staff in this workspace and their roles
route-title-admin-regional = Regional settings
admin-regional-title = Regional settings
admin-regional-description = The time zone, country, language and currency this workspace works in.
admin-regional-heading = Region
admin-regional-never-set = Never set. These are the values Nosdesk started with.
admin-regional-time-zone = Time zone
admin-regional-country = Country
admin-regional-language = Language
admin-regional-currency = Currency
admin-regional-not-set = Not set
admin-regional-change = Change
admin-regional-done = Done
admin-regional-currency-follow = The country's currency
admin-regional-country-follow = From the language
admin-regional-effect-time-zone = A due date with no time ends at midnight in this time zone. { $count ->
    [0] No open tickets have one.
    [one] 1 open ticket has one.
   *[other] { $count } open tickets have one.
}
admin-regional-effect-sla = SLA hours use their own calendar: { $name }, { $zone }.
admin-regional-effect-sla-link = SLA settings
admin-regional-effect-language = Used for mail to people who have not chosen a language, and for new staff until they choose.
admin-regional-effect-currency = Used for a cost entered with no currency.
admin-regional-save = Save
admin-regional-saved = Regional settings saved
admin-regional-save-error = Regional settings were not saved
admin-regional-load-error = Regional settings could not be loaded
money-currency-pick = Currency
money-currency-pick-hint = This workspace has no currency yet. An admin can set one in Regional settings.
money-currency-needed = Choose the currency this amount is in

# Exchange rates: an approximate total in the reader's currency, display only.
exchange-rates-about = about { $amount }
exchange-rates-about-dated = about { $amount } at rates of { $date }
exchange-rates-about-stale = about { $amount } at rates of { $date }, not updated since
exchange-rates-about-not-counting = { $about }, not counting { $missing } (no rate)
admin-exchange-rates-heading = Exchange rates
admin-exchange-rates-source = Convert totals with
admin-exchange-rates-source-off = No rates
admin-exchange-rates-source-ecb = European Central Bank daily rates
admin-exchange-rates-source-ecb-owner-only = Only the server's owner can choose these, since the whole server fetches them
admin-exchange-rates-source-manual = Only rates entered here
admin-exchange-rates-effect-off = Totals list each currency on its own. Nothing is fetched.
admin-exchange-rates-effect-manual = Totals in other currencies also show an approximate total, using only the rates entered here. Nothing is fetched.
admin-exchange-rates-effect-ecb = Totals in other currencies also show an approximate total. Nosdesk fetches the public reference rates once a day and sends nothing about this workspace. Latest rates: { $date }.
admin-exchange-rates-effect-ecb-pending = Totals in other currencies also show an approximate total. Nosdesk fetches the public reference rates once a day and sends nothing about this workspace. The first fetch runs within the hour.
admin-exchange-rates-manual-heading = Rates entered here
admin-exchange-rates-manual-wins = A rate entered here is used instead of the reference rate for the same two currencies.
admin-exchange-rates-manual-only = Totals convert only between currencies that have a rate here.
admin-exchange-rates-pair = 1 { $base } = { $rate } { $quote }
admin-exchange-rates-remove = Remove
admin-exchange-rates-currency = Currency
admin-exchange-rates-rate = Rate in { $quote }
admin-exchange-rates-rate-placeholder = 1.52
admin-exchange-rates-add = Add rate
admin-exchange-rates-needs-currency = Set the workspace currency above to enter rates.
admin-exchange-rates-saved = Exchange rates saved
admin-exchange-rates-rate-saved = Rate saved
admin-exchange-rates-rate-removed = Rate removed
admin-exchange-rates-save-error = Exchange rates were not saved
admin-exchange-rates-source-default = This server's default ({ $source })
admin-exchange-rates-effect-ecb-stale = Totals in other currencies also show an approximate total. Nosdesk fetches the public reference rates once a day and sends nothing about this workspace. Latest rates: { $date }, not updated since.

## Setup: how the workspace is set up, as label and value rows, each with a
## way in. Values name themselves (an address, a name, a count).
admin-nav-setup-title = Setup
nav-setup = Setup
ticket-list-first-turn-on-form = Turn on the request form
onboarding-progress-second-factor-title = Next, your second factor
onboarding-progress-second-factor-subtitle = Your administrator account is created. Set up a second factor to sign in.
admin-nav-setup-description = How the workspace is set up, at a glance
route-title-admin-setup = Setup
setup-title = Setup
setup-load-error = Setup couldn't be loaded. Try again in a moment.
setup-switching = Coming from another helpdesk?
setup-switching-link = Bring it with you.
setup-checked = Checked { $when }
setup-email-title = Email
setup-email-write-to = Customers write to
setup-email-no-address = No address set up yet
setup-email-sent-from = Replies are sent from
setup-email-no-sender = No sending address yet, so replies wait
setup-email-new-mail = New requests wait in
setup-email-new-mail-triage = Triage, unassigned
setup-email-new-mail-triage-team = Owners and admins are told. Whoever picks one up assigns it.
setup-email-new-mail-triage-solo = You're told about each one.
setup-email-route-link = Route requests automatically
setup-email-new-requests = New requests
setup-email-new-mail-rules = Routed by { $count ->
    [one] a rule
   *[other] { $count } rules
}. Anything they don't assign waits in Triage.
setup-email-rule-failed = { $rule } couldn't assign { $count ->
    [one] a request
   *[other] { $count } requests
} in the last week: { $reason }
setup-email-rule-failed-no-team-member = the team has no one who can work tickets.
setup-email-rule-failed-ineligible = the person it names can't be assigned tickets.
setup-email-rule-failed-other = Rule activity says why.
setup-email-rule-trying-out = Trying out { $rule }: it records what it would do and assigns nothing.
setup-email-routing-undo = Turn a rule off and new requests wait in Triage again.
setup-email-nothing-yet = Nothing has arrived yet.
setup-email-not-set-up = No mail can arrive yet.
setup-email-last-message = Last message { $when }.
setup-email-last-reply = Last reply sent { $when }.
setup-notifications-title = Notifications
setup-notifications-new-requests = New requests reach owners and admins
setup-notifications-by-push = on their phone
setup-notifications-by-email = by email
setup-notifications-by-in-app = inside Nosdesk
setup-notifications-nobody = Nobody is told
setup-app-title = Mobile app
setup-app-in-use = In use on this phone
setup-app-none = Not installed on a phone
setup-app-installed = Installed on { $phones }
setup-app-iphone = an iPhone
setup-app-android = an Android phone
setup-team-title = Team
setup-team-only = { $name } only
setup-team-staff = { $count ->
    [one] 1 staff member
   *[other] { $count } staff
}
setup-team-with-invites = { $team }, { $count ->
    [one] 1 invite
   *[other] { $count } invites
} waiting since { $since }
setup-regional-title = Region
setup-regional-never-set = { $values }. Never confirmed
setup-features-title = Features
setup-features-sla-on = SLA timing on
setup-features-sla-off = SLA timing off
setup-features-all-shown = All features shown, { $sla }
setup-features-tucked = { $names } tucked away, { $sla }
setup-feature-projects = Projects
setup-feature-assets = Assets
setup-feature-docs = Documentation
setup-feature-sizes = Sizes
setup-feature-recurrence = Repeating tickets
setup-feature-costs = Costs
setup-form-title = Request form
setup-form-off = Public form off
setup-form-on = On, open to anyone with the link
setup-form-on-confirmed = On, senders confirm their address first
setup-sign-in-title = Portal sign-in
setup-sign-in-email-link = Email link
setup-sign-in-with = Email link and { $providers }
setup-imports-title = Bring your data
setup-imports-none = Nothing imported
setup-imports-done = { $count ->
    [one] 1 import
   *[other] { $count } imports
}, the last on { $last }

## Setup flow: a new staff member's essentials, once, on first sign-in
## (docs/plans/onboarding-1.2/10-setup-flow.md). Every step can be left for
## later; Finish setting up in Settings lists what is still open.

route-title-setup-flow = Set up Nosdesk
setup-flow-back = Back
setup-flow-skip = Skip setup
setup-flow-continue = Continue
setup-flow-later = Set up later in Settings
setup-flow-start = Start using Nosdesk
setup-flow-done = Done
setup-flow-copy = Copy
setup-flow-copied = Copied
setup-flow-save-failed = That didn't save. Try again, or set it up later in Settings.

setup-flow-language-title = Language and time
setup-flow-language-body = Nosdesk shows dates, due times and reminders in your time zone, in your language.

setup-flow-look-title = Choose a look
setup-flow-look-body = Follow your device, or pick light or dark. There are more themes and a text size setting in Settings.

setup-flow-notifications-title = Hear about new requests
setup-flow-notifications-body = Let this browser tell you when a request arrives or someone needs you, even when Nosdesk isn't the tab you're on.
setup-flow-notifications-pending = Turn on notifications so a new request reaches you
setup-flow-notifications-title-agent = Hear when you're needed
setup-flow-notifications-body-agent = Let this browser tell you when a ticket is assigned to you or someone needs you, even when Nosdesk isn't the tab you're on.
setup-flow-notifications-pending-agent = Turn on notifications so your tickets reach you
setup-flow-notifications-allow = Allow notifications
setup-flow-notifications-on = Notifications are on in this browser.
setup-flow-notifications-blocked = This browser is blocking Nosdesk's notifications. You can allow them in the browser's site settings.
setup-flow-notifications-anyway = The bell and email reach you either way. You choose what interrupts you, and for what, in Settings.

setup-flow-phone-title = Nosdesk on your phone
setup-flow-phone-body = Answer requests, add photos from a job and get notified on the go.
setup-flow-phone-pending = Get the app on your phone
setup-flow-phone-app-store = App Store
setup-flow-phone-play-store = Google Play
setup-flow-phone-qr-alt = QR code for { $store }
setup-flow-phone-server = Server address
setup-flow-phone-server-note = Type this into the app when it asks which Nosdesk to sign in to.

setup-flow-requests-title = Where requests arrive
setup-flow-requests-body = Customers email this address and each message becomes a ticket. Try it: send yourself one.
setup-flow-requests-pending = Send yourself a first ticket
setup-flow-requests-pending-no-address = Choose where customers email you
setup-flow-requests-body-no-address = Customers email your support address and each message becomes a ticket. Connect a mailbox or forward one, and requests start arriving.
setup-flow-requests-address = Your support address
setup-flow-requests-send-yourself = Send yourself a ticket
setup-flow-requests-send-yourself-note = It opens your mail app. Your message arrives as a ticket from you.
setup-flow-requests-no-address = No address receives mail yet. You can connect a mailbox or forward one from Setup at any time.
setup-flow-requests-form-on = People can also ask through your request form, which is on.
setup-flow-requests-form-off = A request form people can fill in without an account is ready when you want it. It's off for now.
setup-flow-requests-write = A request that arrives some other way, by phone or in person, you write as a ticket yourself.

setup-flow-team-title = Your team
setup-flow-team-body = Invite the people who answer requests with you. They get an email to set their password.
setup-flow-team-pending = Invite your team
setup-flow-team-name = Name
setup-flow-team-email = Email
setup-flow-team-invite = Send invite
setup-flow-team-invited = Invited { $name } ({ $email })
setup-flow-team-failed = The invite didn't send.
setup-flow-team-note = Everyone you invite here joins as staff. You can change roles and add groups on People.

setup-flow-bring-data-title = Coming from somewhere else?
setup-flow-bring-data-body = Bring your people, devices and history with you, now or whenever you're ready.
setup-flow-bring-data-sheet = A spreadsheet
setup-flow-bring-data-sheet-note = People, assets or tickets from a CSV or Excel file
setup-flow-bring-data-entra = Microsoft Entra ID
setup-flow-bring-data-entra-note = Users, groups and devices from your Microsoft tenant
setup-flow-bring-data-nosdesk = Another Nosdesk
setup-flow-bring-data-nosdesk-note = A whole workspace, from its export
setup-flow-bring-data-fresh = I'm starting fresh

setup-flow-areas-title = Your helpdesk
setup-flow-areas-body = Here's what's in it. Everything stays in the sidebar, so it's there when you need it.
setup-flow-areas-body-set-up = Your team has already set up this workspace. Here's what's in it, and it all stays in the sidebar for when you need it.
setup-flow-areas-home = Your day: what needs you, what's due and what's new
setup-flow-areas-tickets = Every request, from email, the form or written in
setup-flow-areas-projects = Bigger pieces of work, broken into tickets
setup-flow-areas-assets = Devices and equipment, who has them and where
setup-flow-areas-people = Your customers and your team
setup-flow-areas-docs = Guides for your team and answers for your customers

settings-finish-setting-up = Finish setting up
settings-finish-see-setup = See everything on Setup
## Home as the welcome: a workspace that has never had a ticket.
home-welcome-tickets = Tickets
home-welcome-send-title = Send yourself the first ticket
home-welcome-send-body = Email { $address } from your own address. It arrives here as the workspace's first ticket, asked by you.
home-welcome-send-body-no-reply = Email { $address } from your own address. It arrives here as the workspace's first ticket, asked by you. Replies to customers stay inside Nosdesk until outgoing mail is set up.
home-welcome-send-action = Email { $address }
home-welcome-copy-address = Copy address
home-welcome-copy-link = Copy link
home-welcome-copied = Copied
home-welcome-write-instead = Write the ticket here instead
home-welcome-send-instead = Send it by email instead
home-welcome-set-up-sending = Set up outgoing mail
home-welcome-write-body-admin = This workspace has no mailbox yet, so the first ticket is written here. Once a mailbox is connected, mail sent to it arrives as tickets.
home-welcome-write-body = Write down a request that reached you another way, by phone or in person.
home-welcome-title-placeholder = What does someone need?
home-welcome-write-opens = Opens on its own page, asked by
home-welcome-create = Create ticket
home-welcome-untitled = Untitled ticket
home-welcome-arrived = Ticket #{ $number } is here
home-welcome-arrived-reply = Open it to reply. A reply to a customer is emailed to them; an internal note stays inside Nosdesk.
home-welcome-arrived-reply-inside = Open it to reply. Until outgoing mail is set up, replies stay inside Nosdesk.
home-welcome-ways = Ways a ticket arrives
home-welcome-way-email = By email to
home-welcome-way-email-none = No address yet
home-welcome-email-none = Nosdesk reads no mailbox for this workspace yet.
home-welcome-email-waiting = Receiving.
home-welcome-connect-mailbox = Connect a mailbox
home-welcome-own-address = Use an address at your own domain
home-welcome-way-form = Through the request form at
home-welcome-form-open = Open to anyone with the link.
home-welcome-form-closed = Closed. Nobody can send a request through it.
home-welcome-form-open-action = Open the form
home-welcome-form-close = Close the form
home-welcome-form-error = The request form was not changed
home-welcome-way-import = From a spreadsheet
home-welcome-way-import-what = Tickets, people and assets from a .csv or .xlsx file
home-welcome-way-import-quiet = Brought in quietly. Nobody is emailed.
home-welcome-bring-tickets = Bring tickets
home-welcome-ticket-error = The ticket was not created
home-welcome-project-error = The project was not created
home-welcome-page-error = The page was not created
home-welcome-asset-error = The asset was not created
home-welcome-area-projects = Projects
home-welcome-area-projects-holds = Tickets grouped toward one outcome, as a list, a board or a timeline.
home-welcome-area-projects-act = Start a project
home-welcome-area-projects-label = Project name
home-welcome-area-projects-finish = Start project
home-welcome-area-assets = Assets
home-welcome-area-assets-holds = Laptops, phones and equipment, each with who holds it and the tickets about it.
home-welcome-area-assets-act = Add an asset
home-welcome-area-assets-bring = Bring assets from a spreadsheet
home-welcome-area-people = People
home-welcome-area-people-holds = The staff who answer tickets, and the people who ask.
home-welcome-area-people-act = Add a staff member
home-welcome-area-people-bring = Bring people from a spreadsheet or a directory
home-welcome-area-docs = Documentation
home-welcome-area-docs-holds = Pages your team writes once and links from tickets.
home-welcome-area-docs-act = Write a page
home-welcome-area-docs-label = Page title
home-welcome-area-docs-finish = Start page
home-welcome-area-docs-bring = Bring pages from Confluence, BookStack, Notion or Obsidian

## Settings search: one search over personal and workspace settings, down to
## single rows (frontend/src/components/settings/search/settingsIndex.ts).
## A `-words` message is a comma-separated list of extra search words in this
## language; it is never shown.

settings-search-placeholder = Search settings
settings-search-results-label = Settings found
settings-search-count = { $count ->
    [0] No settings found
    [one] 1 setting found
   *[other] { $count } settings found
}
settings-search-none = No settings match “{ $query }”.
settings-search-everything = Search everything for “{ $query }”
settings-search-ask = Ask for it, or get help

settings-find-profile-details = Name and photo
settings-find-profile-emails = Email addresses
settings-find-time-zone = Time zone
settings-find-display-currency = Currency for totals
settings-find-notification-channels = How you are notified
settings-find-two-factor = Two-factor authentication
settings-find-sign-in-methods = Sign-in methods
settings-find-setup-email = Where requests arrive
settings-find-setup-notifications = Who is told about new requests
settings-find-branding-app-name = Name and colour
settings-find-guest-request-form = Request form
settings-find-guest-org-domains = Organisation email domains

settings-find-profile-details-words = full name, profile picture, headshot
settings-find-profile-pronouns-words = pronoun
settings-find-profile-signature-words = email footer, sign-off
settings-find-profile-emails-words = extra address, work email, personal email
settings-find-appearance-theme-words = night mode, colour scheme, color scheme
settings-find-appearance-text-size-words = font, readability, small text
settings-find-appearance-color-blind-words = colour vision, protanopia, tritanopia
settings-find-language-language-words = English, French, Dutch
settings-find-language-time-zone-words = local time, hours
settings-find-language-currency-words = dollars, euros, pounds
settings-find-notifications-channels-words = notify, email me, phone alerts
settings-find-notifications-interruptions-words = do not disturb, popups, banners
settings-find-security-password-words = new password, forgot password
settings-find-security-two-factor-words = two-step, authenticator app, one-time code
settings-find-security-passkeys-words = fingerprint, biometrics
settings-find-security-sign-in-methods-words = connected accounts, single sign-on
settings-find-security-sessions-words = signed in, other devices, log out
settings-find-setup-email-words = support email, forward mail, mailbox
settings-find-setup-notifications-words = new tickets, alert admins
settings-find-regional-time-zone-words = working hours, office hours
settings-find-regional-country-words = nation, location
settings-find-regional-language-words = workspace language
settings-find-regional-currency-words = dollars, euros, pounds
settings-find-regional-exchange-rates-words = convert currency, rates
settings-find-branding-app-name-words = company name, brand name, accent colour
settings-find-branding-logo-words = company logo, picture
settings-find-branding-favicon-words = icon, bookmark icon
settings-find-guest-request-form-words = web form, submit a request, anonymous tickets
settings-find-guest-public-docs-words = help articles, faq
settings-find-guest-org-domains-words = company domain, staff domain
settings-find-notification-push-detail-words = notification preview, hide content
settings-find-system-export-words = archive, my data

# Settings search: titles for rows found by name, topics and the reasons
# a related result is offered. `-words` messages are never shown.
settings-search-group-matches = Matches
settings-search-group-related = Related
settings-find-regional-defaults = Workspace region
settings-find-user-fields-schema = Custom fields for people
settings-find-workflow-states = Ticket states
settings-find-channels-email-status = Mailbox status
settings-find-notification-defaults-ticket = Ticket notifications for everyone
settings-find-requester-sso-provider = Sign-in provider for requesters
settings-find-teams-entra = Entra app for Teams
settings-find-teams-enable = Turn on the Teams app
settings-find-teams-package = Teams app package
settings-find-asset-kinds-list = Asset kinds
settings-find-asset-currency = Currency for asset costs
settings-find-places-workspace = Places in this workspace
settings-find-places-server = Maps on this server
settings-find-plugins-browse = Browse the plugin registry
settings-find-auth-providers-list = Sign-in providers
settings-find-unrouted-count = Unrouted messages this week
settings-find-bug-reports-filter = Reports by state
settings-topic-email-words = email address, mail server
settings-topic-alerts-words = heads up, ping
settings-topic-assignment-words = hand off, who gets it
settings-topic-people-words = team members, employees
settings-topic-security-words = two factor, single sign-on
settings-topic-branding-words = look and feel, company colours
settings-topic-mobile-words = smartphone, tablet
settings-topic-integrations-words = third party, automation
settings-topic-hours-words = opening hours, after hours
settings-topic-reason-api-keys = Keys for scripts and other systems
settings-topic-reason-assigned-notification = Told when a ticket is assigned to you
settings-topic-reason-audit = A record of who changed what
settings-topic-reason-auto-replies = Automatic replies by email
settings-topic-reason-directory = People from your directory
settings-topic-reason-email-domains = Matches people by their email domain
settings-topic-reason-email-notifications = Notifications sent by email
settings-topic-reason-erasure = Erasing a person’s data
settings-topic-reason-groups = Groups that tickets are assigned to
settings-topic-reason-import = Bring data in from other tools
settings-topic-reason-inbound = Email coming in
settings-topic-reason-interruptions = Pop-ups and desktop alerts
settings-topic-reason-lock-screen = What a phone’s lock screen shows
settings-topic-reason-new-requests = Who hears about new requests
settings-topic-reason-notices = Banners that warn requesters of an outage
settings-topic-reason-notification-defaults = Defaults for everyone in the workspace
settings-topic-reason-outbound = Email going out
settings-topic-reason-own-addresses = Your own email addresses
settings-topic-reason-phishing = Anti-phishing line on emails
settings-topic-reason-plugins = Add features with plugins
settings-topic-reason-push-relay = Push to phones needs the Cloud relay
settings-topic-reason-push-to-phone = Push to your phone
settings-topic-reason-requester-sign-in = How requesters sign in
settings-topic-reason-rules-assign = Rules can assign and route tickets
settings-topic-reason-server-sign-in = Sign-in for the whole server
settings-topic-reason-sessions = Where you are signed in
settings-topic-reason-signature = Added to your email replies
settings-topic-reason-signed-in-phones = Phones you are signed in on
settings-topic-reason-sla-group = SLA policies can match the assignee’s group
settings-topic-reason-sla-warnings = Warns before and after an SLA is missed
settings-topic-reason-starter-rules = Ready-made rules to start from
settings-topic-reason-team = Your team and requesters
settings-topic-reason-teams = Nosdesk inside Microsoft Teams
settings-topic-reason-triage = Told when a request has nobody assigned
settings-topic-reason-user-fields = Fields on each person
settings-topic-reason-webhooks = Send events to other systems
settings-topic-reason-widget = The help widget on your website
settings-topic-reason-working-hours = Working hours for SLA timing
settings-topic-reason-workspace-brand = How the workspace looks to everyone
settings-topic-reason-workspace-time-zone = The workspace’s time zone
settings-topic-reason-your-notifications = What you are told, and how
settings-topic-reason-your-sign-in = How you sign in
settings-topic-reason-your-theme = How Nosdesk looks to you
settings-topic-reason-your-time-zone = Your own time zone

# Settings home: one place for the person's own settings and the workspace's.
user-menu-settings = Settings
settings-group-you = You
settings-area-workspace = Workspace
settings-home-subtitle = Your own settings, in one place.
settings-home-subtitle-admin = Your own settings and the workspace’s, in one place.
settings-home-you-summary = Profile, appearance, language, notifications, security
