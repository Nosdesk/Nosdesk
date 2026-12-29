/**
 * The settings registry: every admin settings page, once. The admin index and
 * the admin sidebar read it (through `adminNavData.ts`), and it is the source
 * of truth for who may reach each page:
 *
 * - `tier`: `tenant` pages are any workspace admin's (running their own
 *   workspace); `platform` pages are Nosdesk operators' only (cross-tenant
 *   lifecycle and instance infrastructure), hidden from workspace admins and
 *   route-guarded with `platformAdminRequired`.
 * - `deployment`: where the page exists at all.
 * - `owner`: `workspace` pages change this workspace; `account` pages open the
 *   Nosdesk account (hosted), which owns the person and the business.
 *
 * A page reached from an entry's page sits under its route
 * (`/admin/rules/conflicts` under `/admin/rules`) and takes its tier. A page
 * under `/admin` that no entry holds fails `settingsRegistry.spec.ts`, as does
 * a page whose `platformAdminRequired` disagrees with its entry's tier, so a
 * new surface takes a deliberate group and tier, and an operator page can
 * never silently reach a workspace admin.
 */
import type { IconName } from '@/components/common/icons'
import { CONTROL_PLANE_BILLING_PATH, CONTROL_PLANE_SEATS_PATH } from '@/services/nosdeskAccount'

export type SettingsGroupKey =
  | 'workspace'
  | 'people'
  | 'tickets'
  | 'email'
  | 'portal'
  | 'assets'
  | 'data'
  | 'account'

export type SettingsTier = 'tenant' | 'platform'
export type SettingsDeployment = 'hosted' | 'self_hosted' | 'both'
export type SettingsOwner = 'workspace' | 'account'

export interface SettingsGroup {
  key: SettingsGroupKey
  labelKey: string
  /** Replaces `labelKey` on hosted deployments. */
  hostedLabelKey?: string
}

export interface SettingsEntry {
  group: SettingsGroupKey
  titleKey: string
  descriptionKey: string
  /** Replaces `descriptionKey` on hosted deployments. */
  hostedDescriptionKey?: string
  icon: IconName
  /** In-app page. Absent on an entry that leaves the app (`controlPlanePath`). */
  route?: string
  /** A page on the Nosdesk account dashboard (hosted), opened in a new tab.
   * Shown only when the control-plane URL is known. */
  controlPlanePath?: string
  tier: SettingsTier
  deployment: SettingsDeployment
  owner: SettingsOwner
  /** Search words, in no particular language: a search for "logo" finds
   * Branding whatever the active locale calls it. */
  keywords: string[]
  /** Also visible to the standalone audit_reviewer role. */
  auditReviewerAllowed?: boolean
  /** Shown only to the workspace owner. */
  ownerOnly?: boolean
}

/** The eight groups, in the order the index and sidebar show them. */
export const SETTINGS_GROUPS: readonly SettingsGroup[] = [
  { key: 'workspace', labelKey: 'settings-group-workspace' },
  { key: 'people', labelKey: 'settings-group-people' },
  { key: 'tickets', labelKey: 'settings-group-tickets' },
  { key: 'email', labelKey: 'settings-group-email' },
  { key: 'portal', labelKey: 'settings-group-portal' },
  { key: 'assets', labelKey: 'settings-group-assets' },
  { key: 'data', labelKey: 'settings-group-data' },
  { key: 'account', labelKey: 'settings-group-server', hostedLabelKey: 'settings-group-account' },
]

const tenant = { tier: 'tenant', deployment: 'both', owner: 'workspace' } as const
const platform = { tier: 'platform', deployment: 'both', owner: 'workspace' } as const

