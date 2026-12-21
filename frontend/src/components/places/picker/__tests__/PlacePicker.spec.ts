import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { seedPlaces } from '@/views/__tests__/placesTestKit'
import PlacePicker from '../PlacePicker.vue'
import PlacePickerHost from '../PlacePickerHost.vue'
import { readRecentPlaces } from '../recentPlaces'

// One picker for tickets, assets, moves and stand-ins. It lists before it
// asks for typing, searches addresses only when asked, never forces a
// location inside a site, and names an address before an asset can be put
// there.

const api = vi.hoisted(() => ({ search: vi.fn(), createSite: vi.fn(), setSitePin: vi.fn(), listUserAddresses: vi.fn() }))
vi.mock('@nosdesk/core/services/locationService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/locationService')>()),
  locationService: { search: api.search },
}))
vi.mock('@nosdesk/core/services/placesService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesService')>()),
  placesService: { createSite: api.createSite, setSitePin: api.setSitePin },
}))
vi.mock('@nosdesk/core/services/userContactService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/userContactService')>()),
  listUserAddresses: api.listUserAddresses,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
const env = vi.hoisted(() => ({ map: { value: true } }))
vi.mock('@/composables/usePlacesMap', async () => {
  const { computed } = await import('vue')
  return {
    usePlacesMap: () => ({
      mapOn: computed(() => env.map.value),
      tileSource: computed(() => (env.map.value ? { scheme: 'spike', base: 'https://tiles.test' } : null)),
    }),
  }
})
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({
    name: 'LocationMap',
    emits: ['center'],
    setup(_p, { emit, expose }) {
      expose({ setView: () => {} })
      return () => h('button', { 'data-testid': 'map-stub', onClick: () => emit('center', { lat: -37.81, lon: 144.96 }) })
    },
  }),
}))

const ADDRESS = { id: 71, user_uuid: 'u1', address_type: 'home', is_primary: true, street: '27 Earl St', city: 'Windsor', region: 'VIC', postal_code: '3181', country: 'AU', source: null, label: null }
const FOUND = {
  status: 'found', reason: null, message: null, country: 'AU', country_from: null, countries: ['AU'],
  candidates: [{ label: '3/12 Raleigh St, Windsor VIC 3181', precision: 'house', position: { lat: -37.85, lon: 144.99 }, place_confirmed: true, approximate: false, source: 'G-NAF', locality: 'Windsor', postcode: '3181', region: 'VIC', country: 'AU' }],
}

let wrapper: VueWrapper
async function mountPicker(props: Record<string, unknown> = {}) {
  wrapper = mountWithProviders(PlacePicker, props, {}, [PiniaColada])
  await flushPromises()
  return wrapper
}
const step = () => wrapper.find('[data-testid="place-picker"]').attributes('data-step')
const rows = () => wrapper.findAll('[data-testid="place-picker-row"]')
const row = (text: string) => rows().find((r) => r.text().includes(text))!
const chosen = () => (wrapper.findComponent(PlacePicker).emitted('choose') ?? []).map((e) => e[0])
async function type(text: string, enter = false) {
  const find = wrapper.find('[data-testid="place-picker-find"]')
  await find.setValue(text)
  if (enter) await find.trigger('keydown', { key: 'Enter' })
  await flushPromises()
}

beforeEach(() => {
  pool.reset()
  localStorage.clear()
  seedPlaces()
  env.map.value = true
  for (const fn of Object.values(api)) fn.mockReset()
  api.listUserAddresses.mockResolvedValue([ADDRESS])
})
afterEach(() => wrapper?.unmount())

