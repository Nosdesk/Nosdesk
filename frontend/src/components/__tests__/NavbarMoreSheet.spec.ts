import { afterEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'

// On a phone, admins reach Setup from the More sheet; everyone else's sheet
// has no such row.

vi.hoisted(() => {
  Object.defineProperty(window, 'innerWidth', { value: 390, configurable: true, writable: true })
})
const auth = vi.hoisted(() => ({ isAdmin: false }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => auth }))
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
vi.mock('@/composables/useWorkspaceCapabilities', () => ({
  useWorkspaceCapabilities: () => ({ assetsVisible: ref(true) }),
}))
vi.mock('@/composables/useTriageCount', () => ({ useTriageCount: () => ref(0) }))
vi.mock('@/plugins/loader', () => ({ getSlotRegistrations: () => [] }))
vi.mock('@/components/documentationComponents/DocumentationNav.vue', () => ({
  default: { template: '<div />' },
}))
vi.mock('@/components/RecentTickets.vue', () => ({ default: { template: '<div />' } }))

import Navbar from '@/components/Navbar.vue'
import { mountWithProviders } from '@/test/mountWithProviders'
import { makeWorkspaceRouter, stubRoute } from '@/test/workspaceRouter'

const routes = [
  stubRoute('/', 'home'),
  stubRoute('/tickets', 'tickets'),
  stubRoute('/projects', 'projects'),
  stubRoute('/assets', 'assets'),
  stubRoute('/users', 'users'),
  stubRoute('/documentation', 'documentation'),
  stubRoute('/inbox', 'inbox'),
  stubRoute('/help-and-feedback', 'help'),
  stubRoute('/admin/setup', 'admin-setup'),
]
const noopDirective = { install: (app: import('vue').App) => void app.directive('prefetch', {}) }

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  auth.isAdmin = false
})

async function mountSheet() {
  const router = makeWorkspaceRouter(routes)
  await router.push('/tickets')
  wrapper = mountWithProviders(Navbar, {}, {}, [router, noopDirective])
  await flushPromises()
  return wrapper
}

describe('the More sheet', () => {
  it('offers Setup to an admin', async () => {
    auth.isAdmin = true
    const page = await mountSheet()
    const setup = page.find('[data-testid="nav-more-setup"]')
    expect(setup.exists()).toBe(true)
    expect(setup.attributes('href')).toBe('/admin/setup')
    expect(page.find('[data-testid="nav-more-help"]').exists()).toBe(true)
  })

  it('has no Setup row for anyone else', async () => {
    const page = await mountSheet()
    expect(page.find('[data-testid="nav-more-setup"]').exists()).toBe(false)
    expect(page.find('[data-testid="nav-more-help"]').exists()).toBe(true)
  })
})
