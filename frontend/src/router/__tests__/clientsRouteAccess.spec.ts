import { describe, expect, it, vi } from 'vitest'

// Clients are staff's (location 1.2, P15): the list and a client's page carry
// the staff gate in the real route table, so a requester, who may belong to
// a client, is never shown one. Only the session and services are stubbed.

vi.mock('extendable-media-recorder', () => ({ MediaRecorder: class {}, register: async () => {} }))
vi.mock('extendable-media-recorder-wav-encoder', () => ({ connect: async () => ({}) }))

vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  fetchInstanceConfig: async () => {},
  getWorkspaceRouting: () => 'path',
  isHostedDeployment: () => true,
}))
vi.mock('@nosdesk/core/services/authService', async (importOriginal) => {
  const actual = await importOriginal<{ default: object }>()
  return {
    ...actual,
    default: { ...actual.default, checkSetupStatus: async () => ({ requires_setup: false }) },
  }
})

const agent = {
  isAuthenticated: true,
  loading: false,
  user: { uuid: 'agent-1', workspace_role: 'agent', platform_role: null },
  isAdmin: false,
  isTechnician: true,
  isAuditReviewer: false,
  isPlatformAdmin: false,
  ensureWorkspaceIdentity: async () => {},
}
vi.mock('@/stores/auth', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  useAuthStore: () => agent,
}))
vi.mock('@/stores/workspaceReset', () => ({
  resetWorkspaceScopedState: async () => {},
  enterWorkspace: async () => {},
}))
vi.mock('@nosdesk/core/stores/featureFlags', () => ({
  useFeatureFlagsStore: () => ({ loaded: true, loading: false, load: async () => {} }),
}))
vi.mock('@nosdesk/core/stores/workflowStates', () => ({
  useWorkflowStatesStore: () => ({ loaded: true, loading: false, load: async () => {} }),
}))
vi.mock('@/sync/lifecycle', () => ({ ensureSyncRuntime: async () => {} }))

import router from '@/router'
import { ensureSignedInTransport } from '@/test/workspaceRouter'
import { canOpenRoute, type RouteViewer } from '../access'

ensureSignedInTransport()

const viewer = (overrides: Partial<RouteViewer>): RouteViewer => ({
  isAdmin: false,
  isAuditReviewer: false,
  isPlatformAdmin: false,
  ...overrides,
})

describe('the Clients routes', () => {
  const paths = ['/acme/clients', '/acme/clients/3']

  it('resolve to the clients pages', () => {
    expect(router.resolve(paths[0]).name).toBe('clients')
    expect(router.resolve(paths[1]).name).toBe('client-view')
  })

  it.each(paths)('%s is staff only', (path) => {
    const matched = router.resolve(path).matched
    expect(canOpenRoute(matched, viewer({ isTechnician: false, workspaceRole: 'user' }))).toBe(false)
    expect(canOpenRoute(matched, viewer({ isTechnician: true, workspaceRole: 'agent' }))).toBe(true)
  })
})
