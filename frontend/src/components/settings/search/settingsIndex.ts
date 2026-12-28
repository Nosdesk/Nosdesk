/**
 * The settings search index: every settings page and the single settings
 * worth finding by name, each with a stable place to land.
 *
 * Pages come from two places. Workspace pages are the settings registry's
 * entries (`components/admin/settingsRegistry.ts`), so a new admin page is
 * searchable the day it is registered. Personal pages are the tabs of
 * `/profile/settings`, listed here.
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
  /** Where on the page: a `data-setting-anchor` (or Setup's `id`). */
  anchor?: string
  titleKey: string
  /** First crumb: "Settings" or "Administration". */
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

// ── Personal pages: the tabs of /profile/settings ──────────────────────────

export type PersonalTab = 'profile' | 'appearance' | 'language' | 'notifications' | 'security'

export const PERSONAL_TABS: readonly PersonalTab[] = ['profile', 'appearance', 'language', 'notifications', 'security']

export function personalRoute(tab: PersonalTab): string {
  return tab === 'profile' ? '/profile/settings' : `/profile/settings/${tab}`
}

const PERSONAL_PAGES: ReadonlyArray<{ tab: PersonalTab; icon: IconName; keywords: string[] }> = [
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
  anchor: string
  titleKey: string
  keywords: string[]
  ownerOnly?: boolean
}

/** Each personal setting's synonyms key is `settings-find-<anchor>-words`. */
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

/** Each workspace setting's synonyms key is `settings-find-<anchor>-words`. */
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
]

export function synonymsKeyFor(anchor: string): string {
  return `settings-find-${anchor}-words`
}

function registryEntryFor(route: string): SettingsEntry | undefined {
  return settingsEntriesForRoute(route)[0]
}

function groupLabelKey(entry: SettingsEntry): string {
  return SETTINGS_GROUPS.find((g) => g.key === entry.group)?.labelKey ?? 'admin-heading'
}

/** A setup flow step as a search entry: its title and search words, opening
 *  where the same thing lives in Settings (`settingsTo`, hash and all). A
 *  step with no search words, or one that lives outside Settings, isn't
 *  indexed. */
export function setupStepEntries(steps: readonly SetupFlowStep[]): SettingsSearchEntry[] {
  return steps
    .filter((s) => s.keywords.length > 0 && s.settingsTo !== '/')
    .map((s) => {
      const [route, anchor] = s.settingsTo.split('#')
      const personal = route.startsWith('/profile/settings')
      return {
        id: `step:${s.id}`,
        kind: 'step' as const,
        scope: personal ? ('personal' as const) : ('workspace' as const),
        route,
        anchor: anchor || undefined,
        titleKey: s.searchTitleKey ?? s.titleKey,
        areaKey: personal ? 'settings-sidebar-heading' : 'admin-heading',
        placeKey: 'settings-finish-setting-up',
        icon: s.icon,
        keywords: s.keywords,
        adminOnly: s.audience === 'admin',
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
      areaKey: 'settings-sidebar-heading',
      placeKey: 'settings-sidebar-heading',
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
        areaKey: 'settings-sidebar-heading',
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
      areaKey: 'admin-heading',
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
        anchor: s.anchor,
        titleKey: s.titleKey,
        areaKey: 'admin-heading',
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
  return e.anchor ? `${e.route}#${e.anchor}` : e.route
}

// ── Searching ──────────────────────────────────────────────────────────────

/** Reads a Fluent message; `null` (or the key) when it doesn't exist. */
export type Lookup = (key: string) => string | null | undefined

export interface SettingsSearchResult {
  entry: SettingsSearchEntry
  score: number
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
