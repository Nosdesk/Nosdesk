import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, ref } from 'vue'
import { PiniaColada } from '@pinia/colada'
import { flushPromises, type VueWrapper } from '@vue/test-utils'
import * as pool from '@nosdesk/core/sync/pool'
import type { CardData } from '@nosdesk/core/sync/views/types'
import { mountWithProviders } from '@/test/mountWithProviders'
import { applyWorkspaceFeatures, resetWorkspaceFeatures } from '@/composables/useWorkspaceFeatures'

// My day beside its map (E11): the placed jobs of the day as pins numbered
// in the day's order, which is an order and not a route. With the map off
// there is no control, no map and no request for where the jobs are beyond
// the towns the rows already say.

const places = vi.hoisted(() => ({ pins: vi.fn() }))
vi.mock('@nosdesk/core/services/placesService', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@nosdesk/core/services/placesService')>()),
  placesService: places,
}))
vi.mock('@/services/activeWorkspace', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/services/activeWorkspace')>()),
  workspaceReady: () => true,
  activeWorkspaceSlug: () => null,
}))
const env = vi.hoisted(() => ({ map: { value: true }, staff: true }))
vi.mock('@/composables/usePlacesMap', async () => {
  const { computed } = await import('vue')
  return {
    usePlacesMap: () => ({
      mapOn: computed(() => env.map.value),
      tileSource: computed(() => (env.map.value ? { scheme: 'spike', base: 'https://tiles.test' } : null)),
    }),
  }
})
vi.mock('@/stores/auth', () => ({ useAuthStore: () => ({ isTechnician: env.staff }) }))
vi.mock('@/composables/useUsersDirectory', async () => {
  const { computed } = await import('vue')
  return { useUsersDirectory: () => ({ getUserHandle: () => ({ user: computed(() => ({ name: 'Priya Raman' })) }) }) }
})
const mapProps = ref<Record<string, unknown> | null>(null)
vi.mock('@/components/location/LocationMap.vue', () => ({
  default: defineComponent({
    name: 'LocationMap',
    inheritAttrs: false,
    props: { pins: Array, selected: String, highlighted: String, cluster: { type: Boolean, default: true }, cooperative: { type: Boolean, default: true }, selectable: Boolean, tileSource: Object },
    emits: ['update:selected', 'update:highlighted'],
    setup(props) {
      return () => {
        mapProps.value = { ...props }
        return h('div', { 'data-testid': 'map-stub' })
      }
    },
  }),
}))

import AgendaView from '../AgendaView.vue'

const TODAY = '2026-12-02'
const NOW = '2026-12-01T00:00:00Z'

function job(id: number, title: string, time: string | null): CardData {
  return {
    id,
    number: id,
    title,
    workflow_state: { id: 2, name: 'Open', category: 'backlog', color: 'gray' },
    priority: 'none',
    requester_uuid: 'u-1',
    start_date: `${TODAY}T00:00:00`,
    start_time: time,
    due_date: null,
    created_at: NOW,
    updated_at: NOW,
    last_activity_at: NOW,
  } as CardData
}

function placed(ticketId: number, siteId: number | null = null): void {
  pool.upsert('ticket_place', ticketId, {
    ticket_id: ticketId,
    site_id: siteId,
    location_id: null,
    origin: siteId ? 'site' : 'typed',
    residential: !siteId,
    has_point: true,
    precision: 'house',
    updated_at: NOW,
  })
}

function at(key: string, ticketIds: number[], extra: Record<string, unknown> = {}) {
  return {
    key,
    site_id: null,
    address_hash: key,
    street: '27 Earl St',
    city: 'Windsor',
    address: '27 Earl St, Windsor VIC 3181',
    latitude: -37.8561,
    longitude: 144.9921,
    precision: 'house',
    place_confirmed: true,
    residential: true,
    jobs: ticketIds.map((ticket_id) => ({ ticket_id, location_id: null })),
    ...extra,
  }
}

// Booked 9:30 and 11:00, then Any time: 433 (placed), 440 (no place).
const BOOKED = [job(418, 'Projector won’t wake', '11:00:00'), job(412, 'Leaking tap', '09:30:00')]
const ANY = [job(440, 'Call back about invoice', null), job(433, 'Quote for bathroom', null)]

let wrapper: VueWrapper | null = null
const shown = vi.fn()

async function mountDay(map: boolean): Promise<VueWrapper> {
  const onMap = ref(map)
  const Host = defineComponent({
    setup() {
      return () =>
        h(AgendaView, {
          day: TODAY,
          map: onMap.value,
          'onUpdate:map': (v: boolean) => (onMap.value = v),
          onMapShown: shown,
          today: TODAY,
          plan: { overdue: [], booked: [BOOKED[1], BOOKED[0]], anyTime: ANY, undated: [] },
        })
    },
  })
  wrapper = mountWithProviders(Host, {}, {}, [PiniaColada])
  await flushPromises()
  return wrapper
}

