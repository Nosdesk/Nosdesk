import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

// The answer mail links one request on the app's Help page. A reader who is
// signed out goes through sign-in and back to that request; the guest help
// centre keeps /help. The real route table and guards run here.

vi.mock('extendable-media-recorder', () => ({ MediaRecorder: class {}, register: async () => {} }))
vi.mock('extendable-media-recorder-wav-encoder', () => ({ connect: async () => ({}) }))

vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  fetchInstanceConfig: async () => {},
  getWorkspaceRouting: () => 'host',
}))
const service = vi.hoisted(() => ({
  checkSetupStatus: vi.fn(),
  getCurrentUser: vi.fn(),
}))
vi.mock('@nosdesk/core/services/authService', async (importOriginal) => {
  const actual = await importOriginal<{ default: object }>()
  return { ...actual, default: { ...actual.default, ...service } }
})
vi.mock('@/stores/workspaceReset', () => ({
  resetWorkspaceScopedState: async () => {},
  enterWorkspace: async () => {},
}))
vi.mock('@/stores/theme', () => ({
  useThemeStore: () => ({ resetToDefault: vi.fn(), loadThemeFromUser: vi.fn() }),
}))
vi.mock('@nosdesk/core/stores/featureFlags', () => ({
  useFeatureFlagsStore: () => ({ loaded: true, loading: false, load: async () => {} }),
}))
vi.mock('@nosdesk/core/stores/workflowStates', () => ({
  useWorkflowStatesStore: () => ({ loaded: true, loading: false, load: async () => {} }),
}))
vi.mock('@/sync/lifecycle', () => ({ ensureSyncRuntime: vi.fn(async () => {}) }))

import '@/services/transport'
import router from '@/router'

const installed = { requires_setup: false, user_count: 3, microsoft_auth_enabled: false, oidc_enabled: false }

beforeEach(async () => {
  vi.clearAllMocks()
  document.cookie = 'csrf_token=; path=/; expires=Thu, 01 Jan 1970 00:00:00 GMT'
  localStorage.clear()
  service.checkSetupStatus.mockResolvedValue(installed)
  setActivePinia(createPinia())
  await router.replace('/login')
})

describe('the answer mail link, signed out', () => {
  it('goes through sign-in and back to the request', async () => {
    await router.push('/help-and-feedback/requests/42')

    const here = router.currentRoute.value
    expect(here.name).toBe('login')
    expect(here.query.redirect).toBe('/help-and-feedback/requests/42')
    // Where sign-in returns to is the Help page, opened on that request.
    const back = router.resolve(here.query.redirect as string)
    expect(back.name).toBe('help-request')
    expect(back.params.id).toBe('42')
  })

  it('leaves /help to the guest help centre', async () => {
    await router.push('/help')
    expect(router.currentRoute.value.name).toBe('public-help')
  })
})
