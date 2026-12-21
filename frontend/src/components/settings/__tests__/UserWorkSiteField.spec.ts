import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, RouterLinkStub, type VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { seedPlaces } from '@/views/__tests__/placesTestKit'

// Where a person works, on their page: a site and a location inside it,
// from their pool row. Staff who may edit their contact details choose it
// through the place picker and clear it; the server's refusal (a home,
// another client's site) is said and the row goes back. Anyone else reads
// it as text.

const api = vi.hoisted(() => ({ setPersonWorkSite: vi.fn() }))
vi.mock('@nosdesk/core/services/clientsService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/clientsService')>()),
  clientsService: { setPersonWorkSite: api.setPersonWorkSite },
}))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: true }) }))
// The picker host, to choose from and to see which client leads it.
vi.mock('@/components/places/picker/PlacePickerHost.vue', () => ({
  default: defineComponent({
    name: 'PlacePickerHost',
    props: { open: Boolean, accepts: String, client: Object, siteFits: Function },
    emits: ['choose', 'close'],
    setup: () => () => null,
  }),
}))

import UserWorkSiteField from '../UserWorkSiteField.vue'

const UUID = '019a0000-0000-7000-8000-0000000000c1'

let wrapper: VueWrapper
async function mountCard(props: Record<string, unknown> = {}) {
  wrapper = mountWithProviders(
    defineComponent({ setup: (_p, { attrs }) => () => h(UserWorkSiteField, attrs) }),
    { uuid: UUID, editable: true, name: 'Ivy Stone', ...props },
    {},
    [{ install: (app) => void app.component('RouterLink', RouterLinkStub) }],
  )
  await flushPromises()
  return wrapper
}
const card = () => wrapper.find('[data-testid="user-work-site"]')
const host = () => wrapper.findComponent({ name: 'PlacePickerHost' })
const row = () => pool.get<Record<string, unknown>>('user', UUID)

beforeEach(() => {
  pool.reset()
  seedPlaces()
  pool.upsert('user', UUID, { uuid: UUID, name: 'Ivy Stone', work_site_id: 1, work_location_id: 13 })
  api.setPersonWorkSite.mockReset()
})
afterEach(() => {
  wrapper?.unmount()
  pool.reset()
})

describe('where someone works', () => {
  it('shows the site and the location inside it, with the way to its page', async () => {
    await mountCard()
    expect(card().text()).toContain('Head office')
    expect(card().text()).toContain('Studio B')
    expect(wrapper.findAllComponents(RouterLinkStub).map((l) => l.props('to'))).toContain('/places/1/13')
    expect(host().props('accepts')).toBe('site')
  })

  it('saves a site chosen in the picker, and clears it', async () => {
    api.setPersonWorkSite.mockResolvedValue({ user_uuid: UUID, site_id: 2, location_id: null })
    await mountCard()
    host().vm.$emit('choose', { kind: 'site', siteId: 2, locationId: null, label: 'Van 3' })
    await flushPromises()
    expect(api.setPersonWorkSite).toHaveBeenCalledWith(UUID, 2, null)
    expect(row()).toMatchObject({ work_site_id: 2, work_location_id: null })
    expect(card().text()).toContain('Van 3')

    api.setPersonWorkSite.mockResolvedValue({ user_uuid: UUID, site_id: null, location_id: null })
    await wrapper.find('[data-testid="place-field-clear"]').trigger('click')
    await flushPromises()
    expect(api.setPersonWorkSite).toHaveBeenLastCalledWith(UUID, null, null)
    expect(card().text()).toContain('user-work-site-placeholder')
  })

  it("says why the server refused, and puts the person's row back", async () => {
    api.setPersonWorkSite.mockRejectedValue({
      response: { status: 422, data: { message: 'That site belongs to another client.' } },
    })
    await mountCard()
    host().vm.$emit('choose', { kind: 'site', siteId: 2, locationId: null, label: 'Van 3' })
    await flushPromises()
    expect(row()).toMatchObject({ work_site_id: 1, work_location_id: 13 })
    expect(card().text()).toContain('Head office')
    expect(card().text()).toContain('That site belongs to another client.')
  })

  it("leads the picker with the person's client's sites", async () => {
    pool.upsert('client', 7, { id: 7, name: 'Acme Freight', code: null, archived_at: null, updated_at: '' })
    pool.patch('site', 2, { client_id: 7 })
    pool.patch('user', UUID, { client_id: 7 })
    await mountCard()
    expect(host().props('client')).toMatchObject({ id: 7, name: 'Acme Freight', siteIds: [2] })
  })

  it('offers no home and no other client’s site, as the server would refuse them', async () => {
    pool.patch('user', UUID, { client_id: 7 })
    await mountCard()
    const fits = host().props('siteFits') as (site: Record<string, unknown>) => boolean
    expect(fits({ id: 1, client_id: null, residential: false })).toBe(true)
    expect(fits({ id: 2, client_id: 7, residential: false })).toBe(true)
    expect(fits({ id: 3, client_id: 8, residential: false })).toBe(false)
    expect(fits({ id: 4, client_id: 7, residential: true })).toBe(false)
  })

  it('reads as text for someone who may not change it, and says an archived site is kept', async () => {
    pool.patch('user', UUID, { work_site_id: 3, work_location_id: null })
    await mountCard({ editable: false })
    expect(host().exists()).toBe(false)
    expect(wrapper.find('[data-testid="user-work-site-text"]').text()).toContain('Old depot')
    expect(card().text()).toContain('user-work-site-archived')
  })

  it('says nothing is set', async () => {
    pool.patch('user', UUID, { work_site_id: null, work_location_id: null })
    await mountCard({ editable: false })
    expect(wrapper.find('[data-testid="user-work-site-text"]').text()).toBe('user-work-site-none')
  })
})
