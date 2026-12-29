import { describe, expect, it } from 'vitest'
import enUS from '../../../../../i18n/locales/en-US/main.ftl?raw'
import frFR from '../../../../../i18n/locales/fr-FR/main.ftl?raw'
import nlNL from '../../../../../i18n/locales/nl-NL/main.ftl?raw'
import { SETTINGS_ENTRIES, settingsEntriesForRoute } from '@/components/admin/settingsRegistry'
import type { SetupFlowStep } from '@/components/setupFlow/setupFlowSteps'
import {
  PERSONAL_SETTINGS,
  PERSONAL_TABS,
  SETTINGS_INDEX,
  WORKSPACE_SETTINGS,
  buildSettingsIndex,
  entryLocation,
  searchSettings,
  visibleSettingsIndex,
  type SettingsSearchEntry,
} from './settingsIndex'

// Every view and component, raw, to check the index against what renders.
const sources = import.meta.glob(['../../../**/*.vue', '../../../**/*.ts', '!**/*.spec.ts', '!**/__tests__/**'], {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>

function keysOf(ftl: string): Map<string, string> {
  const out = new Map<string, string>()
  for (const m of ftl.matchAll(/^([a-zA-Z][\w-]*) = ?(.*)$/gm)) out.set(m[1], m[2])
  return out
}
const catalogues = { 'en-US': keysOf(enUS), 'fr-FR': keysOf(frFR), 'nl-NL': keysOf(nlNL) }

/** A tiny catalogue lookup: the first line of the message (enough here). */
const lookupIn = (locale: keyof typeof catalogues) => (key: string) => catalogues[locale].get(key) ?? null

const allAnchors = [...PERSONAL_SETTINGS.map((s) => s.anchor), ...WORKSPACE_SETTINGS.map((s) => s.anchor)]

describe('settings index, against the app', () => {
  it('names only anchors that some view or component renders', () => {
    const missing = allAnchors.filter(
      (anchor) =>
        !Object.values(sources).some(
          (src) =>
            src.includes(`data-setting-anchor="${anchor}"`) ||
            src.includes(`id="${anchor}"`) ||
            // Anchors held in a map a template binds (`:data-setting-anchor`).
            (src.includes(':data-setting-anchor') && src.includes(`'${anchor}'`)) ||
            // Or built from a prefix there: `notification-defaults-${group.category}`.
            [...src.matchAll(/:data-setting-anchor="`([\w-]+)\$\{/g)].some((m) => anchor.startsWith(m[1])),
        ),
    )
    expect(missing).toEqual([])
  })

  it('keeps ids and anchors unique', () => {
    const ids = SETTINGS_INDEX.map((e) => e.id)
    expect(new Set(ids).size).toBe(ids.length)
    expect(new Set(allAnchors).size).toBe(allAnchors.length)
  })

  it('puts every workspace setting on a registered page', () => {
    for (const s of WORKSPACE_SETTINGS) {
      expect(settingsEntriesForRoute(s.route), s.route).toHaveLength(1)
    }
  })

  it('puts every personal setting on a tab the settings page offers', () => {
    const view = Object.entries(sources).find(([p]) => p.endsWith('views/ProfileSettingsView.vue'))?.[1] ?? ''
    const tabs = /const validTabs = \[([^\]]+)\]/.exec(view)?.[1] ?? ''
    for (const tab of PERSONAL_TABS) expect(tabs).toContain(`'${tab}'`)
    for (const s of PERSONAL_SETTINGS) expect(PERSONAL_TABS).toContain(s.tab)
  })

  it('indexes every registered page', () => {
    const pages = SETTINGS_INDEX.filter((e) => e.kind === 'page' && e.scope === 'workspace')
    expect(pages).toHaveLength(SETTINGS_ENTRIES.length)
  })

  it('has every title, crumb and search-word message in en-US, fr-FR and nl-NL', () => {
    const keys = new Set<string>()
    for (const e of SETTINGS_INDEX) {
      ;[e.titleKey, e.areaKey, e.placeKey].forEach((k) => k && keys.add(k))
      // Search words are optional; where en-US has them, so do the others.
      if (e.synonymsKey && catalogues['en-US'].has(e.synonymsKey)) keys.add(e.synonymsKey)
    }
    for (const [locale, catalogue] of Object.entries(catalogues)) {
      const missing = [...keys].filter((k) => !catalogue.has(k))
      expect(missing, locale).toEqual([])
    }
  })
})

describe('visibleSettingsIndex', () => {
  const tenantRoutes = SETTINGS_ENTRIES.filter((e) => e.tier === 'tenant')

  it('shows a workspace admin no platform setting or page', () => {
    const seen = visibleSettingsIndex(SETTINGS_INDEX, {
      workspaceEntries: tenantRoutes,
      identityManaged: false,
      isOwner: false,
      isAdmin: true,
    })
    expect(seen.some((e) => e.registryEntry?.tier === 'platform')).toBe(false)
    expect(seen.some((e) => e.id === 'setting:regional-time-zone')).toBe(true)
    // The export card renders for the owner only.
    expect(seen.some((e) => e.id === 'setting:system-export')).toBe(false)
  })

  it('shows someone who is not an admin their own settings only', () => {
    const seen = visibleSettingsIndex(SETTINGS_INDEX, {
      workspaceEntries: [],
      identityManaged: false,
      isOwner: false,
      isAdmin: false,
    })
    expect(seen.length).toBeGreaterThan(0)
    expect(seen.every((e) => e.scope === 'personal')).toBe(true)
  })

  it('leaves out what a Nosdesk account owns on hosted', () => {
    const seen = visibleSettingsIndex(SETTINGS_INDEX, {
      workspaceEntries: [],
      identityManaged: true,
      isOwner: false,
      isAdmin: false,
    })
    expect(seen.some((e) => e.id === 'setting:security-password')).toBe(false)
    expect(seen.some((e) => e.id === 'setting:security-sessions')).toBe(true)
  })
})

describe('searchSettings', () => {
  const everyone = visibleSettingsIndex(SETTINGS_INDEX, {
    workspaceEntries: SETTINGS_ENTRIES.filter((e) => e.tier === 'tenant'),
    identityManaged: false,
    isOwner: true,
    isAdmin: true,
  })
  const en = lookupIn('en-US')
  const ids = (q: string, t = en, d: (k: string) => string | null = en) =>
    searchSettings(everyone, q, t, d).map((r) => r.entry.id)

  it('finds a single setting, not only its page, and links to its row', () => {
    const top = searchSettings(everyone, 'time zone', en, en)[0].entry
    expect(top.kind).toBe('setting')
    expect(['setting:language-time-zone', 'setting:regional-time-zone']).toContain(top.id)
    expect(entryLocation(top)).toMatch(/#(language|regional)-time-zone$/)
  })

  it('finds both time zones, personal first, however it is spelled', () => {
    for (const q of ['time zone', 'timezone', 'Time-Zone']) {
      const found = ids(q)
      expect(found, q).toContain('setting:language-time-zone')
      expect(found, q).toContain('setting:regional-time-zone')
      expect(found.indexOf('setting:language-time-zone'), q).toBeLessThan(found.indexOf('setting:regional-time-zone'))
    }
  })

  it('finds by the words people use: macros, logo, 2fa, dark mode', () => {
    expect(ids('macros')[0]).toBe('page:/admin/saved-replies')
    expect(ids('logo')).toContain('setting:branding-logo')
    expect(ids('2fa')[0]).toBe('setting:security-two-factor')
    expect(ids('dark mode')).toContain('setting:appearance-theme')
  })

  it('finds a French word for a French reader, and the English one too', () => {
    const fr = lookupIn('fr-FR')
    expect(ids('fuseau', fr, en)).toContain('setting:language-time-zone')
    expect(ids('mot de passe', fr, en)[0]).toBe('setting:security-password')
    expect(ids('password', fr, en)[0]).toBe('setting:security-password')
    expect(ids('daltonien', fr, en)).toContain('setting:appearance-color-blind')
  })

  it('finds a Dutch word for a Dutch reader', () => {
    const nl = lookupIn('nl-NL')
    expect(ids('wachtwoord', nl, en)[0]).toBe('setting:security-password')
    expect(ids('tijdzone', nl, en)).toContain('setting:regional-time-zone')
  })

  it('never searches a missing message as its key', () => {
    const echo = (k: string) => k
    expect(searchSettings(everyone, 'settings find', echo, () => null)).toEqual([])
  })

  it('finds nothing for nonsense', () => {
    expect(ids('zzqx')).toEqual([])
  })
})

describe('setup flow steps in the index', () => {
  const steps: SetupFlowStep[] = [
    {
      id: 'phone',
      part: 'personal',
      icon: 'phone' as SetupFlowStep['icon'],
      titleKey: 'setup-flow-phone-title',
      bodyKey: 'setup-flow-phone-body',
      settingsTo: '/profile/settings/notifications',
      keywords: ['phone', 'mobile app', 'qr'],
    },
    {
      id: 'requests',
      part: 'workspace',
      icon: 'email',
      titleKey: 'setup-flow-requests-title',
      bodyKey: 'setup-flow-requests-body',
      settingsTo: '/admin/setup#setup-email',
      keywords: ['email', 'first ticket'],
    },
    {
      id: 'areas',
      part: 'welcome',
      icon: 'home' as SetupFlowStep['icon'],
      titleKey: 'setup-flow-areas-title',
      bodyKey: 'setup-flow-areas-body',
      settingsTo: '/',
      keywords: [],
    },
  ]
  const index = buildSettingsIndex(steps)
  const titles = (k: string) => (k.startsWith('setup-flow-') ? `Step ${k}` : en(k))
  const en = lookupIn('en-US')

  it('indexes a step by its own words and opens where it lives in Settings', () => {
    const phone = index.find((e) => e.id === 'step:phone') as SettingsSearchEntry
    expect(phone).toBeDefined()
    // Given at its earlier address, it opens at the current one.
    expect(entryLocation(phone)).toBe('/settings/notifications')
    const requests = index.find((e) => e.id === 'step:requests') as SettingsSearchEntry
    expect(entryLocation(requests)).toBe('/admin/setup#setup-email')
    expect(index.some((e) => e.id === 'step:areas')).toBe(false)
  })

  it('finds a step by "QR" and keeps admin steps from staff', () => {
    const staff = visibleSettingsIndex(index, { workspaceEntries: [], identityManaged: false, isOwner: false, isAdmin: false })
    expect(searchSettings(staff, 'qr', titles).map((r) => r.entry.id)).toContain('step:phone')
    expect(staff.some((e) => e.id === 'step:requests')).toBe(false)
  })

  it("names the notifications step in words that hold for everyone, since new requests page owners and admins only", () => {
    const real = buildSettingsIndex().find((e) => e.id === 'step:notifications') as SettingsSearchEntry
    expect(real.titleKey).toBe('setup-flow-notifications-title-agent')
  })
})