describe('the list', () => {
  it("leads with the requester's address and copies it on the tap", async () => {
    await mountPicker({ requester: { uuid: 'u1', name: 'Priya Raman' } })
    expect(wrapper.text()).toContain('place-picker-for')
    await row('27 Earl St').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'person_address', addressId: 71 })
  })

  it("shows no suggestion when the person's addresses can't be read", async () => {
    api.listUserAddresses.mockRejectedValue(new Error('403'))
    await mountPicker({ requester: { uuid: 'u1', name: 'Priya Raman' } })
    expect(wrapper.text()).not.toContain('place-picker-for')
    expect(rows().length).toBeGreaterThan(0)
  })

  it('leads the requester\'s group with where they work, which links the site and location on the tap', async () => {
    pool.upsert('user', 'u1', { uuid: 'u1', name: 'Priya Raman', work_site_id: 1, work_location_id: 14 })
    await mountPicker({ requester: { uuid: 'u1', name: 'Priya Raman' } })
    const texts = rows().map((r) => r.text())
    expect(texts.findIndex((x) => x.includes('place-picker-works-at'))).toBeLessThan(texts.findIndex((x) => x.includes('27 Earl St')))
    const works = row('place-picker-works-at')
    expect(works.text()).toContain('Head office › Level 2')
    await works.trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'site', siteId: 1, locationId: 14, label: 'Head office › Level 2' })
    expect(readRecentPlaces()).toEqual([{ siteId: 1, locationId: 14 }])
  })

  it('asks where at their site when they work at the site itself, and shows it with no address of theirs', async () => {
    api.listUserAddresses.mockResolvedValue([])
    pool.upsert('user', 'u1', { uuid: 'u1', name: 'Priya Raman', work_site_id: 1, work_location_id: null })
    await mountPicker({ requester: { uuid: 'u1', name: 'Priya Raman' } })
    expect(wrapper.text()).toContain('place-picker-for')
    await row('place-picker-works-at').trigger('click')
    expect(step()).toBe('where')
    await wrapper.find('[data-testid="place-picker-confirm"]').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'site', siteId: 1, locationId: null })
  })

  it('leaves out archived sites', async () => {
    await mountPicker()
    expect(wrapper.text()).toContain('Van 3')
    expect(wrapper.text()).not.toContain('Old depot')
  })

  it('offers only the sites a rule keeps, in the list, in Find and inside them', async () => {
    await mountPicker({ accepts: 'site', siteFits: (s: { id: number }) => s.id !== 1 })
    expect(wrapper.text()).toContain('Van 3')
    expect(wrapper.text()).not.toContain('Head office')
    await type('studio')
    expect(rows()).toHaveLength(0)
    await type('head')
    expect(rows()).toHaveLength(0)
  })
})

describe('a site with locations inside', () => {
  it('asks where, with anywhere chosen, and one more tap confirms', async () => {
    await mountPicker()
    await row('Head office').trigger('click')
    expect(step()).toBe('where')
    expect(chosen()).toHaveLength(0)
    expect(wrapper.find('[role="option"][aria-selected="true"]').text()).toContain('place-picker-anywhere')
    await wrapper.find('[data-testid="place-picker-confirm"]').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'site', siteId: 1, locationId: null })
  })

  it('takes a location when one is picked, and remembers ids only', async () => {
    await mountPicker()
    await row('Head office').trigger('click')
    await wrapper.findAll('[role="option"]').find((o) => o.text().includes('Studio B'))!.trigger('click')
    await wrapper.find('[data-testid="place-picker-confirm"]').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'site', siteId: 1, locationId: 13, label: 'Head office › Level 1 › Studio B' })
    expect(readRecentPlaces()).toEqual([{ siteId: 1, locationId: 13 }])
  })

  it('a site with nothing inside is chosen on the first tap', async () => {
    await mountPicker()
    await row('Van 3').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'site', siteId: 2, locationId: null })
  })
})

describe('find and address search', () => {
  it('filters names as you type without searching addresses', async () => {
    await mountPicker()
    await type('studio')
    expect(rows().map((r) => r.text())).toEqual([expect.stringContaining('Studio B')])
    expect(api.search).not.toHaveBeenCalled()
  })

  it('searches on Enter and lists candidates with their precision', async () => {
    api.search.mockResolvedValue(FOUND)
    await mountPicker()
    await type('3/12 raleigh st windsor', true)
    expect(api.search).toHaveBeenCalledWith('3/12 raleigh st windsor', null)
    expect(wrapper.text()).toContain('place-picker-precision-house')
    await row('3/12 Raleigh St').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'candidate' })
  })

  it('says why a PO box has no place, and offers nothing typed for it', async () => {
    api.search.mockResolvedValue({ ...FOUND, status: 'declined', candidates: [], reason: 'postal_address' })
    await mountPicker()
    await type('po box 412 prahran', true)
    expect(wrapper.find('[data-testid="place-picker-declined"]').text()).toContain('place-picker-declined-po-box')
    expect(wrapper.find('[data-testid="place-picker-typed"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="place-picker-pin"]').exists()).toBe(true)
  })

  it('offers the countries the server can search when one is needed, and remembers the pick', async () => {
    api.search.mockResolvedValueOnce({ ...FOUND, status: 'declined', candidates: [], reason: 'country_needed', country: null, countries: ['AU', 'NZ'] })
    api.search.mockResolvedValueOnce(FOUND)
    await mountPicker()
    await type('12 high st', true)
    await wrapper.find('[data-testid="place-picker-declined"] button').trigger('click')
    await flushPromises()
    expect(api.search).toHaveBeenLastCalledWith('12 high st', 'AU')
    expect(wrapper.text()).toContain('3/12 Raleigh St')
  })

  it('with the map off there is no address search and no pin', async () => {
    env.map.value = false
    await mountPicker()
    expect(wrapper.find('[data-testid="place-picker-pin"]').exists()).toBe(false)
    await type('12 high st', true)
    expect(api.search).not.toHaveBeenCalled()
    await wrapper.find('[data-testid="place-picker-typed"]').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'typed', text: '12 high st' })
  })
})

