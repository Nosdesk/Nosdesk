import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, RouterLinkStub, type VueWrapper } from '@vue/test-utils'
import type { SuggestedSite, TicketPlace } from '@nosdesk/core/types/places'
import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'
import { brief } from '@/views/__tests__/placesTestKit'
import TicketPlaceCard from '../TicketPlaceCard.vue'

// A ticket's place: its copy as chosen, or a suggestion that is copied only
// on a tap: where the requester works, else their client's only site, else
// their own address when they have no client. A site that has moved asks, a
// closed ticket's place is never changed, and an address or a pin carries
// the home marker.

const places = vi.hoisted(() => ({
  getTicketPlace: vi.fn(),
  ticketPlaceBrief: vi.fn(),
  setTicketPlace: vi.fn(),
  clearTicketPlace: vi.fn(),
  refreshTicketPlace: vi.fn(),
  keepTicketPlace: vi.fn(),
  markTicketPlace: vi.fn(),
  ticketPlaceSuggestion: vi.fn(),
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
// The card's live handlers, to fire sync actions at.
const sync = vi.hoisted(() => ({ handlers: [] as { run: (actions: unknown[]) => void; aggregates: string[] }[] }))
vi.mock('@/composables/useSyncActions', () => ({
  useSyncActions: (run: (actions: unknown[]) => void, options: { aggregates?: string[] } = {}) =>
    void sync.handlers.push({ run, aggregates: options.aggregates ?? [] }),
}))
/** Deliver `actions` as the sync stream would, to the handlers that asked for their aggregate. */
function fire(actions: { aggregate: string; aggregate_id: string; data?: unknown }[]): void {
  for (const h of sync.handlers) {
    const mine = actions.filter((a) => h.aggregates.length === 0 || h.aggregates.includes(a.aggregate))
    if (mine.length) h.run(mine.map((a) => ({ data: {}, ...a })))
  }
}
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({ name: 'LocationMap', props: { pins: Array, interactive: Boolean }, setup: () => () => h('div', { 'data-testid': 'map-stub' }) }),
}))
vi.mock('@/components/places/picker/PlacePickerHost.vue', () => ({
  default: defineComponent({ name: 'PlacePickerHost', props: { open: Boolean, startAt: String, nameable: Object, client: Object }, emits: ['choose', 'close'], setup: () => () => null }),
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
const OWN_ADDRESS = { kind: 'own_address' as const, person_uuid: 'u1' }
function suggestedSite(extra: Partial<SuggestedSite> = {}): SuggestedSite {
  return {
    kind: 'work_site', site_id: 1, location_id: 13, label: 'Head office › Studio B', street: '40 Moray St', city: 'Southbank', region: 'VIC',
    postal_code: '3006', country: 'AU', address: '40 Moray St, Southbank VIC 3006', latitude: -37.8255, longitude: 144.9614, has_point: true,
    precision: 'house', place_confirmed: true, residential: false, client: null, ...extra,
  }
}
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
  sync.handlers.length = 0
  localStorage.clear()
  env.map.value = true
  env.staff = true
  resetWorkspaceFeatures()
  for (const fn of [...Object.values(places), ...Object.values(contact)]) fn.mockReset()
  places.ticketPlaceBrief.mockResolvedValue(brief())
  places.ticketPlaceSuggestion.mockResolvedValue(OWN_ADDRESS)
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
    expect(places.ticketPlaceSuggestion).not.toHaveBeenCalled()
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
    expect(places.ticketPlaceSuggestion).not.toHaveBeenCalled()
  })
})

