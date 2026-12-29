/**
 * The settings search index: every settings page and the single settings
 * worth finding by name, each with a stable place to land.
 *
 * Pages come from two places. Workspace pages are the settings registry's
 * entries (`components/admin/settingsRegistry.ts`), so a new admin page is
 * searchable the day it is registered. Personal pages are the "You" pages of
 * Settings, at `/settings/<section>`, listed here.
 *
 * Single settings are listed here, each pointing at its page's route and an
 * anchor: an element on that page carrying `data-setting-anchor="<anchor>"`
 * (or, for Setup's sections, the element `id` Setup already uses). A result
 * opens `<route>#<anchor>`, and `useSettingTarget` scrolls to the row and
 * marks it. `settingsIndex.spec.ts` checks every anchor exists in the source,
 * so the index can't point at a row that isn't there.
 *
 * A workspace setting takes its page's tier, deployment and owner from the
 * registry: it is shown exactly when its page is, so a platform setting
 * never reaches a workspace admin.
 *
 * Search words: `keywords` are the registry's kind (any language, matched as
 * typed). `synonymsKey` names a Fluent message holding comma-separated words
 * in the reader's own language, so translators add the words people in that
 * language use ("fuseau", "tijdzone").
 */
import type { IconName } from '@/components/common/icons'
import {
  SETTINGS_ENTRIES,
  SETTINGS_GROUPS,
  settingsEntriesForRoute,
  type SettingsEntry,
} from '@/components/admin/settingsRegistry'
import { SETUP_FLOW_STEPS, type SetupFlowStep } from '@/components/setupFlow/setupFlowSteps'
import { normalize, scoreMatch, splitWords } from './settingsMatch'
import { SETTINGS_TOPICS, topicWordsKey, topicsFor, type SettingsTopic } from './settingsTopics'

export type SettingScope = 'personal' | 'workspace'

export interface SettingsSearchEntry {
  /** Stable and unique: `page:<route>` or `setting:<anchor>`. */
  id: string
  /** `step`: a setup flow step, found by its own words, opening where it
   *  lives in Settings. */
  kind: 'page' | 'setting' | 'step'
  scope: SettingScope
  /** In-app route of the page (bare, without the workspace slug). */
  route?: string
  /** Opens the Nosdesk account instead (hosted); see the registry. */
  controlPlanePath?: string
  /** A query the row needs to render (a tab), without the `?`. */
  query?: string
  /** Where on the page: a `data-setting-anchor` (or Setup's `id`). */
  anchor?: string
  titleKey: string
  /** First crumb: "You" or "Workspace". */
  areaKey: string
  /** Second crumb: the page (for a setting) or the group (for a page). */
  placeKey: string
  descriptionKey?: string
  icon: IconName
  keywords: readonly string[]
  /** Fluent message: comma-separated search words in the reader's language. */
  synonymsKey?: string
  /** The registry entry a workspace page or setting belongs to. */
  registryEntry?: SettingsEntry
  /** Not rendered when a Nosdesk account owns the person's identity. */
  hiddenWhenIdentityManaged?: boolean
  /** Rendered for the workspace owner only. */
  ownerOnly?: boolean
  /** Shown to workspace admins only (an admin setup step). */
  adminOnly?: boolean
}

// ── Personal pages: Settings › You, at /settings/<section> ──────────────────

export type PersonalTab = 'profile' | 'appearance' | 'language' | 'notifications' | 'security'

export const PERSONAL_TABS: readonly PersonalTab[] = ['profile', 'appearance', 'language', 'notifications', 'security']

export function personalRoute(tab: PersonalTab): string {
  return `/settings/${tab}`
}

/** Whether a route is one of the personal pages, at its address now or the
 *  one before Settings was one place (`/profile/settings/...`). */
export function isPersonalRoute(route: string): boolean {
  return route.startsWith('/settings/') || route === '/profile/settings' || route.startsWith('/profile/settings/')
}

/** A personal page's address now: `/profile/settings/language` is
 *  `/settings/language`, and a bare `/profile/settings` is Profile. */