describe('a dropped pin', () => {
  it('confirms the spot under the pin', async () => {
    await mountPicker()
    await wrapper.find('[data-testid="place-picker-pin"]').trigger('click')
    await wrapper.find('[data-testid="map-stub"]').trigger('click')
    await wrapper.find('[data-testid="place-picker-confirm"]').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'pin', latitude: -37.81, longitude: 144.96 })
  })

  it('offers "Use where I am" on a phone only', async () => {
    Object.defineProperty(navigator, 'geolocation', { value: { getCurrentPosition: vi.fn() }, configurable: true })
    await mountPicker()
    await wrapper.find('[data-testid="place-picker-pin"]').trigger('click')
    expect(wrapper.find('[data-testid="place-picker-locate"]').exists()).toBe(false)
    wrapper.unmount()
    await mountPicker({ phone: true })
    await wrapper.find('[data-testid="place-picker-pin"]').trigger('click')
    const locate = wrapper.find('[data-testid="place-picker-locate"]')
    expect(locate.exists()).toBe(true)
    await locate.trigger('click')
    expect(navigator.geolocation.getCurrentPosition).toHaveBeenCalledTimes(1)
  })
})

describe('an asset’s place is a site', () => {
  it('names a dropped pin first, makes the site, sets its pin and answers with the site', async () => {
    api.createSite.mockResolvedValue({ id: 9, name: 'Gate 4' })
    api.setSitePin.mockResolvedValue({ id: 9, name: 'Gate 4' })
    await mountPicker({ accepts: 'site' })
    await wrapper.find('[data-testid="place-picker-pin"]').trigger('click')
    await wrapper.find('[data-testid="map-stub"]').trigger('click')
    await wrapper.find('[data-testid="place-picker-confirm"]').trigger('click')
    expect(step()).toBe('name')
    expect(chosen()).toHaveLength(0)
    await wrapper.find('form input').setValue('Gate 4')
    await wrapper.find('form').trigger('submit')
    await flushPromises()
    expect(api.createSite).toHaveBeenCalledWith({ name: 'Gate 4' })
    expect(api.setSitePin).toHaveBeenCalledWith(9, -37.81, 144.96)
    expect(chosen()[0]).toMatchObject({ kind: 'site', siteId: 9, locationId: null })
  })
})

describe('only an address', () => {
  it('lists no site, finds none by name, and answers with the address itself', async () => {
    api.search.mockResolvedValue(FOUND)
    await mountPicker({ accepts: 'address' })
    expect(wrapper.text()).not.toContain('Head office')
    expect(wrapper.find('[data-testid="place-picker-pin"]').exists()).toBe(true)
    expect(wrapper.find('[data-testid="place-picker-find"]').attributes('placeholder')).toBe('place-picker-find-address')
    await type('studio')
    expect(rows()).toHaveLength(0)
    await type('3/12 raleigh st windsor', true)
    await row('3/12 Raleigh St').trigger('click')
    // No name step: the host makes the site, in its own request.
    expect(step()).toBe('list')
    expect(api.createSite).not.toHaveBeenCalled()
    expect(chosen()[0]).toMatchObject({ kind: 'candidate' })
  })

  it('with the map off keeps the address as typed', async () => {
    env.map.value = false
    await mountPicker({ accepts: 'address' })
    expect(wrapper.text()).toContain('place-picker-empty-address')
    await type('12 high st')
    await wrapper.find('[data-testid="place-picker-typed"]').trigger('click')
    expect(chosen()[0]).toMatchObject({ kind: 'typed', text: '12 high st' })
  })
})

describe('whether the place is someone’s home', () => {
  const ask = () => wrapper.find('[data-testid="place-picker-home"]')

  it('is said at the foot of the list, and goes while another place is looked for', async () => {
    await mountPicker({ home: true })
    const toggle = ask().findComponent({ name: 'ToggleSwitch' })
    expect(toggle.props('modelValue')).toBe(true)
    toggle.vm.$emit('update:modelValue', false)
    expect(wrapper.findComponent(PlacePicker).emitted('mark')).toEqual([[false]])
    expect(chosen()).toEqual([])
    await type('studio')
    expect(ask().exists()).toBe(false)
  })

  it('is not asked unless the host asks it', async () => {
    await mountPicker()
    expect(ask().exists()).toBe(false)
    wrapper.unmount()
    wrapper = mountWithProviders(PlacePickerHost, { open: true, anchor: document.body, forcePhone: true }, {}, [PiniaColada])
    await flushPromises()
    expect(wrapper.findComponent(PlacePicker).props('home')).toBe(null)
  })
})
