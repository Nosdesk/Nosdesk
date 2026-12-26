import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, RouterLinkStub, type VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { seedPlaces } from '@/views/__tests__/placesTestKit'

// The client someone belongs to and the site they work at, on one card.
// Each row is there only when the workspace has something to choose.

vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: true }) }))
vi.mock('@/components/places/picker/PlacePickerHost.vue', () => ({
  default: defineComponent({ name: 'PlacePickerHost', setup: () => () => null }),
}))

import UserWorkCard from '../UserWorkCard.vue'

const UUID = '019a0000-0000-7000-8000-0000000000c1'

let wrapper: VueWrapper
async function mountCard(showClient: boolean, showWorkSite: boolean) {
  wrapper = mountWithProviders(
    defineComponent({ setup: () => () => h(UserWorkCard, { uuid: UUID, showClient, showWorkSite, workSiteEditable: true, name: 'Ivy Stone' }) }),
    {},
    {},
    [PiniaColada, { install: (app) => void app.component('RouterLink', RouterLinkStub) }],
  )
  await flushPromises()
}
const has = (id: string) => wrapper.find(`[data-testid="${id}"]`).exists()

beforeEach(() => {
  pool.reset()
  seedPlaces()
  pool.upsert('client', 7, { id: 7, name: 'Acme Freight', code: null, archived_at: null, updated_at: '' })
  pool.upsert('user', UUID, { uuid: UUID, name: 'Ivy Stone', client_id: 7, work_site_id: 1, work_location_id: null })
})
afterEach(() => {
  wrapper?.unmount()
  pool.reset()
})

describe("a person's Work card", () => {
  it('holds the client and the work site, each with the way to its page', async () => {
    await mountCard(true, true)
    expect(wrapper.findAll('[data-testid="user-work"]')).toHaveLength(1)
    expect(wrapper.find('[data-testid="user-client"]').text()).toContain('Acme Freight')
    expect(wrapper.find('[data-testid="user-work-site"]').text()).toContain('Head office')
    const links = wrapper.findAllComponents(RouterLinkStub).map((l) => l.props('to'))
    expect(links).toEqual(['/clients/7', '/places/1'])
  })

  it('shows one row where the workspace has only one of them', async () => {
    await mountCard(false, true)
    expect(has('user-client')).toBe(false)
    expect(has('user-work-site')).toBe(true)
  })

  it('shows a work site cleared by a change of client', async () => {
    await mountCard(true, true)
    pool.patch('user', UUID, { client_id: null, work_site_id: null })
    await flushPromises()
    expect(wrapper.find('[data-testid="user-work-site"]').text()).toContain('user-work-site-placeholder')
  })
})