export function currentPersonalRoute(route: string): string {
  if (route === '/profile/settings') return personalRoute('profile')
  return route.replace(/^\/profile\/settings\//, '/settings/')
}

/** The "You" pages, in the order the Settings sidebar lists them. */
export const PERSONAL_PAGES: ReadonlyArray<{ tab: PersonalTab; icon: IconName; keywords: string[] }> = [
  { tab: 'profile', icon: 'user', keywords: ['profile', 'account', 'me', 'name', 'photo', 'avatar'] },
  { tab: 'appearance', icon: 'paint', keywords: ['appearance', 'look', 'display', 'dark mode', 'light mode'] },
  { tab: 'language', icon: 'language', keywords: ['language', 'locale', 'region', 'time zone', 'currency'] },
  { tab: 'notifications', icon: 'bell', keywords: ['notifications', 'alerts', 'push', 'email', 'digest'] },
  { tab: 'security', icon: 'shieldCheck', keywords: ['security', 'sign in', 'login', 'password', '2fa'] },
]

// ── Single settings ────────────────────────────────────────────────────────

interface PersonalSetting {
  tab: PersonalTab
  anchor: string
  titleKey: string
  keywords: string[]
  icon?: IconName
  hiddenWhenIdentityManaged?: boolean
}

interface WorkspaceSetting {
  /** The page's route; it must belong to a registry entry. */
  route: string
  /** A query the row needs to render, such as a tab: `tab=activity`. */
  query?: string
  anchor: string
  titleKey: string
  keywords: string[]
  ownerOnly?: boolean
}

/** Each personal setting's synonyms key is `settings-find-<anchor>-words`,
 *  read where a catalogue has it. */
export const PERSONAL_SETTINGS: readonly PersonalSetting[] = [
  { tab: 'profile', anchor: 'profile-details', titleKey: 'settings-find-profile-details', keywords: ['name', 'photo', 'avatar', 'picture', 'banner', 'display name'], hiddenWhenIdentityManaged: true },
  { tab: 'profile', anchor: 'profile-pronouns', titleKey: 'settings-profile-pronouns-label', keywords: ['pronouns', 'she', 'he', 'they'] },
  { tab: 'profile', anchor: 'profile-signature', titleKey: 'settings-profile-signature-label', keywords: ['signature', 'sign off', 'reply footer'] },
  { tab: 'profile', anchor: 'profile-emails', titleKey: 'settings-find-profile-emails', keywords: ['email', 'emails', 'address', 'alias', 'secondary email'], hiddenWhenIdentityManaged: true },
  { tab: 'appearance', anchor: 'appearance-theme', titleKey: 'settings-appearance-theme-heading', keywords: ['theme', 'dark mode', 'light mode', 'colors', 'colours'] },
  { tab: 'appearance', anchor: 'appearance-text-size', titleKey: 'settings-text-size-heading', keywords: ['text size', 'font size', 'bigger text', 'zoom', 'larger'] },
  { tab: 'appearance', anchor: 'appearance-color-blind', titleKey: 'settings-appearance-colorblind-label', keywords: ['color blind', 'colour blind', 'accessibility', 'contrast', 'deuteranopia'] },
  { tab: 'language', anchor: 'language-language', titleKey: 'settings-language-label', keywords: ['language', 'locale', 'translation'] },
  { tab: 'language', anchor: 'language-time-zone', titleKey: 'settings-find-time-zone', keywords: ['time zone', 'timezone', 'tz', 'clock'] },
  { tab: 'language', anchor: 'language-currency', titleKey: 'settings-find-display-currency', keywords: ['currency', 'money', 'totals', 'exchange'] },
  { tab: 'notifications', anchor: 'notifications-channels', titleKey: 'settings-find-notification-channels', keywords: ['notifications', 'push', 'email', 'in app', 'frequency', 'digest', 'mute'] },
  { tab: 'notifications', anchor: 'notifications-interruptions', titleKey: 'settings-notifications-interrupt-origin-title', keywords: ['interruptions', 'toast', 'desktop alert', 'quiet', 'automation'] },
  { tab: 'security', anchor: 'security-password', titleKey: 'settings-security-title', keywords: ['password', 'change password', 'reset'], hiddenWhenIdentityManaged: true },
  { tab: 'security', anchor: 'security-two-factor', titleKey: 'settings-find-two-factor', keywords: ['2fa', 'mfa', 'two factor', 'authenticator', 'totp', 'backup codes'], hiddenWhenIdentityManaged: true },
  { tab: 'security', anchor: 'security-passkeys', titleKey: 'settings-passkey-section-title', keywords: ['passkey', 'passkeys', 'webauthn', 'face id', 'touch id', 'security key'], hiddenWhenIdentityManaged: true },
  { tab: 'security', anchor: 'security-sign-in-methods', titleKey: 'settings-find-sign-in-methods', keywords: ['sign in', 'login', 'microsoft', 'google', 'sso', 'linked accounts'], hiddenWhenIdentityManaged: true },
  { tab: 'security', anchor: 'security-sessions', titleKey: 'settings-sessions-section-title', keywords: ['sessions', 'devices', 'sign out', 'log out everywhere'] },
]

/** Each workspace setting's synonyms key is `settings-find-<anchor>-words`,
 *  read where a catalogue has it. */
export const WORKSPACE_SETTINGS: readonly WorkspaceSetting[] = [
  { route: '/admin/setup', anchor: 'setup-email', titleKey: 'settings-find-setup-email', keywords: ['email', 'support address', 'inbox', 'forwarding', 'reply from'] },
  { route: '/admin/setup', anchor: 'setup-notifications', titleKey: 'settings-find-setup-notifications', keywords: ['new requests', 'who is told', 'notifications', 'alerts'] },
  { route: '/admin/regional', anchor: 'regional-time-zone', titleKey: 'admin-regional-time-zone', keywords: ['time zone', 'timezone', 'tz', 'due dates', 'business hours'] },
  { route: '/admin/regional', anchor: 'regional-country', titleKey: 'admin-regional-country', keywords: ['country', 'address search', 'region'] },
  { route: '/admin/regional', anchor: 'regional-language', titleKey: 'admin-regional-language', keywords: ['language', 'locale', 'default language'] },
  { route: '/admin/regional', anchor: 'regional-currency', titleKey: 'admin-regional-currency', keywords: ['currency', 'money', 'costs', 'prices'] },
  { route: '/admin/regional', anchor: 'regional-exchange-rates', titleKey: 'admin-exchange-rates-heading', keywords: ['exchange rates', 'fx', 'conversion', 'ecb'] },
  { route: '/admin/settings/branding', anchor: 'branding-app-name', titleKey: 'settings-find-branding-app-name', keywords: ['name', 'app name', 'title', 'primary color', 'brand colour'] },
  { route: '/admin/settings/branding', anchor: 'branding-logo', titleKey: 'admin-branding-logo-heading', keywords: ['logo', 'image', 'brand'] },
  { route: '/admin/settings/branding', anchor: 'branding-favicon', titleKey: 'admin-branding-favicon-heading', keywords: ['favicon', 'tab icon', 'browser icon'] },
  { route: '/admin/guest-access', anchor: 'guest-request-form', titleKey: 'settings-find-guest-request-form', keywords: ['request form', 'submit ticket', 'guest tickets', 'public form', 'contact form'] },
  { route: '/admin/guest-access', anchor: 'guest-public-docs', titleKey: 'admin-guest-toggle-public-docs-label', keywords: ['public docs', 'knowledge base', 'kb', 'help centre', 'help center'] },
  { route: '/admin/guest-access', anchor: 'guest-org-domains', titleKey: 'settings-find-guest-org-domains', keywords: ['domains', 'organisation', 'organization', 'company email'] },
  { route: '/admin/notification-defaults', anchor: 'notification-push-detail', titleKey: 'admin-notification-content-title', keywords: ['push', 'lock screen', 'preview', 'private', 'detail'] },
  { route: '/admin/system-settings', anchor: 'system-export', titleKey: 'settings-export-title', keywords: ['export', 'download', 'backup', 'take my data', 'leave'], ownerOnly: true },
  { route: '/admin/system-settings', anchor: 'system-info', titleKey: 'admin-system-info-title', keywords: ['version', 'server', 'storage', 'database'] },
  { route: '/admin/regional', anchor: 'regional-defaults', titleKey: 'settings-find-regional-defaults', keywords: ['region', 'workspace defaults', 'regional defaults'] },

  // People
  { route: '/admin/groups', anchor: 'groups-new', titleKey: 'groups-mgmt-action-new', keywords: ['new group', 'create group', 'new team', 'add team', 'teams'] },
  { route: '/admin/user-fields', anchor: 'user-fields-schema', titleKey: 'settings-find-user-fields-schema', keywords: ['custom fields', 'attributes', 'profile fields', 'department', 'employee id'] },
  { route: '/admin/ldap', anchor: 'ldap-general', titleKey: 'admin-ldap-section-general', keywords: ['turn on ldap', 'directory sync'] },
  { route: '/admin/ldap', anchor: 'ldap-connection', titleKey: 'admin-ldap-section-connection', keywords: ['server', 'host', 'port', 'tls', 'ldaps'] },
  { route: '/admin/ldap', anchor: 'ldap-auth', titleKey: 'admin-ldap-section-auth', keywords: ['bind', 'service account', 'password'] },
  { route: '/admin/ldap', anchor: 'ldap-users', titleKey: 'admin-ldap-section-users', keywords: ['base dn', 'user filter', 'ou'] },
  { route: '/admin/ldap', anchor: 'ldap-attrs', titleKey: 'admin-ldap-section-attrs', keywords: ['attributes', 'mail', 'samaccountname', 'display name'] },
  { route: '/admin/ldap', anchor: 'ldap-groups', titleKey: 'admin-ldap-section-groups', keywords: ['group mapping', 'roles', 'admin group'] },
  { route: '/admin/ldap', anchor: 'ldap-status', titleKey: 'admin-ldap-section-status', keywords: ['sync now', 'last sync', 'schedule'] },
  { route: '/admin/erasures', anchor: 'erasures-tickets', titleKey: 'erasures-settings-tickets-label', keywords: ['erase tickets', 'keep tickets', 'delete tickets'] },
  { route: '/admin/erasures', anchor: 'erasures-list', titleKey: 'erasures-list-title', keywords: ['erased', 'certificates', 'history'] },

  // Tickets
  { route: '/admin/workflow', anchor: 'workflow-states', titleKey: 'settings-find-workflow-states', keywords: ['states', 'status', 'statuses', 'columns', 'kanban', 'closed', 'resolved'] },
  { route: '/admin/categories', anchor: 'categories-new', titleKey: 'admin-categories-new', keywords: ['new category', 'ticket type', 'request type'] },
  { route: '/admin/approvals', anchor: 'approvals-display', titleKey: 'approval-settings-display-label', keywords: ['held', 'badge', 'waiting for approval'] },
  { route: '/admin/approvals', anchor: 'approvals-skip', titleKey: 'approval-settings-skip-label', keywords: ['skip approval', 'bypass', 'override'] },
  { route: '/admin/approvals', anchor: 'approvals-auto', titleKey: 'approval-settings-auto-label', keywords: ['auto approve', 'timeout', 'days'] },
  { route: '/admin/sla', anchor: 'sla-switch', titleKey: 'admin-sla-switch-heading', keywords: ['turn on sla', 'sla on', 'sla off', 'timing'] },
  { route: '/admin/sla', anchor: 'sla-calendars', titleKey: 'admin-sla-calendars-heading', keywords: ['working hours', 'business hours', 'holidays', 'calendar'] },
  { route: '/admin/sla', anchor: 'sla-policies', titleKey: 'admin-sla-policies-heading', keywords: ['response time', 'resolution time', 'targets', 'breach', 'at risk', 'priority'] },
  { route: '/admin/rules', anchor: 'rules-new', titleKey: 'admin-rules-new-cta', keywords: ['new rule', 'create rule', 'automation'] },
  { route: '/admin/rules', anchor: 'rules-starters', titleKey: 'admin-rules-starters-cta', keywords: ['starter rules', 'auto assign', 'round robin', 'routing', 'examples'] },
  { route: '/admin/rules', anchor: 'rules-activity', titleKey: 'admin-rules-activity-cta', keywords: ['rule runs', 'rule history', 'what ran'] },
  { route: '/admin/saved-replies', anchor: 'saved-replies-new', titleKey: 'admin-canned-responses-create', keywords: ['new saved reply', 'new template', 'canned response'] },
  { route: '/admin/saved-replies', anchor: 'saved-replies-starters', titleKey: 'admin-canned-responses-browse-starters', keywords: ['starter replies', 'examples', 'templates'] },

  // Email and notifications
  { route: '/admin/channels', anchor: 'channels-add', titleKey: 'admin-channels-add', keywords: ['add mailbox', 'connect inbox', 'new channel', 'imap', 'inbound'] },
  { route: '/admin/channels/email', anchor: 'channels-email-mailbox', titleKey: 'admin-channels-email-form-heading-create', keywords: ['mailbox', 'imap', 'microsoft 365', 'gmail', 'inbox', 'inbound'] },
  { route: '/admin/channels/email', anchor: 'channels-email-status', titleKey: 'settings-find-channels-email-status', keywords: ['mailbox status', 'last checked', 'connection', 'inbound'] },
  { route: '/admin/channels/forwarding', anchor: 'channels-forwarding-address', titleKey: 'admin-channels-forwarding-address-heading', keywords: ['forwarding', 'forward', 'inbound address', 'support address'] },
  { route: '/admin/email', anchor: 'email-sending', titleKey: 'email-mode-heading', keywords: ['sending', 'smtp', 'own domain', 'from address', 'dkim', 'spf', 'outbound'] },
  { route: '/admin/email', anchor: 'email-auto-ack', titleKey: 'admin-channels-email-auto-ack-heading', keywords: ['auto reply', 'we got your message', 'acknowledgement', 'acknowledgment'] },
  { route: '/admin/email', anchor: 'email-requester-ack', titleKey: 'admin-requester-ack-heading', keywords: ['request received', 'confirmation email', 'acknowledgement'] },
  { route: '/admin/email', anchor: 'email-security-note', titleKey: 'admin-email-security-note-heading', keywords: ['phishing', 'footer', 'spoof'] },
  { route: '/admin/email', query: 'tab=activity', anchor: 'email-queue', titleKey: 'admin-email-queue-title', keywords: ['queue', 'sent', 'failed', 'retry', 'outbound'] },
  { route: '/admin/email', query: 'tab=activity', anchor: 'email-suppressions', titleKey: 'admin-suppressions-title', keywords: ['suppressions', 'bounce', 'bounced', 'unsubscribe', 'blocked'] },
  { route: '/admin/notification-defaults', anchor: 'notification-defaults-ticket', titleKey: 'settings-find-notification-defaults-ticket', keywords: ['ticket assigned', 'sla breached', 'new request', 'defaults for everyone'] },

  // Portal
  { route: '/admin/requester-sign-in', anchor: 'requester-sso-provider', titleKey: 'settings-find-requester-sso-provider', keywords: ['entra', 'google', 'oidc', 'client id', 'portal sign in'] },
  { route: '/admin/widget', anchor: 'widget-install', titleKey: 'widget-admin-install-title', keywords: ['embed code', 'snippet', 'script', 'website'] },
  { route: '/admin/widget', anchor: 'widget-secret', titleKey: 'widget-admin-secret-title', keywords: ['secret', 'signing', 'identity verification'] },
  { route: '/admin/teams', anchor: 'teams-entra', titleKey: 'settings-find-teams-entra', keywords: ['entra app', 'app registration', 'client id'] },
  { route: '/admin/teams', anchor: 'teams-enable', titleKey: 'settings-find-teams-enable', keywords: ['turn on teams', 'enable teams'] },
  { route: '/admin/teams', anchor: 'teams-package', titleKey: 'settings-find-teams-package', keywords: ['app package', 'manifest', 'download', 'upload to teams'] },
  { route: '/admin/notices', anchor: 'notices-new', titleKey: 'notices-new', keywords: ['new notice', 'outage', 'banner', 'announcement'] },

  // Assets
  { route: '/admin/asset-kinds', anchor: 'asset-kinds-list', titleKey: 'settings-find-asset-kinds-list', keywords: ['kinds', 'device types', 'custom kinds'] },
  { route: '/admin/asset-kinds', anchor: 'asset-requester-access', titleKey: 'asset-access-title', keywords: ['requesters see assets', 'asset visibility', 'my devices'] },
  { route: '/admin/asset-kinds', anchor: 'asset-currency', titleKey: 'settings-find-asset-currency', keywords: ['purchase price', 'cost', 'money'] },
  { route: '/admin/asset-record-types', anchor: 'asset-record-types-workspace', titleKey: 'admin-asset-record-types-workspace-heading', keywords: ['record types', 'repairs', 'inspections'] },
  { route: '/admin/asset-record-types', anchor: 'asset-record-types-catalogue', titleKey: 'admin-asset-record-types-catalogue-heading', keywords: ['catalogue', 'catalog', 'starter record types'] },
  { route: '/admin/places', anchor: 'places-workspace', titleKey: 'settings-find-places-workspace', keywords: ['sites', 'locations', 'map'] },
  { route: '/admin/places', anchor: 'places-server', titleKey: 'settings-find-places-server', keywords: ['geocoding', 'maps', 'tiles', 'server'] },
  { route: '/admin/places', anchor: 'places-packs', titleKey: 'admin-places-packs-heading', keywords: ['address packs', 'download addresses', 'country'] },
  { route: '/admin/places', anchor: 'places-backfill', titleKey: 'admin-places-backfill-heading', keywords: ['backfill', 'geocode existing'] },

  // Data and integrations
  { route: '/admin/data-import', anchor: 'data-import-history', titleKey: 'import-history-title', keywords: ['import history', 'past imports'] },
  { route: '/admin/data-import', anchor: 'data-import-matches', titleKey: 'import-matches-title', keywords: ['matches', 'mapping', 'saved mapping'] },
  { route: '/admin/api-tokens', anchor: 'api-tokens-new', titleKey: 'admin-api-tokens-create', keywords: ['new token', 'create token', 'api key'] },
  { route: '/admin/webhooks', anchor: 'webhooks-new', titleKey: 'admin-webhooks-create', keywords: ['new webhook', 'create webhook', 'endpoint'] },
  { route: '/admin/plugins', anchor: 'plugins-browse', titleKey: 'settings-find-plugins-browse', keywords: ['registry', 'install plugin', 'marketplace'] },
  { route: '/admin/audit', anchor: 'audit-log', titleKey: 'admin-audit-title', keywords: ['audit', 'who changed', 'events', 'filter'] },

  // Nosdesk account or server
  { route: '/admin/license', anchor: 'license-compare', titleKey: 'admin-license-compare-title', keywords: ['what you get', 'compare plans', 'features'] },
  { route: '/admin/license', anchor: 'license-push', titleKey: 'admin-license-push-title', keywords: ['push relay', 'mobile push', 'phone notifications'] },
  { route: '/admin/license', anchor: 'license-offline', titleKey: 'admin-license-offline-title', keywords: ['offline', 'air gapped', 'no internet'] },
  { route: '/admin/auth-providers', anchor: 'auth-providers-list', titleKey: 'settings-find-auth-providers-list', keywords: ['providers', 'microsoft', 'oidc', 'sso'] },
  { route: '/admin/search', anchor: 'search-index', titleKey: 'admin-search-mgmt-stats-title', keywords: ['index', 'rebuild', 'reindex'] },
  { route: '/admin/backup-restore', anchor: 'backup-create', titleKey: 'admin-backup-create-heading', keywords: ['new backup', 'export everything', 'encrypted backup'] },
  { route: '/admin/backup-restore', anchor: 'backup-recent', titleKey: 'admin-backup-recent-heading', keywords: ['backups', 'restore', 'download backup'] },
  { route: '/admin/inbound/unrouted', anchor: 'unrouted-count', titleKey: 'settings-find-unrouted-count', keywords: ['unrouted', 'dead letter', 'lost email'] },
  { route: '/admin/bug-reports', anchor: 'bug-reports-filter', titleKey: 'settings-find-bug-reports-filter', keywords: ['reports', 'open', 'fixed'] },
  { route: '/admin/workspaces', anchor: 'workspaces-new', titleKey: 'admin-workspaces-create', keywords: ['new workspace', 'create workspace', 'tenant'] },
]

export function synonymsKeyFor(anchor: string): string {
  return `settings-find-${anchor}-words`
}

function registryEntryFor(route: string): SettingsEntry | undefined {
  return settingsEntriesForRoute(route)[0]
}

function groupLabelKey(entry: SettingsEntry): string {
  return SETTINGS_GROUPS.find((g) => g.key === entry.group)?.labelKey ?? 'settings-area-workspace'
}

/** A setup flow step as a search entry: its title and search words, opening
 *  where the same thing lives in Settings (`settingsTo`, hash and all). A
 *  step with no search words, or one that lives outside Settings, isn't
 *  indexed. */
export function setupStepEntries(steps: readonly SetupFlowStep[]): SettingsSearchEntry[] {
  return steps
    .filter((s) => s.keywords.length > 0 && s.settingsTo !== '/')
    .map((s) => {
      const [given, anchor] = s.settingsTo.split('#')
      const personal = isPersonalRoute(given)
      const route = personal ? currentPersonalRoute(given) : given
      return {
        id: `step:${s.id}`,
        kind: 'step' as const,
        scope: personal ? ('personal' as const) : ('workspace' as const),
        route,
        anchor: anchor || undefined,
        titleKey: s.searchTitleKey ?? s.titleKey,
        areaKey: personal ? 'settings-group-you' : 'settings-area-workspace',
        placeKey: 'settings-finish-setting-up',
        icon: s.icon,
        keywords: s.keywords,
        adminOnly: s.part === 'workspace',
        registryEntry: personal ? undefined : registryEntryFor(route),
      }
    })
}

/** The whole index, in display order: personal first, then the workspace,
 *  then the setup flow's steps. */
export function buildSettingsIndex(steps: readonly SetupFlowStep[] = SETUP_FLOW_STEPS): SettingsSearchEntry[] {
  const out: SettingsSearchEntry[] = []

  for (const page of PERSONAL_PAGES) {
    const route = personalRoute(page.tab)
    out.push({
      id: `page:${route}`,
      kind: 'page',
      scope: 'personal',
      route,
      titleKey: `settings-tab-${page.tab}`,
      areaKey: 'settings-group-you',
      placeKey: 'settings-group-you',
      icon: page.icon,
      keywords: page.keywords,
    })
    for (const s of PERSONAL_SETTINGS.filter((p) => p.tab === page.tab)) {
      out.push({
        id: `setting:${s.anchor}`,
        kind: 'setting',
        scope: 'personal',
        route,
        anchor: s.anchor,
        titleKey: s.titleKey,
        areaKey: 'settings-group-you',
        placeKey: `settings-tab-${page.tab}`,
        icon: s.icon ?? page.icon,
        keywords: s.keywords,
        synonymsKey: synonymsKeyFor(s.anchor),
        hiddenWhenIdentityManaged: s.hiddenWhenIdentityManaged,
      })
    }
  }

  for (const entry of SETTINGS_ENTRIES) {
    const key = entry.route ?? entry.controlPlanePath ?? ''
    out.push({
      id: `page:${key}`,
      kind: 'page',
      scope: 'workspace',
      route: entry.route,
      controlPlanePath: entry.controlPlanePath,
      titleKey: entry.titleKey,
      areaKey: 'settings-area-workspace',
      placeKey: groupLabelKey(entry),
      descriptionKey: entry.descriptionKey,
      icon: entry.icon,
      keywords: entry.keywords,
      registryEntry: entry,
    })
    if (!entry.route) continue
    for (const s of WORKSPACE_SETTINGS.filter((w) => registryEntryFor(w.route) === entry)) {
      out.push({
        id: `setting:${s.anchor}`,
        kind: 'setting',
        scope: 'workspace',
        route: s.route,
        query: s.query,
        anchor: s.anchor,
        titleKey: s.titleKey,
        areaKey: 'settings-area-workspace',
        placeKey: entry.titleKey,
        icon: entry.icon,
        keywords: s.keywords,
        synonymsKey: synonymsKeyFor(s.anchor),
        registryEntry: entry,
        ownerOnly: s.ownerOnly,
      })
    }
  }
  out.push(...setupStepEntries(steps))
  return out
}

export const SETTINGS_INDEX: readonly SettingsSearchEntry[] = buildSettingsIndex()

/** A registry entry's identity across the role filter, which copies entries. */
function registryKey(e: Pick<SettingsEntry, 'route' | 'controlPlanePath'>): string {
  return e.route ?? e.controlPlanePath ?? ''
}

export interface VisibilityOptions {
  /** The registry entries this person may reach here (the role filter's
   *  output), or none for someone who isn't an admin. */
  workspaceEntries: readonly Pick<SettingsEntry, 'route' | 'controlPlanePath'>[]
  /** A Nosdesk account owns the person's name, photo and sign-in (hosted). */
  identityManaged: boolean
  isOwner: boolean
  isAdmin: boolean
}

/** The entries this person may see. Personal settings are always their own. */
export function visibleSettingsIndex(
  index: readonly SettingsSearchEntry[],
  opts: VisibilityOptions,
): SettingsSearchEntry[] {
  const reachable = new Set(opts.workspaceEntries.map(registryKey))
  return index.filter((e) => {
    if (e.hiddenWhenIdentityManaged && opts.identityManaged) return false
    if (e.ownerOnly && !opts.isOwner) return false
    if (e.adminOnly && !opts.isAdmin) return false
    if (e.scope === 'personal') return true
    return !!e.registryEntry && reachable.has(registryKey(e.registryEntry))
  })
}

/** The address a result opens: its route, with the anchor as the hash. */
export function entryLocation(e: SettingsSearchEntry): string | undefined {
  if (!e.route) return undefined
  const path = e.query ? `${e.route}?${e.query}` : e.route
  return e.anchor ? `${path}#${e.anchor}` : path
}

// ── Searching ──────────────────────────────────────────────────────────────

/** Reads a Fluent message; `null` (or the key) when it doesn't exist. */
export type Lookup = (key: string) => string | null | undefined

export interface SettingsSearchResult {
  entry: SettingsSearchEntry
  /** 0 for a related suggestion. */
  score: number
  /** Set on a suggestion from a topic: why it is offered. */
  related?: { topicId: string; reasonKey: string }
}

/** A message only if it exists: fluent-vue returns the key itself for a
 *  missing one, which must never be searched as words. */
function text(lookup: Lookup, key: string | undefined): string | null {
  if (!key) return null
  const v = lookup(key)
  return v && v !== key ? v : null
}

/**
 * The entries matching `query`, best first; ties keep index order (personal
 * before workspace, a page before its settings). `translate` reads the
 * reader's language; `translateDefault` reads en-US, so the English word
 * works in any language.
 */
export function searchSettings(
  entries: readonly SettingsSearchEntry[],
  query: string,
  translate: Lookup,
  translateDefault: Lookup = () => null,
  limit = 12,
): SettingsSearchResult[] {
  if (!normalize(query)) return []
  const both = (key: string | undefined) =>
    [text(translate, key), text(translateDefault, key)].filter((v): v is string => !!v)
  const results: SettingsSearchResult[] = []
  entries.forEach((entry) => {
    const score = scoreMatch(query, {
      titles: both(entry.titleKey),
      pages: entry.kind === 'page' ? [] : both(entry.placeKey),
      keywords: [
        ...entry.keywords,
        ...splitWords(text(translate, entry.synonymsKey)),
        ...splitWords(text(translateDefault, entry.synonymsKey)),
      ],
      descriptions: both(entry.descriptionKey),
    })
    if (score > 0) results.push({ entry, score })
  })
  // At an equal score a single setting outranks a page ("2fa" is the
  // two-factor row before the Security tab); then index order, since
  // Array.prototype.sort is stable.
  const pageLast = (r: SettingsSearchResult) => (r.entry.kind === 'page' ? 1 : 0)
  return results.sort((a, b) => b.score - a.score || pageLast(a) - pageLast(b)).slice(0, limit)
}

/**
 * A whole settings search: the entries the words find, best first, then the
 * related suggestions of any topic the query names ("email", "alerts"),
 * each with its reason. A suggestion is drawn only from `entries`, so it
 * passes the same role filter as a match, and never repeats a match.
 */
export function findSettings(
  entries: readonly SettingsSearchEntry[],
  query: string,
  translate: Lookup,
  translateDefault: Lookup = () => null,
  options: { limit?: number; relatedLimit?: number; topics?: readonly SettingsTopic[] } = {},
): SettingsSearchResult[] {
  const { limit = 12, relatedLimit = 10, topics = SETTINGS_TOPICS } = options
  const matches = searchSettings(entries, query, translate, translateDefault, limit)
  const phrases = (t: SettingsTopic) => [
    ...t.words,
    ...splitWords(text(translate, topicWordsKey(t))),
    ...splitWords(text(translateDefault, topicWordsKey(t))),
  ]
  const byId = new Map(entries.map((e) => [e.id, e]))
  const taken = new Set(matches.map((r) => r.entry.id))
  const related: SettingsSearchResult[] = []
  for (const topic of topicsFor(query, phrases, topics)) {
    for (const member of topic.members) {
      const entry = byId.get(member.id)
      if (!entry || taken.has(entry.id)) continue
      taken.add(entry.id)
      related.push({ entry, score: 0, related: { topicId: topic.id, reasonKey: member.reasonKey } })
    }
  }
  return [...matches, ...related.slice(0, relatedLimit)]
}