export const SETTINGS_ENTRIES: readonly SettingsEntry[] = [
  // Workspace
  {
    ...tenant,
    group: 'workspace',
    titleKey: 'admin-nav-setup-title',
    descriptionKey: 'admin-nav-setup-description',
    icon: 'clipboardCheck',
    route: '/admin/setup',
    keywords: ['setup', 'set up', 'getting started', 'onboarding', 'overview', 'summary', 'email', 'notifications', 'team', 'mobile app']
  },
  {
    ...tenant,
    group: 'workspace',
    titleKey: 'admin-nav-regional-title',
    descriptionKey: 'admin-nav-regional-description',
    icon: 'language',
    route: '/admin/regional',
    keywords: ['regional', 'region', 'country', 'time zone', 'timezone', 'language', 'locale', 'currency', 'due dates']
  },
  {
    ...tenant,
    group: 'workspace',
    titleKey: 'admin-nav-branding-title',
    descriptionKey: 'admin-nav-branding-description',
    icon: 'paint',
    route: '/admin/settings/branding',
    keywords: ['branding', 'logo', 'theme', 'appearance', 'colors', 'customization']
  },

  // People
  {
    ...tenant,
    group: 'people',
    titleKey: 'admin-nav-team-title',
    descriptionKey: 'admin-nav-team-description',
    icon: 'userPlus',
    route: '/users',
    keywords: ['team', 'staff', 'people', 'users', 'agents', 'admins', 'invite', 'roles', 'members']
  },
  {
    ...tenant,
    group: 'people',
    titleKey: 'admin-nav-groups-title',
    descriptionKey: 'admin-nav-groups-description',
    icon: 'team',
    route: '/admin/groups',
    keywords: ['groups', 'teams', 'members', 'membership']
  },
  {
    ...tenant,
    group: 'people',
    titleKey: 'admin-nav-user-fields-title',
    descriptionKey: 'admin-nav-user-fields-description',
    icon: 'account',
    route: '/admin/user-fields',
    keywords: ['user', 'fields', 'custom', 'contact', 'profile', 'properties', 'directory']
  },
  {
    ...tenant,
    deployment: 'self_hosted',
    group: 'people',
    titleKey: 'admin-nav-ldap-title',
    descriptionKey: 'admin-nav-ldap-description',
    icon: 'directory',
    route: '/admin/ldap',
    keywords: ['ldap', 'active directory', 'directory', 'ad', 'sync', 'sso', 'entra', 'openldap']
  },
  {
    ...tenant,
    group: 'people',
    titleKey: 'admin-nav-erasures-title',
    descriptionKey: 'admin-nav-erasures-description',
    icon: 'eraser',
    route: '/admin/erasures',
    keywords: ['erase', 'erasure', 'privacy', 'personal data', 'delete', 'forget', 'requester', 'contact', 'certificate', 'gdpr']
  },

  // Tickets
  {
    ...tenant,
    group: 'tickets',
    titleKey: 'admin-nav-workflow-title',
    descriptionKey: 'admin-nav-workflow-description',
    icon: 'tag',
    route: '/admin/workflow',
    keywords: ['workflow', 'states', 'status', 'kanban', 'categories']
  },
  {
    ...tenant,
    group: 'tickets',
    titleKey: 'admin-nav-categories-title',
    descriptionKey: 'admin-nav-categories-description',
    icon: 'tag',
    route: '/admin/categories',
    keywords: ['categories', 'tags', 'ticket types', 'visibility']
  },
  {
    ...tenant,
    group: 'tickets',
    titleKey: 'admin-nav-approvals-title',
    descriptionKey: 'admin-nav-approvals-description',
    icon: 'checkCircle',
    route: '/admin/approvals',
    keywords: ['approval', 'approve', 'approver', 'manager', 'sign off', 'request types']
  },
  {
    ...tenant,
    group: 'tickets',
    titleKey: 'admin-nav-sla-title',
    descriptionKey: 'admin-nav-sla-description',
    icon: 'clock',
    route: '/admin/sla',
    keywords: ['sla', 'service level', 'response time', 'resolution time', 'breach', 'policies', 'calendars', 'working hours']
  },
  {
    ...tenant,
    group: 'tickets',
    titleKey: 'admin-nav-rules-title',
    descriptionKey: 'admin-nav-rules-description',
    icon: 'lightning',
    route: '/admin/rules',
    keywords: ['rules', 'actions', 'quick actions', 'steps', 'apply', 'automation', 'assignment', 'auto-assign', 'routing']
  },
  {
    ...tenant,
    group: 'tickets',
    titleKey: 'admin-nav-canned-responses-title',
    descriptionKey: 'admin-nav-canned-responses-description',
    icon: 'comment',
    route: '/admin/saved-replies',
    keywords: ['canned', 'responses', 'templates', 'replies', 'reusable', 'snippets', 'saved replies', 'macros']
  },

  // Email and notifications
  {
    ...tenant,
    group: 'email',
    titleKey: 'admin-nav-channels-title',
    descriptionKey: 'admin-nav-channels-description',
    icon: 'email',
    route: '/admin/channels',
    keywords: ['email', 'imap', 'ingestion', 'inbox', 'mailbox', 'channel', 'channels', 'pipeline', 'tickets', 'source']
  },
  {
    ...tenant,
    group: 'email',
    titleKey: 'admin-nav-email-delivery-title',
    descriptionKey: 'admin-nav-email-delivery-description',
    icon: 'email',
    route: '/admin/email',
    keywords: ['email', 'delivery', 'sending', 'smtp', 'domain', 'dkim', 'spf', 'dmarc', 'queue', 'suppressions', 'bounce', 'unsubscribe', 'outbound', 'from']
  },
  {
    ...tenant,
    group: 'email',
    titleKey: 'admin-nav-notification-defaults-title',
    descriptionKey: 'admin-nav-notification-defaults-description',
    icon: 'bell',
    route: '/admin/notification-defaults',
    keywords: ['notifications', 'defaults', 'preferences', 'channels', 'digest', 'push', 'locked', 'workspace', 'frequency']
  },

  // Portal
  {
    ...tenant,
    group: 'portal',
    titleKey: 'admin-nav-requester-sso-title',
    descriptionKey: 'admin-nav-requester-sso-description',
    icon: 'lock',
    route: '/admin/requester-sign-in',
    keywords: ['sso', 'single sign-on', 'requester', 'portal', 'entra', 'microsoft', 'google', 'oidc', 'sign in']
  },
  {
    ...tenant,
    group: 'portal',
    titleKey: 'admin-nav-guest-access-title',
    descriptionKey: 'admin-nav-guest-access-description',
    icon: 'user',
    route: '/admin/guest-access',
    keywords: ['guest', 'public', 'anonymous', 'ticket submission', 'access', 'self-service']
  },
  {
    ...tenant,
    group: 'portal',
    titleKey: 'admin-nav-widget-title',
    descriptionKey: 'admin-nav-widget-description',
    icon: 'comment',
    route: '/admin/widget',
    keywords: ['widget', 'embed', 'website', 'chat', 'help button', 'launcher', 'intranet']
  },
  {
    ...tenant,
    group: 'portal',
    titleKey: 'admin-nav-teams-title',
    descriptionKey: 'admin-nav-teams-description',
    icon: 'microsoft',
    route: '/admin/teams',
    keywords: ['teams', 'microsoft', 'microsoft 365', 'outlook', 'tab', 'app', 'entra']
  },
  {
    ...tenant,
    group: 'portal',
    titleKey: 'admin-nav-notices-title',
    descriptionKey: 'admin-nav-notices-description',
    icon: 'info',
    route: '/admin/notices',
    keywords: ['notice', 'known issue', 'outage', 'incident', 'banner', 'announcement', 'maintenance']
  },

  // Assets
  {
    ...tenant,
    group: 'assets',
    titleKey: 'admin-nav-asset-kinds-title',
    descriptionKey: 'admin-nav-asset-kinds-description',
    icon: 'device',
    route: '/admin/asset-kinds',
    keywords: ['assets', 'kinds', 'devices', 'inventory', 'attributes', 'schema', 'discriminator', 'custom', 'requesters', 'access', 'visibility', 'currency']
  },
  {
    ...tenant,
    group: 'assets',
    titleKey: 'admin-nav-asset-record-types-title',
    descriptionKey: 'admin-nav-asset-record-types-description',
    icon: 'clipboardCheck',
    route: '/admin/asset-record-types',
    keywords: ['assets', 'records', 'record types', 'service history', 'repairs', 'inspections', 'maintenance', 'firmware', 'outcomes', 'work done']
  },
  {
    ...tenant,
    group: 'assets',
    titleKey: 'admin-nav-places-title',
    descriptionKey: 'admin-nav-places-description',
    icon: 'mapPin',
    route: '/admin/places',
    keywords: ['places', 'sites', 'map', 'maps', 'location', 'address', 'addresses', 'geocoding', 'packs', 'tiles', 'country', 'credits', 'attribution', 'openstreetmap', 'privacy']
  },

  // Data and integrations
  {
    ...tenant,
    group: 'data',
    titleKey: 'admin-nav-data-import-title',
    descriptionKey: 'admin-nav-data-import-description',
    icon: 'database',
    route: '/admin/data-import',
    keywords: ['import', 'data', 'intune', 'csv', 'microsoft', 'graph', 'migration']
  },
  {
    // Tenant-facing for the workspace data export; its instance-wide
    // maintenance buttons are gated inside the view.
    ...tenant,
    group: 'data',
    titleKey: 'admin-nav-system-settings-title',
    descriptionKey: 'admin-nav-system-settings-description',
    icon: 'settings',
    route: '/admin/system-settings',
    keywords: ['system', 'settings', 'storage', 'maintenance', 'cleanup', 'configuration', 'export']
  },
  {
    ...tenant,
    group: 'data',
    titleKey: 'admin-nav-api-tokens-title',
    descriptionKey: 'admin-nav-api-tokens-description',
    icon: 'key',
    route: '/admin/api-tokens',
    keywords: ['api', 'tokens', 'keys', 'programmatic', 'access']
  },
  {
    ...tenant,
    group: 'data',
    titleKey: 'admin-nav-webhooks-title',
    descriptionKey: 'admin-nav-webhooks-description',
    icon: 'link',
    route: '/admin/webhooks',
    keywords: ['webhooks', 'hooks', 'events', 'external', 'integrations']
  },
  {
    ...tenant,
    group: 'data',
    titleKey: 'admin-nav-plugins-title',
    descriptionKey: 'admin-nav-plugins-description',
    icon: 'puzzle',
    route: '/admin/plugins',
    keywords: ['plugins', 'extensions', 'addons', 'integrations']
  },
  {
    ...tenant,
    group: 'data',
    titleKey: 'admin-nav-audit-log-title',
    descriptionKey: 'admin-nav-audit-log-description',
    icon: 'clock',
    route: '/admin/audit',
    keywords: ['audit', 'log', 'history', 'forensic', 'compliance', 'changes', 'who', 'when', 'events', 'auth'],
    auditReviewerAllowed: true
  },

  // Nosdesk account (hosted) or Server (self-hosted)
  {
    // The Cloud counterpart of License: the owner's plan, trial, payment
    // method and invoices, on the Nosdesk account dashboard.
    tier: 'tenant',
    deployment: 'hosted',
    owner: 'account',
    group: 'account',
    titleKey: 'admin-nav-plan-billing-title',
    descriptionKey: 'admin-nav-plan-billing-description',
    icon: 'document',
    controlPlanePath: CONTROL_PLANE_BILLING_PATH,
    keywords: ['billing', 'plan', 'trial', 'cancel', 'payment', 'card', 'invoice', 'receipt', 'subscription', 'upgrade', 'pricing'],
    ownerOnly: true
  },
  {
    // Every Cloud admin's way to the Nosdesk account: staff and their seats
    // are added there, not in the workspace.
    tier: 'tenant',
    deployment: 'hosted',
    owner: 'account',
    group: 'account',
    titleKey: 'admin-nav-staff-seats-title',
    descriptionKey: 'admin-nav-staff-seats-description',
    icon: 'userPlus',
    controlPlanePath: CONTROL_PLANE_SEATS_PATH,
    keywords: ['seats', 'staff', 'add', 'invite', 'agents', 'technicians', 'account', 'nosdesk', 'manage']
  },
  {
    ...platform,
    deployment: 'self_hosted',
    group: 'account',
    titleKey: 'admin-nav-license-title',
    descriptionKey: 'admin-nav-license-description',
    icon: 'key',
    route: '/admin/license',
    keywords: ['license', 'licence', 'cloud', 'relay', 'push', 'enterprise', 'plan', 'subscription', 'key']
  },
  {
    ...platform,
    group: 'account',
    titleKey: 'admin-nav-auth-providers-title',
    descriptionKey: 'admin-nav-auth-providers-description',
    icon: 'lock',
    route: '/admin/auth-providers',
    keywords: ['auth', 'authentication', 'sso', 'saml', 'oidc', 'oauth', 'microsoft', 'entra', 'ldap', 'login', 'providers']
  },
  {
    ...platform,
    group: 'account',
    titleKey: 'admin-nav-search-title',
    descriptionKey: 'admin-nav-search-description',
    icon: 'search',
    route: '/admin/search',
    keywords: ['search', 'index', 'indexing', 'reindex', 'statistics']
  },
  {
    ...platform,
    group: 'account',
    titleKey: 'admin-nav-backup-restore-title',
    descriptionKey: 'admin-nav-backup-restore-description',
    icon: 'archive',
    route: '/admin/backup-restore',
    keywords: ['backup', 'restore', 'export', 'import', 'data', 'recovery']
  },
  {
    ...platform,
    group: 'account',
    titleKey: 'admin-nav-unrouted-inbound-title',
    descriptionKey: 'admin-nav-unrouted-inbound-description',
    icon: 'inbox',
    route: '/admin/inbound/unrouted',
    keywords: ['inbound', 'unrouted', 'dead letter', 'forwarding', 'email', 'token', 'misconfigured']
  },
  {
    ...platform,
    group: 'account',
    titleKey: 'admin-nav-bug-reports-title',
    descriptionKey: 'admin-nav-bug-reports-description',
    icon: 'warning',
    route: '/admin/bug-reports',
    keywords: ['bug', 'report', 'report a problem', 'feedback', 'issue', 'problem', 'feature request', 'help']
  },
  {
    ...platform,
    group: 'account',
    titleKey: 'admin-nav-workspaces-title',
    descriptionKey: 'admin-nav-workspaces-description',
    icon: 'folder',
    route: '/admin/workspaces',
    keywords: ['workspaces', 'tenants', 'lifecycle', 'archive', 'members', 'multi-tenant']
  },
]

/** The entries a route path belongs to: the one whose page it is or sits
 * under. Exactly one for every admin page. */
export function settingsEntriesForRoute(route: string): SettingsEntry[] {
  return SETTINGS_ENTRIES.filter(
    (e) => e.route !== undefined && (route === e.route || route.startsWith(`${e.route}/`)),
  )
}
