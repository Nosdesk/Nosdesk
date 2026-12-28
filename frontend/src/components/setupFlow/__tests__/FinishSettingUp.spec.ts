import { describe, expect, it, vi } from 'vitest'
import { defineComponent, h, type App } from 'vue'
import { flushPromises } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { SetupFlowStep } from '../setupFlowSteps'

// Finish setting up lists the setup steps still open, each opening that one
// step and coming back here, and gives an admin the way into Setup. Nothing
// open, nothing shown.

// The template uses the globally registered RouterLink.
const RouterLinkStub = defineComponent({
  props: { to: { type: [String, Object], required: true } },
  setup: (props, { slots }) => () => h('a', { href: typeof props.to === 'string' ? props.to : JSON.stringify(props.to) }, slots.default?.()),
})
const withRouterLink = { install: (app: App) => void app.component('RouterLink', RouterLinkStub) }
vi.mock('@/platform/runtime', () => ({ isTauriRuntime: () => false }))
vi.mock('vue-router', () => ({ useRoute: () => ({ params: {}, fullPath: '/profile/settings' }) }))
vi.mock('@nosdesk/core/services/setupService', () => ({ setupService: { get: vi.fn().mockResolvedValue(null) } }))
const auth = vi.hoisted(() => ({ isAdmin: true }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => auth }))
const steps = vi.hoisted(() => ({ open: [] as SetupFlowStep[] }))
vi.mock('../setupFlowSteps', () => ({
  pendingSteps: () => steps.open,
  pendingKeyOf: (s: SetupFlowStep) => s.pendingKey ?? s.titleKey,
}))

import FinishSettingUp from '../FinishSettingUp.vue'

const phone: SetupFlowStep = {
  id: 'phone',
  audience: 'everyone',
  icon: 'bell',
  titleKey: 'setup-flow-phone-title',
  bodyKey: 'setup-flow-phone-body',
  pendingKey: 'setup-flow-phone-pending',
  settingsTo: '/profile/settings/notifications',
  keywords: ['phone'],
}

describe('FinishSettingUp', () => {
  it('shows nothing when no step is open', async () => {
    steps.open = []
    const w = mountWithProviders(FinishSettingUp, {}, {}, [withRouterLink])
    await flushPromises()
    expect(w.find('[data-test="finish-setting-up"]').exists()).toBe(false)
  })

  it('lists each open step by its pending line and opens that step, coming back here', async () => {
    steps.open = [phone]
    auth.isAdmin = true
    const w = mountWithProviders(FinishSettingUp, {}, {}, [withRouterLink])
    await flushPromises()
    expect(w.text()).toContain('settings-finish-setting-up')
    expect(w.text()).toContain('setup-flow-phone-pending')
    const row = JSON.parse(w.find('[data-test="finish-setting-up"] ul a').attributes('href')!)
    expect(row).toEqual({ name: 'setup-flow', params: { step: 'phone' }, query: { return: '/profile/settings' } })
    expect(JSON.parse(w.find('[data-test="finish-setting-up-all"]').attributes('href')!).name).toBe('admin-setup')
  })

  it('gives staff who are not admins no way into Setup', async () => {
    steps.open = [phone]
    auth.isAdmin = false
    const w = mountWithProviders(FinishSettingUp, {}, {}, [withRouterLink])
    await flushPromises()
    expect(w.find('[data-test="finish-setting-up-all"]').exists()).toBe(false)
  })
})
