import { describe, expect, it } from 'vitest'
import enUS from '../../../../../i18n/locales/en-US/main.ftl?raw'
import frFR from '../../../../../i18n/locales/fr-FR/main.ftl?raw'
import nlNL from '../../../../../i18n/locales/nl-NL/main.ftl?raw'
import { SETTINGS_ENTRIES, type SettingsEntry } from '@/components/admin/settingsRegistry'
import { SETTINGS_INDEX, findSettings, visibleSettingsIndex, type SettingsSearchResult } from './settingsIndex'
import { SETTINGS_TOPICS, topicWordsKey, topicsFor } from './settingsTopics'

function keysOf(ftl: string): Map<string, string> {
  const out = new Map<string, string>()
  for (const m of ftl.matchAll(/^([a-zA-Z][\w-]*) = ?(.*)$/gm)) out.set(m[1], m[2])
  return out
}
const catalogues = { 'en-US': keysOf(enUS), 'fr-FR': keysOf(frFR), 'nl-NL': keysOf(nlNL) }
const lookupIn = (locale: keyof typeof catalogues) => (key: string) => catalogues[locale].get(key) ?? null
const en = lookupIn('en-US')

/** The index as one person sees it. */
function seenBy(who: { isAdmin: boolean; isOwner?: boolean; entries?: readonly SettingsEntry[] }) {
  return visibleSettingsIndex(SETTINGS_INDEX, {
    workspaceEntries: who.isAdmin ? (who.entries ?? SETTINGS_ENTRIES.filter((e) => e.tier === 'tenant')) : [],
    identityManaged: false,
    isOwner: who.isOwner ?? false,
    isAdmin: who.isAdmin,
  })
}
const admin = seenBy({ isAdmin: true, isOwner: true })
const ids = (results: SettingsSearchResult[]) => results.map((r) => r.entry.id)
const find = (q: string, entries = admin, t = en) => findSettings(entries, q, t, en)

describe('the topic map', () => {
  it('names only entries that are in the index', () => {
    const known = new Set(SETTINGS_INDEX.map((e) => e.id))
    const missing = SETTINGS_TOPICS.flatMap((t) => t.members.map((m) => m.id)).filter((id) => !known.has(id))
    expect(missing).toEqual([])
  })

  it('has every reason and topic word list in en-US, fr-FR and nl-NL', () => {
    const keys = new Set(SETTINGS_TOPICS.flatMap((t) => [topicWordsKey(t), ...t.members.map((m) => m.reasonKey)]))
    for (const [locale, catalogue] of Object.entries(catalogues)) {
      expect([...keys].filter((k) => !catalogue.has(k)), locale).toEqual([])
    }
  })

  it('is named by whole words and their endings, never a prefix', () => {
    expect(topicsFor('email').map((t) => t.id)).toEqual(['email'])
    expect(topicsFor('emails').map((t) => t.id)).toEqual(['email'])
    expect(topicsFor('ema')).toEqual([])
    expect(topicsFor('assignments').map((t) => t.id)).toEqual(['assignment'])
    expect(topicsFor('round robin').map((t) => t.id)).toEqual(['assignment'])
    expect(topicsFor('round')).toEqual([])
  })
})

describe('"email"', () => {
  const results = find('email')
  const found = ids(results)

  it('finds where email comes in, goes out, people’s own addresses and email notifications', () => {
    // Inbound: addresses and mailboxes.
    expect(found).toEqual(expect.arrayContaining(['page:/admin/channels', 'setting:channels-email-mailbox', 'setting:channels-forwarding-address', 'setting:setup-email']))
    // Outbound delivery.
    expect(found).toEqual(expect.arrayContaining(['page:/admin/email', 'setting:email-sending']))
    // A person's own addresses.
    expect(found).toContain('setting:profile-emails')
    // Email notification preferences, personal and the workspace's.
    expect(found).toEqual(expect.arrayContaining(['setting:notifications-channels', 'page:/admin/notification-defaults']))
  })

  it('puts what the word matched first, then related suggestions, each with a reason', () => {
    const firstRelated = results.findIndex((r) => r.related)
    expect(firstRelated).toBeGreaterThan(0)
    expect(results.slice(firstRelated).every((r) => r.related && en(r.related.reasonKey))).toBe(true)
    expect(results.slice(0, firstRelated).some((r) => r.related)).toBe(false)
    expect(new Set(found).size).toBe(found.length)
    const mailbox = results.find((r) => r.entry.id === 'setting:channels-email-mailbox')
    expect(mailbox?.related?.reasonKey).toBe('settings-topic-reason-inbound')
  })
})

describe('"alerts" and "notifications"', () => {
  it.each(['alerts', 'notifications', 'alert'])('%s finds personal notifications, the defaults and SLA warnings', (q) => {
    const found = ids(find(q))
    expect(found).toContain('setting:notifications-channels')
    expect(found).toContain('page:/admin/notification-defaults')
    expect(found).toContain('setting:sla-policies')
  })
})

describe('"assignments"', () => {
  it.each(['assignments', 'assignment', 'assign'])('%s finds rules, routing and groups', (q) => {
    const found = ids(find(q))
    expect(found).toEqual(expect.arrayContaining(['page:/admin/rules', 'setting:rules-starters', 'page:/admin/groups']))
  })

  it('never offers unrelated system settings', () => {
    const found = ids(find('assignments'))
    for (const unrelated of ['page:/admin/system-settings', 'setting:system-info', 'setting:system-export', 'page:/admin/teams', 'page:/admin/regional', 'page:/admin/settings/branding']) {
      expect(found).not.toContain(unrelated)
    }
  })
})

describe('who sees what', () => {
  it('shows someone who is not an admin only their own settings, related ones included', () => {
    const results = find('email', seenBy({ isAdmin: false }))
    expect(results.length).toBeGreaterThan(0)
    expect(results.every((r) => r.entry.scope === 'personal')).toBe(true)
    expect(ids(results)).toEqual(expect.arrayContaining(['setting:profile-emails', 'setting:notifications-channels']))
  })

  it('keeps a platform page from a workspace admin, and offers it to an operator', () => {
    expect(ids(find('email'))).not.toContain('page:/admin/inbound/unrouted')
    const operator = seenBy({ isAdmin: true, isOwner: true, entries: SETTINGS_ENTRIES })
    expect(ids(find('email', operator))).toContain('page:/admin/inbound/unrouted')
  })
})

describe('other languages', () => {
  it('names a topic by a French word for a French reader', () => {
    const found = ids(find('courriel', admin, lookupIn('fr-FR')))
    expect(found).toEqual(expect.arrayContaining(['page:/admin/email', 'setting:profile-emails']))
  })

  it('names a topic by a Dutch word for a Dutch reader', () => {
    const found = ids(find('toewijzing', admin, lookupIn('nl-NL')))
    expect(found).toContain('page:/admin/rules')
  })
})
