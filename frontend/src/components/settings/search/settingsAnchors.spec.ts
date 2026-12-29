/**
 * Every settings page can be landed on at a row, and every section on one
 * says where it is. Two checks, so coverage holds without an audit:
 *
 * - each registered in-app page has at least one indexed row
 *   (`WORKSPACE_SETTINGS`), so a search can open it at a setting;
 * - each `SectionCard` a registered page renders, in its own file or any
 *   component it imports, carries `data-setting-anchor` (static or bound).
 *
 * A new section without an anchor fails here; add the anchor, and an index
 * entry for it in `settingsIndex.ts`.
 */
import { describe, expect, it } from 'vitest'
import { posix } from 'node:path'
import routerSource from '@/router/index.ts?raw'
import { SETTINGS_ENTRIES } from '@/components/admin/settingsRegistry'
import { WORKSPACE_SETTINGS } from './settingsIndex'

// Every view and component, raw, keyed by its path under src/.
const raw = import.meta.glob(['/src/**/*.vue', '!**/__tests__/**'], {
  query: '?raw',
  import: 'default',
  eager: true,
}) as Record<string, string>
const sources = new Map(Object.entries(raw).map(([k, v]) => [k.replace(/^\/src\//, ''), v]))

/** Pages with no row an anchor would mean anything on, and why. */
const PAGES_WITHOUT_ROWS: Record<string, string> = {
  '/users': 'The people list, outside Settings; its add button is the app header’s.',
}

/** Components whose sections edit one record, opened from its row, so they
 *  have no fixed address to link to. */
const RECORD_EDITORS: Record<string, string> = {
  'components/admin/GroupConfigurationPanel.vue': 'Edits one group, opened from its row.',
}

/** The view file a registered route renders. */
function viewFor(route: string): string | undefined {
  const path = route === '/users' ? '/users' : route.replace(/^\/admin\//, '')
  const escaped = path.replace(/[/.*+?^${}()|[\]\\]/g, '\\$&')
  const m = new RegExp(`path: '${escaped}',[^}]*?import\\('([^']+)'\\)`).exec(routerSource)
  return m ? posix.normalize(posix.join('router', m[1])) : undefined
}

/** The `.vue` files a file imports, under src/. Shared primitives are left out. */
function importsOf(file: string): string[] {
  const src = sources.get(file) ?? ''
  return [...src.matchAll(/from\s+'((?:@\/|\.)[^']+\.vue)'/g)]
    .map((m) => (m[1].startsWith('@/') ? m[1].slice(2) : posix.normalize(posix.join(posix.dirname(file), m[1]))))
    .filter((f) => sources.has(f) && !f.startsWith('components/common/'))
}

/** A page's view and every component it pulls in. */
function treeOf(view: string): string[] {
  const seen = new Set([view])
  const queue = [view]
  while (queue.length) {
    for (const f of importsOf(queue.shift() as string)) {
      if (!seen.has(f)) {
        seen.add(f)
        queue.push(f)
      }
    }
  }
  return [...seen]
}

/** The opening tags of `SectionCard`s with no anchor. */
export function sectionsWithoutAnchor(src: string): string[] {
  return [...src.matchAll(/<SectionCard\b[^>]*>/g)].map((m) => m[0]).filter((tag) => !/data-setting-anchor=/.test(tag))
}

const pages = SETTINGS_ENTRIES.flatMap((e) => (e.route ? [e.route] : []))

describe('settings anchors', () => {
  it('finds the view of every registered page', () => {
    expect(pages.filter((r) => !viewFor(r) || !sources.has(viewFor(r) as string))).toEqual([])
  })

  it('gives every registered page at least one indexed row', () => {
    const withRows = (route: string) =>
      WORKSPACE_SETTINGS.some((s) => s.route === route || s.route.startsWith(`${route}/`))
    const missing = pages.filter((r) => !PAGES_WITHOUT_ROWS[r] && !withRows(r))
    expect(missing).toEqual([])
  })

  it('anchors every section a registered page renders', () => {
    const missing: string[] = []
    for (const route of pages) {
      for (const file of treeOf(viewFor(route) as string)) {
        if (RECORD_EDITORS[file]) continue
        for (const tag of sectionsWithoutAnchor(sources.get(file) ?? '')) missing.push(`${route} ${file}: ${tag}`)
      }
    }
    expect(missing).toEqual([])
  })

  it('catches a section without an anchor', () => {
    expect(sectionsWithoutAnchor('<SectionCard content-padding="p-4">')).toHaveLength(1)
    expect(sectionsWithoutAnchor('<SectionCard data-setting-anchor="a">')).toEqual([])
    expect(sectionsWithoutAnchor('<SectionCard :data-setting-anchor="`a-${b}`">')).toEqual([])
  })

  it('keeps its exemptions to pages and files that exist', () => {
    for (const route of Object.keys(PAGES_WITHOUT_ROWS)) expect(pages).toContain(route)
    for (const file of Object.keys(RECORD_EDITORS)) expect(sources.has(file), file).toBe(true)
  })
})
