import { afterEach, describe, expect, it } from 'vitest'
import type { VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'
import type { OwnFeedback } from '@nosdesk/core/services/bugReportsService'
import YourRequests from '@/components/help/YourRequests.vue'

function request(over: Partial<OwnFeedback>): OwnFeedback {
  return {
    id: 1,
    kind: 'feature',
    body: 'A survey after each ticket',
    query: null,
    state: 'received',
    state_changed_at: null,
    answer: null,
    answered_at: null,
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
})

const rows = () => Array.from(document.querySelectorAll<HTMLElement>('[data-testid="your-request"]'))

describe('Your requests', () => {
  it('says what shows here when nothing has been sent', () => {
    wrapper = mountWithProviders(YourRequests, { requests: [] })
    expect(document.body.textContent).toContain('help-requests-empty')
  })

  it('shows a new request as received, with no answer', () => {
    wrapper = mountWithProviders(YourRequests, { requests: [request({})] })
    const [row] = rows()
    expect(row.textContent).toContain('help-state-received')
    expect(row.querySelector('[data-testid="your-request-answer"]')).toBeNull()
  })

  it('shows the answer, the release it shipped in and the link', () => {
    wrapper = mountWithProviders(YourRequests, {
      requests: [
        request({
          state: 'shipped',
          release_version: '1.2.1',
          answer: 'It is in Settings, Surveys.',
          answered_at: '2026-12-10T00:00:00Z',
          link: 'https://nosdesk.com/roadmap/surveys',
        }),
      ],
    })
    const [row] = rows()
    expect(row.textContent).toContain('help-requests-shipped-in')
    expect(row.textContent).not.toContain('help-state-shipped')
    expect(row.querySelector('[data-testid="your-request-answer"]')?.textContent).toContain(
      'It is in Settings, Surveys.',
    )
    expect(row.querySelector('a[href="https://nosdesk.com/roadmap/surveys"]')).toBeTruthy()
  })

  it('marks the request a link opened', () => {
    wrapper = mountWithProviders(YourRequests, {
      requests: [request({ id: 1 }), request({ id: 2 })],
      focusId: 2,
    })
    const [first, second] = rows()
    expect(first.getAttribute('aria-current')).toBeNull()
    expect(second.getAttribute('aria-current')).toBe('true')
    expect(second.id).toBe('request-2')
  })
})
