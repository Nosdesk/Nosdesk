import { describe, expect, it, vi } from 'vitest'

// Every page under /admin belongs to exactly one settings registry entry, and
// its route guard agrees with that entry's tier: a platform page carries
// `platformAdminRequired`, a workspace page doesn't. The real route table runs
// here; only the services it imports at load are stubbed.

vi.mock('extendable-media-recorder', () => ({ MediaRecorder: class {}, register: async () => {} }))
vi.mock('extendable-media-recorder-wav-encoder', () => ({ connect: async () => ({}) }))

import router from '@/router'
import { SETTINGS_ENTRIES, settingsEntriesForRoute } from '@/components/admin/settingsRegistry'

/** Admin pages as app paths (`/admin/rules/:id`), redirects left out. */
const adminPages = router
  .getRoutes()
  .filter((r) => !r.redirect)
  .map((r) => ({ path: r.path.replace(/^\/:workspace\?/, ''), meta: r.meta }))
  .filter((r) => r.path.startsWith('/admin/') && !r.path.includes(':pathMatch'))

const pathOf = (route: string) => router.getRoutes().find((r) => r.path.replace(/^\/:workspace\?/, '') === route)

describe('the settings registry and the route table', () => {
  it('finds the admin pages', () => {
    expect(adminPages.length).toBeGreaterThan(40)
  })

  it('gives every admin page exactly one entry', () => {
    const wrong = adminPages
      .map((p) => ({ path: p.path, entries: settingsEntriesForRoute(p.path).map((e) => e.route) }))
      .filter((p) => p.entries.length !== 1)
    expect(wrong, JSON.stringify(wrong)).toEqual([])
  })

  it("guards each admin page as its entry's tier says", () => {
    const wrong = adminPages
      .map((p) => ({
        path: p.path,
        guarded: Boolean(p.meta.platformAdminRequired),
        tier: settingsEntriesForRoute(p.path)[0]?.tier,
      }))
      .filter((p) => p.guarded !== (p.tier === 'platform'))
    expect(wrong, JSON.stringify(wrong)).toEqual([])
  })

  it('points every in-app entry at a page that exists', () => {
    const missing = SETTINGS_ENTRIES.flatMap((e) => (e.route && !pathOf(e.route) ? [e.route] : []))
    expect(missing).toEqual([])
  })
})
