import { afterEach, describe, expect, it, vi } from 'vitest'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { OwnFeedback } from '@nosdesk/core/services/bugReportsService'

// The Help page: the one place for documentation, problem reports, feature
// requests and help, with the person's own requests under them. On Cloud it
// states the terms where the person decides; self-hosted it points at the
// project's public issues and states no Nosdesk terms.

const { hosted, mine, send, openSearch } = await vi.hoisted(async () => {
  const { ref } = await import('vue')
  return { hosted: ref(true), mine: vi.fn(), send: vi.fn(), openSearch: vi.fn() }
})
vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  isHostedDeploymentRef: hosted,
}))
vi.mock('@nosdesk/core/services/bugReportsService', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  feedbackService: { send, mine },
}))
vi.mock('@/composables/useGlobalSearch', () => ({ useGlobalSearch: () => ({ openSearch }) }))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))

import HelpAndFeedbackView from '@/views/HelpAndFeedbackView.vue'

function request(over: Partial<OwnFeedback>): OwnFeedback {
  return {
    id: 1,
    kind: 'help',
    body: 'Replies go missing',
    query: null,
    state: 'answered',
    state_changed_at: null,
    answer: 'Check the forwarding rule.',
    answered_at: '2026-12-02T00:00:00Z',
    link: null,
    release_version: null,
    received_at: '2026-12-01T00:00:00Z',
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

async function mountPage(isHosted: boolean, existing: OwnFeedback[] = []) {
  hosted.value = isHosted
  mine.mockResolvedValue(existing)
  wrapper = mountWithProviders(HelpAndFeedbackView, {}, {}, [[PiniaColada, {}] as never])
  await flushPromises()
}

const text = () => document.body.textContent ?? ''
const click = async (selector: string) => {
  ;(document.querySelector(selector) as HTMLElement).click()
  await flushPromises()
}

describe('the Help page', () => {
  it('offers every way to find help, in rows', async () => {
    await mountPage(true)
    for (const id of ['docs', 'problem', 'feature', 'help']) {
      expect(document.querySelector(`[data-testid="help-row-${id}"]`), id).toBeTruthy()
    }
    await click('[data-testid="help-row-docs"]')
    expect(openSearch).toHaveBeenCalledWith('documentation')
  })

  it('on Cloud, states the terms and promises no response time', async () => {
    await mountPage(true)
    expect(document.querySelector('[data-testid="help-terms"]')?.textContent).toContain('help-terms')
    expect(text()).toContain('help-row-help-description-hosted')
    expect(document.querySelector('[data-testid="help-row-github"]')).toBeNull()
  })

  it('self-hosted, points at the public issues and the server\'s own people', async () => {
    await mountPage(false)
    expect(document.querySelector('[data-testid="help-terms"]')).toBeNull()
    expect(text()).toContain('help-row-help-description-self-hosted')
    const github = document.querySelector('[data-testid="help-row-github"]') as HTMLAnchorElement
    expect(github.href).toBe('https://github.com/Nosdesk/Nosdesk/issues')
  })

  it('lists the person\'s own requests with their answers', async () => {
    await mountPage(true, [request({})])
    expect(mine).toHaveBeenCalled()
    expect(text()).toContain('Replies go missing')
    expect(text()).toContain('Check the forwarding rule.')
  })

  it('shows a sent request in Your requests at once, as received', async () => {
    await mountPage(true, [])
    send.mockResolvedValue(request({ id: 7, kind: 'feature', body: 'Quiet hours', state: 'received', answer: null }))
    await click('[data-testid="help-row-feature"]')
    const textarea = document.querySelector('textarea') as HTMLTextAreaElement
    textarea.value = 'Quiet hours'
    textarea.dispatchEvent(new Event('input'))
    await flushPromises()
    ;(document.querySelector('form') as HTMLFormElement).dispatchEvent(new Event('submit'))
    await flushPromises()
    expect(send.mock.calls[0][0]).toMatchObject({ kind: 'feature', body: 'Quiet hours' })
    const rows = Array.from(document.querySelectorAll('[data-testid="your-request"]'))
    expect(rows).toHaveLength(1)
    expect(rows[0].textContent).toContain('Quiet hours')
    expect(rows[0].textContent).toContain('help-state-received')
  })
})