describe('who sees it', () => {
  it('a requester sees nothing and asks the server nothing', async () => {
    env.staff = false
    places.getTicketPlace.mockResolvedValue(place())
    await mountCard()
    expect(card().exists()).toBe(false)
    expect(places.getTicketPlace).not.toHaveBeenCalled()
    expect(places.ticketPlaceSuggestion).not.toHaveBeenCalled()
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

describe('what is suggested, in order', () => {
  const addable = () => (wrapper.findComponent(TicketPlaceCard).vm as unknown as { addable: boolean }).addable

  it('1. where the requester works: the site and its path, linked as the picker would', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.ticketPlaceSuggestion.mockResolvedValue(suggestedSite())
    places.setTicketPlace.mockResolvedValue(place(AT_SITE))
    await mountCard()
    expect(card().attributes('data-state')).toBe('suggested')
    expect(card().text()).toContain('ticket-place-suggested-work')
    expect(card().text()).toContain('Head office')
    expect(card().text()).toContain('40 Moray St, Southbank VIC 3006')
    expect(wrapper.find('[data-testid="map-stub"]').exists()).toBe(true)
    // The site's page opens from its name.
    expect(wrapper.findAllComponents(RouterLinkStub).map((l) => l.props('to'))).toContain('/places/1')
    expect(contact.listUserAddresses).not.toHaveBeenCalled()
    expect(places.setTicketPlace).not.toHaveBeenCalled()
    await wrapper.find('[data-testid="ticket-place-use"]').trigger('click')
    await flushPromises()
    expect(places.setTicketPlace).toHaveBeenCalledWith(412, { site_id: 1, location_id: 13 })
    expect(card().attributes('data-state')).toBe('placed')
    // Remembered among recent places, by id only, as a pick in the picker is.
    expect(Object.values(localStorage).join()).toContain('"siteId":1')
  })

  it("2. else their client's only site, named with its client", async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.ticketPlaceSuggestion.mockResolvedValue(
      suggestedSite({ kind: 'client_site', site_id: 5, location_id: null, label: 'Acme Depot', client: { id: 3, name: 'Acme' } }),
    )
    places.setTicketPlace.mockResolvedValue(place(AT_SITE))
    await mountCard()
    expect(card().text()).toContain('ticket-place-suggested-client-site')
    expect(card().text()).toContain('Acme Depot')
    await wrapper.find('[data-testid="ticket-place-use"]').trigger('click')
    await flushPromises()
    expect(places.setTicketPlace).toHaveBeenCalledWith(412, { site_id: 5 })
  })

  it('3. else their own address, read only when the server says they have no client', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    await mountCard()
    expect(places.ticketPlaceSuggestion).toHaveBeenCalledWith(412)
    expect(contact.listUserAddresses).toHaveBeenCalledWith('u1')
    expect(card().text()).toContain('27 Earl St, Windsor VIC 3181')
  })

  it('a client with several sites and no work site: no card, Add place in the details, and no address', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.ticketPlaceSuggestion.mockResolvedValue({ kind: 'none' })
    await mountCard()
    expect(card().exists()).toBe(false)
    expect(addable()).toBe(true)
    expect(contact.listUserAddresses).not.toHaveBeenCalled()
  })

  it('offers Add place only once the suggestion is known', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.ticketPlaceSuggestion.mockReturnValue(new Promise(() => {}))
    await mountCard()
    expect(card().exists()).toBe(false)
    expect(addable()).toBe(false)
  })

  it("hands the picker the client's sites to lead with when the requester is the client's, and not otherwise", async () => {
    pool.reset()
    pool.upsert('client', 3, { id: 3, name: 'Acme', code: null, archived_at: null, updated_at: '' })
    pool.upsert('site', 5, { id: 5, name: 'Acme Depot', client_id: 3, archived_at: null })
    pool.upsert('ticket', 412, { id: 412, client_id: null })
    pool.upsert('user', 'u1', { uuid: 'u1', name: 'Priya Raman', client_id: 3 })
    try {
      places.getTicketPlace.mockResolvedValue(null)
      places.ticketPlaceSuggestion.mockResolvedValue({ kind: 'none' })
      await mountCard()
      expect(picker().props('client')).toMatchObject({ id: 3, name: 'Acme', siteIds: [5], leads: true })
      // The ticket names the client and the requester has none: as before.
      pool.upsert('ticket', 412, { id: 412, client_id: 3 })
      pool.patch('user', 'u1', { client_id: null })
      await flushPromises()
      expect(picker().props('client')).toMatchObject({ id: 3, leads: false })
    } finally {
      pool.reset()
    }
  })

  it('asks again when a site, a client or the requester changes, and not for someone else', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.ticketPlaceSuggestion.mockResolvedValue({ kind: 'none' })
    await mountCard()
    expect(places.ticketPlaceSuggestion).toHaveBeenCalledTimes(1)
    // A second active site went, so the client has one: it is suggested now.
    places.ticketPlaceSuggestion.mockResolvedValue(
      suggestedSite({ kind: 'client_site', site_id: 5, location_id: null, label: 'Acme Depot', client: { id: 3, name: 'Acme' } }),
    )
    fire([{ aggregate: 'site', aggregate_id: '6' }])
    await flushPromises()
    expect(places.ticketPlaceSuggestion).toHaveBeenCalledTimes(2)
    expect(card().text()).toContain('Acme Depot')
    fire([{ aggregate: 'user', aggregate_id: 'someone-else' }])
    await flushPromises()
    expect(places.ticketPlaceSuggestion).toHaveBeenCalledTimes(2)
    fire([{ aggregate: 'user', aggregate_id: 'u1' }])
    await flushPromises()
    expect(places.ticketPlaceSuggestion).toHaveBeenCalledTimes(3)
  })

  it('suggests nothing, rather than failing, when the suggestion can’t be read', async () => {
    places.getTicketPlace.mockResolvedValue(null)
    places.ticketPlaceSuggestion.mockRejectedValue(new Error('500'))
    await mountCard()
    expect(card().exists()).toBe(false)
    expect(addable()).toBe(true)
  })
})

