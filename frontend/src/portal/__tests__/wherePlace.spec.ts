/**
 * The Where field on a new portal request (location 1.2): shown only when the
 * requester's client opens at least one place to them, folded into "At ..."
 * for a lone place, and sent with the request. No map: the portal never
 * draws one.
 */
import { afterEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { PiniaColada } from '@pinia/colada'
import { createMemoryHistory, createRouter } from 'vue-router'
import { mountWithProviders } from '@/test/mountWithProviders'

const service = vi.hoisted(() => ({
  getMe: vi.fn(async () => ({ uuid: 'u', name: 'Pat', email: null, effective_locale: 'en-US', scope: { kind: 'full' } })),
  getNotice: vi.fn(async () => ({ notice: null, following: false })),
  listMyApprovals: vi.fn(async () => []),
  followNotice: vi.fn(),
  signOut: vi.fn(async () => {}),
  listRequestTypes: vi.fn(async () => []),
  listPlaces: vi.fn(async (): Promise<unknown[]> => []),
  searchHelpArticles: vi.fn(async () => []),
  createMyTicket: vi.fn(async () => ({ id: 9, number: 5 })),
}))
vi.mock('@/portal/service', () => service)
vi.mock('@nosdesk/core/services/publicService', () => ({
  publicService: { getSettings: vi.fn(async () => ({})) },
}))

import NewTicketView from '@/portal/views/NewTicketView.vue'

const HEAD_OFFICE = { site_id: 3, location_id: null, label: 'Head office' }
const BOARDROOM = { site_id: 3, location_id: 8, label: 'Head office › Boardroom' }

let wrapper: VueWrapper | null = null
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  document.body.innerHTML = ''
  vi.clearAllMocks()
})

async function mount(places: unknown[]) {
  service.listPlaces.mockResolvedValue(places)
  const stub = { template: '<div />' }
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/tickets', component: stub },
      { path: '/tickets/new', component: stub },
      { path: '/tickets/:number', component: stub },
    ],
  })
  await router.push('/tickets/new')
  wrapper = mountWithProviders(NewTicketView as never, {}, {}, [router, [PiniaColada, {}] as never])
  await flushPromises()
  return wrapper
}

async function send(page: VueWrapper) {
  await page.find('input').setValue('Projector won’t turn on')
  await page.find('form').trigger('submit')
  await flushPromises()
}

describe('the Where field on a new request', () => {
  it('is absent when the requester sees no place', async () => {
    const page = await mount([])
    expect(page.text()).not.toContain('portal-where-label')
    await send(page)
    expect(service.createMyTicket).toHaveBeenCalledWith('Projector won’t turn on', '', [], null, null)
  })

  it('folds a lone place into one line, and sends it', async () => {
    const page = await mount([HEAD_OFFICE])
    expect(page.text()).toContain('portal-where-label')
    expect(page.text()).toContain('portal-where-at')
    expect(page.text()).toContain('portal-where-change')
    expect(page.findAll('[role="radio"]')).toHaveLength(0)
    await send(page)
    expect(service.createMyTicket).toHaveBeenCalledWith(
      'Projector won’t turn on',
      '',
      [],
      null,
      HEAD_OFFICE,
    )
  })

  it('lists several by name path, none chosen until the requester picks one', async () => {
    const page = await mount([BOARDROOM, HEAD_OFFICE])
    const radios = page.findAll('[role="radio"]')
    // Each place, then "None of these".
    expect(radios).toHaveLength(3)
    expect(radios[0].text()).toContain('Boardroom')
    expect(radios[2].attributes('aria-checked')).toBe('true')
    await radios[0].trigger('click')
    await send(page)
    expect(service.createMyTicket).toHaveBeenCalledWith(
      'Projector won’t turn on',
      '',
      [],
      null,
      BOARDROOM,
    )
  })

  it('draws no map', async () => {
    const page = await mount([BOARDROOM, HEAD_OFFICE])
    expect(page.find('svg[aria-label*="map" i]').exists()).toBe(false)
    expect(page.html()).not.toMatch(/LocationMap|tile/i)
  })
})
