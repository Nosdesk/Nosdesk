import { afterEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'

// The one form for a problem, a feature request and a request for help. It
// says who reads what is sent: the Nosdesk team on Cloud, this server's
// administrators self-hosted. Only a problem carries the page and the steps
// before it, and the page is the one the person came to Help from.

const { hosted, send } = await vi.hoisted(async () => {
  const { ref } = await import('vue')
  return { hosted: ref(true), send: vi.fn() }
})
vi.mock('@nosdesk/core/services/instanceConfig', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  isHostedDeploymentRef: hosted,
}))
vi.mock('@nosdesk/core/services/bugReportsService', async (importOriginal) => ({
  ...(await importOriginal<object>()),
  feedbackService: { send, mine: vi.fn(async () => []) },
}))

import FeedbackModal from '@/components/help/FeedbackModal.vue'

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
  vi.clearAllMocks()
})

async function open(props: Record<string, unknown>, isHosted = true) {
  hosted.value = isHosted
  wrapper = mountWithProviders(FeedbackModal, { isOpen: true, ...props })
  await flushPromises()
}

async function typeAndSend(text: string) {
  const textarea = document.querySelector('textarea') as HTMLTextAreaElement
  textarea.value = text
  textarea.dispatchEvent(new Event('input'))
  await flushPromises()
  ;(document.querySelector('form') as HTMLFormElement).dispatchEvent(new Event('submit'))
  await flushPromises()
}

describe('the feedback form', () => {
  it('on Cloud, says a problem goes to the Nosdesk team', async () => {
    await open({ kind: 'problem' }, true)
    const text = document.body.textContent ?? ''
    expect(text).toContain('feedback-form-context-problem-hosted')
    expect(text).not.toContain('feedback-form-context-problem-self-hosted')
  })

  it('self-hosted, says a request stays on this server', async () => {
    await open({ kind: 'feature' }, false)
    const text = document.body.textContent ?? ''
    expect(text).toContain('feedback-form-to-self-hosted')
    expect(text).toContain('help-terms')
  })

  it('sends a problem with the page the person came from, not the Help page', async () => {
    send.mockResolvedValue({ id: 1, kind: 'problem', body: 'Save does nothing', state: 'received' })
    await open({ kind: 'problem', page: '/tickets/42?token=secret' })
    await typeAndSend('Save does nothing')
    expect(send).toHaveBeenCalledTimes(1)
    const payload = send.mock.calls[0][0]
    expect(payload.kind).toBe('problem')
    expect(payload.body).toBe('Save does nothing')
    expect(payload.context.url).toBe('/tickets/42')
    expect(Array.isArray(payload.context.breadcrumbs)).toBe(true)
    expect(wrapper?.findComponent(FeedbackModal).emitted('sent')?.[0]?.[0]).toMatchObject({ id: 1, state: 'received' })
  })

  it('sends a feature request with its search and no page or steps', async () => {
    send.mockResolvedValue({ id: 2, kind: 'feature', body: 'Surveys', state: 'received' })
    await open({ kind: 'feature', query: 'csat', initialBody: 'customer satisfaction survey' })
    expect((document.querySelector('textarea') as HTMLTextAreaElement).value).toBe(
      'customer satisfaction survey',
    )
    await typeAndSend('Surveys after a ticket closes')
    const payload = send.mock.calls[0][0]
    expect(payload.kind).toBe('feature')
    expect(payload.query).toBe('csat')
    expect(payload.context).toBeUndefined()
  })

  it('keeps what was typed and says so when sending fails', async () => {
    send.mockRejectedValue(new Error('offline'))
    await open({ kind: 'help' })
    await typeAndSend('Replies go missing')
    expect(document.body.textContent).toContain('feedback-form-error')
    expect((document.querySelector('textarea') as HTMLTextAreaElement).value).toBe('Replies go missing')
    expect(wrapper?.findComponent(FeedbackModal).emitted('sent')).toBeUndefined()
  })

  it('stops a request too large to store, counting bytes, not characters', async () => {
    await open({ kind: 'help' })
    // 2100 accented characters fit the 4000-character box but not the
    // 4096 bytes the server stores.
    await typeAndSend('é'.repeat(2100))
    expect(document.body.textContent).toContain('feedback-form-too-long')
    expect(send).not.toHaveBeenCalled()
  })
})
