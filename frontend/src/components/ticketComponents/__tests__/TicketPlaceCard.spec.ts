import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, RouterLinkStub, type VueWrapper } from '@vue/test-utils'
import type { TicketPlace } from '@nosdesk/core/types/places'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { brief } from '@/views/__tests__/placesTestKit'
import TicketPlaceCard from '../TicketPlaceCard.vue'

// A ticket's place: its copy as chosen, or the requester's address as a
// suggestion that is copied only on a tap. A site that has moved asks, and
// a closed ticket's place is never changed.

const places = vi.hoisted(() => ({
  getTicketPlace: vi.fn(),
  ticketPlaceBrief: vi.fn(),
  setTicketPlace: vi.fn(),
  clearTicketPlace: vi.fn(),
  refreshTicketPlace: vi.fn(),
  keepTicketPlace: vi.fn(),
}))
const contact = vi.hoisted(() => ({ listUserAddresses: vi.fn(), listUserPhones: vi.fn() }))
vi.mock('@nosdesk/core/services/placesService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesService')>()),
  placesService: places,
}))
vi.mock('@nosdesk/core/services/userContactService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/userContactService')>()),
  ...contact,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
const env = vi.hoisted(() => ({ map: { value: true }, staff: true }))
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: env.staff }) }))
vi.mock('@/composables/usePlacesMap', async () => {
  const { computed } = await import('vue')
  return {
    usePlacesMap: () => ({
      mapOn: computed(() => env.map.value),
      tileSource: computed(() => (env.map.value ? { scheme: 'spike', base: 'https://tiles.test' } : null)),
    }),
  }
})
vi.mock('@/composables/useSyncActions', () => ({ useSyncActions: () => {} }))
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({ name: 'LocationMap', props: { pins: Array, interactive: Boolean }, setup: () => () => h('div', { 'data-testid': 'map-stub' }) }),
}))
vi.mock('@/components/places/picker/PlacePickerHost.vue', () => ({
  default: defineComponent({ name: 'PlacePickerHost', props: { open: Boolean, startAt: String, nameable: Object }, emits: ['choose', 'close'], setup: () => () => null }),
}))

function place(extra: Partial<TicketPlace> = {}): TicketPlace {
  return {
    ticket_id: 412, site_id: null, location_id: null, origin: 'typed', residential: true, has_point: true, precision: 'house',
    updated_at: '', label: null, street: '27 Earl St', city: 'Windsor', region: 'VIC', postal_code: '3181', country: 'AU',
    address: '27 Earl St, Windsor VIC 3181', latitude: -37.8561, longitude: 144.9921, place_confirmed: true, geocode_source: null,
    address_hash: null, origin_type: null, origin_person_uuid: null, site_moved: null, created_by: null, created_at: '', ...extra,
  }
}
const AT_SITE = { site_id: 1, origin: 'site' as const, residential: false, label: 'Head office › Studio B', address: '40 Moray St, Southbank VIC 3006' }
const HOME = { id: 71, user_uuid: 'u1', address_type: 'home', is_primary: true, street: '27 Earl St', city: 'Windsor', region: 'VIC', postal_code: '3181', country: 'AU', source: null, label: null }

let wrapper: VueWrapper
async function mountCard(props: Record<string, unknown> = {}) {
  wrapper = mountWithProviders(
    defineComponent({ components: { TicketPlaceCard, RouterLink: RouterLinkStub }, setup: (_p, { attrs }) => () => h(TicketPlaceCard, attrs) }),
    { ticketId: 412, ticketNumber: 412, requesterUuid: 'u1', requesterName: 'Priya Raman', ...props },
    {},
    [PiniaColada, { install: (app) => void app.component('RouterLink', RouterLinkStub) }],
  )
  await flushPromises()
  return wrapper
}
const card = () => wrapper.find('[data-testid="ticket-place"]')
const picker = () => wrapper.findComponent({ name: 'PlacePickerHost' })

