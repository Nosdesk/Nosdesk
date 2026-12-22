import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import type { VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import { SETTINGS_ENTRIES } from '../settingsRegistry'

// The admin sidebar and the admin index list the same settings, in the same
// groups and order, for the same person: both read the registry.

vi.mock('vue-router', () => ({
  RouterLink: defineComponent({
    props: { to: { type: String, required: true } },
    setup: (props, { slots }) => () => h('a', { href: props.to, 'data-route': props.to }, slots.default?.()),
  }),
  useRoute: () => ({ path: '/admin', params: {} }),
}))
vi.mock('@/router/workspaceRouting', () => ({ workspacePath: () => '/admin' }))
vi.mock('@/platform', () => ({ openExternalUrl: vi.fn() }))
const hosted = vi.hoisted(() => ({ value: false }))
vi.mock('@nosdesk/core/services/instanceConfig', () => ({
  isHostedDeployment: () => hosted.value,
  getControlPlaneUrl: () => 'https://cp.invalid',
}))
const auth = vi.hoisted(() => ({
  isAdmin: true,
  isAuditReviewer: false,
  isPlatformAdmin: false,
  isOwner: false,
}))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => auth }))

import AdminSidebar from '../AdminSidebar.vue'
import AdminIndexView from '@/views/AdminIndexView.vue'

const REGISTRY_ROUTES = new Set(SETTINGS_ENTRIES.flatMap((e) => (e.route ? [e.route] : [])))

const mounted: VueWrapper[] = []
afterEach(() => {
  mounted.splice(0).forEach((w) => w.unmount())
  Object.assign(auth, { isAdmin: true, isAuditReviewer: false, isPlatformAdmin: false, isOwner: false })
  hosted.value = false
})

/** Each group heading with the links under it, as the surface renders them. */
function listing(component: object): string[][] {
  const w = mountWithProviders(component)
  mounted.push(w)
  // Only the settings links: the sidebar also has its way back to the app.
  const links = w
    .findAll('a')
    .map((a) => a.attributes('data-route') ?? a.attributes('href') ?? '')
    .filter((href) => REGISTRY_ROUTES.has(href) || href.startsWith('https://cp.invalid'))
  const headings = w
    .findAll('h2, h3')
    .map((e) => e.text())
    .filter((t) => t.startsWith('settings-group-'))
  return [headings, links as string[]]
}

const people = {
  'a workspace admin': {},
  'a platform admin': { isPlatformAdmin: true },
  'an audit reviewer': { isAdmin: false, isAuditReviewer: true },
}

describe('the admin sidebar and index', () => {
  for (const [who, role] of Object.entries(people)) {
    it(`list the same entries for ${who}`, () => {
      Object.assign(auth, role)
      const sidebar = listing(AdminSidebar)
      const index = listing(AdminIndexView)
      expect(sidebar[1].length).toBeGreaterThan(0)
      expect(sidebar).toEqual(index)
    })
  }

  it('list the same entries on Cloud for the account owner', () => {
    hosted.value = true
    Object.assign(auth, { isOwner: true })
    expect(listing(AdminSidebar)).toEqual(listing(AdminIndexView))
  })

  it('list every workspace entry from the registry for a workspace admin', () => {
    const [, links] = listing(AdminSidebar)
    const expected = SETTINGS_ENTRIES.filter(
      (e) => e.route && e.tier !== 'platform' && e.deployment !== 'hosted',
    ).map((e) => e.route)
    expect(links).toEqual(expected)
    expect(links.slice(0, 2)).toEqual(['/admin/setup', '/admin/regional'])
  })
})
