import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'

// Places in the sidebar follows the workspace's `places` area: Shown sits
// between Assets and People, Tucked away moves to a More group at the end,
// Off draws nothing. A requester never sees the link. Clients follows
// People once the workspace has a client, for staff alone.

vi.mock('@nosdesk/core/services/instanceConfig', () => ({
  fetchInstanceConfig: async () => {},
  getWorkspaceRouting: () => 'host',
}))
vi.mock('@/stores/workspaceReset', () => ({
  resetWorkspaceScopedState: async () => {},
  enterWorkspace: async () => {},
}))
vi.mock('@/services/activeWorkspace', () => ({
  beginWorkspaceSwitch: () => {},
  activeWorkspaceSlug: () => null,
  setActiveWorkspaceSlug: () => {},
}))
vi.mock('@/composables/useNotificationFeed', () => ({
  useNotificationFeed: () => ({ unreadCount: ref(0) }),
}))
const caps = vi.hoisted(() => ({ clients: false }))
vi.mock('@/composables/useWorkspaceCapabilities', () => ({
  useWorkspaceCapabilities: () => ({ assetsVisible: ref(true), hasClients: ref(caps.clients) }),
}))
vi.mock('@/composables/useTriageCount', () => ({ useTriageCount: () => ref(0) }))
vi.mock('@/plugins/loader', () => ({ getSlotRegistrations: () => [] }))
vi.mock('@/components/documentationComponents/DocumentationNav.vue', () => ({
  default: { template: '<div />' },
}))
vi.mock('@/components/RecentTickets.vue', () => ({ default: { template: '<div />' } }))
const viewer = vi.hoisted(() => ({ staff: true }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: viewer.staff }) }))

import Navbar from '@/components/Navbar.vue'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { mountWithProviders } from '@/test/mountWithProviders'
import { makeWorkspaceRouter, stubRoute } from '@/test/workspaceRouter'

const routes = ['/', '/tickets', '/projects', '/assets', '/places', '/users', '/clients', '/documentation', '/inbox', '/help'].map((path) =>
  stubRoute(path, path === '/' ? 'home' : path.slice(1)),
)
const noopDirective = { install: (app: import('vue').App) => void app.directive('prefetch', {}) }

let wrapper: VueWrapper | null = null

async function sidebar(): Promise<string[]> {
  const router = makeWorkspaceRouter(routes)
  await router.push('/')
  wrapper = mountWithProviders(Navbar, {}, {}, [router, noopDirective])
  await flushPromises()
  // The desktop sidebar's links and group headings, top to bottom.
  const nav = wrapper.find('nav')
  return nav
    .findAll('a, h2, h3, [data-nav-group]')
    .map((el) => el.text())
    .filter(Boolean)
}

beforeEach(() => {
  viewer.staff = true
  caps.clients = false
  localStorage.setItem('navbarCollapsed', 'false')
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  resetWorkspaceFeatures()
})

describe('Places in the sidebar', () => {
  it('sits between Assets and People while the area is shown', async () => {
    applyWorkspaceFeatures({ places: 'shown' })
    const links = await sidebar()
    const at = (label: string) => links.indexOf(label)
    expect(at('nav-places')).toBeGreaterThan(at('nav-assets'))
    expect(at('nav-places')).toBeLessThan(at('nav-users'))
  })

  it('moves to the end, after Documentation, while the area is tucked away', async () => {
    applyWorkspaceFeatures({ places: 'tucked' })
    const links = await sidebar()
    expect(links.indexOf('nav-places')).toBeGreaterThan(links.indexOf('nav-documentation'))
    expect(wrapper!.text()).toContain('nav-group-more')
  })

  it('is not drawn while the area is off', async () => {
    applyWorkspaceFeatures({ places: 'off' })
    expect(await sidebar()).not.toContain('nav-places')
  })

  it('is not drawn for a requester', async () => {
    viewer.staff = false
    applyWorkspaceFeatures({ places: 'shown' })
    expect(await sidebar()).not.toContain('nav-places')
  })
})

describe('Clients in the sidebar', () => {
  it('is not drawn until the workspace has a client', async () => {
    applyWorkspaceFeatures({ places: 'shown' })
    expect(await sidebar()).not.toContain('nav-clients')
  })

  it('follows People once there is one', async () => {
    caps.clients = true
    applyWorkspaceFeatures({ places: 'shown' })
    const links = await sidebar()
    expect(links.indexOf('nav-clients')).toBe(links.indexOf('nav-users') + 1)
  })

  it('is not drawn for a requester, who may have a client of their own', async () => {
    caps.clients = true
    viewer.staff = false
    applyWorkspaceFeatures({ places: 'shown' })
    expect(await sidebar()).not.toContain('nav-clients')
  })
})