beforeEach(() => {
  localStorage.clear()
  env.map.value = true
  env.staff = true
  resetWorkspaceFeatures()
  for (const fn of [...Object.values(places), ...Object.values(contact)]) fn.mockReset()
  places.ticketPlaceBrief.mockResolvedValue(brief())
  contact.listUserAddresses.mockResolvedValue([HOME])
  contact.listUserPhones.mockResolvedValue([])
})
afterEach(() => wrapper?.unmount())

describe('with a place', () => {
  it('shows the path, the address and the map, and reads no addresses', async () => {
    places.getTicketPlace.mockResolvedValue(place(AT_SITE))
    await mountCard()
    expect(card().attributes('data-state')).toBe('placed')
    expect(card().text()).toContain('Head office')
    expect(card().text()).toContain('40 Moray St, Southbank VIC 3006')
    expect(wrapper.find('[data-testid="map-stub"]').exists()).toBe(true)
    expect(contact.listUserAddresses).not.toHaveBeenCalled()
  })

  it('draws no map box while the map is off, and keeps Open in Maps', async () => {
    env.map.value = false
    places.getTicketPlace.mockResolvedValue(place())
    await mountCard()
    expect(wrapper.find('[data-testid="ticket-place-map"]').exists()).toBe(false)
    expect(wrapper.find('[data-testid="ticket-place-maps"]').attributes('href')).toContain('-37.856100,144.992100')
  })

  it('says why a pin is approximate, sends the address to Maps, and offers Move pin', async () => {
    places.getTicketPlace.mockResolvedValue(place({ precision: 'street', street: 'Earl St', address: 'Earl St, Windsor VIC 3181' }))
    await mountCard()
    expect(wrapper.find('[data-testid="ticket-place-approximate"]').text()).toBe('location-map-approximate-street')
    const href = wrapper.find('[data-testid="ticket-place-maps"]').attributes('href')!
    expect(href).toContain(encodeURIComponent('Earl St, Windsor VIC 3181'))
    expect(href).not.toContain('-37.85')
    await wrapper.find('[data-testid="ticket-place-move-pin"]').trigger('click')
    expect(picker().props()).toMatchObject({ open: true, startAt: 'pin' })
    // The moved pin keeps the address it is the pin of.
    places.setTicketPlace.mockResolvedValue(place())
    picker().vm.$emit('choose', { kind: 'pin', latitude: -37.85, longitude: 144.99, label: 'x' })
    await flushPromises()
    expect(places.setTicketPlace).toHaveBeenCalledWith(412, expect.objectContaining({ address: expect.objectContaining({ street: 'Earl St' }), pin: { latitude: -37.85, longitude: 144.99 } }))
  })

  it('removes the place', async () => {
    places.getTicketPlace.mockResolvedValue(place())
    places.clearTicketPlace.mockResolvedValue(undefined)
    contact.listUserAddresses.mockResolvedValue([])
    await mountCard()
    await wrapper.find('[data-testid="ticket-place-remove"]').trigger('click')
    await flushPromises()
    expect(places.clearTicketPlace).toHaveBeenCalledWith(412)
    expect(card().exists()).toBe(false)
  })

  it('offers to name an unnamed address through the picker', async () => {
    places.getTicketPlace.mockResolvedValue(place())
    await mountCard()
    expect(picker().props('nameable')).toMatchObject({ kind: 'typed', text: '27 Earl St', residential: true })
  })
})

describe('a suggestion', () => {
  it("shows the requester's address and stores nothing until the tap", async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.setTicketPlace.mockResolvedValue(place())
    await mountCard()
    expect(card().attributes('data-state')).toBe('suggested')
    expect(card().text()).toContain('27 Earl St, Windsor VIC 3181')
    expect(places.setTicketPlace).not.toHaveBeenCalled()
    await wrapper.find('[data-testid="ticket-place-use"]').trigger('click')
    await flushPromises()
    expect(places.setTicketPlace).toHaveBeenCalledWith(412, { address_id: 71 })
    expect(card().attributes('data-state')).toBe('placed')
  })

  it('draws nothing with no place and no address', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    contact.listUserAddresses.mockRejectedValue(new Error('403'))
    await mountCard()
    expect(card().exists()).toBe(false)
    // No card, so the ticket's details offer Add place instead.
    expect((wrapper.findComponent(TicketPlaceCard).vm as unknown as { addable: boolean }).addable).toBe(true)
  })

  it('leaves Add place to the card while it suggests an address', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    await mountCard()
    expect(card().exists()).toBe(true)
    expect((wrapper.findComponent(TicketPlaceCard).vm as unknown as { addable: boolean }).addable).toBe(false)
  })
})

