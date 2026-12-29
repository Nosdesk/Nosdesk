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
  useRouter: () => router,
}))
const router = vi.hoisted(() => ({
  push: vi.fn(),
  currentRoute: { value: { path: '/admin', params: {}, hash: '' } },
}))
vi.mock('@nosdesk/core/services/setupService', () => ({ setupService: { get: vi.fn().mockResolvedValue(null) } }))
const workspace = vi.hoisted(() => ({ path: '/admin' }))
vi.mock('@/router/workspaceRouting', () => ({ workspacePath: () => workspace.path }))
vi.mock('@/platform', () => ({ openExternalUrl: vi.fn(), isTauriRuntime: () => false }))
const hosted = vi.hoisted(() => ({ value: false }))
vi.mock('@nosdesk/core/services/instanceConfig', () => ({
  isHostedDeployment: () => hosted.value,
  getControlPlaneUrl: () => 'https://cp.invalid',
  isIdentityExternallyManaged: () => false,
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

describe('searching settings from the sidebar', () => {
  it('finds a single setting and opens its page at the row', async () => {
    const w = mountWithProviders(AdminSidebar)
    mounted.push(w)
    await w.find('input').setValue('currency')
    const result = w.find('[data-test="settings-search-result-setting:regional-currency"]')
    expect(result.exists()).toBe(true)
    // Personal settings come with it: one search for everything.
    expect(w.find('[data-test="settings-search-result-setting:language-currency"]').exists()).toBe(true)
    await result.trigger('click')
    expect(router.push).toHaveBeenCalledWith('/admin/regional#regional-currency')
  })

  it('shows what the words matched, then related settings with why they are there', async () => {
    const w = mountWithProviders(AdminSidebar)
    mounted.push(w)
    await w.find('input').setValue('email')
    const related = w.find('[data-test="settings-search-group-related"]')
    expect(related.exists()).toBe(true)
    expect(related.text()).toContain('settings-search-group-related')
    const mailbox = related.find('[data-test="settings-search-result-setting:channels-email-mailbox"]')
    expect(mailbox.text()).toContain('settings-topic-reason-inbound')
    // A match is never offered again as related.
    expect(related.find('[data-test="settings-search-result-page:/admin/email"]').exists()).toBe(false)
    expect(w.find('[data-test="settings-search-group-matches"] [data-test="settings-search-result-page:/admin/email"]').exists()).toBe(true)
  })

  it('says when nothing matches and offers the search of everything', async () => {
    const w = mountWithProviders(AdminSidebar)
    mounted.push(w)
    await w.find('input').setValue('zzqx')
    expect(w.find('[data-test="settings-search-empty"]').exists()).toBe(true)
  })

  it('lands on the row again when the result is the address already open', async () => {
    const { settingTargetRequests } = await import('@/composables/useSettingTarget')
    router.push.mockClear()
    router.currentRoute.value = { path: '/admin/regional', params: {}, hash: '#regional-currency' }
    workspace.path = '/admin/regional'
    const before = settingTargetRequests.value
    const w = mountWithProviders(AdminSidebar)
    mounted.push(w)
    await w.find('input').setValue('currency')
    await w.find('[data-test="settings-search-result-setting:regional-currency"]').trigger('click')
    expect(router.push).not.toHaveBeenCalled()
    expect(settingTargetRequests.value).toBe(before + 1)
    router.currentRoute.value = { path: '/admin', params: {}, hash: '' }
    workspace.path = '/admin'
  })

  it('opens the active result with Enter', async () => {
    router.push.mockClear()
    const w = mountWithProviders(AdminSidebar)
    mounted.push(w)
    const input = w.find('input')
    await input.setValue('logo')
    await input.trigger('keydown', { key: 'Enter' })
    expect(router.push).toHaveBeenCalledWith('/admin/settings/branding#branding-logo')
  })
})
