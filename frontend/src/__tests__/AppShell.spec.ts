import { afterEach, describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'

// The signed-in frame keeps the workspace's sync pool subscribed for staff,
// whatever the width: a phone draws no sidebar, and every staff page (Places,
// Clients, a site, an asset's client) reads the pool.

const env = vi.hoisted(() => ({ staff: true }))
const subscription = vi.hoisted(() => ({ enabled: [] as (() => boolean)[] }))

vi.mock('@/sync/useWorkspaceGroup', async () => {
  const { ref } = await import('vue')
  return {
    useWorkspaceGroupSubscription: (_alongside?: unknown, enabled: () => boolean = () => true) => {
      subscription.enabled.push(enabled)
      return { ready: ref(true), populated: ref(true), failed: ref(false), retry: () => {} }
    },
  }
})
vi.mock('@/stores/auth', () => ({
  useAuthStore: () => ({
    get isTechnician() {
      return env.staff
    },
  }),
}))
const stub = vi.hoisted(() => (name: string) => ({ default: { name, render: () => null } }))
vi.mock('@/components/Navbar.vue', () => stub('Navbar'))
vi.mock('@/components/SiteHeader.vue', () => stub('SiteHeader'))
vi.mock('@/components/MobileSearchBar.vue', () => stub('MobileSearchBar'))
vi.mock('@/components/TrialReminderBanner.vue', () => stub('TrialReminderBanner'))
vi.mock('@/router', () => ({ warmAppViews: () => {} }))
vi.mock('@/composables/useWorkspaceSwitch', async () => {
  const { ref } = await import('vue')
  return { useWorkspaceSwitch: () => ({ isSwitchingWorkspace: ref(false) }) }
})
vi.mock('@/composables/useMobileSearch', async () => {
  const { ref } = await import('vue')
  return { useMobileSearch: () => ({ isActive: ref(false) }) }
})
vi.mock('@/composables/useNotificationSSE', () => ({ useNotificationSSE: () => {} }))
vi.mock('@/composables/useTicketDeletionCleanup', () => ({ useTicketDeletionCleanup: () => {} }))
vi.mock('@/composables/useDocDeletionCleanup', () => ({ useDocDeletionCleanup: () => {} }))
vi.mock('@/composables/useTitleManager', async () => {
  const { ref } = await import('vue')
  return { useTitleManager: () => ({
    pageTitle: ref(''),
    headerTicket: ref(null),
    currentDevice: ref(null),
    currentDocument: ref(null),
    isCustomTitleEditable: ref(false),
    isDeviceTitleEditable: ref(false),
    isTransitioning: ref(false),
  }) }
})

import AppShell from '@/AppShell.vue'

let wrapper: VueWrapper | null = null

async function mountShell(): Promise<void> {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/:pathMatch(.*)*', component: { render: () => h('div') } }],
  })
  await router.push('/places')
  await router.isReady()
  wrapper = mountWithProviders(AppShell, {}, {}, [router])
  await flushPromises()
}

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  subscription.enabled = []
  env.staff = true
})

describe('AppShell', () => {
  it('subscribes the workspace pool once for staff, with no sidebar involved', async () => {
    await mountShell()
    expect(subscription.enabled).toHaveLength(1)
    expect(subscription.enabled[0]()).toBe(true)
  })

  it('subscribes nothing for a requester', async () => {
    env.staff = false
    await mountShell()
    expect(subscription.enabled.every((on) => !on())).toBe(true)
  })
})