describe('a site that has moved', () => {
  const moved = () => place({ ...AT_SITE, site_moved: { at: '2026-11-28T03:00:00Z' } })

  it('Update copies the site again', async () => {
    places.getTicketPlace.mockResolvedValue(moved())
    places.refreshTicketPlace.mockResolvedValue(place(AT_SITE))
    await mountCard()
    expect(wrapper.find('[data-testid="ticket-place-moved"]').exists()).toBe(true)
    await wrapper.find('[data-testid="ticket-place-update"]').trigger('click')
    await flushPromises()
    expect(places.refreshTicketPlace).toHaveBeenCalledWith(412)
    expect(wrapper.find('[data-testid="ticket-place-moved"]').exists()).toBe(false)
  })

  it('Keep is the ticket’s answer: the server holds it, so nobody is asked again', async () => {
    places.getTicketPlace.mockResolvedValue(moved())
    // The place as the server answers once Keep is stored: the same copy,
    // no question.
    places.keepTicketPlace.mockResolvedValue(place(AT_SITE))
    await mountCard()
    await wrapper.find('[data-testid="ticket-place-keep"]').trigger('click')
    await flushPromises()
    expect(places.keepTicketPlace).toHaveBeenCalledWith(412)
    expect(places.refreshTicketPlace).not.toHaveBeenCalled()
    expect(wrapper.find('[data-testid="ticket-place-moved"]').exists()).toBe(false)
    // Nothing is left on the device to remember the answer by.
    expect(Object.keys(localStorage).filter((k) => k.includes('kept'))).toEqual([])
  })

  it('asks again when the server says the site has moved once more', async () => {
    places.getTicketPlace.mockResolvedValue(place({ ...AT_SITE, site_moved: { at: '2026-12-01T00:00:00Z' } }))
    await mountCard()
    expect(wrapper.find('[data-testid="ticket-place-moved"]').exists()).toBe(true)
  })
})

describe('a closed ticket', () => {
  it('shows its place with nothing that writes, and no suggestion', async () => {
    places.getTicketPlace.mockResolvedValue(place({ ...AT_SITE, site_moved: { at: '2026-11-28T03:00:00Z' } }))
    await mountCard({ readonly: true })
    expect(card().exists()).toBe(true)
    for (const id of ['change', 'remove', 'update', 'keep', 'move-pin']) {
      expect(wrapper.find(`[data-testid="ticket-place-${id}"]`).exists()).toBe(false)
    }
    wrapper.unmount()
    places.getTicketPlace.mockResolvedValue(null)
    await mountCard({ readonly: true })
    expect(card().exists()).toBe(false)
    expect(contact.listUserAddresses).not.toHaveBeenCalled()
  })
})

describe('who sees it', () => {
  it('a requester sees nothing and asks the server nothing', async () => {
    env.staff = false
    places.getTicketPlace.mockResolvedValue(place())
    await mountCard()
    expect(card().exists()).toBe(false)
    expect(places.getTicketPlace).not.toHaveBeenCalled()
    expect(contact.listUserAddresses).not.toHaveBeenCalled()
  })

  it('nothing shows while the Places area is off', async () => {
    applyWorkspaceFeatures({ places: 'off' })
    places.getTicketPlace.mockResolvedValue(place())
    await mountCard()
    expect(card().exists()).toBe(false)
    expect(places.getTicketPlace).not.toHaveBeenCalled()
  })
})