describe('the home marker', () => {
  const marker = () => wrapper.find('[data-testid="ticket-place-marker"]')

  it('a typed address is treated as a home until staff say it is a business, and back', async () => {
    places.getTicketPlace.mockResolvedValue(place())
    places.markTicketPlace.mockResolvedValue(place({ residential: false }))
    await mountCard()
    expect(wrapper.find('[data-testid="ticket-place-marker-state"]').text()).toBe('ticket-place-marker-home')
    const toggle = wrapper.find('[data-testid="ticket-place-marker-toggle"]')
    expect(toggle.text()).toBe('ticket-place-mark-business')
    // What it changes is said beside it, and read with it.
    const hint = marker().find(`#${toggle.attributes('aria-describedby')}`)
    expect(hint.text()).toBe('ticket-place-marker-hint')
    await toggle.trigger('click')
    await flushPromises()
    expect(places.markTicketPlace).toHaveBeenCalledWith(412, false)
    expect(wrapper.find('[data-testid="ticket-place-marker-state"]').text()).toBe('ticket-place-marker-business')
    places.markTicketPlace.mockResolvedValue(place())
    await wrapper.find('[data-testid="ticket-place-marker-toggle"]').trigger('click')
    await flushPromises()
    expect(places.markTicketPlace).toHaveBeenLastCalledWith(412, true)
  })

  it('a dropped pin carries it too', async () => {
    places.getTicketPlace.mockResolvedValue(place({ origin: 'pin', street: null, city: null, region: null, postal_code: null, country: null, address: null, precision: 'manual' }))
    await mountCard()
    expect(marker().exists()).toBe(true)
  })

  it("a site's place takes the site's answer, and a closed ticket changes nothing", async () => {
    places.getTicketPlace.mockResolvedValue(place(AT_SITE))
    await mountCard()
    expect(marker().exists()).toBe(false)
    wrapper.unmount()
    places.getTicketPlace.mockResolvedValue(place())
    await mountCard({ readonly: true })
    expect(marker().exists()).toBe(false)
  })

  it("a copy of someone's home address stays a home; a copy of their work address can be marked one", async () => {
    places.getTicketPlace.mockResolvedValue(place({ origin: 'person_address', origin_type: 'home', origin_person_uuid: 'u1' }))
    await mountCard()
    expect(marker().exists()).toBe(false)
    wrapper.unmount()
    places.getTicketPlace.mockResolvedValue(place({ origin: 'person_address', origin_type: 'work', origin_person_uuid: 'u1', residential: false }))
    await mountCard()
    expect(wrapper.find('[data-testid="ticket-place-marker-toggle"]').text()).toBe('ticket-place-mark-home')
  })
})

describe("the path to the place's site", () => {
  const links = () => wrapper.findAllComponents(RouterLinkStub).map((l) => l.props('to'))

  it('staff keep the link to an archived site, whose page offers Restore', async () => {
    places.getTicketPlace.mockResolvedValue(place(AT_SITE))
    places.ticketPlaceBrief.mockResolvedValue(
      brief({ gaps: ['archived'], identity: { ...brief().identity, site: { ...brief().identity.site!, archived: true } } }),
    )
    await mountCard()
    expect(links()).toContain('/places/1')
  })

  it('is plain text for a deleted site', async () => {
    // A deleted site leaves the copy and its path, unlinked.
    places.getTicketPlace.mockResolvedValue(place({ ...AT_SITE, site_id: null, label: 'Old depot' }))
    places.ticketPlaceBrief.mockResolvedValue(brief({ hand_off: { ...brief().hand_off, place_page: null } }))
    await mountCard()
    expect(card().text()).toContain('Old depot')
    expect(links().filter((to) => typeof to === 'string' && to.startsWith('/places/'))).toEqual([])
  })

  it('is plain text when the reader can’t open the site', async () => {
    places.getTicketPlace.mockResolvedValue(place(AT_SITE))
    places.ticketPlaceBrief.mockResolvedValue(brief({ hand_off: { ...brief().hand_off, place_page: null } }))
    await mountCard()
    expect(card().text()).toContain('Head office')
    expect(links()).not.toContain('/places/1')
  })
})
