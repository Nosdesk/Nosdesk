import { afterEach, describe, expect, it, vi } from 'vitest'
import { flushPromises } from '@vue/test-utils'
import { PiniaColada } from '@pinia/colada'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'

vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
}))
const service = vi.hoisted(() => ({ get: vi.fn() }))
vi.mock('@nosdesk/core/services/setupService', () => ({ setupService: service }))

import FirstTicketsState from '@/components/views/FirstTicketsState.vue'

async function mountState(isAdmin: boolean, opts: { formOn?: boolean; onCreate?: () => void } = {}) {
  service.get.mockResolvedValue({ request_form: { enabled: opts.formOn ?? false, email_verification: false } })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: { template: '<div />' } },
      { path: '/:pathMatch(.*)*', component: { template: '<div />' } },
    ],
  })
  const w = mountWithProviders(FirstTicketsState, { isAdmin, onCreate: opts.onCreate }, {}, [
    router,
    [PiniaColada, {}] as never,
  ])
  await flushPromises()
  return w
}

afterEach(() => vi.clearAllMocks())

// The test bundle carries no catalogue, so keys render as themselves.
describe('FirstTicketsState', () => {
  it('shows an admin the three ways a ticket arrives, each into Setup, and the invite', async () => {
    const w = await mountState(true)
    const text = w.text()
    expect(text).toContain('ticket-list-first-title')
    expect(text).toContain('ticket-list-first-connect-mailbox')
    expect(text).toContain('ticket-list-first-create')
    expect(text).toContain('ticket-list-first-invite')
    expect(w.find('a[href="/admin/setup#setup-email"]').exists()).toBe(true)
    expect(w.find('a[href="/users"]').exists()).toBe(true)
    w.unmount()
  })

  it('sends an admin to turn the form on while it is off, instead of copying a dead link', async () => {
    const w = await mountState(true, { formOn: false })
    expect(w.text()).not.toContain('ticket-list-first-share-form')
    const link = w.find('a[href="/admin/setup#setup-request-form"]')
    expect(link.exists()).toBe(true)
    expect(link.text()).toBe('ticket-list-first-turn-on-form')
    w.unmount()
  })

  it('offers to copy the form link once the form is on', async () => {
    const w = await mountState(true, { formOn: true })
    expect(w.text()).toContain('ticket-list-first-share-form')
    expect(w.find('a[href="/admin/setup#setup-request-form"]').exists()).toBe(false)
    w.unmount()
  })

  it('shows an agent only the heading and create, and reads no setup', async () => {
    const w = await mountState(false)
    const text = w.text()
    expect(text).toContain('ticket-list-first-title')
    expect(text).toContain('ticket-list-first-create')
    expect(text).not.toContain('ticket-list-first-connect-mailbox')
    expect(text).not.toContain('ticket-list-first-share-form')
    expect(text).not.toContain('ticket-list-first-turn-on-form')
    expect(text).not.toContain('ticket-list-first-invite')
    expect(service.get).not.toHaveBeenCalled()
    w.unmount()
  })

  it('create asks the page action, not a route', async () => {
    let created = 0
    const w = await mountState(false, { onCreate: () => created++ })
    const btn = w.findAll('button').find((b) => b.text() === 'ticket-list-first-create')!
    await btn.trigger('click')
    expect(created).toBe(1)
    w.unmount()
  })
})
