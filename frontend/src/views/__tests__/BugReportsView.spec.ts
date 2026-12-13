import { afterEach, describe, expect, it, vi } from 'vitest'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { BugReportRow } from '@nosdesk/core/services/bugReportsService'

// The operator's list. Self-hosted, a feature request can be passed on to
// Nosdesk as a prefilled public issue the admin posts by hand: a link, and
// no call from this server.

const { hosted, list, apiCalls } = await vi.hoisted(async () => {
  const { ref } = await import('vue')
  return { hosted: ref(false), list: vi.fn(), apiCalls: vi.fn() }
})
vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  isHostedDeploymentRef: hosted,
  getServerVersion: () => '1.2.0',
}))
vi.mock('@nosdesk/core/services/bugReportsService', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  bugReportsService: { list, answer: vi.fn() },
}))
vi.mock('@nosdesk/core/apiClient', () => {
  const record = (method: string) => (...args: unknown[]) => {
    apiCalls(method, ...args)
    return Promise.resolve({ data: null })
  }
  return {
    default: { get: record('get'), post: record('post'), put: record('put'), patch: record('patch'), delete: record('delete') },
  }
})
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isPlatformAdmin: true }) }))

import BugReportsView from '@/views/admin/BugReportsView.vue'

function row(over: Partial<BugReportRow>): BugReportRow {
  return {
    id: 3,
    workspace_id: 1,
    user_uuid: '00000000-0000-0000-0000-000000000077',
    session_id: '00000000-0000-0000-0000-000000000088',
    description: 'Quiet hours for notifications',
    url: null,
    breadcrumbs: [],
    build_sha: 'abc123',
    user_agent: null,
    viewport: null,
    occurred_at: '2026-12-01T00:00:00Z',
    received_at: '2026-12-01T00:00:00Z',
    kind: 'feature',
    query: 'quiet hours',
    state: 'received',
    state_changed_at: null,
    answer: null,
    answered_at: null,
    link: null,
    release_version: null,
    ...over,
  }
}

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
  vi.clearAllMocks()
})

async function mountList(isHosted: boolean, rows: BugReportRow[]) {
  hosted.value = isHosted
  list.mockResolvedValue(rows)
  wrapper = mountWithProviders(BugReportsView, {}, {}, [[PiniaColada, {}] as never])
  await flushPromises()
}

const sendLinks = () => Array.from(document.querySelectorAll<HTMLAnchorElement>('[data-testid="send-to-nosdesk"]'))

describe('Send to Nosdesk', () => {
  it('self-hosted, opens a prefilled public issue for a feature request and calls nothing', async () => {
    await mountList(false, [row({}), row({ id: 4, kind: 'problem', url: '/tickets/9', query: null })])
    const links = sendLinks()
    expect(links).toHaveLength(1)
    const url = new URL(links[0].href)
    expect(`${url.origin}${url.pathname}`).toBe('https://github.com/Nosdesk/Nosdesk/issues/new')
    const body = url.searchParams.get('body') ?? ''
    expect(body).toContain('Quiet hours for notifications')
    expect(body).toContain('Nosdesk version: 1.2.0')
    expect(body).not.toContain('00000000-0000-0000-0000-000000000077')
    expect(links[0].target).toBe('_blank')

    links[0].addEventListener('click', (e) => e.preventDefault())
    links[0].click()
    await flushPromises()
    expect(apiCalls).not.toHaveBeenCalled()
  })

  it('on Cloud, is not offered: requests already reach Nosdesk', async () => {
    await mountList(true, [row({})])
    expect(sendLinks()).toHaveLength(0)
  })
})
