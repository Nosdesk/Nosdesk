import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import { mountWithProviders } from '@/test/mountWithProviders'

// The map under a person's address (02-experience.md 5.5): for staff, while
// the workspace draws maps. Anyone else, and everyone with the map off, gets
// the rows as text and no map mounts.

const contact = vi.hoisted(() => ({
  listUserAddresses: vi.fn(),
  setUserAddressPin: vi.fn(),
  clearUserAddressPin: vi.fn(),
}))
vi.mock('@nosdesk/core/services/userContactService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/userContactService')>()),
  ...contact,
}))
const env = vi.hoisted(() => ({ map: { value: true }, staff: { value: true } }))
vi.mock('@/composables/usePlacesMap', async () => {
  const { computed } = await import('vue')
  return {
    usePlacesMap: () => ({
      mapOn: computed(() => env.map.value),
      tileSource: computed(() => (env.map.value ? { scheme: 'spike', base: 'https://tiles.test' } : null)),
    }),
  }
})
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ get isTechnician() { return env.staff.value } }) }))
vi.mock('@/plugins/components/PluginSlot.vue', () => ({
  default: defineComponent({ name: 'PluginSlot', props: { target: String, context: Object }, render: () => h('div', { 'data-testid': 'plugin-slot' }) }),
}))
const maps = ref<Record<string, unknown>[]>([])
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({
    name: 'LocationMap',
    inheritAttrs: false,
    props: { pins: Array, interactive: { type: Boolean, default: true }, centerPin: Boolean, center: Object },
    emits: ['center'],
    setup(props, { expose }) {
      expose({ setView: vi.fn() })
      return () => {
        if (!props.centerPin) maps.value.push({ ...props })
        return h('div', { 'data-testid': props.centerPin ? 'pin-map' : 'map-stub' })
      }
    },
  }),
}))

import UserAddressesCard from '../UserAddressesCard.vue'

const UUID = '019a0000-0000-7000-8000-0000000000b1'

function address(id: number, extra: Record<string, unknown> = {}) {
  return {
    id,
    user_uuid: UUID,
    address_type: 'home',
    is_primary: id === 1,
    street: '27 Earl St',
    city: 'Windsor',
    region: 'VIC',
    postal_code: '3181',
    country: 'AU',
    source: null,
    label: null,
    pin: { status: 'placed', latitude: -37.8561, longitude: 144.9921, precision: 'house', place_confirmed: true },
    ...extra,
  }
}

let wrapper: VueWrapper | null = null
async function mountCard(): Promise<VueWrapper> {
  wrapper = mountWithProviders(UserAddressesCard, { uuid: UUID, editable: true })
  await flushPromises()
  return wrapper
}

beforeEach(() => {
  env.map.value = true
  env.staff.value = true
  maps.value = []
  for (const fn of Object.values(contact)) fn.mockReset()
})
afterEach(() => {
  wrapper?.unmount()
  wrapper = null
})

describe('the map under an address', () => {
  it('opens the primary address’s map and leaves the others behind "Show map"', async () => {
    contact.listUserAddresses.mockResolvedValue([address(1), address(2, { street: '40 Moray St', city: 'Southbank' })])
    const w = await mountCard()
    expect(w.findAll('[data-testid="address-map"]')).toHaveLength(1)
    const toggles = w.findAll('[data-testid="address-toggle-map"]')
    expect(toggles.map((t) => t.attributes('aria-expanded'))).toEqual(['true', 'false'])
    await toggles[1].trigger('click')
    expect(w.findAll('[data-testid="address-map"]')).toHaveLength(2)
    // A card on a scrolling page: no gestures.
    expect(maps.value.every((m) => m.interactive === false)).toBe(true)
    // The plugin slot stays under every row.
    expect(w.findAll('[data-testid="plugin-slot"]')).toHaveLength(2)
  })

  it('says Approximate with its reason, never alone', async () => {
    contact.listUserAddresses.mockResolvedValue([address(1, { street: 'Earl St', pin: { status: 'placed', latitude: -37.8561, longitude: 144.9921, precision: 'street', place_confirmed: true } })])
    const w = await mountCard()
    expect(w.get('[data-testid="address-approximate"]').text()).toBe('location-map-approximate-street')
    // Open in Maps sends the text for an approximate pin, not the point.
    const href = w.get('[data-testid="address-open-maps"]').attributes('href')!
    expect(href).not.toContain('-37.856100')
    expect(decodeURIComponent(href)).toContain('Earl St')
  })

  it('offers "Drop a pin" for an address the geocoder couldn’t place', async () => {
    contact.listUserAddresses.mockResolvedValue([address(1, { pin: { status: 'not_found' } })])
    const w = await mountCard()
    expect(w.find('[data-testid="address-map"]').exists()).toBe(false)
    expect(w.get('[data-testid="address-not-placed"]').text()).toBe('user-addresses-not-placed')
    expect(w.get('[data-testid="address-move-pin"]').text()).toBe('user-addresses-drop-pin')
  })

  it('staff move a synced address’s pin, and the row takes the server’s answer', async () => {
    contact.listUserAddresses.mockResolvedValue([address(1, { source: 'microsoft', pin: { status: 'placed', latitude: -37.8561, longitude: 144.9921, precision: 'street', place_confirmed: true } })])
    contact.setUserAddressPin.mockResolvedValue(address(1, { source: 'microsoft', pin: { status: 'placed', latitude: -37.857, longitude: 144.993, precision: 'manual', place_confirmed: true } }))
    const w = await mountCard()
    await w.get('[data-testid="address-move-pin"]').trigger('click')
    await flushPromises()
    w.findAllComponents({ name: 'LocationMap' }).find((m) => m.props('centerPin'))!.vm.$emit('center', { lat: -37.857, lon: 144.993 })
    await flushPromises()
    // The dialog's footer is drawn in the overlay layer.
    document.querySelector<HTMLElement>('[data-testid="move-pin-save"]')!.click()
    await flushPromises()
    expect(contact.setUserAddressPin).toHaveBeenCalledWith(UUID, 1, -37.857, 144.993)
    // Exact now: the reason is gone.
    expect(w.find('[data-testid="address-approximate"]').exists()).toBe(false)
  })

  it('mounts no map with the workspace’s map off, and keeps Open in Maps', async () => {
    env.map.value = false
    contact.listUserAddresses.mockResolvedValue([address(1, { pin: undefined })])
    const w = await mountCard()
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.find('[data-testid="address-move-pin"]').exists()).toBe(false)
    expect(w.find('[data-testid="address-toggle-map"]').exists()).toBe(false)
    expect(decodeURIComponent(w.get('[data-testid="address-open-maps"]').attributes('href')!)).toContain('27 Earl St')
  })

  it('shows someone who isn’t staff the rows as they were: no map, no pin, no actions', async () => {
    env.staff.value = false
    contact.listUserAddresses.mockResolvedValue([address(1)])
    const w = await mountCard()
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.find('[data-testid="address-actions"]').exists()).toBe(false)
    expect(w.findAll('[data-testid="plugin-slot"]')).toHaveLength(1)
  })
})