const orders = (w: VueWrapper) => w.findAll('[data-row-order]').map((el) => el.find('[aria-hidden]').exists() ? el.find('[aria-hidden]').text() : '')

beforeEach(() => {
  env.map.value = true
  env.staff = true
  mapProps.value = null
  shown.mockReset()
  places.pins.mockReset()
  placed(412)
  placed(418, 1)
  placed(433)
  places.pins.mockResolvedValue({
    sites: [],
    locations: [],
    truncated: false,
    jobs: [
      at('address:v1:a', [412]),
      at('site:1', [418], { site_id: 1, address_hash: null, latitude: -37.8275, longitude: 144.9601 }),
      at('address:v1:c', [433], { latitude: -37.8676, longitude: 144.9809, precision: 'locality', street: null }),
    ],
  })
  applyWorkspaceFeatures({ places: 'shown', maps: 'shown' })
})

afterEach(() => {
  wrapper?.unmount()
  wrapper = null
  pool.reset()
  resetWorkspaceFeatures()
})

describe('My day beside its map', () => {
  it('offers the map only once a job of the day has a pin, and draws none until asked', async () => {
    const w = await mountDay(false)
    expect(w.find('[data-testid="day-map-toggle"]').exists()).toBe(true)
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.findAll('[data-row-order]')).toHaveLength(0)
    expect(shown).toHaveBeenLastCalledWith(false)
  })

  it('numbers the placed jobs in the day’s order, Booked by time then Any time', async () => {
    const w = await mountDay(true)
    expect(w.find('[data-testid="day-map"]').exists()).toBe(true)
    const pins = mapProps.value!.pins as { id: string; order: number; label: string }[]
    expect(pins.map((p) => [p.id, p.order])).toEqual([
      ['job:412', 1],
      ['job:418', 2],
      ['job:433', 3],
    ])
    // Numbered pins stand alone, and the map is the surface: no clusters,
    // and the wheel is the map's.
    expect(mapProps.value!.cluster).toBe(false)
    expect(mapProps.value!.cooperative).toBe(false)
    // The rows lead with the same numerals; the job with no pin has none.
    expect(orders(w)).toEqual(['1', '2', '', '3'])
    expect(w.find('[data-day-unplaced]').exists()).toBe(true)
    expect(shown).toHaveBeenLastCalledWith(true)
  })

  it('numbers a suggested place with the rest, and says it is a suggestion', async () => {
    const answer = await places.pins()
    places.pins.mockResolvedValue({ ...answer, suggested: [at('address:v1:d', [440], { city: 'Prahran' })] })
    const w = await mountDay(true)
    const pins = mapProps.value!.pins as { id: string; order: number; suggested?: boolean }[]
    expect(pins.map((p) => [p.id, p.order, p.suggested])).toEqual([
      ['job:412', 1, false],
      ['job:418', 2, false],
      ['job:440', 3, true],
      ['job:433', 4, false],
    ])
    expect(w.find('[data-row="440"] [data-row-place]').text()).toContain('job-place-suggested')
    expect(w.find('[data-row="412"] [data-row-place]').text()).toBe('Windsor')
    expect(w.find('[data-day-unplaced]').exists()).toBe(false)
  })

  it('the control goes back to the list alone, and the map unmounts', async () => {
    const w = await mountDay(true)
    await w.find('[data-testid="day-map-toggle"]').trigger('click')
    await flushPromises()
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(shown).toHaveBeenLastCalledWith(false)
  })

  it('a pin chosen on the map points at its row', async () => {
    const w = await mountDay(true)
    w.findComponent({ name: 'LocationMap' }).vm.$emit('update:selected', 'job:418')
    await flushPromises()
    expect(w.find('[data-row="418"]').classes()).toContain('bg-surface-hover')
    expect(w.find('[data-row="412"]').classes()).not.toContain('bg-surface-hover')
  })

  it('with the map off there is no control and no map, even when asked for', async () => {
    env.map.value = false
    const w = await mountDay(true)
    expect(w.find('[data-testid="day-map-toggle"]').exists()).toBe(false)
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
    expect(w.findAll('[data-row-order]')).toHaveLength(0)
    // The towns still read.
    expect(w.find('[data-row="412"] [data-row-place]').text()).toBe('Windsor')
  })

  it('a day whose jobs have no pin offers no map', async () => {
    places.pins.mockResolvedValue({ sites: [], locations: [], truncated: false, jobs: [at('address:v1:a', [412], { latitude: null, longitude: null, precision: null })] })
    const w = await mountDay(true)
    expect(w.find('[data-testid="day-map-toggle"]').exists()).toBe(false)
    expect(w.find('[data-testid="map-stub"]').exists()).toBe(false)
  })
})
